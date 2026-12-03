//! Middleware pipeline for actions.
//!
//! Middleware runs before every action dispatch, regardless of transport
//! (HTTP, IPC, or in-process). Built-ins:
//! - [`RequireAuth`]: reject unauthenticated calls.
//! - [`RateLimiter`]: simple in-memory fixed-window limiter.

use crate::ctx::Ctx;
use crate::error::RufastError;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[async_trait]
pub trait Middleware: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    async fn before(&self, ctx: &Ctx, action: &str, input: &Value) -> Result<(), RufastError>;
}

static MIDDLEWARE: Mutex<Vec<Arc<dyn Middleware>>> = Mutex::new(Vec::new());

/// Register a middleware in the global pipeline.
pub fn use_middleware<M: Middleware>(m: M) {
    let mut guard = MIDDLEWARE.lock().unwrap_or_else(|e| e.into_inner());
    if guard.iter().any(|e| e.name() == m.name()) {
        return;
    }
    guard.push(Arc::new(m));
}

/// All registered middleware.
pub fn all() -> Vec<Arc<dyn Middleware>> {
    MIDDLEWARE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Reject calls that are not authenticated.
#[derive(Debug, Clone, Copy)]
pub struct RequireAuth;

#[async_trait]
impl Middleware for RequireAuth {
    fn name(&self) -> &'static str {
        "require_auth"
    }

    async fn before(&self, ctx: &Ctx, _action: &str, _input: &Value) -> Result<(), RufastError> {
        if ctx.auth.is_none() {
            return Err(RufastError::Unauthorized);
        }
        Ok(())
    }
}

/// In-memory fixed-window rate limiter keyed by user id (or `"anon"`).
pub struct RateLimiter {
    max: u32,
    window: Duration,
    hits: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    pub fn new(max: u32, window_secs: u64) -> Self {
        Self {
            max,
            window: Duration::from_secs(window_secs),
            hits: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl Middleware for RateLimiter {
    fn name(&self) -> &'static str {
        "rate_limiter"
    }

    async fn before(&self, ctx: &Ctx, _action: &str, _input: &Value) -> Result<(), RufastError> {
        let key = ctx
            .auth
            .as_ref()
            .map(|u| u.id.clone())
            .unwrap_or_else(|| "anon".to_string());
        let now = Instant::now();
        let mut hits = self.hits.lock().unwrap_or_else(|e| e.into_inner());
        let entry = hits.entry(key).or_insert((now, 0));
        if now.duration_since(entry.0) > self.window {
            *entry = (now, 0);
        }
        entry.1 += 1;
        if entry.1 > self.max {
            return Err(RufastError::TooManyRequests);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Db;
    use crate::ctx::AppConfig;
    use std::sync::Arc;

    async fn ctx(auth: bool) -> Ctx {
        let db = Db::connect("sqlite::memory:").await.unwrap();
        let mut c = Ctx::new(db, Arc::new(AppConfig::default()), "r");
        if auth {
            c = c.with_auth(crate::AuthUser {
                id: "u1".into(),
                email: None,
            });
        }
        c
    }

    #[tokio::test]
    async fn require_auth_rejects_anon() {
        let c = ctx(false).await;
        assert!(RequireAuth.before(&c, "a", &Value::Null).await.is_err());
    }

    #[tokio::test]
    async fn rate_limiter_blocks_after_max() {
        let c = ctx(true).await;
        let rl = RateLimiter::new(2, 60);
        assert!(rl.before(&c, "a", &Value::Null).await.is_ok());
        assert!(rl.before(&c, "a", &Value::Null).await.is_ok());
        assert!(rl.before(&c, "a", &Value::Null).await.is_err());
    }
}

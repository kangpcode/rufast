//! Execution context passed to every action handler.

use serde::Serialize;
use std::sync::Arc;

use crate::db::Db;

/// Authenticated user (minimal).
#[derive(Debug, Clone, Serialize)]
pub struct AuthUser {
    pub id: String,
    pub email: Option<String>,
}

/// Shared configuration handle.
#[derive(Debug, Clone, Default)]
pub struct AppConfig {
    pub app_key: String,
    pub env: String,
}

/// Execution context for an action.
#[derive(Clone)]
pub struct Ctx {
    pub db: Db,
    pub auth: Option<AuthUser>,
    pub config: Arc<AppConfig>,
    pub request_id: String,
}

impl Ctx {
    pub fn new(db: Db, config: Arc<AppConfig>, request_id: impl Into<String>) -> Self {
        Self {
            db,
            auth: None,
            config,
            request_id: request_id.into(),
        }
    }

    pub fn with_auth(mut self, user: AuthUser) -> Self {
        self.auth = Some(user);
        self
    }
}

impl std::fmt::Debug for Ctx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ctx")
            .field("auth", &self.auth)
            .field("request_id", &self.request_id)
            .finish()
    }
}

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
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_key: String,
    pub env: String,
    pub host: String,
    pub port: u16,
    pub database_url: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_key: String::new(),
            env: "development".to_string(),
            host: "127.0.0.1".to_string(),
            port: 3000,
            database_url: "sqlite://storage/rufast.db?mode=rwc".to_string(),
        }
    }
}

impl AppConfig {
    /// Load configuration from the environment (and `.env` if present).
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        Self {
            app_key: std::env::var("APP_KEY").unwrap_or_default(),
            env: std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string()),
            host: std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(3000),
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://storage/rufast.db?mode=rwc".to_string()),
        }
    }

    /// Return the `host:port` socket address string.
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn is_production(&self) -> bool {
        self.env == "production"
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_from_env_reads_app_key() {
        // SAFETY: single-threaded test; we set and read our own variable.
        unsafe { std::env::set_var("APP_KEY", "test-key-123") };
        let cfg = AppConfig::from_env();
        assert_eq!(cfg.app_key, "test-key-123");
        assert!(!cfg.is_production());
    }
}

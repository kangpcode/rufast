//! Database connection helpers built on SeaORM.

use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;

use crate::error::RufastError;

/// Wrapper around a SeaORM connection.
#[derive(Clone)]
pub struct Db {
    pub conn: DatabaseConnection,
}

impl Db {
    pub async fn connect(url: &str) -> Result<Self, RufastError> {
        let mut opt = ConnectOptions::new(url.to_string());
        opt.max_connections(20)
            .min_connections(2)
            .connect_timeout(Duration::from_secs(10))
            .acquire_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(600))
            .sqlx_logging(false);
        let conn = Database::connect(opt)
            .await
            .map_err(|e| RufastError::Database(e.to_string()))?;
        Ok(Self { conn })
    }

    pub fn connection(&self) -> &DatabaseConnection {
        &self.conn
    }

    /// Execute a single SQL statement (used by the migrator).
    pub async fn execute(&self, sql: &str) -> Result<(), RufastError> {
        use sea_orm::{ConnectionTrait, Statement};
        let backend = self.conn.get_database_backend();
        self.conn
            .execute(&Statement::from_string(backend, sql.to_string()))
            .await
            .map(|_| ())
            .map_err(|e| RufastError::Database(e.to_string()))
    }
}

/// Read DATABASE_URL from environment (or .env) and connect.
pub async fn connect_from_env() -> Result<Db, RufastError> {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://storage/rufast.db?mode=rwc".to_string());
    Db::connect(&url).await
}

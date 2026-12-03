use crate::action::{Action, register};
use crate::ctx::Ctx;
use crate::error::RufastError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use specta::Type;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Validate)]
pub struct HealthPingInput {
    #[validate(length(min = 1, max = 64))]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct HealthPingOutput {
    pub status: String,
    pub db: String,
    pub echo: Option<String>,
    pub request_id: String,
}

pub struct HealthPing;

#[async_trait]
impl Action for HealthPing {
    const NAME: &'static str = "health.ping";
    const HTTP: Option<&'static str> = Some("GET /api/health/ping");
    const IPC: Option<&'static str> = Some("health_ping");

    type Input = HealthPingInput;
    type Output = HealthPingOutput;

    async fn handle(ctx: Ctx, input: Self::Input) -> Result<Self::Output, RufastError> {
        let db = match ctx.db.connection().ping().await {
            Ok(()) => "ok".to_string(),
            Err(e) => return Err(RufastError::Database(e.to_string())),
        };
        Ok(HealthPingOutput {
            status: "ok".to_string(),
            db,
            echo: input.message,
            request_id: ctx.request_id,
        })
    }
}

pub fn register_health() {
    register::<HealthPing>();
}

use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json,
};
use rufast_compiler::compile_web;
use rufast_core::{Ctx, RufastError, AppConfig, action, init};
use serde_json::Value;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
pub struct AppState {
    pub ctx: Ctx,
}

pub fn build_app(ctx: Ctx) -> Router {
    init();
    let state = AppState { ctx };
    Router::new()
        .route("/", get(index_handler))
        .route("/api/{action}", post(action_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn index_handler(State(_state): State<AppState>) -> Result<Html<String>, (StatusCode, String)> {
    let template = r#"<Page><Heading>Rufast</Heading><Text>{{ $message }}</Text></Page>"#;
    let html = compile_web(template).map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    })?;
    // Replace interpolation placeholder with a static message for the demo page.
    let html = html.replace("{$message}", "Hello from Rufast");
    Ok(Html(html))
}

async fn action_handler(
    State(state): State<AppState>,
    Path(action_name): Path<String>,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    match action::dispatch(state.ctx.clone(), &action_name, payload).await {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => {
            let status = StatusCode::from_u16(e.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, Json(e.to_json(&state.ctx.request_id)))
        }
    }
}
EOF
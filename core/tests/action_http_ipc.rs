use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    response::IntoResponse,
    routing::post,
};
use http_body_util::BodyExt;
use rufast_core::{AppConfig, Ctx, Db, RufastError, action, init};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn health_action_identical_via_http_and_ipc() {
    init();

    let db = Db::connect("sqlite::memory:").await.expect("db");
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-42".to_string());

    let input = json!({"message": "hello"});

    // IPC path
    let ipc_result = action::dispatch(ctx.clone(), "health.ping", input.clone())
        .await
        .expect("ipc dispatch");
    assert_eq!(ipc_result["status"], "ok");

    // HTTP path: wrap the same dispatch in an Axum handler
    let app = Router::new()
        .route(
            "/api/health/ping",
            post(
                |State(ctx): State<Ctx>, Json(payload): Json<Value>| async move {
                    match action::dispatch(ctx, "health.ping", payload).await {
                        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
                        Err(e) => {
                            let status = StatusCode::from_u16(e.status_code()).unwrap();
                            (status, Json(e.to_json("req-42"))).into_response()
                        }
                    }
                },
            ),
        )
        .with_state(ctx);

    let req = Request::builder()
        .method("POST")
        .uri("/api/health/ping")
        .header("content-type", "application/json")
        .body(Body::from(input.to_string()))
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let http_result: Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(ipc_result, http_result);
}

#[tokio::test]
async fn invalid_input_returns_422_json() {
    init();

    let db = Db::connect("sqlite::memory:").await.expect("db");
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-99".to_string());

    // message too long (>64) and empty not allowed? empty string length 0 < min 1
    let input = json!({"message": ""});

    let err = action::dispatch(ctx, "health.ping", input)
        .await
        .unwrap_err();
    assert_eq!(err.status_code(), 422);
    assert_eq!(err.code(), "validation_failed");

    let body = err.to_json("req-99");
    assert_eq!(body["message"], "The given data was invalid.");
    assert_eq!(body["code"], "validation_failed");
    assert_eq!(body["request_id"], "req-99");
    let errors = &body["errors"];
    assert!(errors["message"].is_array(), "errors: {}", errors);
}

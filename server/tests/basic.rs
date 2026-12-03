use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use rufast_core::{AppConfig, Ctx, Db};
use rufast_server::build_app;
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn index_page_renders() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-1".to_string());
    let app = build_app(ctx);

    let resp = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8_lossy(&bytes);
    assert!(body.contains("Rufast"));
}

#[tokio::test]
async fn action_endpoint_dispatches() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-2".to_string());
    let app = build_app(ctx);

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/health.ping")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"message":"hi"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "ok");
    assert_eq!(body["echo"], "hi");
}

#[tokio::test]
async fn metadata_route_honours_get_method() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-3".to_string());
    let app = build_app(ctx);

    // `health.ping` declares `GET /api/health/ping`, so a GET must succeed.
    let resp = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/health/ping")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "ok");
}

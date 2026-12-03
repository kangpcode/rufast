use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use rufast::build_app;
use rufast::{AppConfig, Ctx, Db};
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

#[tokio::test]
async fn get_route_merges_query_params_and_sets_security_headers() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-4".to_string());
    let app = build_app(ctx);

    let resp = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/health/ping?message=pong")
                .header("x-request-id", "custom-req-99")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );
    assert_eq!(resp.headers().get("x-request-id").unwrap(), "custom-req-99");
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["echo"], "pong");
    assert_eq!(body["request_id"], "custom-req-99");
}

#[tokio::test]
async fn serves_design_token_stylesheet() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-5".to_string());
    let app = build_app(ctx);

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/assets/rufast-ui.css")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let css = String::from_utf8_lossy(&bytes);
    assert!(css.contains("--rf-radius-clay"));
    assert!(css.contains(".rf-glass"));
}

#[tokio::test]
async fn csrf_endpoint_issues_token() {
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-csrf".to_string());
    let app = build_app(ctx);

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/csrf")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let token = body["token"].as_str().unwrap();
    assert!(!token.is_empty());
}

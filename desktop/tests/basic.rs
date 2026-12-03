use rufast_core::{AppConfig, Ctx, Db};
use rufast_desktop::IpcBridge;
use std::sync::Arc;

#[tokio::test]
async fn ipc_invokes_core_without_http() {
    rufast_core::init();
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-d".to_string());
    let bridge = IpcBridge::new(ctx);

    let out = bridge
        .invoke("health.ping", serde_json::json!({"message": "hi"}))
        .await
        .unwrap();
    assert_eq!(out["status"], "ok");
    assert_eq!(out["echo"], "hi");
}

#[tokio::test]
async fn ipc_error_carries_request_id() {
    rufast_core::init();
    let db = Db::connect("sqlite::memory:").await.unwrap();
    let ctx = Ctx::new(db, Arc::new(AppConfig::default()), "req-err".to_string());
    let bridge = IpcBridge::new(ctx);

    // Empty message violates the min-length rule -> 422 validation error.
    let err = bridge
        .invoke_ipc("health.ping", serde_json::json!({"message": ""}))
        .await
        .unwrap_err();
    assert_eq!(err.status, 422);
    assert_eq!(err.code, "validation_failed");
    assert_eq!(err.request_id, "req-err");
}

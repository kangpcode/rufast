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

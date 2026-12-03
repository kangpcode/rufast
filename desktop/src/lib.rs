//! Rufast desktop backend.
//!
//! Provides an IPC bridge that invokes core actions without HTTP,
//! and vibrancy helpers (Mica/Acrylic/vibrancy). Real Tauri command
//! wrappers and `window-vibrancy` integration land once the Tauri
//! toolchain is available in the build environment.

use rufast_core::{ActionMeta, Ctx, IpcError, RufastError};
use serde_json::Value;

pub mod vibrancy;

#[derive(Clone)]
pub struct IpcBridge {
    ctx: Ctx,
}

impl IpcBridge {
    pub fn new(ctx: Ctx) -> Self {
        rufast_core::init();
        Self { ctx }
    }

    /// List all actions registered in `ActionRegistry`.
    pub fn list_actions(&self) -> Vec<ActionMeta> {
        rufast_core::list()
    }

    /// Check whether a named action is registered.
    pub fn has_action(&self, action: &str) -> bool {
        rufast_core::exists(action)
    }

    pub async fn invoke(&self, action: &str, input: Value) -> Result<Value, RufastError> {
        rufast_core::dispatch(self.ctx.clone(), action, input).await
    }

    /// Invoke an action with a custom per-call request id.
    pub async fn invoke_with_request_id(
        &self,
        action: &str,
        input: Value,
        request_id: impl Into<String>,
    ) -> Result<Value, IpcError> {
        let mut call_ctx = self.ctx.clone();
        let req_id = request_id.into();
        call_ctx.request_id = req_id.clone();
        rufast_core::dispatch(call_ctx, action, input)
            .await
            .map_err(|e| IpcError::new(&e, req_id))
    }

    /// Invoke an action, returning a serializable `IpcError` (with request id)
    /// suitable for sending across the Tauri IPC boundary.
    pub async fn invoke_ipc(&self, action: &str, input: Value) -> Result<Value, IpcError> {
        self.invoke(action, input)
            .await
            .map_err(|e| IpcError::new(&e, self.ctx.request_id.clone()))
    }
}

pub use vibrancy::{VibrancyMode, apply_vibrancy};

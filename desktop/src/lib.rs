//! Rufast desktop backend.
//!
//! Provides an IPC bridge that invokes core actions without HTTP,
//! and vibrancy helpers (Mica/Acrylic/vibrancy). Real Tauri command
//! wrappers and `window-vibrancy` integration land once the Tauri
//! toolchain is available in the build environment.

use rufast_core::{Ctx, RufastError};
use serde_json::Value;

pub mod vibrancy;

#[derive(Clone)]
pub struct IpcBridge {
    ctx: Ctx,
}

impl IpcBridge {
    pub fn new(ctx: Ctx) -> Self {
        Self { ctx }
    }

    pub async fn invoke(&self, action: &str, input: Value) -> Result<Value, RufastError> {
        rufast_core::dispatch(self.ctx.clone(), action, input).await
    }
}

pub use vibrancy::{VibrancyMode, apply_vibrancy};

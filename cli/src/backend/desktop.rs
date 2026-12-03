//! Desktop backend.
//!
//! Tauri renders the compiled HTML in a system webview, so the desktop
//! output is identical to the Web output. Keeping a distinct backend keeps
//! the `Target` surface honest and lets desktop-only transforms (e.g. IPC
//! binding hints) be added later without touching the Web path.

use super::web::WebBackend;
use crate::ir::IrTemplate;

pub struct DesktopBackend;

impl DesktopBackend {
    pub fn render(template: &IrTemplate) -> String {
        WebBackend::render(template)
    }
}

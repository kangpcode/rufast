//! Window vibrancy helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VibrancyMode {
    Mica,
    Acrylic,
    Vibrancy,
    None,
}

/// Apply a vibrancy effect to a window handle.
///
/// Stub: real implementation uses `window-vibrancy` once Tauri is wired.
pub fn apply_vibrancy(_mode: VibrancyMode) -> Result<(), String> {
    Ok(())
}

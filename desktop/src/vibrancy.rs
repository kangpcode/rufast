//! Window vibrancy helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VibrancyMode {
    Mica,
    Acrylic,
    Vibrancy,
    None,
}

impl VibrancyMode {
    /// Return the recommended vibrancy mode for the current target OS.
    pub fn platform_default() -> Self {
        if cfg!(target_os = "windows") {
            Self::Mica
        } else if cfg!(target_os = "macos") {
            Self::Vibrancy
        } else {
            Self::None
        }
    }
}

/// Apply a vibrancy effect to a window handle.
///
/// Planned stub: delegates to `window-vibrancy` when built inside a Tauri app
/// with native windowing system libraries enabled.
pub fn apply_vibrancy(_mode: VibrancyMode) -> Result<(), String> {
    Ok(())
}

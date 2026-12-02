//! Validation integration.
//!
//! Rufast standardizes on the `validator` crate (chosen over `garde`):
//! - Mature, widely used, derives `Validate` with field-level rules.
//! - `ValidationErrors` naturally maps to a field -> [messages] map,
//!   which matches the Laravel 422 error shape.
//! - Supports custom validators and i18n-friendly message overrides.

pub use validator::{Validate, ValidationError, ValidationErrors};

/// Validate a value and convert errors into `RufastError`.
pub fn validate_input<T: Validate>(input: &T) -> Result<(), crate::error::RufastError> {
    input
        .validate()
        .map_err(crate::error::RufastError::validation)
}

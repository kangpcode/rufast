//! Rufast core: models, controllers, validation, auth, db, error.

pub mod action;
pub mod ctx;
pub mod db;
pub mod error;
pub mod tokens;
pub mod validation;

pub use action::{Action, ActionMeta, dispatch, exists, list, register, suggest};
pub use ctx::{AppConfig, AuthUser, Ctx};
pub use db::{Db, connect_from_env};
pub use error::{IpcError, RufastError};
pub use tokens::Tokens;
pub use validation::{Validate, ValidationErrors};

/// Register all built-in actions.
pub fn init() {
    action::health::register_health();
}

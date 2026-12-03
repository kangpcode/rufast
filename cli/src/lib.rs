//! Rufast — full-stack, cross-platform framework (Rust core).
//!
//! Single facade crate containing everything:
//! - Unified Controller, error model, DB, validation, design tokens.
//! - `.fast` lexer/parser/AST/IR + Web/Desktop/Mobile backends.
//! - Axum server (views + action endpoints).
//! - Tauri IPC bridge + vibrancy.
//! - The `rufast` command-line tool (see the binary).

// Core modules.
pub mod action;
pub mod ctx;
pub mod db;
pub mod error;
pub mod tokens;
pub mod validation;

// Compiler modules.
pub mod ast;
pub mod backend;
pub mod compile;
pub mod expand;
pub mod ir;
pub mod parser;
pub mod span;
pub mod transform;

// Server + desktop.
pub mod desktop;
pub mod fastauth;
pub mod fastcache;
pub mod fastconfig;
pub mod fasthash;
pub mod fastid;
pub mod fastjson;
pub mod fastlog;
pub mod fastqueue;
pub mod fastsocket;
pub mod faststorage;
pub mod faststream;
pub mod fasttext;
pub mod fasttime;
pub mod middleware;
pub mod server;
pub mod vibrancy;

// Core re-exports.
pub use action::{Action, ActionMeta, dispatch, exists, list, register, suggest};
pub use ctx::{AppConfig, AuthUser, Ctx};
pub use db::{Db, connect_from_env};
pub use error::{IpcError, RufastError};
pub use tokens::Tokens;
pub use validation::{Validate, ValidationErrors};

// Compiler re-exports.
pub use compile::{
    FsViewLoader, Target, ViewLoader, compile, compile_all, compile_all_with, compile_web,
    compile_web_with, compile_web_with_auth, compile_with, compile_with_auth,
};
pub use parser::Parser;
pub use span::Span;

// Server + desktop re-exports.
pub use desktop::{IpcBridge, VibrancyMode, apply_vibrancy};
pub use middleware::{Middleware, RateLimiter, RequireAuth, use_middleware};
pub use server::{AppState, build_app, serve};

/// Register all built-in actions.
pub fn init() {
    action::health::register_health();
}

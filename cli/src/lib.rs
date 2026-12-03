//! Rufast — full-stack, cross-platform framework (Laravel DX, Rust core).
//!
//! This crate is the public facade: it re-exports the building blocks and ships
//! the `rufast` command-line tool.
//!
//! - [`rufast_core`]: Unified Controller, error model, DB, validation, tokens.
//! - [`rufast_compiler`]: `.fast` lexer/parser/AST/IR + Web/Desktop/Mobile backends.
//! - [`rufast_server`]: Axum server (views + action endpoints).
//! - [`rufast_desktop`]: Tauri IPC bridge + vibrancy.

pub use rufast_compiler::{Parser, Span, Target, compile, compile_all, compile_web};
pub use rufast_core::{
    AppConfig, AuthUser, Ctx, Db, IpcError, RufastError, Tokens, action, connect_from_env,
    dispatch, init, list,
};
pub use rufast_desktop::{IpcBridge, VibrancyMode, apply_vibrancy};
pub use rufast_server::{AppState, build_app};

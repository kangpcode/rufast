//! Rufast compiler: .fast lexer/parser/AST/IR/backends.

pub mod ast;
pub mod backend;
pub mod compile;
pub mod ir;
pub mod parser;
pub mod span;
pub mod transform;

pub use compile::{Target, compile, compile_all, compile_web};
pub use parser::Parser;
pub use span::Span;

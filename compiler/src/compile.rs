#![allow(clippy::result_large_err)]
use crate::backend::WebBackend;
use crate::parser::Parser;
use crate::transform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Web,
    Desktop,
    Mobile,
}

pub fn compile_web(source: &str) -> Result<String, crate::parser::ParseError> {
    let mut parser = Parser::new(source);
    let template = parser.parse()?;
    let ir = transform::lower(&template);
    Ok(WebBackend::render(&ir))
}

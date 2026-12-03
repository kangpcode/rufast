#![allow(clippy::result_large_err)]
use crate::backend::{DesktopBackend, MobileBackend, WebBackend};
use crate::parser::Parser;
use crate::transform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Web,
    Desktop,
    Mobile,
}

impl Target {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }
}

impl std::str::FromStr for Target {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "web" => Ok(Self::Web),
            "desktop" => Ok(Self::Desktop),
            "mobile" => Ok(Self::Mobile),
            other => Err(format!(
                "unknown target '{}' (expected web|desktop|mobile)",
                other
            )),
        }
    }
}

/// Compile a `.fast` template to the Web target (HTML).
pub fn compile_web(source: &str) -> Result<String, crate::parser::ParseError> {
    compile(source, Target::Web)
}

/// Compile a `.fast` template to the given target.
pub fn compile(source: &str, target: Target) -> Result<String, crate::parser::ParseError> {
    let mut parser = Parser::new(source);
    let template = parser.parse()?;
    let ir = transform::lower(&template);
    Ok(match target {
        Target::Web => WebBackend::render(&ir),
        Target::Desktop => DesktopBackend::render(&ir),
        Target::Mobile => MobileBackend::render(&ir),
    })
}

/// Compile every target, returning `(target, output)` pairs.
pub fn compile_all(source: &str) -> Result<Vec<(Target, String)>, crate::parser::ParseError> {
    let mut parser = Parser::new(source);
    let template = parser.parse()?;
    let ir = transform::lower(&template);
    Ok(vec![
        (Target::Web, WebBackend::render(&ir)),
        (Target::Desktop, DesktopBackend::render(&ir)),
        (Target::Mobile, MobileBackend::render(&ir)),
    ])
}

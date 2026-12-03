#![allow(clippy::result_large_err)]
use crate::backend::{DesktopBackend, MobileBackend, WebBackend};
use crate::parser::Parser;
use crate::transform;
use std::path::PathBuf;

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

/// Resolves view names (used by `@include`, `@extends`) to template source.
pub trait ViewLoader {
    fn load(&self, name: &str) -> Option<String>;
}

/// Filesystem loader rooted at a views directory (default `resources/views`).
#[derive(Debug, Clone)]
pub struct FsViewLoader {
    root: PathBuf,
}

impl FsViewLoader {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl Default for FsViewLoader {
    fn default() -> Self {
        Self::new("resources/views")
    }
}

impl ViewLoader for FsViewLoader {
    fn load(&self, name: &str) -> Option<String> {
        let path = self.root.join(format!("{name}.fast"));
        std::fs::read_to_string(path).ok()
    }
}

/// Compile a `.fast` template to the Web target (HTML).
pub fn compile_web(source: &str) -> Result<String, crate::parser::ParseError> {
    compile_web_with(source, &FsViewLoader::default())
}

/// Compile to Web with a custom view loader.
pub fn compile_web_with(
    source: &str,
    loader: &dyn ViewLoader,
) -> Result<String, crate::parser::ParseError> {
    compile_with(source, Target::Web, loader)
}

/// Compile to Web with a custom view loader and auth state.
pub fn compile_web_with_auth(
    source: &str,
    loader: &dyn ViewLoader,
    auth: bool,
) -> Result<String, crate::parser::ParseError> {
    compile_with_auth(source, Target::Web, loader, auth)
}

/// Compile a `.fast` template to the given target.
pub fn compile(source: &str, target: Target) -> Result<String, crate::parser::ParseError> {
    compile_with(source, target, &FsViewLoader::default())
}

/// Compile with a custom view loader.
pub fn compile_with(
    source: &str,
    target: Target,
    loader: &dyn ViewLoader,
) -> Result<String, crate::parser::ParseError> {
    compile_with_auth(source, target, loader, false)
}

/// Compile with a custom view loader and auth state.
pub fn compile_with_auth(
    source: &str,
    target: Target,
    loader: &dyn ViewLoader,
    auth: bool,
) -> Result<String, crate::parser::ParseError> {
    let mut parser = Parser::new(source);
    let template = parser.parse()?;
    let expanded = crate::expand::expand_template(&template, loader, 0, auth);
    let ir = transform::lower(&expanded);
    Ok(match target {
        Target::Web => WebBackend::render(&ir),
        Target::Desktop => DesktopBackend::render(&ir),
        Target::Mobile => MobileBackend::render(&ir),
    })
}

/// Compile every target, returning `(target, output)` pairs.
pub fn compile_all(source: &str) -> Result<Vec<(Target, String)>, crate::parser::ParseError> {
    compile_all_with(source, &FsViewLoader::default())
}

/// Compile every target with a custom view loader.
pub fn compile_all_with(
    source: &str,
    loader: &dyn ViewLoader,
) -> Result<Vec<(Target, String)>, crate::parser::ParseError> {
    let mut parser = Parser::new(source);
    let template = parser.parse()?;
    let expanded = crate::expand::expand_template(&template, loader, 0, false);
    let ir = transform::lower(&expanded);
    Ok(vec![
        (Target::Web, WebBackend::render(&ir)),
        (Target::Desktop, DesktopBackend::render(&ir)),
        (Target::Mobile, MobileBackend::render(&ir)),
    ])
}

//! Unified Controller: transport-agnostic actions.

use crate::ctx::Ctx;
use crate::error::RufastError;
use crate::validation::{Validate, validate_input};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

pub mod health;

#[derive(Debug, Clone, Serialize)]
pub struct ActionMeta {
    pub name: &'static str,
    pub http: Option<&'static str>,
    pub ipc: Option<&'static str>,
}

pub type InvokeFn = Arc<
    dyn Fn(Ctx, Value) -> Pin<Box<dyn Future<Output = Result<Value, RufastError>> + Send>>
        + Send
        + Sync,
>;

pub struct ActionEntry {
    pub name: &'static str,
    pub http: Option<&'static str>,
    pub ipc: Option<&'static str>,
    pub invoke: InvokeFn,
}

impl ActionEntry {
    pub fn meta(&self) -> ActionMeta {
        ActionMeta {
            name: self.name,
            http: self.http,
            ipc: self.ipc,
        }
    }
}

#[async_trait]
pub trait Action: Send + Sync + 'static {
    const NAME: &'static str;
    const HTTP: Option<&'static str> = None;
    const IPC: Option<&'static str> = None;

    type Input: for<'de> Deserialize<'de> + Serialize + Validate + Send + Sync + 'static;
    type Output: Serialize + Send + Sync + 'static;

    async fn handle(ctx: Ctx, input: Self::Input) -> Result<Self::Output, RufastError>;
}

static REGISTRY: Mutex<Vec<ActionEntry>> = Mutex::new(Vec::new());

pub fn register<A: Action>() {
    let invoke: InvokeFn = Arc::new(move |ctx, input| {
        Box::pin(async move {
            let parsed: A::Input = serde_json::from_value(input)
                .map_err(|e| RufastError::BadRequest(e.to_string()))?;
            validate_input(&parsed)?;
            let out = A::handle(ctx, parsed).await?;
            serde_json::to_value(out).map_err(|e| RufastError::Internal(e.to_string()))
        })
    });

    let entry = ActionEntry {
        name: A::NAME,
        http: A::HTTP,
        ipc: A::IPC,
        invoke,
    };
    let mut guard = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
    if guard.iter().any(|e| e.name == entry.name) {
        return;
    }
    guard.push(entry);
}

pub fn list() -> Vec<ActionMeta> {
    REGISTRY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|e| e.meta())
        .collect()
}

/// Check whether an action with the given name is registered.
pub fn exists(name: &str) -> bool {
    REGISTRY
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|e| e.name == name)
}

/// Suggest the closest registered action name for typo diagnostics.
pub fn suggest(name: &str) -> Option<&'static str> {
    let guard = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
    guard
        .iter()
        .map(|e| (e.name, levenshtein(name, e.name)))
        .filter(|(_, dist)| *dist <= 4)
        .min_by_key(|(_, dist)| *dist)
        .map(|(n, _)| n)
}

pub async fn dispatch(ctx: Ctx, name: &str, input: Value) -> Result<Value, RufastError> {
    // Run the middleware pipeline before the action.
    for mw in crate::middleware::all() {
        mw.before(&ctx, name, &input).await?;
    }

    let invoke = {
        let guard = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.invoke.clone())
            .ok_or_else(|| {
                let suggestion = guard
                    .iter()
                    .map(|e| (e.name, levenshtein(name, e.name)))
                    .filter(|(_, dist)| *dist <= 4)
                    .min_by_key(|(_, dist)| *dist)
                    .map(|(n, _)| n);
                match suggestion {
                    Some(s) => RufastError::NotFound(format!(
                        "action '{}' not found; did you mean '{}'?",
                        name, s
                    )),
                    None => RufastError::NotFound(format!("action '{}' not found", name)),
                }
            })?
    };
    invoke(ctx, input).await
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_suggests_close_action_name() {
        crate::init();
        assert!(exists("health.ping"));
        assert!(!exists("health.pin"));
        assert_eq!(suggest("health.pin"), Some("health.ping"));
        assert_eq!(suggest("totally.unrelated.action.name"), None);
    }
}

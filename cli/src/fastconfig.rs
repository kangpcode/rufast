//! Configuration helpers (fastconfig) for Rufast.

use std::env;

#[derive(Debug, Clone)]
pub struct EnvConfig {
    pub values: Vec<(String, String)>,
}

impl EnvConfig {
    pub fn from_env() -> Self {
        Self {
            values: env::vars().collect(),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .or_else(|| env::var(key).ok())
    }

    pub fn get_or(&self, key: &str, default: &str) -> String {
        self.get(key).unwrap_or_else(|| default.to_string())
    }
}

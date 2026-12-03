//! File storage helpers (faststorage) for Rufast.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Storage {
    base: PathBuf,
}

impl Storage {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
    }

    pub fn base(&self) -> &Path {
        &self.base
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.base)
    }

    pub fn write(&self, name: &str, data: &[u8]) -> std::io::Result<PathBuf> {
        self.ensure()?;
        let path = self.base.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, data)?;
        Ok(path)
    }

    pub fn read(&self, name: &str) -> std::io::Result<Vec<u8>> {
        fs::read(self.base.join(name))
    }

    pub fn read_string(&self, name: &str) -> std::io::Result<String> {
        fs::read_to_string(self.base.join(name))
    }

    pub fn exists(&self, name: &str) -> bool {
        self.base.join(name).exists()
    }

    pub fn remove(&self, name: &str) -> std::io::Result<()> {
        let path = self.base.join(name);
        if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }
}

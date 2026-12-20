use crate::model::{Value, ValueKind};
use std::collections::HashMap;
use std::path::PathBuf;

/// A place settings are read from / written to. v1 ships the Windows HKCU
/// registry backend plus mock/file backends for Linux testing. Later:
/// services, scheduled tasks, elevated helper (see ARCHITECTURE.md).
pub trait Backend {
    /// Ok(None) = value is absent. That distinction is load-bearing for undo.
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String>;
    /// Write `value`, creating the key if needed.
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: ValueKind,
        value: &Value,
    ) -> Result<(), String>;
    /// Delete the value. Deleting an absent value is Ok.
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String>;
    fn name(&self) -> &'static str;
}

fn map_key(key: &str, value_name: &str) -> String {
    format!("{}\u{1}{}", key.to_lowercase(), value_name.to_lowercase())
}

/// In-memory backend for tests.
#[derive(Default)]
pub struct MockBackend {
    pub values: HashMap<String, Value>,
    /// Test hook: fail writes to keys containing this substring.
    pub fail_write_containing: Option<String>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn seed(&mut self, key: &str, value_name: &str, value: Value) {
        self.values.insert(map_key(key, value_name), value);
    }
}

impl Backend for MockBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        Ok(self.values.get(&map_key(key, value_name)).cloned())
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        if let Some(f) = &self.fail_write_containing {
            if key.contains(f.as_str()) {
                return Err(format!("mock write failure for {key}"));
            }
        }
        self.values.insert(map_key(key, value_name), value.clone());
        Ok(())
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        self.values.remove(&map_key(key, value_name));
        Ok(())
    }
    fn name(&self) -> &'static str {
        "mock (in-memory)"
    }
}

/// JSON-file backend so the CLI fully works on Linux for testing/demo.
/// Clearly labelled mock — it never touches a real registry.
pub struct FileBackend {
    path: PathBuf,
    values: HashMap<String, Value>,
}

impl FileBackend {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let values = if path.exists() {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            if text.trim().is_empty() {
                HashMap::new()
            } else {
                serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?
            }
        } else {
            HashMap::new()
        };
        Ok(Self { path, values })
    }
    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(&self.values).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, text).map_err(|e| format!("write {}: {e}", self.path.display()))
    }
}

impl Backend for FileBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        Ok(self.values.get(&map_key(key, value_name)).cloned())
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        _kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        self.values.insert(map_key(key, value_name), value.clone());
        self.save()
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        self.values.remove(&map_key(key, value_name));
        self.save()
    }
    fn name(&self) -> &'static str {
        "mock (JSON file, non-Windows)"
    }
}

/// Real HKCU registry backend (Windows only, direct Win32 FFI, no crates).
#[cfg(windows)]
pub struct RegistryBackend;

#[cfg(windows)]
impl Backend for RegistryBackend {
    fn read(&self, key: &str, value_name: &str) -> Result<Option<Value>, String> {
        crate::win::reg_read(key, value_name)
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: ValueKind,
        value: &Value,
    ) -> Result<(), String> {
        crate::win::reg_write(key, value_name, kind, value)
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        crate::win::reg_delete(key, value_name)
    }
    fn name(&self) -> &'static str {
        "Windows registry (HKCU)"
    }
}

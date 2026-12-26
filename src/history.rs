use crate::model::{Restart, Value, ValueKind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// One registry value change inside a batch. `before: None` means the value
/// was ABSENT — undo deletes it again instead of writing a default.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub setting_id: String,
    pub key: String,
    pub value_name: String,
    pub value_kind: ValueKind,
    pub before: Option<Value>,
    pub after: Option<Value>,
    /// Human old→new label, e.g. "On battery: Sleep → Do nothing".
    #[serde(default)]
    pub label: Option<String>,
}

/// One user action (single setting or whole preset) = one undo unit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Batch {
    pub id: u64,
    pub timestamp_unix: u64,
    pub description: String,
    pub changes: Vec<Change>,
    #[serde(default)]
    pub restart: Vec<Restart>,
    #[serde(default)]
    pub undone: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    pub batches: Vec<Batch>,
}

impl History {
    pub fn load(path: &Path) -> Result<History, String> {
        if !path.exists() {
            return Ok(History::default());
        }
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if text.trim().is_empty() {
            return Ok(History::default());
        }
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Write-then-rename so a crash mid-write cannot corrupt history.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("rename to {}: {e}", path.display()))
    }

    pub fn next_id(&self) -> u64 {
        self.batches.iter().map(|b| b.id).max().unwrap_or(0) + 1
    }

    pub fn last_undoable(&self) -> Option<&Batch> {
        self.batches.iter().rev().find(|b| !b.undone)
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Default state directory: %APPDATA%\RustySettings on Windows,
/// $XDG_DATA_HOME/rusty-settings or ~/.local/share/rusty-settings elsewhere.
pub fn default_state_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("RustySettings");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("rusty-settings");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local/share/rusty-settings")
}

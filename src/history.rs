use crate::model::{Restart, Value, ValueKind};
use serde::{Deserialize, Serialize};
use std::fs::{File, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// One registry value change inside a batch. `before: None` means the value
/// was ABSENT - undo deletes it again instead of writing a default.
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

    /// Like `load`, but a damaged file is renamed and the history starts
    /// empty. The second value tells the user what happened.
    pub fn load_or_set_aside(path: &Path) -> (History, Option<String>) {
        let error = match Self::load(path) {
            Ok(history) => return (history, None),
            Err(e) => e,
        };
        let aside = path.with_file_name(format!("history.damaged-{}.json", now_unix()));
        let notice = match std::fs::rename(path, &aside) {
            Ok(()) => format!(
                "The change history was damaged, so it starts empty. The old file is {}",
                aside.display()
            ),
            Err(e) => format!("The change history cannot be used ({error}; rename: {e})"),
        };
        (History::default(), Some(notice))
    }

    /// Held while one program changes settings and history. The lock ends when
    /// the returned file is dropped, also after a crash.
    pub fn lock(path: &Path) -> Result<File, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        // A separate file, because saving replaces history.json.
        let lock = path.with_extension("lock");
        let file = File::create(&lock).map_err(|e| format!("open {}: {e}", lock.display()))?;
        match file.try_lock() {
            Err(TryLockError::WouldBlock) => {
                Err("another Rusty Settings window is changing a setting, try again".to_string())
            }
            // A file system without locks must not block every change.
            _ => Ok(file),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Write-then-rename so a crash mid-write cannot corrupt history.
        let tmp = path.with_extension("json.tmp");
        File::create(&tmp)
            .and_then(|mut f| {
                f.write_all(text.as_bytes())?;
                // Without this a power cut can leave a renamed but empty file.
                f.sync_all()
            })
            .map_err(|e| format!("write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("rename to {}: {e}", path.display()))
    }

    pub fn next_id(&self) -> u64 {
        self.batches.iter().map(|b| b.id).max().unwrap_or(0) + 1
    }

    pub fn last_undoable(&self) -> Option<&Batch> {
        self.batches.iter().rev().find(|b| !b.undone)
    }

    /// The newest later batch that changed one of the same values and is still
    /// in place. Undoing batch `idx` before it would end on the wrong value.
    pub fn blocked_by(&self, idx: usize) -> Option<&Batch> {
        let mine = &self.batches[idx].changes;
        let same = |a: &Change, b: &Change| {
            a.key.eq_ignore_ascii_case(&b.key) && a.value_name.eq_ignore_ascii_case(&b.value_name)
        };
        self.batches[idx + 1..]
            .iter()
            .rev()
            .find(|b| !b.undone && b.changes.iter().any(|c| mine.iter().any(|m| same(m, c))))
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

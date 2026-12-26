//! Favourites (pinned settings) persisted as JSON in the state dir.
//! Recent is derived from change history - no extra file needed.
use crate::history::History;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Favourites {
    #[serde(default)]
    pub ids: Vec<String>,
}

impl Favourites {
    pub fn load(path: &Path) -> Favourites {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
    pub fn contains(&self, id: &str) -> bool {
        self.ids.iter().any(|i| i == id)
    }
    /// Returns true if now pinned.
    pub fn toggle(&mut self, id: &str) -> bool {
        if let Some(pos) = self.ids.iter().position(|i| i == id) {
            self.ids.remove(pos);
            false
        } else {
            self.ids.push(id.to_string());
            true
        }
    }
}

/// Most recently changed setting ids, newest first, de-duplicated.
pub fn recent_ids(history: &History, cap: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for batch in history.batches.iter().rev() {
        for change in batch.changes.iter().rev() {
            if !out.contains(&change.setting_id) {
                out.push(change.setting_id.clone());
                if out.len() >= cap {
                    return out;
                }
            }
        }
    }
    out
}

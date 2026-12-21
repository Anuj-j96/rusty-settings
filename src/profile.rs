//! Profile export/import: a portable JSON snapshot of toggle/enum states.
//! Import applies as ONE undoable batch; unknown/gated ids are skipped.
use crate::backend::Backend;
use crate::engine::{ApplyOutcome, Engine};
use crate::model::{SettingKind, State};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfileEntry {
    pub id: String,
    pub value: String, // on|off|<option id>
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Profile {
    pub app: String,
    pub version: u32,
    pub exported_unix: u64,
    pub settings: Vec<ProfileEntry>,
}

pub fn export<B: Backend>(engine: &Engine<B>) -> Profile {
    let mut settings = Vec::new();
    for s in &engine.catalog.settings {
        if s.kind == SettingKind::Link {
            continue;
        }
        let value = match engine.state(s) {
            Ok(State::On) => Some("on".to_string()),
            Ok(State::Off) => Some("off".to_string()),
            Ok(State::Enum(id)) => Some(id),
            _ => None, // mixed/unknown: not exported, honestly
        };
        if let Some(value) = value {
            settings.push(ProfileEntry {
                id: s.id.clone(),
                value,
            });
        }
    }
    Profile {
        app: "Rusty Settings".to_string(),
        version: 1,
        exported_unix: crate::history::now_unix(),
        settings,
    }
}

pub fn save(profile: &Profile, path: &Path) -> Result<(), String> {
    std::fs::write(
        path,
        serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn load(path: &Path) -> Result<Profile, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let profile: Profile =
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
    if profile.app != "Rusty Settings" {
        return Err("not a Rusty Settings profile".to_string());
    }
    Ok(profile)
}

pub fn import<B: Backend>(
    engine: &mut Engine<B>,
    profile: &Profile,
) -> Result<(ApplyOutcome, Vec<String>), String> {
    let actions: Vec<(String, String)> = profile
        .settings
        .iter()
        .map(|e| (e.id.clone(), e.value.clone()))
        .collect();
    engine.apply_actions(&actions, "Imported profile")
}

use crate::backend::Backend;
use crate::catalog::Catalog;
use crate::history::{now_unix, Batch, Change, History};
use crate::model::{Preset, Restart, Setting, SettingKind, State, Value, ValueKind};
use std::path::PathBuf;

/// The change engine: snapshot -> apply -> read-back verify -> log.
/// Every user action becomes one Batch in history = one undo unit.
pub struct Engine<B: Backend> {
    pub catalog: Catalog,
    pub backend: B,
    pub history: History,
    pub history_path: PathBuf,
    /// Windows build for version gating (detected on Windows, injectable).
    pub windows_build: u32,
}

pub struct ApplyOutcome {
    pub batch_id: u64,
    pub description: String,
    pub changed_values: usize,
    pub restart_notes: Vec<&'static str>,
}

struct PlannedChange {
    setting_id: String,
    key: String,
    value_name: String,
    value_kind: ValueKind,
    desired: Option<Value>, // None = delete (absent state)
    /// "On battery: Sleep → Do nothing" for history rows.
    label: String,
}

impl<B: Backend> Engine<B> {
    pub fn new(
        catalog: Catalog,
        backend: B,
        history_path: PathBuf,
        windows_build: u32,
    ) -> Result<Self, String> {
        let history = History::load(&history_path)?;
        Ok(Self {
            catalog,
            backend,
            history,
            history_path,
            windows_build,
        })
    }

    pub fn state(&self, setting: &Setting) -> Result<State, String> {
        if setting.action.is_some() && setting.targets.is_empty() {
            return Ok(State::Unknown);
        }
        match setting.kind {
            SettingKind::Link => Ok(State::Link),
            SettingKind::Toggle => {
                let mut all_on = true;
                let mut all_off = true;
                let mut any_unknown = false;
                for t in &setting.targets {
                    let stored = self.backend.read(&t.key, &t.value_name)?;
                    let on = t.desired(true);
                    let off = t.desired(false);
                    // Match against desired stored form first (handles
                    // delete-states), then against effective/default value.
                    let is_on = stored == on
                        || (stored.is_none()
                            && t.default_when_absent.is_some()
                            && t.default_when_absent == on);
                    let is_off = stored == off
                        || (stored.is_none()
                            && t.default_when_absent.is_some()
                            && t.default_when_absent == off);
                    if stored.is_none()
                        && t.default_when_absent.is_none()
                        && on.is_some()
                        && off.is_some()
                    {
                        any_unknown = true;
                    }
                    all_on &= is_on;
                    all_off &= is_off;
                }
                Ok(if all_on {
                    State::On
                } else if all_off {
                    State::Off
                } else if any_unknown {
                    State::Unknown
                } else {
                    State::Mixed
                })
            }
            SettingKind::Enum => {
                for option in &setting.options {
                    let mut matches = true;
                    for t in &option.targets {
                        let stored = self.backend.read(&t.key, &t.value_name)?;
                        let effective = stored.as_ref().or(t.default_when_absent.as_ref());
                        if effective != Some(&t.value) {
                            matches = false;
                            break;
                        }
                    }
                    if matches {
                        return Ok(State::Enum(option.id.clone()));
                    }
                }
                Ok(State::Unknown)
            }
        }
    }

    /// Human label of a setting's current state (history old→new).
    pub fn state_label(&self, setting: &Setting) -> String {
        match self.state(setting) {
            Ok(State::On) => "On".to_string(),
            Ok(State::Off) => "Off".to_string(),
            Ok(State::Enum(id)) => setting
                .options
                .iter()
                .find(|o| o.id == id)
                .map(|o| o.label.clone())
                .unwrap_or(id),
            Ok(State::Mixed) => "Mixed".to_string(),
            _ => "Unknown".to_string(),
        }
    }

    fn change_label(&self, setting: &Setting, after_label: &str) -> String {
        let prefix = setting
            .history_prefix
            .clone()
            .unwrap_or_else(|| setting.title.clone());
        format!(
            "{}: {} \u{2192} {}",
            prefix,
            self.state_label(setting),
            after_label
        )
    }

    fn plan_setting(
        &self,
        setting: &Setting,
        value: &str,
        force: bool,
    ) -> Result<Vec<PlannedChange>, String> {
        if setting.admin {
            return Err(format!(
                "{} is an ADMIN setting; the elevated helper arrives in v3.1 - not applied",
                setting.title
            ));
        }
        if !force && !setting.applies_to_build(self.windows_build) {
            return Err(format!(
                "{} does not apply to Windows build {} (min {:?}, max {:?}); use --force to override",
                setting.id, self.windows_build, setting.min_build, setting.max_build
            ));
        }
        match setting.kind {
            SettingKind::Link => Err(format!(
                "{} is a link; use `open {}` instead",
                setting.id, setting.id
            )),
            SettingKind::Toggle => {
                let on = match value {
                    "on" => true,
                    "off" => false,
                    other => {
                        return Err(format!(
                            "{} is a toggle; value must be on|off, got {other}",
                            setting.id
                        ))
                    }
                };
                let label = self.change_label(setting, if on { "On" } else { "Off" });
                Ok(setting
                    .targets
                    .iter()
                    .map(|t| PlannedChange {
                        setting_id: setting.id.clone(),
                        key: t.key.clone(),
                        value_name: t.value_name.clone(),
                        value_kind: t.value_kind,
                        desired: t.desired(on),
                        label: label.clone(),
                    })
                    .collect())
            }
            SettingKind::Enum => {
                let option = setting
                    .options
                    .iter()
                    .find(|o| o.id == value)
                    .ok_or_else(|| {
                        let ids: Vec<&str> =
                            setting.options.iter().map(|o| o.id.as_str()).collect();
                        format!(
                            "{}: unknown option {value:?}; options: {}",
                            setting.id,
                            ids.join(", ")
                        )
                    })?;
                let label = self.change_label(setting, &option.label);
                Ok(option
                    .targets
                    .iter()
                    .map(|t| PlannedChange {
                        setting_id: setting.id.clone(),
                        key: t.key.clone(),
                        value_name: t.value_name.clone(),
                        value_kind: t.value_kind,
                        desired: Some(t.value.clone()),
                        label: label.clone(),
                    })
                    .collect())
            }
        }
    }

    /// Human-readable preview lines for a preset, without applying anything.
    pub fn preset_preview(&self, preset: &Preset) -> Result<Vec<String>, String> {
        let mut lines = Vec::new();
        for action in &preset.actions {
            let setting = self
                .catalog
                .get(&action.setting)
                .ok_or_else(|| format!("unknown setting {}", action.setting))?;
            let current = self.state(setting)?;
            let skipped = if setting.admin {
                " [skipped: needs admin]"
            } else if setting.applies_to_build(self.windows_build) {
                ""
            } else {
                " [not applicable to this Windows build]"
            };
            lines.push(format!(
                "{}: {} -> {}{}",
                setting.title, current, action.value, skipped
            ));
        }
        Ok(lines)
    }

    pub fn apply_setting(
        &mut self,
        id: &str,
        value: &str,
        force: bool,
    ) -> Result<ApplyOutcome, String> {
        let setting = self
            .catalog
            .get(id)
            .ok_or_else(|| format!("unknown setting id: {id}"))?
            .clone();
        let planned = self.plan_setting(&setting, value, force)?;
        let description = planned
            .first()
            .map(|p| p.label.clone())
            .unwrap_or_else(|| format!("{} -> {}", setting.title, value));
        self.apply_planned(planned, description, vec![setting.restart])
    }

    /// Apply a list of (setting id, value) as ONE undoable batch.
    /// Unknown/gated/link entries are skipped and reported in `skipped`.
    pub fn apply_actions(
        &mut self,
        actions: &[(String, String)],
        description: &str,
    ) -> Result<(ApplyOutcome, Vec<String>), String> {
        let mut planned = Vec::new();
        let mut restarts = Vec::new();
        let mut skipped = Vec::new();
        for (id, value) in actions {
            let Some(setting) = self.catalog.get(id).cloned() else {
                skipped.push(format!("{id} (unknown)"));
                continue;
            };
            if setting.admin {
                skipped.push(format!("{id} (ADMIN - helper in v3.1)"));
                continue;
            }
            if setting.kind == SettingKind::Link || !setting.applies_to_build(self.windows_build) {
                skipped.push(format!("{id} (not applicable)"));
                continue;
            }
            match self.plan_setting(&setting, value, true) {
                Ok(p) => {
                    planned.extend(p);
                    restarts.push(setting.restart);
                }
                Err(e) => skipped.push(format!("{id} ({e})")),
            }
        }
        if planned.is_empty() {
            return Err("nothing applicable to apply".to_string());
        }
        let outcome = self.apply_planned(planned, description.to_string(), restarts)?;
        Ok((outcome, skipped))
    }

    /// Apply a preset as ONE undoable batch. Steps that cannot run here are
    /// left out and returned by title, so the caller can show them.
    pub fn apply_preset(
        &mut self,
        id: &str,
        force: bool,
    ) -> Result<(ApplyOutcome, Vec<String>), String> {
        let preset = self
            .catalog
            .preset(id)
            .ok_or_else(|| format!("unknown preset id: {id}"))?
            .clone();
        let mut planned = Vec::new();
        let mut restarts = Vec::new();
        let mut skipped = Vec::new();
        for action in &preset.actions {
            let setting = self
                .catalog
                .get(&action.setting)
                .ok_or_else(|| format!("unknown setting {}", action.setting))?
                .clone();
            if setting.admin {
                // No elevated helper yet (v3.1); the rest still applies.
                skipped.push(format!("{} (needs admin)", setting.title));
                continue;
            }
            if !force && !setting.applies_to_build(self.windows_build) {
                skipped.push(format!("{} (not for this Windows build)", setting.title));
                continue;
            }
            planned.extend(self.plan_setting(&setting, &action.value, true)?);
            restarts.push(setting.restart);
        }
        if planned.is_empty() {
            return Err(format!(
                "preset {id}: nothing applicable on build {}",
                self.windows_build
            ));
        }
        let outcome = self.apply_planned(planned, format!("Preset: {}", preset.title), restarts)?;
        Ok((outcome, skipped))
    }

    fn apply_planned(
        &mut self,
        planned: Vec<PlannedChange>,
        description: String,
        restarts: Vec<Restart>,
    ) -> Result<ApplyOutcome, String> {
        // 1. Snapshot current values (None = absent).
        let mut changes: Vec<Change> = Vec::new();
        for p in &planned {
            let before = self.backend.read(&p.key, &p.value_name)?;
            changes.push(Change {
                setting_id: p.setting_id.clone(),
                key: p.key.clone(),
                value_name: p.value_name.clone(),
                value_kind: p.value_kind,
                before,
                after: p.desired.clone(),
                label: Some(p.label.clone()),
            });
        }
        // 2. Apply; on failure roll back what already changed.
        for (i, change) in changes.iter().enumerate() {
            if let Err(e) = self.write_change(change, &change.after) {
                let rollback = self.rollback(&changes[..i]);
                return Err(match rollback {
                    Ok(()) => format!("apply failed ({e}); rolled back {i} change(s)"),
                    Err(re) => format!("apply failed ({e}); rollback also failed ({re})"),
                });
            }
        }
        // 3. Read-back verify every value.
        for change in &changes {
            let now = self.backend.read(&change.key, &change.value_name)?;
            if now != change.after {
                let rollback = self.rollback(&changes);
                return Err(match rollback {
                    Ok(()) => format!(
                        "verify failed for {} (wrote {:?}, read {:?}); rolled back",
                        change.setting_id, change.after, now
                    ),
                    Err(re) => format!("verify failed and rollback failed ({re})"),
                });
            }
        }
        // 4. Log batch for undo.
        let mut restart_set: Vec<Restart> = Vec::new();
        for r in restarts {
            if r != Restart::None && !restart_set.contains(&r) {
                restart_set.push(r);
            }
        }
        let batch = Batch {
            id: self.history.next_id(),
            timestamp_unix: now_unix(),
            description: description.clone(),
            changes,
            restart: restart_set.clone(),
            undone: false,
        };
        let changed = batch.changes.len();
        let batch_id = batch.id;
        self.history.batches.push(batch);
        self.history.save(&self.history_path)?;
        Ok(ApplyOutcome {
            batch_id,
            description,
            changed_values: changed,
            restart_notes: restart_set.iter().filter_map(|r| r.note()).collect(),
        })
    }

    fn write_change(&mut self, change: &Change, target: &Option<Value>) -> Result<(), String> {
        match target {
            Some(v) => self
                .backend
                .write(&change.key, &change.value_name, change.value_kind, v),
            None => self.backend.delete(&change.key, &change.value_name),
        }
    }

    fn rollback(&mut self, changes: &[Change]) -> Result<(), String> {
        for change in changes.iter().rev() {
            self.write_change(change, &change.before)?;
        }
        Ok(())
    }

    /// Undo the most recent not-yet-undone batch, restoring exact prior
    /// state including ABSENT values (deleted again, not defaulted).
    pub fn undo_last(&mut self) -> Result<ApplyOutcome, String> {
        let id = self
            .history
            .last_undoable()
            .map(|b| b.id)
            .ok_or_else(|| "nothing to undo".to_string())?;
        self.undo_batch(id)
    }

    /// Undo one specific batch by id (history page / CLI `history undo`).
    pub fn undo_batch(&mut self, batch_id: u64) -> Result<ApplyOutcome, String> {
        let idx = self
            .history
            .batches
            .iter()
            .position(|b| b.id == batch_id && !b.undone)
            .ok_or_else(|| format!("batch #{batch_id} not found or already undone"))?;
        let batch = self.history.batches[idx].clone();
        for change in batch.changes.iter().rev() {
            self.write_change(change, &change.before)?;
        }
        for change in &batch.changes {
            let now = self.backend.read(&change.key, &change.value_name)?;
            if now != change.before {
                return Err(format!(
                    "undo verify failed for {} (expected {:?}, read {:?})",
                    change.setting_id, change.before, now
                ));
            }
        }
        self.history.batches[idx].undone = true;
        self.history.save(&self.history_path)?;
        Ok(ApplyOutcome {
            batch_id: batch.id,
            description: format!("Undid: {}", batch.description),
            changed_values: batch.changes.len(),
            restart_notes: batch.restart.iter().filter_map(|r| r.note()).collect(),
        })
    }
}

use crate::model::{Preset, Setting, SettingKind};
use serde::Deserialize;
use std::collections::HashSet;

pub const EMBEDDED_CATALOG: &str = include_str!("../catalog/settings.toml");
pub const LINUX_CATALOG: &str = include_str!("../catalog/settings-linux.toml");
pub const MACOS_CATALOG: &str = include_str!("../catalog/settings-macos.toml");

#[derive(Debug, Deserialize)]
struct CatalogFile {
    #[serde(default, rename = "setting")]
    settings: Vec<Setting>,
    #[serde(default, rename = "preset")]
    presets: Vec<Preset>,
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub settings: Vec<Setting>,
    pub presets: Vec<Preset>,
}

impl Catalog {
    pub fn embedded() -> Result<Catalog, String> {
        Self::parse(EMBEDDED_CATALOG)
    }

    /// Catalog for the OS this binary runs on: Windows 224 entries (119 native + 65 admin + 40 links),
    /// Linux GNOME beta, macOS beta. Windows behaviour unchanged.
    pub fn platform() -> Result<Catalog, String> {
        #[cfg(target_os = "linux")]
        {
            Self::parse(LINUX_CATALOG)
        }
        #[cfg(target_os = "macos")]
        {
            Self::parse(MACOS_CATALOG)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            Self::embedded()
        }
    }

    pub fn parse(text: &str) -> Result<Catalog, String> {
        let file: CatalogFile =
            toml::from_str(text).map_err(|e| format!("catalog parse error: {e}"))?;
        let catalog = Catalog {
            settings: file.settings,
            presets: file.presets,
        };
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn get(&self, id: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.id == id)
    }

    pub fn preset(&self, id: &str) -> Option<&Preset> {
        self.presets.iter().find(|p| p.id == id)
    }

    pub fn categories(&self) -> Vec<String> {
        let mut seen = Vec::new();
        for s in &self.settings {
            if !seen.contains(&s.category) {
                seen.push(s.category.clone());
            }
        }
        seen
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        for s in &self.settings {
            if !ids.insert(s.id.clone()) {
                return Err(format!("duplicate setting id: {}", s.id));
            }
            if s.title.trim().is_empty() || s.category.trim().is_empty() {
                return Err(format!("setting {}: empty title/category", s.id));
            }
            if let (Some(min), Some(max)) = (s.min_build, s.max_build) {
                if min > max {
                    return Err(format!("setting {}: min_build > max_build", s.id));
                }
            }
            match s.kind {
                SettingKind::Link => {
                    let uri = s.uri.as_deref().unwrap_or("");
                    let ok = [
                        "ms-settings:",
                        "gnome-control-center:",
                        "x-apple.systempreferences:",
                    ]
                    .iter()
                    .any(|p| uri.starts_with(p));
                    if !ok {
                        return Err(format!("link {}: unsupported uri {uri}", s.id));
                    }
                    if !s.targets.is_empty() || !s.options.is_empty() {
                        return Err(format!("link {}: must not have targets/options", s.id));
                    }
                }
                SettingKind::Toggle => {
                    if s.targets.is_empty() && s.action.is_none() {
                        return Err(format!("toggle {}: no targets", s.id));
                    }
                    if s.action.is_some() && !s.admin {
                        return Err(format!("toggle {}: action entries must be admin", s.id));
                    }
                    for t in &s.targets {
                        check_key(s, &t.key)?;
                        if t.on_delete == t.on_value.is_some() {
                            return Err(format!(
                                "toggle {}: target {} needs exactly one of on_value/on_delete",
                                s.id, t.value_name
                            ));
                        }
                        if t.off_delete == t.off_value.is_some() {
                            return Err(format!(
                                "toggle {}: target {} needs exactly one of off_value/off_delete",
                                s.id, t.value_name
                            ));
                        }
                        for v in [&t.on_value, &t.off_value, &t.default_when_absent]
                            .into_iter()
                            .flatten()
                        {
                            if !t.value_kind.matches(v) {
                                return Err(format!(
                                    "toggle {}: value {v} does not match kind {:?}",
                                    s.id, t.value_kind
                                ));
                            }
                        }
                    }
                }
                SettingKind::Enum => {
                    if s.options.len() < 2 {
                        return Err(format!("enum {}: needs at least 2 options", s.id));
                    }
                    let mut opt_ids = HashSet::new();
                    for o in &s.options {
                        if !opt_ids.insert(o.id.clone()) {
                            return Err(format!("enum {}: duplicate option {}", s.id, o.id));
                        }
                        if o.targets.is_empty() {
                            return Err(format!("enum {} option {}: no targets", s.id, o.id));
                        }
                        for t in &o.targets {
                            check_key(s, &t.key)?;
                            if !t.value_kind.matches(&t.value) {
                                return Err(format!(
                                    "enum {} option {}: value kind mismatch",
                                    s.id, o.id
                                ));
                            }
                        }
                    }
                }
            }
        }
        let mut preset_ids = HashSet::new();
        for p in &self.presets {
            if !preset_ids.insert(p.id.clone()) {
                return Err(format!("duplicate preset id: {}", p.id));
            }
            if p.actions.is_empty() {
                return Err(format!("preset {}: no actions", p.id));
            }
            for a in &p.actions {
                let s = self
                    .get(&a.setting)
                    .ok_or_else(|| format!("preset {}: unknown setting {}", p.id, a.setting))?;
                match s.kind {
                    SettingKind::Toggle => {
                        if a.value != "on" && a.value != "off" {
                            return Err(format!(
                                "preset {}: toggle {} needs on/off, got {}",
                                p.id, a.setting, a.value
                            ));
                        }
                    }
                    SettingKind::Enum => {
                        if !s.options.iter().any(|o| o.id == a.value) {
                            return Err(format!(
                                "preset {}: {} has no option {}",
                                p.id, a.setting, a.value
                            ));
                        }
                    }
                    SettingKind::Link => {
                        return Err(format!("preset {}: cannot preset a link", p.id));
                    }
                }
            }
        }
        Ok(())
    }
}

fn check_key(s: &Setting, key: &str) -> Result<(), String> {
    // Safety rule: HKCU-relative keys are live. HKLM keys are allowed
    // only on admin=true entries (badged + disabled until the elevated
    // helper). No other hives, no absolute paths.
    // Non-registry dispatch keys (backend.rs): lid-close via powercfg.
    if key == crate::power::LID_KEY {
        return Ok(());
    }
    let upper = key.to_uppercase();
    if upper.starts_with("HKLM\\") {
        if s.admin {
            return Ok(());
        }
        return Err(format!(
            "setting {}: HKLM key requires admin=true, got {key}",
            s.id
        ));
    }
    for bad in ["HKEY_", "HKLM", "HKCR", "HKU", "HKCC"] {
        if upper.starts_with(bad) {
            return Err(format!(
                "setting {}: key must be HKCU-relative, got {key}",
                s.id
            ));
        }
    }
    if key.trim().is_empty() || key.starts_with('\\') {
        return Err(format!("setting {}: bad key {key:?}", s.id));
    }
    Ok(())
}

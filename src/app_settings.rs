//! Rusty's own settings, persisted as TOML (RustyFiles pattern):
//! %APPDATA%\RustySettings\settings.toml - theme, accent, animations,
//! start page, window size. Written only on change; never polled.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
    Black,
    System,
}
impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
            ThemeMode::Black => "Black",
            ThemeMode::System => "System",
        }
    }
    pub fn next(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Black,
            ThemeMode::Black => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
        }
    }
    /// Resolve System against Windows' AppsUseLightTheme (dark if unknown).
    pub fn is_dark(self, system_light: Option<bool>) -> bool {
        match self {
            ThemeMode::Dark | ThemeMode::Black => true,
            ThemeMode::Light => false,
            ThemeMode::System => !system_light.unwrap_or(false),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub accent: String,
    /// v4: wear the accent colour of the system instead of `accent`.
    pub system_accent: bool,
    pub animations: bool,
    /// HyperGlass frosted-glass look (visual only).
    pub hyperglass: bool,
    /// HyperGlass blur intensity 0..=40 (simulated frosted look).
    pub hyperglass_blur: f32,
    /// HyperGlass surface opacity 0.4..=1.0.
    pub hyperglass_opacity: f32,
    /// Background material: glass | mica | acrylic | solid (v4).
    pub material: String,
    /// Compact row density (RustyFiles-style spacing choice).
    pub compact: bool,
    /// Preference: show admin-only features (no elevation until v2.1 helper).
    pub admin_features: bool,
    pub start_page: String,
    pub window_width: f32,
    pub window_height: f32,
    /// Update version the user chose "Skip this version" for ("" = none).
    pub skipped_update_version: String,
    /// Legacy: last update check (unused; check runs every open).
    pub last_update_check: i64,
    /// Local date "YYYY-MM-DD" user chose "Skip for today" ("" = none).
    pub update_skip_date: String,
    /// Ask GitHub for a newer version when the app starts.
    pub check_updates: bool,
    /// Auto Dark Mode schedule (v4.4, runs while the app is open).
    pub auto_dark: bool,
    /// Minutes since midnight dark starts / light starts.
    pub auto_dark_from: u16,
    pub auto_light_from: u16,
    /// Hot Corners (v4.4, while the app is open).
    pub hot_corners: bool,
    /// Global Ctrl+Shift+M mic mute (v4.4, while the app is open).
    pub mic_hotkey: bool,
    /// Clipboard history watcher (off by default: clipboard is private).
    pub clipboard_history: bool,
    /// Auto-clean after this many days (1/3/7/30, pinned exempt).
    pub clipboard_retention_days: u32,
    /// Add-on ids the user enabled (coming-soon ones only save this).
    pub enabled_addons: Vec<String>,
    /// Sidebar pages most-recently-used first ("Wi-Fi", "cat:Power"...).
    /// The sidebar ranks by this: used pages rise to the top, the
    /// previous one shifts down, unused pages sink in default order.
    pub recent_pages: Vec<String>,
}

/// Move `page` to the front of the MRU list (previous front shifts
/// to second, and so on). Returns true if the order changed.
pub fn touch_recent(recent: &mut Vec<String>, page: &str) -> bool {
    if page.is_empty() || recent.first().is_some_and(|p| p == page) {
        return false;
    }
    recent.retain(|p| p != page);
    recent.insert(0, page.to_string());
    recent.truncate(64);
    true
}

/// Order `defaults` by recency: pages in `recent` first (most recent
/// first), the rest after in their default order (less used sink).
/// `key` maps a default entry to its recent-list page id.
pub fn rank_by_recent<'a>(
    defaults: &[&'a str],
    recent: &[String],
    key: impl Fn(&str) -> String,
) -> Vec<&'a str> {
    let mut ranked: Vec<(usize, usize, &'a str)> = defaults
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let pos = recent
                .iter()
                .position(|p| *p == key(name))
                .unwrap_or(usize::MAX);
            (pos, i, *name)
        })
        .collect();
    ranked.sort_by_key(|(pos, i, _)| (*pos, *i));
    ranked.into_iter().map(|(_, _, name)| name).collect()
}
impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            accent: "#E8683A".into(),
            system_accent: true,
            animations: true,
            hyperglass: true,
            hyperglass_blur: 18.0,
            hyperglass_opacity: 0.92,
            material: "glass".into(),
            compact: false,
            admin_features: false,
            start_page: "Home".into(),
            window_width: 1180.0,
            window_height: 760.0,
            skipped_update_version: String::new(),
            last_update_check: 0,
            update_skip_date: String::new(),
            check_updates: true,
            auto_dark: false,
            auto_dark_from: 19 * 60,
            auto_light_from: 7 * 60,
            hot_corners: false,
            mic_hotkey: false,
            clipboard_history: false,
            clipboard_retention_days: 7,
            enabled_addons: Vec::new(),
            recent_pages: Vec::new(),
        }
    }
}
impl AppSettings {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
    pub fn blur(&self) -> f32 {
        self.hyperglass_blur.clamp(0.0, 40.0)
    }
    pub fn opacity(&self) -> f32 {
        self.hyperglass_opacity.clamp(0.4, 1.0)
    }
    pub fn accent_rgb(&self) -> u32 {
        u32::from_str_radix(self.accent.trim_start_matches('#'), 16).unwrap_or(0xE8683A)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toml_round_trip_and_theme_resolution() {
        let s = AppSettings {
            theme: ThemeMode::Light,
            ..Default::default()
        };
        let text = toml::to_string_pretty(&s).unwrap();
        let back: AppSettings = toml::from_str(&text).unwrap();
        assert_eq!(back.theme, ThemeMode::Light);
        assert_eq!(back.accent_rgb(), 0xE8683A);
        assert!(ThemeMode::System.is_dark(Some(false)));
        assert!(!ThemeMode::System.is_dark(Some(true)));
        assert!(ThemeMode::Dark.is_dark(Some(true)));
        // Older versions saved a colour without using it: such a file keeps the system accent.
        let old: AppSettings = toml::from_str("accent = \"#107C10\"").unwrap();
        assert!(old.system_accent);
        assert!(old.recent_pages.is_empty());
    }

    #[test]
    fn mru_used_page_tops_previous_shifts_down() {
        let mut recent = Vec::new();
        assert!(touch_recent(&mut recent, "cat:Power"));
        assert!(touch_recent(&mut recent, "Wi-Fi"));
        // Wi-Fi used last: top. Power was first, now second.
        assert_eq!(recent, ["Wi-Fi", "cat:Power"]);
        // Using Power again brings it back to the top.
        assert!(touch_recent(&mut recent, "cat:Power"));
        assert_eq!(recent, ["cat:Power", "Wi-Fi"]);
        // Re-touching the front page changes nothing.
        assert!(!touch_recent(&mut recent, "cat:Power"));
        assert!(!touch_recent(&mut recent, ""));
    }

    #[test]
    fn rank_recent_first_unused_sink_in_default_order() {
        let defaults = ["Personalization", "Power", "Display", "Gaming", "Admin"];
        let recent = vec!["cat:Admin".to_string(), "cat:Power".to_string()];
        let ranked = rank_by_recent(&defaults, &recent, |c| format!("cat:{c}"));
        // Admin (used last) jumps from last to top, Power second,
        // never-used keep default order below.
        assert_eq!(
            ranked,
            ["Admin", "Power", "Personalization", "Display", "Gaming"]
        );
        // No usage yet: default order untouched.
        assert_eq!(
            rank_by_recent(&defaults, &[], |c| format!("cat:{c}")),
            defaults
        );
    }
}

//! Rusty Settings v4.1.1: exact RustyFiles UI port (final).
//! Their stack (rf-gpui fork + gpui-kit 1.0.0), copied modules in
//! src/v4/ (MIT, (c) 2026 Özer Güzel, THIRD_PARTY_NOTICES.md), our
//! engine/catalog/pages: Home, Favourites, Presets, History,
//! Appearance (material/blur/opacity), grouped nav, exact
//! select_box dropdowns, working search.
#![cfg_attr(windows, windows_subsystem = "windows")]

// Copied from RustyFiles. Not formatted or linted here, so that a newer copy shows only real changes.
#[path = "../v4/accent.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod accent;
#[path = "../v4/liquid.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod liquid;
#[path = "../v4/select_box.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod select_box;
#[path = "../v4/settings_find.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod settings_find;
#[path = "../v4/theme.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod theme;
#[path = "../v4/ui_font.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod ui_font;
// Stand-ins for the parts of RustyFiles that the copied files refer to.
#[path = "../v4/shim.rs"]
#[allow(dead_code)]
mod shim;

use shim::{fluent_menu, glass, glass_watch, icons, look, settings, text_menu, themes};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui_kit::assets::IconName as L;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{h_flex, v_flex, Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rusty_settings::app_settings::{rank_by_recent, touch_recent, AppSettings, ThemeMode};
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::history::default_state_dir;
use rusty_settings::model::{Setting, SettingKind, State};
use rusty_settings::prefs::Favourites;
use theme::Palette;

#[cfg(windows)]
type Backend = rusty_settings::backend::RegistryBackend;
#[cfg(target_os = "linux")]
type Backend = rusty_settings::backend::CachedBackend<rusty_settings::backend::GsettingsBackend>;
#[cfg(target_os = "macos")]
type Backend = rusty_settings::backend::CachedBackend<rusty_settings::backend::DefaultsBackend>;
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
type Backend = rusty_settings::backend::MockBackend;

/// Platform backend, or seeded mock for dev/screenshots
/// (RS_V4_MOCK=1 RS_V4_CATALOG=windows on Linux shows the Windows
/// catalog incl. lid-close with sample values - never real settings).
enum AnyBackend {
    Platform(Backend),
    Mock(rusty_settings::backend::MockBackend),
}
impl rusty_settings::backend::Backend for AnyBackend {
    fn read(
        &self,
        key: &str,
        value_name: &str,
    ) -> Result<Option<rusty_settings::model::Value>, String> {
        match self {
            AnyBackend::Platform(b) => b.read(key, value_name),
            AnyBackend::Mock(b) => b.read(key, value_name),
        }
    }
    fn write(
        &mut self,
        key: &str,
        value_name: &str,
        kind: rusty_settings::model::ValueKind,
        value: &rusty_settings::model::Value,
    ) -> Result<(), String> {
        match self {
            AnyBackend::Platform(b) => b.write(key, value_name, kind, value),
            AnyBackend::Mock(b) => b.write(key, value_name, kind, value),
        }
    }
    fn delete(&mut self, key: &str, value_name: &str) -> Result<(), String> {
        match self {
            AnyBackend::Platform(b) => b.delete(key, value_name),
            AnyBackend::Mock(b) => b.delete(key, value_name),
        }
    }
    fn name(&self) -> &'static str {
        match self {
            AnyBackend::Platform(b) => b.name(),
            AnyBackend::Mock(b) => b.name(),
        }
    }
    fn forget(&self) {
        match self {
            AnyBackend::Platform(b) => b.forget(),
            AnyBackend::Mock(b) => b.forget(),
        }
    }
}

/// Open a native settings page link per-OS.
fn open_uri(cx: &mut App, uri: &str) {
    #[cfg(target_os = "linux")]
    {
        if let Some(page) = uri.strip_prefix("gnome-control-center:") {
            let _ = std::process::Command::new("gnome-control-center")
                .arg(page)
                .spawn();
            return;
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = cx;
        let _ = std::process::Command::new("open").arg(uri).spawn();
    }
    #[cfg(not(target_os = "macos"))]
    cx.open_url(uri);
}

#[cfg(windows)]
const ABOUT_DESC: &str =
    "Windows Settings, rebuilt in Rust. 237 settings (121 to change here, 76 need admin rights, 40 open Windows Settings), instant search, undo for every change.";
#[cfg(target_os = "linux")]
const ABOUT_DESC: &str =
    "Linux (GNOME) beta: 60 settings via gsettings, instant search, undo for every change.";
#[cfg(target_os = "macos")]
const ABOUT_DESC: &str =
    "macOS beta: 41 settings via defaults, instant search, undo for every change. Unsigned build.";
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
const ABOUT_DESC: &str = "Settings hub in Rust, instant search, undo for every change.";
const NAV_W: f32 = 232.0;
const TITLEBAR_LEAD: f32 = 32.0;

/// Sidebar default order (v4.4): Rusty custom pages first (below),
/// then Windows categories. At runtime the order is usage-ranked
/// (MRU, persisted in settings.toml): used pages/categories rise to
/// the top, the previous top shifts down, less-used sink into the
/// collapsed second group. This list is only the starting order for
/// never-used entries. Third field = collapsed by default.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const GROUPS: &[(&str, &[&str], bool)] = &[
    (
        "Windows - most used",
        &[
            "Personalization",
            "Taskbar",
            "Explorer",
            "Privacy",
            "Security",
            "Power",
            "Display",
            "Sound",
            "Network",
            "Input",
            "Notifications",
        ],
        false,
    ),
    (
        "More Windows",
        &[
            "System",
            "Start",
            "Lock Screen",
            "Widgets",
            "Multitasking",
            "Clipboard",
            "Apps",
            "Update",
            "Gaming",
            "Accessibility",
        ],
        true,
    ),
    (
        "Advanced",
        &[
            "Developer",
            "Search",
            "Admin",
            "Debloat",
            "Remaining Windows links",
        ],
        true,
    ),
];
#[cfg(target_os = "linux")]
const GROUPS: &[(&str, &[&str], bool)] = &[
    (
        "Most used",
        &[
            "Appearance",
            "Dock",
            "Display",
            "Input",
            "Sound",
            "Power",
            "Privacy",
        ],
        false,
    ),
    (
        "More",
        &["Top Bar", "Windows", "Notifications", "Files"],
        true,
    ),
    ("Advanced", &["GNOME Settings"], true),
];
#[cfg(target_os = "macos")]
const GROUPS: &[(&str, &[&str], bool)] = &[
    (
        "Most used",
        &["Appearance", "Dock", "Finder", "Input", "Privacy"],
        false,
    ),
    ("More", &["Menu Bar", "Screenshots", "Apps", "System"], true),
    ("Advanced", &["System Settings"], true),
];
const PAGES: &[(&str, L)] = &[
    ("Home", L::House),
    ("Favourites", L::Star),
    ("Presets", L::SlidersHorizontal),
    ("Wi-Fi", L::Wifi),
    ("Bluetooth", L::Bluetooth),
    ("Display & sound", L::Monitor),
    ("Per-app audio", L::Volume2),
    ("Force stop", L::Zap),
    ("Clipboard", L::Clipboard),
    ("Startup", L::RefreshCw),
    ("Battery health", L::Zap),
    ("Add-ons", L::Package),
    ("Antivirus & firewall", L::Shield),
    ("Request a setting", L::Sparkles),
    ("History", L::RotateCcw),
    ("Appearance", L::Palette),
    ("About", L::Info),
];
/// Rusty custom features: top of the sidebar, separate from Windows.
const RUSTY_PAGES: &[&str] = &[
    "Home",
    "Favourites",
    "Presets",
    "Wi-Fi",
    "Bluetooth",
    "Display & sound",
    "Per-app audio",
    "Force stop",
    "Clipboard",
    "Startup",
    "Battery health",
    "Add-ons",
    "Antivirus & firewall",
    "Request a setting",
];
/// App pages: bottom of the sidebar, below the Windows categories.
const APP_PAGES: &[&str] = &["History", "Appearance", "About"];

/// Settings on Home. Linux and macOS have none of these and show their first switches instead.
const HOME_IDS: &[&str] = &[
    "appearance.dark_mode",
    "explorer.show_extensions",
    "taskbar.align_left",
    "privacy.advertising_id",
    "system.clipboard_history",
    "appearance.transparency",
];

/// Page name of a catalog category. The prefix keeps the "Appearance" category of Linux and
/// macOS apart from the app's own Appearance page.
fn category_page(category: &str) -> String {
    format!("cat:{category}")
}

/// Rows that a category page must draw to include this setting.
fn rows_to_show(catalog: &Catalog, setting: &Setting) -> usize {
    catalog
        .settings
        .iter()
        .filter(|s| s.category == setting.category)
        .position(|s| s.id == setting.id)
        .map_or(0, |i| i + 1)
}

fn category_icon(cat: &str) -> L {
    match cat {
        "Personalization" => L::Palette,
        "Taskbar" => L::PanelBottom,
        "Explorer" => L::Folder,
        "Privacy" => L::Shield,
        "System" => L::Monitor,
        "Accessibility" => L::Eye,
        "Input" => L::Keyboard,
        "Gaming" => L::Gamepad2,
        "Multitasking" | "Start" | "Widgets" => L::LayoutGrid,
        "Notifications" => L::Bell,
        "Clipboard" => L::Clipboard,
        "Display" => L::Monitor,
        "Network" => L::Wifi,
        "Sound" => L::Volume2,
        "Apps" => L::Package,
        "Update" => L::RefreshCw,
        "Security" => L::Shield,
        "Developer" => L::Wrench,
        "Power" => L::Zap,
        "Lock Screen" => L::Lock,
        "Search" => L::Search,
        "Admin" => L::ShieldAlert,
        "Debloat" => L::Trash,
        _ => L::Settings,
    }
}

/// After a successful apply/undo, tell Windows to refresh theme-type
/// settings (dark mode, transparency...). Without this the registry
/// value changes but Explorer/apps do not repaint, so the setting
/// looks like it did not change. Only theme settings broadcast
/// (WM_SETTINGCHANGE to all windows lags the system otherwise).
fn notify_if_theme<'a>(ids: impl IntoIterator<Item = &'a str>) {
    #[cfg(windows)]
    if ids.into_iter().any(rusty_settings::is_theme_setting) {
        rusty_settings::win::notify_setting_change();
    }
    #[cfg(not(windows))]
    let _ = ids.into_iter().count();
}

fn push_shim_state(s: &AppSettings) {
    *settings::THEME.lock().unwrap() = match s.theme {
        ThemeMode::Light => settings::ThemePref::Light,
        ThemeMode::Dark => settings::ThemePref::Dark,
        ThemeMode::Black => settings::ThemePref::Black,
        ThemeMode::System => settings::ThemePref::System,
    };
    *settings::BACKDROP.lock().unwrap() = match s.material.as_str() {
        "solid" => settings::BackdropPref::Solid,
        "mica" => settings::BackdropPref::Mica,
        "acrylic" => settings::BackdropPref::Acrylic,
        _ => settings::BackdropPref::Glass,
    };
    // opacity 0.4..1.0 -> hg surface 0..100 (readable default 0.92 -> 87)
    *settings::HG_SURFACE.lock().unwrap() =
        (((s.opacity() - 0.4) / 0.6) * 100.0).clamp(0.0, 100.0) as u8;
    *settings::ANIMATIONS.lock().unwrap() = s.animations;
    accent::set_override((!s.system_accent).then(|| s.accent_rgb()));
}

/// The text fields come from gpui-kit, which has a dark and a light theme of its own. Keep it on
/// the side the app is on, or typed text is dark on dark.
fn sync_field_theme(window: &Window, cx: &mut App) {
    use gpui_kit::component::theme::{Theme, ThemeMode as FieldTheme};
    let mode = if Palette::for_window(window).dark {
        FieldTheme::Dark
    } else {
        FieldTheme::Light
    };
    Theme::change(mode, None, cx);
    Theme::update(cx, |t| {
        t.background = transparent_black();
        t.font_family = ui_font::INAL_SANS.into();
    });
}

fn material_appearance(s: &AppSettings) -> WindowBackgroundAppearance {
    match s.material.as_str() {
        "solid" => WindowBackgroundAppearance::Opaque,
        "mica" => theme::main_window_material(WindowBackgroundAppearance::MicaBackdrop),
        // Glass + Acrylic: DWM blur-behind (works Win10+); surface
        // opacity slider controls our veil over it.
        _ => WindowBackgroundAppearance::Blurred,
    }
}

/// Palette with user opacity applied to surface washes so text stays
/// readable at default 0.92 (stage-1 wallpaper-bleed fix).
fn palette(window: &Window, s: &AppSettings) -> Palette {
    let mut p = Palette::for_window(window);
    if s.material == "solid" {
        // Solid must be fully opaque in every theme (dark palette
        // alphas are tuned for glass and render black otherwise).
        p.window_bg.a = 1.0;
        p.content_bg.a = 1.0;
        p.sidebar_bg.a = 1.0;
        p.titlebar_bg.a = 1.0;
    } else if s.theme != ThemeMode::Black {
        let o = s.opacity();
        p.window_bg.a = p.window_bg.a.max(o * 0.85);
        p.content_bg.a = p.content_bg.a.max(o);
        p.sidebar_bg.a = p.sidebar_bg.a.max(o * 0.9);
        p.titlebar_bg.a = p.titlebar_bg.a.max(o * 0.85);
        p.tile_bg.a = p.tile_bg.a.max(0.55);
        p.hover.a = p.hover.a.max(0.10);
    }
    p
}

fn switch(
    id: impl Into<ElementId>,
    p: &Palette,
    on: bool,
    toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let id: ElementId = id.into();
    let track: AnyElement = if p.liquid {
        liquid::switch_track(id, p, on, false, toggle)
    } else {
        let knob = if on { p.accent_text } else { p.text_secondary };
        h_flex()
            .id(id)
            .w(px(40.))
            .h(px(20.))
            .px(px(3.))
            .items_center()
            .rounded_full()
            .border_1()
            .tab_index(0)
            .when(on, |d| d.bg(p.accent).border_color(p.accent).justify_end())
            .when(!on, |d| {
                d.border_color(p.text_secondary).hover(|s| s.bg(p.hover))
            })
            .child(div().size(px(12.)).rounded_full().bg(knob))
            .on_click(move |_, window, cx| toggle(window, cx))
            .into_any_element()
    };
    h_flex()
        .gap_3()
        .items_center()
        .child(
            div()
                .text_sm()
                .text_color(p.text_secondary)
                .child(if on { "On" } else { "Off" }),
        )
        .child(track)
        .into_any_element()
}

/// Drawn instead of a switch when the setting is neither on nor off.
fn on_off_buttons(
    idx: usize,
    p: &Palette,
    state: &'static str,
    on: impl Fn(&mut Window, &mut App) + 'static,
    off: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let button = |id: &'static str, text: &'static str| {
        div()
            .id((id, idx))
            .px_3()
            .py_1()
            .rounded(theme::RADIUS_SM)
            .border_1()
            .border_color(p.border)
            .bg(p.hover)
            .text_sm()
            .hover(|s| s.bg(p.pressed))
            .child(text)
    };
    h_flex()
        .gap_1()
        .items_center()
        .child(
            div()
                .pr_2()
                .text_sm()
                .text_color(p.text_secondary)
                .child(state),
        )
        .child(button("set-on", "On").on_click(move |_, window, cx| on(window, cx)))
        .child(button("set-off", "Off").on_click(move |_, window, cx| off(window, cx)))
        .into_any_element()
}

fn badge(p: &Palette, text: &str) -> AnyElement {
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .border_1()
        .border_color(p.border)
        .bg(p.hover)
        .text_xs()
        .text_color(p.text_secondary)
        .child(text.to_string())
        .into_any_element()
}

struct V4App {
    engine: Engine<AnyBackend>,
    /// When the remembered values were last dropped in an inactive window.
    asked_at: std::time::Instant,
    settings: AppSettings,
    settings_path: PathBuf,
    favourites: Favourites,
    favourites_path: PathBuf,
    page: String,
    status: String,
    scroll: ScrollHandle,
    nav_scroll: ScrollHandle,
    collapsed: HashSet<String>,
    search_input: Option<Entity<InputState>>,
    query: String,
    found: Option<String>,
    found_at: Option<std::time::Instant>,
    /// The row of `found` still has to be scrolled into view.
    reveal_found: bool,
    preset_preview: Option<(String, Vec<String>)>,
    page_limit: usize,
    focus: Option<FocusHandle>,
    update: Option<rusty_settings::update::ReleaseInfo>,
    update_checked: bool,
    audio: Option<rusty_settings::audio::AudioSnapshot>,
    audio_loading: bool,
    wifi: Option<rusty_settings::native::WifiSnapshot>,
    bt: Option<rusty_settings::native::BtSnapshot>,
    /// Pages that are being read; true = read again, the result is outdated.
    native_loading: HashMap<String, bool>,
    display_loaded: bool,
    brightness: Option<u8>,
    volume: Option<(f32, bool)>,
    request_input: Option<Entity<TextareaState>>,
    force_running: Option<Vec<&'static str>>,
    force_loading: bool,
    security: Option<rusty_settings::security::SecuritySnapshot>,
    security_loading: bool,
    mic_muted: Option<bool>,
    battery: Option<u8>,
    clipboard_search_input: Option<Entity<InputState>>,
    clipboard_query: String,
    startup_entries: Option<Vec<rusty_settings::startup::StartupEntry>>,
    battery_health: Option<rusty_settings::battery::BatteryHealth>,
    state_dir: PathBuf,
}

/// What one native page shows.
enum NativeState {
    Wifi(rusty_settings::native::WifiSnapshot),
    Bluetooth(rusty_settings::native::BtSnapshot),
    Display(Option<u8>, Option<(f32, bool)>, Option<bool>, Option<u8>),
}

impl NativeState {
    fn read(page: &str) -> Self {
        let mock = std::env::var("RS_V4_NATIVE_MOCK").as_deref() == Ok("1");
        match page {
            "Wi-Fi" if mock => Self::Wifi(rusty_settings::native::mock_wifi()),
            "Wi-Fi" => Self::Wifi(rusty_settings::native::wifi_snapshot()),
            "Bluetooth" if mock => Self::Bluetooth(rusty_settings::native::mock_bluetooth()),
            "Bluetooth" => Self::Bluetooth(rusty_settings::native::bluetooth_snapshot()),
            _ if mock => Self::Display(Some(70), Some((0.6, false)), Some(false), Some(82)),
            _ => Self::Display(
                rusty_settings::native::brightness(),
                rusty_settings::audio::master_volume(),
                rusty_settings::audio::mic_muted(),
                rusty_settings::extras::battery_percent(),
            ),
        }
    }
}

impl V4App {
    /// Open a page at its top, with an empty search box.
    fn open_page(&mut self, page: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(category) = page.strip_prefix("cat:") {
            for (group, cats, _) in GROUPS {
                if cats.contains(&category) {
                    self.collapsed.remove(*group);
                }
            }
            // Ranked sidebar: less-used categories live in the second
            // group, whatever group they started in.
            if let Some((more, _, _)) = GROUPS.get(1) {
                self.collapsed.remove(*more);
            }
        }
        // Usage-ranked sidebar: this page rises to the top of its
        // section, the previous top shifts down. Persisted.
        if touch_recent(&mut self.settings.recent_pages, page) {
            let _ = self.settings.save(&self.settings_path);
        }
        self.page = page.to_string();
        self.page_limit = 24;
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.clear_search(window, cx);
    }

    /// Show a search hit on its page, also when it is below the rows that a
    /// page draws at first.
    fn open_found(&mut self, setting: Setting, window: &mut Window, cx: &mut Context<Self>) {
        self.open_page(&category_page(&setting.category), window, cx);
        let rows = rows_to_show(&self.engine.catalog, &setting);
        self.page_limit = self.page_limit.max(rows);
        self.found = Some(setting.id);
        self.found_at = Some(std::time::Instant::now());
        self.reveal_found = true;
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.clear();
        if let Some(input) = self.search_input.clone() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    fn save_settings(&mut self, window: &mut Window) {
        push_shim_state(&self.settings);
        window.set_background_appearance(material_appearance(&self.settings));
        if let Err(e) = self.settings.save(&self.settings_path) {
            self.status = format!("Could not save appearance: {e}");
        }
    }

    fn apply_toggle(&mut self, id: &str, value: &str, cx: &mut Context<Self>) {
        self.status = match self.engine.apply_setting(id, value, false) {
            Ok(out) => {
                notify_if_theme([id]);
                // Using a setting also ranks its category up.
                if let Some(category) = self
                    .engine
                    .catalog
                    .get(id)
                    .map(|s| category_page(&s.category))
                {
                    if touch_recent(&mut self.settings.recent_pages, &category) {
                        let _ = self.settings.save(&self.settings_path);
                    }
                }
                format!(
                    "{} - undo available{}",
                    out.description,
                    out.restart_notes
                        .first()
                        .map(|n| format!(" ({n})"))
                        .unwrap_or_default()
                )
            }
            Err(e) => format!("Failed: {e}"),
        };
        cx.notify();
    }

    fn setting_card(
        &mut self,
        p: &Palette,
        setting: &Setting,
        idx: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let gated = !setting.applies_to_build(self.engine.windows_build);
        let blocked = setting.admin || gated;
        let removed = setting
            .max_build
            .is_some_and(|max| self.engine.windows_build > max);
        let (state, error) = match self.engine.state(setting) {
            Ok(state) => (state, None),
            Err(e) => (State::Unknown, (!blocked).then_some(e)),
        };
        let fav = self.favourites.contains(&setting.id);
        let found = self.found.as_deref() == Some(setting.id.as_str());
        let pulse = if found {
            self.found_at
                .map(|t| {
                    settings_find::pulse_opacity(
                        t.elapsed().as_secs_f32()
                            / settings_find::find_mark_for(self.settings.animations).as_secs_f32(),
                    )
                })
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let control: AnyElement = if blocked {
            let msg = if setting.admin {
                "ADMIN setting: needs the elevated helper (allowlisted catalog IDs only). Disabled until it lands - never written silently."
            } else if removed {
                "Only older Windows versions have this setting. Disabled here because it would do nothing."
            } else {
                "Needs a newer Windows build than this PC. Disabled here instead of breaking anything."
            };
            div()
                .id(("badge", idx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.status = msg.into();
                    cx.notify();
                }))
                .child(badge(
                    p,
                    if setting.admin {
                        "ADMIN"
                    } else if removed {
                        "OLDER WINDOWS ONLY"
                    } else {
                        "WINDOWS 11 ONLY"
                    },
                ))
                .into_any_element()
        } else if error.is_some() {
            badge(p, "NOT AVAILABLE")
        } else {
            match setting.kind {
                SettingKind::Toggle => {
                    let id = setting.id.clone();
                    let entity = cx.entity().clone();
                    let set = move |value: &'static str| {
                        let (id, entity) = (id.clone(), entity.clone());
                        move |_: &mut Window, cx: &mut App| {
                            entity.update(cx, |this, cx| this.apply_toggle(&id, value, cx))
                        }
                    };
                    // Never draw a guess: "Camera access: Off" would be a promise.
                    match state {
                        State::On => switch(("sw", idx), p, true, set("off")),
                        State::Off => switch(("sw", idx), p, false, set("on")),
                        State::Mixed => on_off_buttons(idx, p, "Mixed", set("on"), set("off")),
                        _ => on_off_buttons(idx, p, "Not set", set("on"), set("off")),
                    }
                }
                SettingKind::Enum => {
                    let current = match &state {
                        State::Enum(id) => setting
                            .options
                            .iter()
                            .find(|o| &o.id == id)
                            .map(|o| o.label.clone()),
                        _ => None,
                    }
                    .unwrap_or_else(|| "Choose".into());
                    let options: Vec<(String, String, bool)> = setting
                        .options
                        .iter()
                        .map(|o| {
                            (
                                o.id.clone(),
                                o.label.clone(),
                                matches!(&state, State::Enum(id) if id == &o.id),
                            )
                        })
                        .collect();
                    let sid = setting.id.clone();
                    let entity = cx.entity().clone();
                    select_box::select_box(format!("enum-{}", setting.id), p, current, move |_| {
                        options
                            .iter()
                            .map(|(oid, label, sel)| {
                                let (sid, oid, entity) = (sid.clone(), oid.clone(), entity.clone());
                                select_box::Choice::new(label.clone(), *sel, move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.status =
                                            match this.engine.apply_setting(&sid, &oid, false) {
                                                Ok(out) => {
                                                    notify_if_theme([sid.as_str()]);
                                                    format!("{} - undo available", out.description)
                                                }
                                                Err(e) => format!("Failed: {e}"),
                                            };
                                        cx.notify();
                                    });
                                })
                            })
                            .collect()
                    })
                }
                SettingKind::Link => {
                    let uri = setting.uri.clone().unwrap_or_default();
                    div()
                        .id(("open", idx))
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .border_1()
                        .border_color(p.border)
                        .bg(p.hover)
                        .text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Open")
                        .on_click(move |_, _, cx| {
                            open_uri(cx, &uri);
                        })
                        .into_any_element()
                }
            }
        };
        let sid = setting.id.clone();
        let mut bg = p.hover;
        if pulse > 0.0 {
            bg = Hsla {
                a: pulse,
                ..p.accent
            };
        }
        let reveal = found && std::mem::take(&mut self.reveal_found);
        let scroll = self.scroll.clone();
        v_flex()
            .when(reveal, |card| {
                // The place of a row is known only after layout, so the page scrolls one frame later.
                card.on_children_prepainted(move |row, window, _| {
                    let to_middle = scroll.bounds().center().y - row[0].center().y;
                    scroll.set_offset(scroll.offset() + point(px(0.), to_middle));
                    window.request_animation_frame();
                })
            })
            // The ids inside are row numbers, and search shows two lists that both start at 0.
            .id(SharedString::from(format!("card-{}", setting.id)))
            .w_full()
            .rounded(theme::RADIUS)
            .bg(bg)
            .border_1()
            .border_color(p.border)
            .child(
                h_flex()
                    .min_h(px(if self.settings.compact { 52. } else { 64. }))
                    .px_4()
                    .py_3()
                    .gap_x_4()
                    .gap_y_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(240.))
                            .gap_4()
                            .items_center()
                            .child(
                                Icon::new(category_icon(&setting.category))
                                    .size(px(18.))
                                    .flex_shrink_0()
                                    .text_color(p.text),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .whitespace_normal()
                                            .text_sm()
                                            .child(setting.title.clone()),
                                    )
                                    .children((!setting.description.is_empty()).then(|| {
                                        div()
                                            .min_w_0()
                                            .whitespace_normal()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(setting.description.clone())
                                    }))
                                    .children(error.map(|e| {
                                        div()
                                            .min_w_0()
                                            .whitespace_normal()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(format!("Not available: {e}"))
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_3()
                            .items_center()
                            .ml_auto()
                            .child(
                                div()
                                    .id(("fav", idx))
                                    .size(px(28.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme::RADIUS_SM)
                                    .hover(|s| s.bg(p.hover))
                                    .child(Icon::new(L::Star).size(px(15.)).text_color(if fav {
                                        p.accent
                                    } else {
                                        p.text_tertiary
                                    }))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let now = this.favourites.toggle(&sid);
                                        let _ = this.favourites.save(&this.favourites_path);
                                        this.status = if now {
                                            "Added to Favourites".into()
                                        } else {
                                            "Removed from Favourites".into()
                                        };
                                        cx.notify();
                                    })),
                            )
                            .child(control),
                    ),
            )
            .into_any_element()
    }

    fn cards_for(
        &mut self,
        p: &Palette,
        settings: Vec<Setting>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        // Cap rendered cards per page: the Windows Settings category has
        // 29 link rows; rendering all at once froze the release build on
        // Windows 10 (Not responding). Show more reveals the rest.
        let total = settings.len();
        let limit = self.page_limit.min(total);
        let mut out: Vec<AnyElement> = settings[..limit]
            .iter()
            .enumerate()
            .map(|(i, s)| self.setting_card(p, s, i, cx))
            .collect();
        if total > limit {
            out.push(
                div()
                    .id("show-more-cards")
                    .px_4()
                    .py_3()
                    .rounded(theme::RADIUS)
                    .border_1()
                    .border_color(p.border)
                    .bg(p.hover)
                    .text_sm()
                    .hover(|s| s.bg(p.pressed))
                    .child(format!("Show more ({} of {})", limit, total))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.page_limit += 24;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        out
    }

    fn slider(
        &self,
        p: &Palette,
        id: &'static str,
        frac: f32,
        label: String,
        apply: impl Fn(&mut Self, f32, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let apply = std::rc::Rc::new(apply);
        let mut track = h_flex().relative().w(px(220.)).h(px(20.)).items_center();
        track = track.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(px(4.))
                .rounded_full()
                .bg(p.pressed),
        );
        track = track.child(
            div()
                .absolute()
                .left_0()
                .w(px(220.0 * frac.clamp(0.0, 1.0)))
                .h(px(4.))
                .rounded_full()
                .bg(p.accent),
        );
        track = track.child(
            div()
                .absolute()
                .left(px((220.0 * frac.clamp(0.0, 1.0) - 8.0).max(0.0)))
                .size(px(16.))
                .rounded_full()
                .bg(p.text)
                .border_1()
                .border_color(p.border),
        );
        for i in 0..40 {
            let apply = apply.clone();
            track = track.child(div().id((id, i as usize)).w(px(5.5)).h_full().on_click(
                cx.listener(move |this, _, window, cx| {
                    apply(this, i as f32 / 39.0, window, cx);
                    cx.notify();
                }),
            ));
        }
        h_flex()
            .gap_3()
            .items_center()
            .child(track)
            .child(
                div()
                    .w(px(52.))
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(label),
            )
            .into_any_element()
    }

    /// Load per-app audio snapshot off the UI thread (COM enumeration
    /// must never freeze the window). Mock env for Linux screenshots.
    fn ensure_audio(&mut self, cx: &mut Context<Self>) {
        if self.audio.is_some() || self.audio_loading {
            return;
        }
        self.audio_loading = true;
        cx.spawn(async move |this, cx| {
            let snap = cx
                .background_spawn(async {
                    if std::env::var("RS_V4_AUDIO_MOCK").as_deref() == Ok("1") {
                        rusty_settings::audio::mock_snapshot()
                    } else {
                        rusty_settings::audio::snapshot()
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.audio = Some(snap);
                this.audio_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn audio_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("Send an app to headphones or speakers. Each row shows where the app plays NOW first - unplug the headset and Refresh to see where it falls back."),
                )
                .child(
                    div()
                        .id("audio-refresh")
                        .px_3().py_1()
                        .rounded(theme::RADIUS_SM)
                        .border_1().border_color(p.border).bg(p.hover).text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.audio = None;
                            this.ensure_audio(cx);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        if self.audio_loading && self.audio.is_none() {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Reading audio devices and app sessions…")
                    .into_any_element(),
            );
            return out;
        }
        let Some(snap) = self.audio.clone() else {
            return out;
        };
        if let Some(note) = &snap.note {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(note.clone())
                    .into_any_element(),
            );
        }
        if !snap.devices.is_empty() {
            let names: Vec<String> = snap
                .devices
                .iter()
                .map(|d| {
                    if d.is_default {
                        format!("{} (default)", d.name)
                    } else {
                        d.name.clone()
                    }
                })
                .collect();
            out.push(
                div()
                    .text_xs()
                    .text_color(p.text_tertiary)
                    .child(format!("Outputs: {}", names.join(" · ")))
                    .into_any_element(),
            );
        }
        for (i, app) in snap.apps.iter().enumerate() {
            let current = app.current_label.clone();
            let selected_label = match &app.routed_device_id {
                Some(id) => snap.device_name(id).unwrap_or("System default").to_string(),
                None => "System default".to_string(),
            };
            let mut choices: Vec<(Option<String>, String, bool)> = vec![(
                None,
                "System default".to_string(),
                app.routed_device_id.is_none(),
            )];
            for d in &snap.devices {
                choices.push((
                    Some(d.id.clone()),
                    d.name.clone(),
                    app.routed_device_id.as_deref() == Some(d.id.as_str()),
                ));
            }
            let control: AnyElement = if snap.can_route {
                let entity = cx.entity().clone();
                let app_clone = app.clone();
                select_box::select_box(format!("audio-{i}"), p, selected_label, move |_| {
                    choices
                        .iter()
                        .map(|(device_id, label, sel)| {
                            let (entity, app_clone, device_id, label) = (
                                entity.clone(),
                                app_clone.clone(),
                                device_id.clone(),
                                label.clone(),
                            );
                            select_box::Choice::new(label.clone(), *sel, move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.set_audio_output(
                                        app_clone.clone(),
                                        device_id.clone(),
                                        label.clone(),
                                        cx,
                                    );
                                });
                            })
                        })
                        .collect()
                })
            } else {
                badge(p, "READ-ONLY")
            };
            out.push(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .gap_4()
                    .items_center()
                    .flex_wrap()
                    .rounded(theme::RADIUS)
                    .bg(p.hover)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        Icon::new(L::Volume2)
                            .size(px(18.))
                            .flex_shrink_0()
                            .text_color(p.text),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(220.))
                            .gap_0p5()
                            .child(div().text_sm().child(app.app.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child(format!("Now playing on: {current}")),
                            ),
                    )
                    .child(control)
                    .into_any_element(),
            );
        }
        out
    }

    /// Record a history batch (undo restores the previous device /
    /// system default), then route the app off-UI-thread. No undo on
    /// disk = no change; a failed change takes its batch out again.
    fn set_audio_output(
        &mut self,
        app: rusty_settings::audio::AppSession,
        device_id: Option<String>,
        device_label: String,
        cx: &mut Context<Self>,
    ) {
        let before_id = app.routed_device_id.clone().unwrap_or_default();
        let after_id = device_id.clone().unwrap_or_default();
        if before_id == after_id {
            self.status = format!("{} already plays on {}", app.app, app.current_label);
            cx.notify();
            return;
        }
        if app.exe.is_empty() {
            self.status = format!(
                "Failed: could not read the program name of {}, so undo would not work",
                app.app
            );
            cx.notify();
            return;
        }
        let label = format!(
            "{}: {} \u{2192} {}",
            app.app, app.current_label, device_label
        );
        let batch_id = self.engine.history.next_id();
        let batch = rusty_settings::history::Batch {
            id: batch_id,
            timestamp_unix: rusty_settings::history::now_unix(),
            description: label.clone(),
            changes: vec![rusty_settings::history::Change {
                setting_id: "audio.per_app".into(),
                key: "audio:app".into(),
                value_name: app.exe.clone(),
                value_kind: rusty_settings::model::ValueKind::String,
                before: Some(rusty_settings::model::Value::Text(before_id)),
                after: Some(rusty_settings::model::Value::Text(after_id)),
                label: Some(label.clone()),
            }],
            restart: Vec::new(),
            undone: false,
        };
        self.engine.history.batches.push(batch);
        if let Err(e) = self.engine.history.save(&self.engine.history_path) {
            self.engine.history.batches.retain(|b| b.id != batch_id);
            self.status = format!("Failed: {e}");
            cx.notify();
            return;
        }
        self.status = format!("Moving {} to {}…", app.app, device_label);
        cx.spawn(async move |this, cx| {
            let pid = app.pid;
            let target = device_id.clone();
            let result = cx
                .background_spawn(async move {
                    if std::env::var("RS_V4_AUDIO_MOCK").as_deref() == Ok("1") {
                        Ok(())
                    } else {
                        rusty_settings::audio::set_app_output(pid, target.as_deref())
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.status = format!("{label} - undo available in History");
                        this.audio = None;
                        this.ensure_audio(cx);
                    }
                    Err(e) => {
                        this.status = format!("Failed: {e}");
                        this.engine.history.batches.retain(|b| b.id != batch_id);
                        if let Err(se) = this.engine.history.save(&this.engine.history_path) {
                            this.status = format!("Failed: {e}; history not updated ({se})");
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn ensure_native(&mut self, cx: &mut Context<Self>) {
        if !self.native_loaded() && !self.native_loading.contains_key(&self.page) {
            self.load_native(self.page.clone(), cx);
        }
    }

    fn native_loaded(&self) -> bool {
        match self.page.as_str() {
            "Wi-Fi" => self.wifi.is_some(),
            "Bluetooth" => self.bt.is_some(),
            _ => self.display_loaded,
        }
    }

    /// Read only what `page` shows; the old values stay visible meanwhile.
    fn load_native(&mut self, page: String, cx: &mut Context<Self>) {
        if let Some(outdated) = self.native_loading.get_mut(&page) {
            *outdated = true;
            return;
        }
        self.native_loading.insert(page.clone(), false);
        cx.spawn(async move |this, cx| {
            let shown = page.clone();
            let state = cx
                .background_spawn(async move { NativeState::read(&shown) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.native_loading.remove(&page) == Some(true) {
                    this.load_native(page, cx);
                    return;
                }
                match state {
                    NativeState::Wifi(wifi) => this.wifi = Some(wifi),
                    NativeState::Bluetooth(bt) => this.bt = Some(bt),
                    NativeState::Display(brightness, volume, mic, battery) => {
                        this.brightness = brightness;
                        this.volume = volume;
                        this.mic_muted = mic;
                        this.battery = battery;
                        this.display_loaded = true;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn native_action(
        &mut self,
        action: impl FnOnce() -> Result<String, String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let page = self.page.clone();
        // A load that already runs would bring the old values back.
        if let Some(outdated) = self.native_loading.get_mut(&page) {
            *outdated = true;
        }
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { action() }).await;
            let _ = this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(m) => m,
                    Err(e) => format!("Failed: {e}"),
                };
                this.load_native(page.clone(), cx);
                cx.notify();
            });
            // Windows answers before a network is connected or left.
            if page == "Wi-Fi" {
                for seconds in [2, 4] {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(seconds))
                        .await;
                    let _ = this.update(cx, |this, cx| this.load_native(page.clone(), cx));
                }
            }
        })
        .detach();
    }

    fn native_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        let refresh = div()
            .id("native-refresh")
            .px_3()
            .py_1()
            .rounded(theme::RADIUS_SM)
            .border_1()
            .border_color(p.border)
            .bg(p.hover)
            .text_sm()
            .hover(|s| s.bg(p.pressed))
            .child("Refresh")
            .on_click(cx.listener(|this, _, _, cx| {
                this.load_native(this.page.clone(), cx);
                cx.notify();
            }))
            .into_any_element();
        if !self.native_loaded() {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Reading native state…")
                    .into_any_element(),
            );
            return out;
        }
        match self.page.as_str() {
            "Wi-Fi" => {
                out.push(h_flex().gap_3().items_center()
                    .child(div().flex_1().min_w_0().text_sm().text_color(p.text_secondary)
                        .child("Native Wi-Fi - connect/disconnect here, no Windows Settings redirect. Saved networks connect in one click; first-time password join is Phase 2."))
                    .child(refresh).into_any_element());
                if let Some(w) = self.wifi.clone() {
                    if let Some(note) = &w.note {
                        out.push(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child(note.clone())
                                .into_any_element(),
                        );
                    }
                    out.push(
                        div()
                            .text_xs()
                            .text_color(p.text_tertiary)
                            .child(format!(
                                "Interface: {} · State: {}{}",
                                w.interface.clone().unwrap_or_else(|| "none".into()),
                                w.state,
                                w.connected_ssid
                                    .as_ref()
                                    .map(|s| format!(" · Connected: {s}"))
                                    .unwrap_or_default()
                            ))
                            .into_any_element(),
                    );
                    if w.state == "connected" {
                        out.push(
                            div()
                                .id("wifi-disconnect")
                                .px_3()
                                .py_1()
                                .rounded(theme::RADIUS_SM)
                                .border_1()
                                .border_color(p.border)
                                .bg(p.hover)
                                .text_sm()
                                .hover(|s| s.bg(p.pressed))
                                .child("Disconnect")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.native_action(rusty_settings::native::wifi_disconnect, cx);
                                }))
                                .into_any_element(),
                        );
                    }
                    for (i, n) in w.networks.iter().enumerate() {
                        let label = if n.connected {
                            "Connected"
                        } else if n.profile.is_some() {
                            "Connect"
                        } else {
                            "Saved profile needed"
                        };
                        let detail = match n.signal {
                            Some(s) => format!("{} · {s}%", n.security),
                            None => n.security.clone(),
                        };
                        let mut row = h_flex()
                            .w_full()
                            .px_4()
                            .py_3()
                            .gap_4()
                            .items_center()
                            .rounded(theme::RADIUS)
                            .bg(p.hover)
                            .border_1()
                            .border_color(p.border)
                            .child(Icon::new(L::Wifi).size(px(18.)).text_color(p.accent))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(div().text_sm().child(n.ssid.clone()))
                                    .child(
                                        div().text_xs().text_color(p.text_secondary).child(detail),
                                    ),
                            );
                        if let Some(profile) = n.profile.clone().filter(|_| !n.connected) {
                            row = row.child(
                                div()
                                    .id(("wifi-connect", i))
                                    .px_3()
                                    .py_1()
                                    .rounded(theme::RADIUS_SM)
                                    .bg(p.accent)
                                    .text_color(p.accent_text)
                                    .text_sm()
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let profile = profile.clone();
                                        this.native_action(
                                            move || rusty_settings::native::wifi_connect(&profile),
                                            cx,
                                        );
                                    })),
                            );
                        } else {
                            row = row.child(badge(p, label));
                        }
                        out.push(row.into_any_element());
                    }
                }
            }
            "Bluetooth" => {
                out.push(h_flex().gap_3().items_center()
                    .child(div().flex_1().min_w_0().text_sm().text_color(p.text_secondary)
                        .child("Native Bluetooth device list. Pairing a brand-new device still needs the Windows pairing dialog (OS-only, Phase 2) - everything already paired shows here."))
                    .child(refresh).into_any_element());
                if let Some(bt) = self.bt.clone() {
                    if let Some(note) = &bt.note {
                        out.push(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child(note.clone())
                                .into_any_element(),
                        );
                    }
                    for d in &bt.devices {
                        out.push(
                            h_flex()
                                .w_full()
                                .px_4()
                                .py_3()
                                .gap_4()
                                .items_center()
                                .rounded(theme::RADIUS)
                                .bg(p.hover)
                                .border_1()
                                .border_color(p.border)
                                .child(Icon::new(L::Bluetooth).size(px(18.)).text_color(p.accent))
                                .child(div().flex_1().text_sm().child(d.name.clone()))
                                .child(badge(p, &d.status))
                                .into_any_element(),
                        );
                    }
                }
            }
            _ => {
                out.push(h_flex().gap_3().items_center()
                    .child(div().flex_1().min_w_0().text_sm().text_color(p.text_secondary)
                        .child("Native brightness + master volume - changed here, verified by read-back."))
                    .child(refresh).into_any_element());
                match self.brightness {
                    Some(b) => {
                        out.push(div().text_sm().child("Brightness").into_any_element());
                        out.push(self.slider(p, "brightness", b as f32 / 100.0,
                            format!("{b}%"), |this, frac, _, cx| {
                                let level = (frac * 100.0).round() as u8;
                                this.brightness = Some(level);
                                this.native_action(move || rusty_settings::native::set_brightness(level), cx);
                            }, cx));
                    }
                    None => out.push(div().text_sm().text_color(p.text_secondary)
                        .child("Brightness: unavailable on this display (external monitor / desktop). Use monitor buttons.")
                        .into_any_element()),
                }
                match self.volume {
                    Some((level, muted)) => {
                        out.push(div().text_sm().child("Master volume").into_any_element());
                        out.push(self.slider(
                            p,
                            "volume",
                            level,
                            format!("{}%", (level * 100.0).round() as u8),
                            |this, frac, _, cx| {
                                this.volume = Some((frac, false));
                                this.native_action(
                                    move || {
                                        rusty_settings::audio::set_master_volume(frac).map(|_| {
                                            format!("Volume {}%", (frac * 100.0).round() as u8)
                                        })
                                    },
                                    cx,
                                );
                            },
                            cx,
                        ));
                        let entity = cx.entity().clone();
                        out.push(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(div().text_sm().child("Mute"))
                                .child(switch("mute", p, muted, move |_, cx| {
                                    entity.update(cx, |this, cx| {
                                        this.volume = Some((level, !muted));
                                        this.native_action(
                                            move || {
                                                rusty_settings::audio::set_muted(!muted).map(|_| {
                                                    if !muted {
                                                        "Muted".into()
                                                    } else {
                                                        "Unmuted".into()
                                                    }
                                                })
                                            },
                                            cx,
                                        );
                                    });
                                }))
                                .into_any_element(),
                        );
                    }
                    None => out.push(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Master volume: no active output device found.")
                            .into_any_element(),
                    ),
                }
                if let Some(mic) = self.mic_muted {
                    let entity = cx.entity().clone();
                    out.push(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(div().text_sm().child("Microphone muted"))
                            .child(switch("mic-mute", p, mic, move |_, cx| {
                                entity.update(cx, |this, cx| {
                                    this.mic_muted = Some(!mic);
                                    this.native_action(
                                        move || {
                                            rusty_settings::audio::set_mic_muted(!mic).map(|_| {
                                                if !mic {
                                                    "Mic muted".into()
                                                } else {
                                                    "Mic unmuted".into()
                                                }
                                            })
                                        },
                                        cx,
                                    );
                                });
                            }))
                            .into_any_element(),
                    );
                }
                let mic_hotkey = self.settings.mic_hotkey;
                out.push(self.simple_card(
                    p,
                    L::Keyboard,
                    "Global mic mute shortcut (Ctrl+Shift+M)",
                    "Mute/unmute the mic from any app while Rusty Settings is open.",
                    switch("mic-hotkey", p, mic_hotkey, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                let next = !mic_hotkey;
                                match rusty_settings::extras::set_mic_hotkey(next) {
                                    Ok(()) => {
                                        this.settings.mic_hotkey = next;
                                        this.save_settings(window);
                                        this.status = if next {
                                            "Ctrl+Shift+M mic mute on".into()
                                        } else {
                                            "Mic shortcut off".into()
                                        };
                                    }
                                    Err(e) => this.status = format!("Failed: {e}"),
                                }
                                cx.notify();
                            })
                        }
                    }),
                ));
                if let Some(battery) = self.battery {
                    out.push(self.simple_card(
                        p,
                        L::Zap,
                        "Battery",
                        "Live charge level. A taskbar tray icon needs the tray helper (later).",
                        badge(p, &format!("{battery}%")),
                    ));
                }
                out.push(div().text_xs().text_color(p.text_tertiary)
                    .child("Per-app output: Per-app audio page. Night light schedule: Phase 2 (registry blob).")
                    .into_any_element());
            }
        }
        out
    }

    /// Status line of a finished undo. A theme setting needs the same repaint as after a change.
    fn after_undo(&self, out: rusty_settings::engine::ApplyOutcome) -> String {
        let batches = &self.engine.history.batches;
        if let Some(batch) = batches.iter().find(|b| b.id == out.batch_id) {
            notify_if_theme(batch.changes.iter().map(|c| c.setting_id.as_str()));
        }
        out.description
    }

    fn ensure_force(&mut self, cx: &mut Context<Self>) {
        if self.force_running.is_some() || self.force_loading {
            return;
        }
        self.force_loading = true;
        cx.spawn(async move |this, cx| {
            let running = cx
                .background_spawn(async {
                    if std::env::var("RS_V4_NATIVE_MOCK").as_deref() == Ok("1") {
                        vec!["widgets", "onedrive"]
                    } else {
                        rusty_settings::force::running()
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.force_running = Some(running);
                this.force_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn ensure_security(&mut self, cx: &mut Context<Self>) {
        if self.security.is_some() || self.security_loading {
            return;
        }
        self.security_loading = true;
        cx.spawn(async move |this, cx| {
            let snap = cx
                .background_spawn(async {
                    if std::env::var("RS_V4_NATIVE_MOCK").as_deref() == Ok("1") {
                        rusty_settings::security::mock_snapshot()
                    } else {
                        rusty_settings::security::snapshot()
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.security = Some(snap);
                this.security_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// Force-stop with history: undo restarts it (backend dispatch
    /// "force:process"), the Disable toggle is the durable change.
    fn force_stop(&mut self, id: &'static str, title: &'static str, cx: &mut Context<Self>) {
        let batch_id = self.engine.history.next_id();
        let label = format!("Force-stopped {title}");
        self.engine
            .history
            .batches
            .push(rusty_settings::history::Batch {
                id: batch_id,
                timestamp_unix: rusty_settings::history::now_unix(),
                description: label.clone(),
                changes: vec![rusty_settings::history::Change {
                    setting_id: format!("force.{id}"),
                    key: "force:process".into(),
                    value_name: id.into(),
                    value_kind: rusty_settings::model::ValueKind::Dword,
                    before: Some(rusty_settings::model::Value::Dword(1)),
                    after: Some(rusty_settings::model::Value::Dword(0)),
                    label: Some(label),
                }],
                restart: Vec::new(),
                undone: false,
            });
        if let Err(e) = self.engine.history.save(&self.engine.history_path) {
            self.engine.history.batches.retain(|b| b.id != batch_id);
            self.status = format!("Failed: {e}");
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { rusty_settings::force::force_stop(id) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(m) => this.status = format!("{m} - undo available in History"),
                    Err(e) => {
                        this.status = format!("Failed: {e}");
                        this.engine.history.batches.retain(|b| b.id != batch_id);
                        let _ = this.engine.history.save(&this.engine.history_path);
                    }
                }
                this.force_running = None;
                this.ensure_force(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn request_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(div().text_sm().text_color(p.text_secondary)
            .child("Request a setting, we will add it. Describe it in your own words - e.g. \"close lid pe laptop awake rahe\" or \"auto dark mode at sunset\". Opening GitHub sends nothing: you review and submit the issue yourself.")
            .into_any_element());
        if let Some(input) = self.request_input.clone() {
            out.push(Textarea::new(&input).h(px(140.)).into_any_element());
        }
        let os = if cfg!(windows) {
            "Windows"
        } else if cfg!(target_os = "macos") {
            "macOS"
        } else {
            "Linux"
        };
        let description = self
            .request_input
            .as_ref()
            .map(|input| input.read(cx).value().to_string())
            .unwrap_or_default();
        let url = rusty_settings::request::issue_url(&description, env!("CARGO_PKG_VERSION"), os);
        let text =
            rusty_settings::request::request_text(&description, env!("CARGO_PKG_VERSION"), os);
        out.push(
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .id("request-open")
                        .px_4()
                        .py_2()
                        .rounded(theme::RADIUS_SM)
                        .bg(p.accent)
                        .text_color(p.accent_text)
                        .text_sm()
                        .child("Open GitHub issue (prefilled)")
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                )
                .child(
                    div()
                        .id("request-copy")
                        .px_4()
                        .py_2()
                        .rounded(theme::RADIUS_SM)
                        .border_1()
                        .border_color(p.border)
                        .bg(p.hover)
                        .text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Copy request text")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                            this.status = "Request copied - paste it anywhere".into();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        out.push(
            div()
                .text_xs()
                .text_color(p.text_tertiary)
                .child("No GitHub account? Copy the text and send it to the maintainer anywhere.")
                .into_any_element(),
        );
        out
    }

    fn force_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.ensure_force(cx);
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(div().text_sm().text_color(p.text_secondary)
            .child("Stubborn extras, two levels: Stop now ends the process (it can come back; undo/Start restarts it), Disable is the durable policy toggle with undo. ADMIN rows need the elevated helper and are never attempted silently.")
            .into_any_element());
        let running: Vec<&'static str> = self.force_running.clone().unwrap_or_default();
        for (i, item) in rusty_settings::force::STUBBORN.iter().enumerate() {
            let is_running = running.contains(&item.id);
            let mut row = h_flex()
                .w_full()
                .px_4()
                .py_3()
                .gap_4()
                .items_center()
                .flex_wrap()
                .rounded(theme::RADIUS)
                .bg(p.hover)
                .border_1()
                .border_color(p.border)
                .child(
                    Icon::new(L::Zap)
                        .size(px(18.))
                        .flex_shrink_0()
                        .text_color(p.accent),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(220.))
                        .gap_0p5()
                        .child(div().text_sm().child(item.title))
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(item.description),
                        ),
                )
                .child(badge(
                    p,
                    if item.admin {
                        "ADMIN"
                    } else if is_running {
                        "RUNNING"
                    } else {
                        "NOT RUNNING"
                    },
                ));
            if !item.admin && !item.processes.is_empty() {
                let (id, title) = (item.id, item.title);
                row = row.child(
                    div()
                        .id(("force-stop", i))
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .bg(p.accent)
                        .text_color(p.accent_text)
                        .text_sm()
                        .child("Stop now")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.force_stop(id, title, cx);
                        })),
                );
            }
            if item.restart.is_some() {
                let id = item.id;
                row = row.child(
                    div()
                        .id(("force-start", i))
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .border_1()
                        .border_color(p.border)
                        .text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Start again")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.status = match rusty_settings::force::start_again(id) {
                                Ok(m) => m,
                                Err(e) => format!("Failed: {e}"),
                            };
                            this.force_running = None;
                            this.ensure_force(cx);
                            cx.notify();
                        })),
                );
            }
            out.push(row.into_any_element());
            if let Some(setting_id) = item.disable_setting {
                if let Some(setting) = self.engine.catalog.get(setting_id).cloned() {
                    out.push(self.setting_card(p, &setting, 100 + i, cx));
                }
            }
        }
        // Efficiency Mode (EcoQoS) for heavy background apps.
        out.push(
            div()
                .pt_3()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Efficiency Mode (EcoQoS)")
                .into_any_element(),
        );
        out.push(div().text_sm().text_color(p.text_secondary)
            .child("Windows 11 Efficiency Mode on Windows 10 too: throttles a background app's CPU. Reversible, no admin for your own apps.")
            .into_any_element());
        for (i, image) in [
            "chrome.exe",
            "msedge.exe",
            "ms-teams.exe",
            "OneDrive.exe",
            "Widgets.exe",
        ]
        .iter()
        .enumerate()
        {
            let image = *image;
            out.push(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .gap_4()
                    .items_center()
                    .rounded(theme::RADIUS)
                    .bg(p.hover)
                    .border_1()
                    .border_color(p.border)
                    .child(div().flex_1().text_sm().child(image))
                    .child(
                        div()
                            .id(("eco-on", i))
                            .px_3()
                            .py_1()
                            .rounded(theme::RADIUS_SM)
                            .border_1()
                            .border_color(p.border)
                            .text_sm()
                            .hover(|s| s.bg(p.pressed))
                            .child("Eco on")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.status =
                                    match rusty_settings::force::set_efficiency(image, true) {
                                        Ok(m) => m,
                                        Err(e) => format!("Failed: {e}"),
                                    };
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id(("eco-off", i))
                            .px_3()
                            .py_1()
                            .rounded(theme::RADIUS_SM)
                            .border_1()
                            .border_color(p.border)
                            .text_sm()
                            .hover(|s| s.bg(p.pressed))
                            .child("Eco off")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.status =
                                    match rusty_settings::force::set_efficiency(image, false) {
                                        Ok(m) => m,
                                        Err(e) => format!("Failed: {e}"),
                                    };
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    fn security_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.ensure_security(cx);
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(div().px_4().py_3().rounded(theme::RADIUS).border_1().border_color(p.accent).bg(p.hover)
            .text_sm()
            .child("WARNING: turning Defender or a firewall profile off leaves this PC unprotected. Every toggle here is ADMIN policy, reversible with undo, and Tamper Protection is never bypassed.")
            .into_any_element());
        match &self.security {
            None => out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Reading Defender + Firewall status...")
                    .into_any_element(),
            ),
            Some(snap) => {
                let d = &snap.defender;
                let yn = |v: Option<bool>| match v {
                    Some(true) => "On",
                    Some(false) => "Off",
                    None => "Unknown",
                };
                out.push(self.simple_card(
                    p,
                    L::Shield,
                    "Defender antivirus",
                    &format!(
                            "Antivirus: {} - Real-time protection: {} - Tamper Protection: {}{}",
                            yn(d.antivirus_enabled),
                            yn(d.realtime_enabled),
                            yn(d.tamper_protected),
                            d.signature_updated
                                .as_ref()
                                .map(|s| format!(" - Signatures: {s}"))
                                .unwrap_or_default()
                        ),
                    badge(p, yn(d.realtime_enabled)),
                ));
                if let Some(note) = &d.note {
                    out.push(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(note.clone())
                            .into_any_element(),
                    );
                }
                for profile in &snap.firewall {
                    out.push(self.simple_card(
                        p,
                        L::Shield,
                        &format!("Firewall - {} profile", profile.name),
                        "Live profile state from Windows.",
                        badge(p, if profile.enabled { "On" } else { "Off" }),
                    ));
                }
            }
        }
        out.push(
            div()
                .pt_3()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Toggles (ADMIN, reversible)")
                .into_any_element(),
        );
        let ids = [
            "admin.defender_realtime",
            "admin.defender_behavior",
            "admin.defender_cloud",
            "admin.firewall_domain",
            "admin.firewall_private",
            "admin.firewall_public",
            "security.firewall_notifications",
            "security.smart_screen_apps",
        ];
        let settings: Vec<Setting> = ids
            .iter()
            .filter_map(|id| self.engine.catalog.get(id).cloned())
            .collect();
        out.extend(self.cards_for(p, settings, cx));
        out
    }

    fn clipboard_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        use rusty_settings::clipboard_history as clip;
        let mut out: Vec<AnyElement> = Vec::new();
        let enabled = self.settings.clipboard_history;
        let retention = self.settings.clipboard_retention_days;
        out.push(self.simple_card(
            p,
            L::Clipboard,
            "Clipboard history",
            "Text + screenshots (Win+Shift+S) saved on this PC while Rusty Settings is open. Off by default because clipboard content is private; passwords you copy would be saved too.",
            switch("clipboard-history", p, enabled, {
                let entity = cx.entity().clone();
                move |window, cx| {
                    entity.update(cx, |this, cx| {
                        this.settings.clipboard_history = !enabled;
                        clip::set_watching(
                            this.settings.clipboard_history,
                            this.settings.clipboard_retention_days,
                            this.state_dir.clone(),
                        );
                        this.save_settings(window);
                        cx.notify();
                    })
                }
            }),
        ));
        out.push(
            div()
                .text_sm()
                .child("Auto-clean after (pinned never auto-clean)")
                .into_any_element(),
        );
        let mut chips = h_flex().gap_2().items_center();
        for days in clip::RETENTION_OPTIONS {
            let days = *days;
            chips = chips.child(
                div()
                    .id(("clip-retention", days as usize))
                    .px_3()
                    .py_1()
                    .rounded(theme::RADIUS_SM)
                    .border_1()
                    .border_color(if retention == days {
                        p.accent
                    } else {
                        p.border
                    })
                    .bg(p.hover)
                    .text_sm()
                    .hover(|s| s.bg(p.pressed))
                    .child(format!("{days} day{}", if days == 1 { "" } else { "s" }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.settings.clipboard_retention_days = days;
                        clip::set_watching(
                            this.settings.clipboard_history,
                            days,
                            this.state_dir.clone(),
                        );
                        // Apply the new retention right away.
                        let path = clip::store_path(&this.state_dir);
                        let mut store = clip::ClipboardStore::load(&path);
                        let removed = store.prune(days, rusty_settings::history::now_unix() as i64);
                        for file in &removed {
                            if !file.contains(['\\', '/']) {
                                let _ = std::fs::remove_file(
                                    clip::images_dir(&this.state_dir).join(file),
                                );
                            }
                        }
                        let _ = store.save(&path);
                        this.save_settings(window);
                        cx.notify();
                    })),
            );
        }
        out.push(chips.into_any_element());
        if let Some(input) = self.clipboard_search_input.clone() {
            out.push(Input::new(&input).into_any_element());
        }
        let store = clip::ClipboardStore::load(&clip::store_path(&self.state_dir));
        let entries: Vec<clip::ClipEntry> = store
            .search(&self.clipboard_query)
            .into_iter()
            .cloned()
            .collect();
        out.push(
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(format!(
                            "{} entr{} saved",
                            entries.len(),
                            if entries.len() == 1 { "y" } else { "ies" }
                        )),
                )
                .child(
                    div()
                        .id("clip-clear")
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .border_1()
                        .border_color(p.border)
                        .text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Clear unpinned")
                        .on_click(cx.listener(|this, _, _, cx| {
                            let path = clip::store_path(&this.state_dir);
                            let mut store = clip::ClipboardStore::load(&path);
                            let removed = store.clear_unpinned();
                            for file in &removed {
                                if !file.contains(['\\', '/']) {
                                    let _ = std::fs::remove_file(
                                        clip::images_dir(&this.state_dir).join(file),
                                    );
                                }
                            }
                            let _ = store.save(&path);
                            this.status = "Clipboard history cleared (pinned kept)".into();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        if entries.is_empty() {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(if enabled {
                        "Nothing yet - copy some text or take a screenshot (Win+Shift+S)."
                    } else {
                        "Turn Clipboard history on, then copy text or take a screenshot."
                    })
                    .into_any_element(),
            );
        }
        for (i, entry) in entries.iter().take(50).enumerate() {
            let preview = match (&entry.kind, &entry.text, &entry.image_file) {
                (clip::ClipKind::Image, _, Some(file)) => {
                    format!("Screenshot image - {file} (saved in clipboard-images)")
                }
                (_, Some(text), _) => {
                    let one_line = text.replace('\n', " ");
                    if one_line.chars().count() > 120 {
                        format!("{}...", one_line.chars().take(120).collect::<String>())
                    } else {
                        one_line
                    }
                }
                _ => String::new(),
            };
            let id = entry.id;
            let text = entry.text.clone();
            out.push(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .gap_3()
                    .items_center()
                    .flex_wrap()
                    .rounded(theme::RADIUS)
                    .bg(p.hover)
                    .border_1()
                    .border_color(if entry.pinned { p.accent } else { p.border })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(220.))
                            .gap_0p5()
                            .child(div().text_sm().child(preview))
                            .child(div().text_xs().text_color(p.text_secondary).child(
                                if entry.pinned {
                                    "Pinned - never auto-cleaned"
                                } else {
                                    "Auto-cleans by retention"
                                },
                            )),
                    )
                    .when(text.is_some(), |row| {
                        row.child(
                            div()
                                .id(("clip-copy", i))
                                .px_3()
                                .py_1()
                                .rounded(theme::RADIUS_SM)
                                .border_1()
                                .border_color(p.border)
                                .text_sm()
                                .hover(|s| s.bg(p.pressed))
                                .child("Copy")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(text) = &text {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            text.clone(),
                                        ));
                                        this.status = "Copied from history".into();
                                    }
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        div()
                            .id(("clip-pin", i))
                            .px_3()
                            .py_1()
                            .rounded(theme::RADIUS_SM)
                            .border_1()
                            .border_color(p.border)
                            .text_sm()
                            .hover(|s| s.bg(p.pressed))
                            .child(if entry.pinned { "Unpin" } else { "Pin" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let path = clip::store_path(&this.state_dir);
                                let mut store = clip::ClipboardStore::load(&path);
                                store.toggle_pin(id);
                                let _ = store.save(&path);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id(("clip-delete", i))
                            .px_3()
                            .py_1()
                            .rounded(theme::RADIUS_SM)
                            .border_1()
                            .border_color(p.border)
                            .text_sm()
                            .hover(|s| s.bg(p.pressed))
                            .child("Delete")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let path = clip::store_path(&this.state_dir);
                                let mut store = clip::ClipboardStore::load(&path);
                                if let Some(file) = store.delete(id) {
                                    if !file.contains(['\\', '/']) {
                                        let _ = std::fs::remove_file(
                                            clip::images_dir(&this.state_dir).join(file),
                                        );
                                    }
                                }
                                let _ = store.save(&path);
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        out
    }

    fn startup_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.startup_entries.is_none() {
            self.startup_entries = Some(
                if std::env::var("RS_V4_NATIVE_MOCK").as_deref() == Ok("1") {
                    rusty_settings::startup::mock_list()
                } else {
                    rusty_settings::startup::list()
                },
            );
        }
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(
            h_flex()
                .gap_3()
                .items_center()
                .child(div().flex_1().min_w_0().text_sm().text_color(p.text_secondary)
                    .child("Programs that start at sign-in. Disable uses the same StartupApproved state as Task Manager - the entry stays, so re-enabling is exact. HKLM rows are ADMIN."))
                .child(
                    div()
                        .id("startup-refresh")
                        .px_3().py_1().rounded(theme::RADIUS_SM)
                        .border_1().border_color(p.border).bg(p.hover).text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.startup_entries = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        let entries = self.startup_entries.clone().unwrap_or_default();
        if entries.is_empty() {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("No startup programs found (or not Windows).")
                    .into_any_element(),
            );
        }
        for (i, entry) in entries.iter().enumerate() {
            let entry_clone = entry.clone();
            let enabled = entry.enabled;
            let control: AnyElement = if entry.admin() {
                badge(p, "ADMIN")
            } else {
                switch(("startup", i), p, enabled, {
                    let entity = cx.entity().clone();
                    move |_, cx| {
                        let entry = entry_clone.clone();
                        entity.update(cx, |this, cx| {
                            this.status =
                                match rusty_settings::startup::set_enabled(&entry, !enabled) {
                                    Ok(m) => m,
                                    Err(e) => format!("Failed: {e}"),
                                };
                            this.startup_entries = None;
                            cx.notify();
                        });
                    }
                })
            };
            out.push(self.simple_card(
                p,
                L::RefreshCw,
                &format!("{} ({})", entry.name, entry.source),
                &entry.command,
                control,
            ));
        }
        out
    }

    fn battery_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.battery_health.is_none() {
            self.battery_health = Some(
                if std::env::var("RS_V4_NATIVE_MOCK").as_deref() == Ok("1") {
                    rusty_settings::battery::mock_snapshot()
                } else {
                    rusty_settings::battery::snapshot()
                },
            );
        }
        let health = self.battery_health.clone().unwrap_or_default();
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(
            h_flex()
                .gap_3()
                .items_center()
                .child(div().flex_1().min_w_0().text_sm().text_color(p.text_secondary)
                    .child("Battery charge + health (full-charge vs design capacity). Read-only, nothing is changed."))
                .child(
                    div()
                        .id("battery-refresh")
                        .px_3().py_1().rounded(theme::RADIUS_SM)
                        .border_1().border_color(p.border).bg(p.hover).text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("Refresh")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.battery_health = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        if let Some(percent) = health.percent {
            out.push(self.simple_card(
                p,
                L::Zap,
                "Charge",
                match health.charging {
                    Some(true) => "Charging / on AC power",
                    Some(false) => "On battery",
                    None => "Charging state unknown",
                },
                badge(p, &format!("{percent}%")),
            ));
        }
        if let Some(health_percent) = health.health_percent {
            out.push(self.simple_card(
                p,
                L::Shield,
                "Battery health",
                &format!(
                    "Full charge {} mWh of {} mWh design{}",
                    health.full_mwh.unwrap_or(0),
                    health.design_mwh.unwrap_or(0),
                    health
                        .cycle_count
                        .map(|c| format!(" - {c} cycles"))
                        .unwrap_or_default()
                ),
                badge(p, &format!("{health_percent}%")),
            ));
        }
        if let Some(note) = &health.note {
            out.push(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(note.clone())
                    .into_any_element(),
            );
        }
        out
    }

    fn addons_page(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(div().text_sm().text_color(p.text_secondary)
            .child("Add-ons extend Rusty Settings (architecture: docs/ADDONS.md). The first two are coming soon: their toggles only save your preference today - nothing runs, nothing is faked.")
            .into_any_element());
        for addon in rusty_settings::addons::ADDONS {
            let enabled =
                rusty_settings::addons::is_enabled(&self.settings.enabled_addons, addon.id);
            let id = addon.id;
            out.push(self.simple_card(
                p,
                L::Package,
                &format!("{} - coming soon", addon.title),
                &format!(
                    "{} Permissions it will ask for: {}.",
                    addon.description,
                    addon.permissions.join(", ")
                ),
                switch(SharedString::from(format!("addon-{id}")), p, enabled, {
                    let entity = cx.entity().clone();
                    move |window, cx| {
                        entity.update(cx, |this, cx| {
                            this.status = match rusty_settings::addons::set_enabled(
                                &mut this.settings.enabled_addons,
                                id,
                                !enabled,
                            ) {
                                Ok(m) => m,
                                Err(e) => format!("Failed: {e}"),
                            };
                            this.save_settings(window);
                            cx.notify();
                        })
                    }
                }),
            ));
        }
        out.push(
            div()
                .text_xs()
                .text_color(p.text_tertiary)
                .child(
                    "Want a different add-on? Request a setting page - request it, we will add it.",
                )
                .into_any_element(),
        );
        out
    }

    fn page_body(&mut self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        if !self.query.trim().is_empty() {
            let results: Vec<Setting> =
                rusty_settings::search::search(&self.engine.catalog, &self.query)
                    .into_iter()
                    .cloned()
                    .collect();
            let (links, tweaks): (Vec<Setting>, Vec<Setting>) = results
                .into_iter()
                .partition(|s| s.kind == SettingKind::Link);
            let shown: std::collections::HashSet<String> = tweaks
                .iter()
                .chain(links.iter())
                .map(|s| s.id.clone())
                .collect();
            out.push(
                div()
                    .pb_1()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(format!(
                        "{} native setting(s), {} remaining Windows link(s) for \"{}\" - Enter stays in Rusty Settings",
                        tweaks.len(),
                        links.len(),
                        self.query
                    ))
                    .into_any_element(),
            );
            if let Some(page) = rusty_settings::native::query_native_page(&self.query) {
                let page_owned = page.to_string();
                out.push(
                    h_flex()
                        .id("search-native-page")
                        .w_full()
                        .px_4()
                        .py_3()
                        .gap_4()
                        .items_center()
                        .rounded(theme::RADIUS)
                        .bg(p.hover)
                        .border_1()
                        .border_color(p.accent)
                        .hover(|s| s.bg(p.pressed))
                        .child(Icon::new(L::Wifi).size(px(18.)).text_color(p.accent))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(div().text_sm().child(format!("{page} - native")))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child("Changed inside Rusty Settings, no redirect"),
                                ),
                        )
                        .child(badge(p, "OPEN"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_page(&page_owned, window, cx);
                        }))
                        .into_any_element(),
                );
            }
            if rusty_settings::audio::query_matches_audio(&self.query) {
                out.push(
                    h_flex()
                        .id("search-audio-page")
                        .w_full().px_4().py_3().gap_4().items_center()
                        .rounded(theme::RADIUS).bg(p.hover).border_1().border_color(p.accent)
                        .hover(|s| s.bg(p.pressed))
                        .child(Icon::new(L::Volume2).size(px(18.)).text_color(p.accent))
                        .child(
                            v_flex().flex_1().min_w_0().gap_0p5()
                                .child(div().text_sm().child("Per-app audio output"))
                                .child(div().text_xs().text_color(p.text_secondary)
                                    .child("Send Discord (or any app) to headphones - shows where each app plays now")),
                        )
                        .child(badge(p, "OPEN"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_page("Per-app audio", window, cx);
                        }))
                        .into_any_element(),
                );
            }
            if !tweaks.is_empty() {
                out.push(
                    div()
                        .pt_2()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Rusty Settings tweaks")
                        .into_any_element(),
                );
                out.extend(self.cards_for(p, tweaks, cx));
            }
            if !links.is_empty() {
                out.push(
                    div()
                        .pt_3()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Remaining Windows links (not yet native)")
                        .into_any_element(),
                );
                out.extend(self.cards_for(p, links, cx));
            }
            // Related suggestions: synonyms/typos already matched above;
            // when results are thin, show the closest settings too so
            // search never dead-ends, plus the request option.
            if shown.len() < 8 {
                let related: Vec<Setting> =
                    rusty_settings::search::related(&self.engine.catalog, &self.query, 12)
                        .into_iter()
                        .filter(|s| !shown.contains(&s.id))
                        .take(6)
                        .cloned()
                        .collect();
                if !related.is_empty() {
                    out.push(
                        div()
                            .pt_3()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Related - you might mean")
                            .into_any_element(),
                    );
                    out.extend(self.cards_for(p, related, cx));
                }
            }
            if shown.is_empty() {
                out.push(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(
                            "No exact matches. Try fewer words, e.g. \"close lid\", \"dark\", \"wifi\" - or request it below.",
                        )
                        .into_any_element(),
                );
            }
            if shown.len() < 8 {
                out.push(
                    h_flex()
                        .id("search-request")
                        .w_full()
                        .px_4()
                        .py_3()
                        .gap_4()
                        .items_center()
                        .rounded(theme::RADIUS)
                        .bg(p.hover)
                        .border_1()
                        .border_color(p.accent)
                        .hover(|s| s.bg(p.pressed))
                        .child(Icon::new(L::Sparkles).size(px(18.)).text_color(p.accent))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(div().text_sm().child("Request this setting"))
                                .child(div().text_xs().text_color(p.text_secondary)
                                    .child("Not here yet? Describe it - request a setting, we will add it.")),
                        )
                        .child(badge(p, "REQUEST"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            let query = this.query.clone();
                            this.open_page("Request a setting", window, cx);
                            if let Some(input) = this.request_input.clone() {
                                input.update(cx, |input, cx| {
                                    input.set_value(query, window, cx)
                                });
                            }
                        }))
                        .into_any_element(),
                );
            }
            return out;
        }
        match self.page.as_str() {
            "Home" => {
                out.push(div().text_sm().text_color(p.text_secondary)
                    .child("Quick setup - most-needed settings, one click. Star any setting to pin it in Favourites.")
                    .into_any_element());
                let quick: Vec<Setting> = HOME_IDS
                    .iter()
                    .filter_map(|id| self.engine.catalog.get(id).cloned())
                    .collect();
                let quick = if quick.is_empty() {
                    self.engine
                        .catalog
                        .settings
                        .iter()
                        .filter(|s| s.kind == SettingKind::Toggle && !s.admin)
                        .take(6)
                        .cloned()
                        .collect()
                } else {
                    quick
                };
                out.extend(self.cards_for(p, quick, cx));
                out.push(
                    div()
                        .pt_3()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Quick access")
                        .into_any_element(),
                );
                for (name, icon) in PAGES.iter().skip(1) {
                    let name = name.to_string();
                    out.push(
                        h_flex()
                            .id(SharedString::from(format!("qa-{name}")))
                            .h(px(44.))
                            .px_4()
                            .gap_3()
                            .items_center()
                            .rounded(theme::RADIUS)
                            .bg(p.hover)
                            .border_1()
                            .border_color(p.border)
                            .hover(|s| s.bg(p.pressed))
                            .child(Icon::new(*icon).size(px(16.)).text_color(p.accent))
                            .child(div().text_sm().child(name.clone()))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_page(&name, window, cx);
                            }))
                            .into_any_element(),
                    );
                }
            }
            "Favourites" => {
                let favs: Vec<Setting> = self
                    .favourites
                    .ids
                    .iter()
                    .filter_map(|id| self.engine.catalog.get(id).cloned())
                    .collect();
                if favs.is_empty() {
                    out.push(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(
                                "No favourites yet - tap the star on any setting to pin it here.",
                            )
                            .into_any_element(),
                    );
                }
                out.extend(self.cards_for(p, favs, cx));
            }
            "Presets" => {
                for (i, preset) in self.engine.catalog.presets.clone().iter().enumerate() {
                    let pid = preset.id.clone();
                    let previewing = self
                        .preset_preview
                        .as_ref()
                        .map(|(id, _)| id == &pid)
                        .unwrap_or(false);
                    let mut card = v_flex()
                        .w_full()
                        .rounded(theme::RADIUS)
                        .bg(p.hover)
                        .border_1()
                        .border_color(p.border)
                        .px_4()
                        .py_3()
                        .gap_2()
                        .child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .child(div().text_sm().child(preset.title.clone()))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(p.text_secondary)
                                                .child(preset.description.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(("preset-preview", i))
                                        .px_3()
                                        .py_1()
                                        .rounded(theme::RADIUS_SM)
                                        .border_1()
                                        .border_color(p.border)
                                        .text_sm()
                                        .hover(|s| s.bg(p.pressed))
                                        .child("Preview")
                                        .on_click(cx.listener({
                                            let pid = pid.clone();
                                            move |this, _, _, cx| {
                                                if let Some(pr) =
                                                    this.engine.catalog.preset(&pid).cloned()
                                                {
                                                    let lines = this
                                                        .engine
                                                        .preset_preview(&pr)
                                                        .unwrap_or_else(|e| vec![e]);
                                                    this.preset_preview =
                                                        Some((pid.clone(), lines));
                                                }
                                                cx.notify();
                                            }
                                        })),
                                )
                                .child(
                                    div()
                                        .id(("preset-apply", i))
                                        .px_3()
                                        .py_1()
                                        .rounded(theme::RADIUS_SM)
                                        .bg(p.accent)
                                        .text_color(p.accent_text)
                                        .text_sm()
                                        .child("Apply")
                                        .on_click(cx.listener({
                                            let pid = pid.clone();
                                            move |this, _, _, cx| {
                                                this.status =
                                                    match this.engine.apply_preset(&pid, false) {
                                                        Ok((out, skipped)) => {
                                                            let ids: Vec<String> = this
                                                                .engine
                                                                .catalog
                                                                .preset(&pid)
                                                                .map(|pr| {
                                                                    pr.actions
                                                                        .iter()
                                                                        .map(|a| a.setting.clone())
                                                                        .collect()
                                                                })
                                                                .unwrap_or_default();
                                                            notify_if_theme(
                                                                ids.iter().map(|i| i.as_str()),
                                                            );
                                                            let skipped = if skipped.is_empty() {
                                                                String::new()
                                                            } else {
                                                                format!(
                                                                    " {} step(s) skipped: {}.",
                                                                    skipped.len(),
                                                                    skipped.join(", ")
                                                                )
                                                            };
                                                            format!(
                                                                "{} - single undo available.{}",
                                                                out.description, skipped
                                                            )
                                                        }
                                                        Err(e) => format!("Failed: {e}"),
                                                    };
                                                this.preset_preview = None;
                                                cx.notify();
                                            }
                                        })),
                                ),
                        );
                    if previewing {
                        if let Some((_, lines)) = &self.preset_preview {
                            for line in lines {
                                card = card.child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(line.clone()),
                                );
                            }
                        }
                    }
                    out.push(card.into_any_element());
                }
            }
            "Per-app audio" => {
                self.ensure_audio(cx);
                out.extend(self.audio_page(p, cx));
            }
            "Force stop" => {
                out.extend(self.force_page(p, cx));
            }
            "Antivirus & firewall" => {
                out.extend(self.security_page(p, cx));
            }
            "Request a setting" => {
                out.extend(self.request_page(p, cx));
            }
            "Clipboard" => {
                out.extend(self.clipboard_page(p, cx));
            }
            "Startup" => {
                out.extend(self.startup_page(p, cx));
            }
            "Battery health" => {
                out.extend(self.battery_page(p, cx));
            }
            "Add-ons" => {
                out.extend(self.addons_page(p, cx));
            }
            "Wi-Fi" | "Bluetooth" | "Display & sound" => {
                self.ensure_native(cx);
                out.extend(self.native_page(p, cx));
            }
            "History" => {
                out.push(
                    div()
                        .id("undo-last")
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .bg(p.accent)
                        .text_color(p.accent_text)
                        .text_sm()
                        .child("Undo last change")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.status = match this.engine.undo_last() {
                                Ok(out) => this.after_undo(out),
                                Err(e) => e.to_string(),
                            };
                            cx.notify();
                        }))
                        .into_any_element(),
                );
                for batch in self.engine.history.batches.iter().rev().take(30) {
                    let title = batch
                        .changes
                        .first()
                        .and_then(|c| c.label.clone())
                        .unwrap_or_else(|| batch.description.clone());
                    let more_labels: Vec<String> = batch
                        .changes
                        .iter()
                        .skip(1)
                        .filter_map(|c| c.label.clone())
                        .collect();
                    out.push(
                        h_flex()
                            .w_full()
                            .px_4()
                            .py_3()
                            .gap_3()
                            .items_center()
                            .rounded(theme::RADIUS)
                            .bg(p.hover)
                            .border_1()
                            .border_color(p.border)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().text_sm().child(title))
                                    .child(div().text_xs().text_color(p.text_secondary).child(
                                        format!(
                                            "{} change(s){}{}",
                                            batch.changes.len(),
                                            if batch.undone { " · undone" } else { "" },
                                            if more_labels.is_empty() {
                                                String::new()
                                            } else {
                                                format!(" · {}", more_labels.join(" · "))
                                            }
                                        ),
                                    )),
                            )
                            .when(!batch.undone, |d| {
                                let bid = batch.id;
                                d.child(
                                    div()
                                        .id(("undo-batch", bid as usize))
                                        .px_3()
                                        .py_1()
                                        .rounded(theme::RADIUS_SM)
                                        .border_1()
                                        .border_color(p.border)
                                        .text_sm()
                                        .hover(|s| s.bg(p.pressed))
                                        .child("Undo")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.status = match this.engine.undo_batch(bid) {
                                                Ok(out) => this.after_undo(out),
                                                Err(e) => format!("Failed: {e}"),
                                            };
                                            cx.notify();
                                        })),
                                )
                            })
                            .into_any_element(),
                    );
                }
                if self.engine.history.batches.is_empty() {
                    out.push(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("No changes yet.")
                            .into_any_element(),
                    );
                }
            }
            "Appearance" => {
                let s = self.settings.clone();
                // Theme
                let theme_label = s.theme.label().to_string();
                let entity = cx.entity().clone();
                let theme_box = select_box::select_box("theme", p, theme_label, move |_| {
                    [
                        ThemeMode::Dark,
                        ThemeMode::Light,
                        ThemeMode::Black,
                        ThemeMode::System,
                    ]
                    .iter()
                    .map(|m| {
                        let (m, entity) = (*m, entity.clone());
                        select_box::Choice::new(m.label(), false, move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.theme = m;
                                this.save_settings(window);
                                sync_field_theme(window, cx);
                                cx.notify();
                            });
                        })
                    })
                    .collect()
                });
                out.push(self.simple_card(
                    p,
                    L::Palette,
                    "Theme",
                    "Dark is default. Black is pure OLED.",
                    theme_box,
                ));
                // Material
                let mat_label = match s.material.as_str() {
                    "solid" => "Solid",
                    "mica" => "Mica",
                    "acrylic" => "Acrylic",
                    _ => "HyperGlass",
                }
                .to_string();
                let entity = cx.entity().clone();
                let mat_box = select_box::select_box("material", p, mat_label, move |_| {
                    [
                        ("glass", "HyperGlass"),
                        ("mica", "Mica"),
                        ("acrylic", "Acrylic"),
                        ("solid", "Solid"),
                    ]
                    .iter()
                    .map(|(id, label)| {
                        let (id, entity) = (id.to_string(), entity.clone());
                        select_box::Choice::new(*label, false, move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.material = id.clone();
                                this.settings.hyperglass = id == "glass";
                                this.save_settings(window);
                                cx.notify();
                            });
                        })
                    })
                    .collect()
                });
                out.push(self.simple_card(
                    p,
                    L::Layers,
                    "Background material",
                    "HyperGlass/Acrylic blur behind window. Solid = fully opaque.",
                    mat_box,
                ));
                // Opacity slider
                let opacity_slider = self.slider(
                    p,
                    "opacity",
                    (s.opacity() - 0.4) / 0.6,
                    format!("{}%", (s.opacity() * 100.0) as i32),
                    |this, f, window, _| {
                        this.settings.hyperglass_opacity = 0.4 + f * 0.6;
                        this.save_settings(window);
                    },
                    cx,
                );
                out.push(self.simple_card(
                    p,
                    L::Eye,
                    "Surface opacity",
                    "Higher = more readable, less wallpaper bleed.",
                    opacity_slider,
                ));
                // Blur slider (veil strength proxy; DWM blur fixed)
                let blur_slider = self.slider(
                    p,
                    "blur",
                    s.blur() / 40.0,
                    format!("{}", s.blur() as i32),
                    |this, f, window, _| {
                        this.settings.hyperglass_blur = f * 40.0;
                        this.save_settings(window);
                    },
                    cx,
                );
                out.push(self.simple_card(
                    p,
                    L::Droplet,
                    "Blur intensity",
                    "Frosted strength preference (saved; DWM blur amount is system-fixed).",
                    blur_slider,
                ));
                // Accent: the system's, or one of the swatches
                let mut swatches = h_flex().gap_2().items_center().child(
                    div()
                        .id("accent-system")
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .border_1()
                        .border_color(if s.system_accent { p.text } else { p.border })
                        .text_sm()
                        .hover(|s| s.bg(p.pressed))
                        .child("System")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.settings.system_accent = true;
                            this.save_settings(window);
                            cx.notify();
                        })),
                );
                for (i, hex) in [
                    "#E8683A", "#60CDFF", "#4CC2FF", "#8764B8", "#E81123", "#107C10",
                ]
                .iter()
                .enumerate()
                {
                    let hex = hex.to_string();
                    let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
                    let chosen = !s.system_accent && s.accent == hex;
                    swatches = swatches.child(
                        div()
                            .id(("accent", i))
                            .size(px(24.))
                            .rounded_full()
                            .bg(rgb_color(rgb))
                            .border_1()
                            .border_color(p.border)
                            .when(chosen, |d| d.border_2().border_color(p.text))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.settings.accent = hex.clone();
                                this.settings.system_accent = false;
                                this.save_settings(window);
                                cx.notify();
                            })),
                    );
                }
                out.push(self.simple_card(
                    p,
                    L::Paintbrush,
                    "Accent colour",
                    "Colour of switches, buttons and highlights. System follows the desktop.",
                    swatches.into_any_element(),
                ));
                // Density + animations
                let compact = s.compact;
                out.push(self.simple_card(
                    p,
                    L::Rows3,
                    "Compact density",
                    "Shorter setting rows.",
                    switch("density", p, compact, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.compact = !compact;
                                this.save_settings(window);
                                cx.notify();
                            })
                        }
                    }),
                ));
                // Auto Dark Mode schedule (Mac/Linux have it, Windows does not)
                let auto_dark = s.auto_dark;
                let (dark_from, light_from) = (s.auto_dark_from, s.auto_light_from);
                out.push(self.simple_card(
                    p,
                    L::Palette,
                    "Auto Dark Mode schedule",
                    &format!(
                        "Dark from {:02}:{:02}, light from {:02}:{:02}, while Rusty Settings is open.",
                        dark_from / 60, dark_from % 60, light_from / 60, light_from % 60
                    ),
                    switch("auto-dark", p, auto_dark, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.auto_dark = !auto_dark;
                                rusty_settings::extras::set_auto_dark(
                                    this.settings.auto_dark,
                                    this.settings.auto_dark_from,
                                    this.settings.auto_light_from,
                                );
                                this.save_settings(window);
                                cx.notify();
                            })
                        }
                    }),
                ));
                for (label, dark_h, light_h) in [
                    ("Sunset 18:00 - 06:00", 18u16, 6u16),
                    ("Evening 19:00 - 07:00", 19, 7),
                    ("Night 20:00 - 08:00", 20, 8),
                ] {
                    let chosen = dark_from == dark_h * 60 && light_from == light_h * 60;
                    out.push(
                        div()
                            .id(SharedString::from(format!("auto-dark-{dark_h}")))
                            .px_4()
                            .py_2()
                            .rounded(theme::RADIUS_SM)
                            .border_1()
                            .border_color(if chosen { p.accent } else { p.border })
                            .bg(p.hover)
                            .text_sm()
                            .hover(|s| s.bg(p.pressed))
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.settings.auto_dark_from = dark_h * 60;
                                this.settings.auto_light_from = light_h * 60;
                                if this.settings.auto_dark {
                                    rusty_settings::extras::set_auto_dark(
                                        true,
                                        dark_h * 60,
                                        light_h * 60,
                                    );
                                }
                                this.save_settings(window);
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                let hot_corners = s.hot_corners;
                out.push(self.simple_card(
                    p,
                    L::LayoutGrid,
                    "Hot Corners",
                    "macOS-style: top-left Task View, top-right notifications, bottom-left Start, bottom-right desktop. While Rusty Settings is open.",
                    switch("hot-corners", p, hot_corners, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.hot_corners = !hot_corners;
                                rusty_settings::extras::set_hot_corners(this.settings.hot_corners);
                                this.save_settings(window);
                                cx.notify();
                            })
                        }
                    }),
                ));
                let anim = s.animations;
                out.push(self.simple_card(
                    p,
                    L::Sparkles,
                    "Animations",
                    "Switch/pulse motion.",
                    switch("animations", p, anim, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.animations = !anim;
                                this.save_settings(window);
                                cx.notify();
                            })
                        }
                    }),
                ));
            }
            "About" => {
                out.push(self.simple_card(
                    p,
                    L::Settings,
                    concat!("Rusty Settings ", env!("CARGO_PKG_VERSION")),
                    ABOUT_DESC,
                    badge(p, concat!("v", env!("CARGO_PKG_VERSION"))),
                ));
                out.push(self.simple_card(p, L::Shield, "Safety model", "Snapshot, write, read-back verify, history, exact undo (absent values deleted again). ADMIN settings stay disabled until the elevated helper.", badge(p, "MIT")));
                out.push(self.simple_card(p, L::Palette, "Exact UI", "Settings UI/window code adapted from RustyFiles (MIT, (c) 2026 Özer Güzel) - see THIRD_PARTY_NOTICES.md. Logo and catalog are ours.", badge(p, "RustyFiles UI")));
                out.push(self.simple_card(p, L::Keyboard, "Keyboard", "Ctrl+K focuses search. Esc clears it. Enter opens the matching Windows Settings page or jumps to the top tweak.", badge(p, "Ctrl+K")));
                let check = self.settings.check_updates;
                out.push(self.simple_card(
                    p,
                    L::RefreshCw,
                    "Check for updates",
                    "Asks GitHub for a newer version each time the app starts.",
                    switch("check-updates", p, check, {
                        let entity = cx.entity().clone();
                        move |window, cx| {
                            entity.update(cx, |this, cx| {
                                this.settings.check_updates = !check;
                                this.save_settings(window);
                                cx.notify();
                            })
                        }
                    }),
                ));
            }
            page => {
                let category = page.strip_prefix("cat:").unwrap_or(page);
                let settings: Vec<Setting> = self
                    .engine
                    .catalog
                    .settings
                    .iter()
                    .filter(|s| s.category == category)
                    .cloned()
                    .collect();
                out.extend(self.cards_for(p, settings, cx));
            }
        }
        out
    }

    fn simple_card(
        &self,
        p: &Palette,
        icon: L,
        title: &str,
        desc: &str,
        control: AnyElement,
    ) -> AnyElement {
        h_flex()
            .w_full()
            .min_h(px(64.))
            .px_4()
            .py_3()
            .gap_4()
            .items_center()
            .flex_wrap()
            .rounded(theme::RADIUS)
            .bg(p.hover)
            .border_1()
            .border_color(p.border)
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(220.))
                    .gap_4()
                    .items_center()
                    .child(
                        Icon::new(icon)
                            .size(px(18.))
                            .flex_shrink_0()
                            .text_color(p.text),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_sm().child(title.to_string()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child(desc.to_string()),
                            ),
                    ),
            )
            .child(h_flex().flex_shrink_0().ml_auto().child(control))
            .into_any_element()
    }
}

fn rgb_color(rgb: u32) -> Hsla {
    gpui_kit::rgb(rgb).into()
}

impl Render for V4App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Auto-update: every app open, background thread, fail-silent offline.
        if !self.update_checked {
            self.update_checked = true;
            if self.settings.check_updates && self.update.is_none() {
                let skipped = self.settings.skipped_update_version.clone();
                let skip_date = self.settings.update_skip_date.clone();
                let today = rusty_settings::update::today_local();
                cx.spawn(async move |this, cx| {
                    let info = cx
                        .background_spawn(async { rusty_settings::update::fetch_latest() })
                        .await;
                    if let Some(info) = info.filter(|i| {
                        rusty_settings::update::should_show(
                            i,
                            env!("CARGO_PKG_VERSION"),
                            &skipped,
                            &skip_date,
                            &today,
                        )
                    }) {
                        let _ = this.update(cx, |this, cx| {
                            this.update = Some(info);
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
        }
        if self.search_input.is_none() {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search settings"));
            cx.subscribe_in(
                &input,
                window,
                |this: &mut Self, input, ev: &InputEvent, window, cx| match ev {
                    InputEvent::Change => {
                        this.query = input.read(cx).value().to_string();
                        this.scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        // Enter stays inside Rusty Settings: native page
                        // first, else jump to top tweak. Never redirect
                        // to Windows Settings (Anuj directive v4.2).
                        if rusty_settings::audio::query_matches_audio(&this.query) {
                            this.open_page("Per-app audio", window, cx);
                        } else if let Some(page) =
                            rusty_settings::native::query_native_page(&this.query)
                        {
                            this.open_page(page, window, cx);
                        } else {
                            let results =
                                rusty_settings::search::search(&this.engine.catalog, &this.query);
                            if let Some(first) =
                                results.iter().find(|s| s.kind != SettingKind::Link)
                            {
                                let first = (*first).clone();
                                this.open_found(first, window, cx);
                            } else if let Some(first) = results.first() {
                                let first = (*first).clone();
                                this.open_found(first, window, cx);
                                this.status =
                                    "No native control yet for this - shown in Remaining Windows links".into();
                            }
                        }
                        cx.notify();
                    }
                    _ => {}
                },
            )
            .detach();
            // Settings changed in another app show up on return.
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    rusty_settings::backend::Backend::forget(&this.engine.backend);
                    cx.notify();
                }
            })
            .detach();
            self.search_input = Some(input);
        }
        if self.clipboard_search_input.is_none() {
            let input =
                cx.new(|cx| InputState::new(window, cx).placeholder("Search clipboard history"));
            cx.subscribe_in(
                &input,
                window,
                |this: &mut Self, input, ev: &InputEvent, _, cx| {
                    if let InputEvent::Change = ev {
                        this.clipboard_query = input.read(cx).value().to_string();
                        cx.notify();
                    }
                },
            )
            .detach();
            self.clipboard_search_input = Some(input);
        }
        if self.request_input.is_none() {
            self.request_input = Some(cx.new(|cx| {
                TextareaState::new(window, cx).placeholder("Describe the setting you want...")
            }));
        }
        // Someone may use another settings app beside this window. The mouse
        // over an inactive window then shows new values before the click.
        if !window.is_window_active() && self.asked_at.elapsed().as_secs() >= 1 {
            self.asked_at = std::time::Instant::now();
            rusty_settings::backend::Backend::forget(&self.engine.backend);
        }
        let p = palette(window, &self.settings);
        let narrow = f32::from(window.bounds().size.width) < 760.0;
        let titlebar = TitleBar::new()
            .h(theme::titlebar_h())
            .bg(p.titlebar_bg)
            .border_color(transparent_black())
            .child(
                h_flex()
                    .h_full()
                    .min_w_0()
                    .overflow_hidden()
                    .items_end()
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .w(px(TITLEBAR_LEAD))
                            .h_full()
                            .items_end()
                            .child(
                                div()
                                    .id("tab-actions")
                                    .ml(px(-2.))
                                    .mb(px(2.))
                                    .size(px(28.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme::RADIUS_SM)
                                    .text_color(p.text_secondary)
                                    .hover(|s| s.bg(p.hover))
                                    .child(Icon::new(L::PanelLeft).size(px(16.))),
                            ),
                    )
                    .child(
                        h_flex()
                            .h(px(32.))
                            .px_3()
                            .gap_2()
                            .items_center()
                            .rounded_t(theme::RADIUS_SM)
                            .bg(p.tab_active)
                            .text_sm()
                            .text_color(p.text)
                            .child(Icon::new(L::Settings).size(px(14.)).text_color(p.accent))
                            .child("Settings"),
                    ),
            );

        let nav_row = |this: &Self, page: String, name: &str, icon: L, cx: &mut Context<Self>| {
            let on = this.page == page && this.query.is_empty();
            h_flex()
                .id(SharedString::from(format!("nav-{page}")))
                .h(px(36.))
                .px_3()
                .gap_3()
                .items_center()
                .relative()
                .rounded(theme::RADIUS_SM)
                .text_sm()
                .when(on, |d| d.bg(p.selection).child(theme::selection_pill(&p)))
                .when(!on, |d| d.hover(|s| s.bg(p.hover)))
                .child(
                    Icon::new(icon)
                        .size(px(16.))
                        .flex_shrink_0()
                        .text_color(if on { p.accent } else { p.text_secondary }),
                )
                .when(!narrow, |d| {
                    d.child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(name.to_string()),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_page(&page, window, cx);
                }))
        };

        let mut nav = v_flex()
            .id("settings-nav")
            .w(px(if narrow { 60. } else { NAV_W }))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.nav_scroll)
            .px_3()
            .pt_5()
            .gap_0p5()
            .when(!narrow, |d| {
                d.child(
                    div()
                        .px_2()
                        .pb_3()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Settings"),
                )
            })
            .when(!narrow, |d| {
                let input = self.search_input.clone().unwrap();
                d.child(div().mb_2().child(Input::new(&input)))
            });
        let section = |nav: Stateful<Div>, label: &str| {
            if narrow {
                nav
            } else {
                nav.child(
                    div()
                        .px_2()
                        .pt_3()
                        .pb_1()
                        .text_xs()
                        .text_color(p.text_tertiary)
                        .child(label.to_string()),
                )
            }
        };
        let page_icon = |name: &str| {
            PAGES
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, icon)| *icon)
                .unwrap_or(L::Settings)
        };
        // Usage-ranked: used pages first (most recent on top, previous
        // shifts down), unused sink below in default order. Home stays
        // pinned as the anchor.
        let recent = &self.settings.recent_pages;
        nav = section(nav, "RUSTY - CUSTOM");
        nav = nav.child(nav_row(self, "Home".into(), "Home", page_icon("Home"), cx));
        for name in rank_by_recent(&RUSTY_PAGES[1..], recent, |n| n.to_string()) {
            nav = nav.child(nav_row(self, name.to_string(), name, page_icon(name), cx));
        }
        // All Windows categories in one ranked list: the top slice is
        // "most used" (open), the rest sink into the collapsed group.
        // Using a sunk category pulls it back into the top slice.
        let all_cats: Vec<&str> = GROUPS
            .iter()
            .flat_map(|(_, cats, _)| cats.iter().copied())
            .filter(|cat| {
                self.engine
                    .catalog
                    .settings
                    .iter()
                    .any(|s| &s.category == cat)
            })
            .collect();
        let ranked_cats = rank_by_recent(&all_cats, recent, category_page);
        let top_n = GROUPS.first().map_or(0, |(_, cats, _)| cats.len());
        let (top_cats, sunk_cats) = ranked_cats.split_at(top_n.min(ranked_cats.len()));
        let dyn_groups: Vec<(&str, &[&str])> = match (GROUPS.first(), GROUPS.get(1)) {
            (Some((top, _, _)), Some((more, _, _))) => {
                vec![(*top, top_cats), (*more, sunk_cats)]
            }
            (Some((top, _, _)), None) => vec![(*top, top_cats)],
            _ => Vec::new(),
        };
        for (group, cats) in dyn_groups {
            if cats.is_empty() {
                continue;
            }
            let collapsed = self.collapsed.contains(group);
            if !narrow {
                let g = group.to_string();
                nav = nav.child(
                    h_flex()
                        .id(SharedString::from(format!("group-{group}")))
                        .h(px(30.))
                        .px_2()
                        .pt_2()
                        .gap_1()
                        .items_center()
                        .text_xs()
                        .text_color(p.text_tertiary)
                        .child(div().flex_1().child(group.to_uppercase()))
                        .child(
                            Icon::new(if collapsed {
                                L::ChevronRight
                            } else {
                                L::ChevronDown
                            })
                            .size(px(13.)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.collapsed.remove(&g) {
                                this.collapsed.insert(g.clone());
                            }
                            cx.notify();
                        })),
                );
            }
            if !collapsed || narrow {
                for cat in cats {
                    let icon = category_icon(cat);
                    nav = nav.child(nav_row(self, category_page(cat), cat, icon, cx));
                }
            }
        }
        nav = section(nav, "APP");
        for name in rank_by_recent(APP_PAGES, recent, |n| n.to_string()) {
            nav = nav.child(nav_row(self, name.to_string(), name, page_icon(name), cx));
        }

        let title = if self.query.is_empty() {
            let page = self.page.as_str();
            page.strip_prefix("cat:").unwrap_or(page).to_string()
        } else {
            "Search".into()
        };
        let cards = self.page_body(&p, cx);
        let body = h_flex()
            .size_full()
            .relative()
            .child(
                div().relative().h_full().bg(p.sidebar_bg).child(nav).child(
                    gpui_kit::component::scroll::Scrollbar::vertical(&self.nav_scroll)
                        .id("nav-scrollbar")
                        .mode(gpui_kit::component::scroll::ScrollbarMode::Always),
                ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .id("settings-page")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                v_flex()
                                    .relative()
                                    .w_full()
                                    .max_w(px(980.))
                                    .px_6()
                                    .pt_5()
                                    .pb_8()
                                    .gap_2()
                                    .child(
                                        div()
                                            .pb_2()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(title),
                                    )
                                    .children(cards)
                                    .child(
                                        div()
                                            .px_4()
                                            .py_3()
                                            .rounded(theme::RADIUS)
                                            .border_1()
                                            .border_color(p.border)
                                            .bg(if self.status.starts_with("Failed") {
                                                Hsla {
                                                    a: 0.18,
                                                    ..gpui_kit::rgb(0xE81123).into()
                                                }
                                            } else {
                                                p.hover
                                            })
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(self.status.clone()),
                                    ),
                            ),
                    )
                    .child(
                        gpui_kit::component::scroll::Scrollbar::vertical(&self.scroll)
                            .id("settings-scrollbar")
                            .mode(gpui_kit::component::scroll::ScrollbarMode::Always),
                    ),
            );

        if self.focus.is_none() {
            self.focus = Some(cx.focus_handle());
        }
        let focus = self.focus.clone().unwrap();
        v_flex()
            .size_full()
            .track_focus(&focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.control && key == "k" {
                    if let Some(input) = this.search_input.clone() {
                        let handle = input.read(cx).focus_handle(cx);
                        window.focus(&handle, cx);
                    }
                    cx.notify();
                } else if key == "escape" && !this.query.is_empty() {
                    this.clear_search(window, cx);
                }
            }))
            .bg(p.window_bg)
            .text_color(p.text)
            .font_family(ui_font::INAL_SANS)
            .child(titlebar)
            .when_some(self.update.clone(), |d, info| {
                let btn = |label: &'static str, primary: bool| {
                    div()
                        .px_3()
                        .py_1()
                        .rounded(theme::RADIUS_SM)
                        .text_sm()
                        .when(primary, |b| b.bg(p.accent).text_color(gpui_kit::white()))
                        .when(!primary, |b| {
                            b.border_1().border_color(p.border).text_color(p.text)
                        })
                        .child(label)
                };
                d.child(
                    h_flex()
                        .mx_4()
                        .mt_3()
                        .px_4()
                        .py_3()
                        .gap_3()
                        .items_center()
                        .rounded(theme::RADIUS)
                        .border_1()
                        .border_color(p.accent)
                        .bg(p.hover)
                        .child(div().flex_1().min_w_0().text_sm().child(format!(
                            "Rusty Settings v{} available (you have v{}).",
                            info.version,
                            env!("CARGO_PKG_VERSION"),
                        )))
                        .child(btn("Open download page", true).id("update-open").on_click(
                            |_, _, cx| cx.open_url(rusty_settings::update::RELEASES_PAGE),
                        ))
                        .child(
                            btn("Skip for today", false)
                                .id("update-skip-today")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.update_skip_date =
                                        rusty_settings::update::today_local();
                                    let _ = this.settings.save(&this.settings_path);
                                    this.update = None;
                                    cx.notify();
                                })),
                        )
                        .child(btn("Skip this version", false).id("update-skip").on_click(
                            cx.listener(|this, _, _, cx| {
                                if let Some(info) = this.update.take() {
                                    this.settings.skipped_update_version = info.version;
                                    let _ = this.settings.save(&this.settings_path);
                                }
                                cx.notify();
                            }),
                        )),
                )
            })
            .child(div().flex_1().min_h_0().bg(p.content_bg).child(body))
    }
}

fn main() {
    let state_dir = default_state_dir();
    let settings_path = state_dir.join("settings.toml");
    let mut app_settings = AppSettings::load(&settings_path);
    // Dev/screenshot overrides (not persisted).
    match std::env::var("RS_V4_THEME").as_deref() {
        Ok("dark") => app_settings.theme = ThemeMode::Dark,
        Ok("light") => app_settings.theme = ThemeMode::Light,
        Ok("black") => app_settings.theme = ThemeMode::Black,
        _ => {}
    }
    if let Ok(m) = std::env::var("RS_V4_MATERIAL") {
        app_settings.material = m;
    }
    push_shim_state(&app_settings);
    if app_settings.auto_dark {
        rusty_settings::extras::set_auto_dark(
            true,
            app_settings.auto_dark_from,
            app_settings.auto_light_from,
        );
    }
    if app_settings.hot_corners {
        rusty_settings::extras::set_hot_corners(true);
    }
    if app_settings.mic_hotkey {
        let _ = rusty_settings::extras::set_mic_hotkey(true);
    }
    if app_settings.clipboard_history {
        rusty_settings::clipboard_history::set_watching(
            true,
            app_settings.clipboard_retention_days,
            state_dir.clone(),
        );
    }
    // Screenshot/dev overrides: RS_V4_PAGE=Appearance RS_V4_THEME=dark
    let mut start_page = std::env::var("RS_V4_PAGE").unwrap_or_else(|_| "Home".into());
    if !start_page.starts_with("cat:") && !PAGES.iter().any(|(name, _)| *name == start_page) {
        start_page = category_page(&start_page);
    }
    let start_query = std::env::var("RS_V4_QUERY").unwrap_or_default();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            cx.set_global(settings::Settings {
                menu_material: settings::MenuMaterial::Automatic,
            });
            ui_font::register(cx);
            theme::follow_system_accent(cx);
            let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
            let material = material_appearance(&app_settings);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_background: material,
                    titlebar: Some(TitlebarOptions {
                        title: Some("Rusty Settings".into()),
                        ..TitleBar::title_bar_options()
                    }),
                    ..TitleBar::window_options()
                },
                move |window, cx| {
                    sync_field_theme(window, cx);
                    let state_dir = state_dir.clone();
                    let settings_path = settings_path.clone();
                    let app_settings = app_settings.clone();
                    let start_page = start_page.clone();
                    let start_query = start_query.clone();
                    cx.new(move |cx| {
                        cx.observe_window_appearance(window, |_: &mut V4App, window, cx| {
                            sync_field_theme(window, cx)
                        })
                        .detach();
                        let catalog = if std::env::var("RS_V4_CATALOG").as_deref() == Ok("windows")
                        {
                            Catalog::embedded().expect("windows catalog")
                        } else {
                            Catalog::platform().expect("platform catalog")
                        };
                        #[cfg(windows)]
                        let (platform_backend, build) = (
                            rusty_settings::backend::RegistryBackend::default(),
                            rusty_settings::win::windows_build(),
                        );
                        #[cfg(not(windows))]
                        let (platform_backend, build) =
                            (Backend::default(), rusty_settings::DEFAULT_MOCK_BUILD);
                        let backend = if std::env::var("RS_V4_MOCK").as_deref() == Ok("1") {
                            let mut mock = rusty_settings::backend::MockBackend::new();
                            // Sample lid values for screenshots: battery=Sleep, plugged=Do nothing.
                            mock.seed(
                                rusty_settings::power::LID_KEY,
                                "dc",
                                rusty_settings::model::Value::Dword(1),
                            );
                            mock.seed(
                                rusty_settings::power::LID_KEY,
                                "ac",
                                rusty_settings::model::Value::Dword(0),
                            );
                            AnyBackend::Mock(mock)
                        } else {
                            AnyBackend::Platform(platform_backend)
                        };
                        let mut engine =
                            Engine::new(catalog, backend, state_dir.join("history.json"), build)
                                .expect("engine");
                        let status = engine.notice.take().unwrap_or_else(|| {
                            "Every change is snapshot, verified and undoable. Ctrl+K to search."
                                .into()
                        });
                        let favourites_path = state_dir.join("favourites.json");
                        V4App {
                            engine,
                            asked_at: std::time::Instant::now(),
                            settings: app_settings,
                            settings_path,
                            favourites: Favourites::load(&favourites_path),
                            favourites_path,
                            page: start_page,
                            status,
                            scroll: ScrollHandle::new(),
                            nav_scroll: ScrollHandle::new(),
                            collapsed: GROUPS
                                .iter()
                                .filter(|(_, _, collapsed)| *collapsed)
                                .map(|(group, _, _)| group.to_string())
                                .collect(),
                            search_input: None,
                            query: start_query,
                            found: None,
                            found_at: None,
                            reveal_found: false,
                            preset_preview: None,
                            page_limit: 24,
                            focus: None,
                            // Screenshot/dev: RS_V4_UPDATE_MOCK=9.9.9
                            update: std::env::var("RS_V4_UPDATE_MOCK")
                                .ok()
                                .map(|version| rusty_settings::update::ReleaseInfo { version }),
                            update_checked: false,
                            audio: None,
                            audio_loading: false,
                            wifi: None,
                            bt: None,
                            native_loading: HashMap::new(),
                            display_loaded: false,
                            brightness: None,
                            volume: None,
                            request_input: None,
                            force_running: None,
                            force_loading: false,
                            security: None,
                            security_loading: false,
                            mic_muted: None,
                            battery: None,
                            clipboard_search_input: None,
                            clipboard_query: String::new(),
                            startup_entries: None,
                            battery_health: None,
                            state_dir: state_dir.clone(),
                        }
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    // (not super::*: gpui-kit has a `test` of its own)
    use super::{Catalog, GROUPS};

    #[test]
    fn every_category_is_in_the_sidebar() {
        for setting in &Catalog::platform().unwrap().settings {
            let category = setting.category.as_str();
            assert!(
                GROUPS.iter().any(|(_, names, _)| names.contains(&category)),
                "{category} is missing"
            );
        }
    }

    #[test]
    fn every_search_hit_can_be_shown_on_its_page() {
        let catalog = Catalog::platform().unwrap();
        for setting in &catalog.settings {
            let rows = super::rows_to_show(&catalog, setting);
            let mut page = catalog
                .settings
                .iter()
                .filter(|s| s.category == setting.category);
            assert_eq!(page.nth(rows - 1).unwrap().id, setting.id);
        }
    }

    #[cfg(windows)]
    #[test]
    fn every_home_setting_is_in_the_catalog() {
        let catalog = Catalog::platform().unwrap();
        for id in super::HOME_IDS {
            assert!(catalog.get(id).is_some(), "{id} is missing");
        }
    }
}

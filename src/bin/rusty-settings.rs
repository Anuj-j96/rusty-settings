//! Rusty Settings v2 - GPUI shell, RustyFiles settings UI clone.
//! Parts copied/adapted from RustyFiles under MIT (see
//! ACKNOWLEDGMENTS.md; Copyright (c) 2026 Özer Güzel (gelenmedya)):
//! settings_view.rs layout (232px nav column, card rows min-h 64,
//! px-4/py-3, icon+title+description+control), its Windows-11 switch
//! (40x20 track, 12px knob, state word left), theme.rs RADIUS 8px.
//! Rewired to our engine; upstream uses a forked GPUI + gpui-kit and
//! internal crates, so code was adapted to stock gpui 0.3, not pasted
//! wholesale. No file-manager/shell/marketplace code. Rest original.
//! UI clone fidelity + smooth animation first (author's priority,
//! 2026-12-22); RAM optimization is a later phase. Animation is
//! GPUI-native springs/easing: frames only while something moves,
//! zero idle timers/polling, respects reduce-motion.
#![cfg_attr(windows, windows_subsystem = "windows")]

use gpui::{prelude::*, *};
use rusty_settings::app_settings::{AppSettings, ThemeMode};
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::history::default_state_dir;
use rusty_settings::model::{Setting, SettingKind, State};
use rusty_settings::prefs::{recent_ids, Favourites};
use rusty_settings::search::search;
use std::path::PathBuf;

#[cfg(windows)]
type Backend = rusty_settings::backend::RegistryBackend;
#[cfg(not(windows))]
type Backend = rusty_settings::backend::MockBackend;

#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    panel: u32,
    card: u32,
    hover: u32,
    border: u32,
    text: u32,
    muted: u32,
    accent: u32,
    off: u32,
}
fn palette(dark: bool, accent: u32) -> Palette {
    if dark {
        Palette {
            bg: 0x100f0e,
            panel: 0x171512,
            card: 0x1e1b18,
            hover: 0x2a2622,
            border: 0x38332d,
            text: 0xf6f1e9,
            muted: 0xa79e93,
            accent,
            off: 0x4a453f,
        }
    } else {
        Palette {
            bg: 0xf4f1ec,
            panel: 0xffffff,
            card: 0xffffff,
            hover: 0xf0ebe3,
            border: 0xddd5c9,
            text: 0x211c17,
            muted: 0x6f665b,
            accent,
            off: 0xcac2b6,
        }
    }
}

struct RustyApp {
    engine: Engine<Backend>,
    settings: AppSettings,
    settings_path: PathBuf,
    favourites: Favourites,
    favourites_path: PathBuf,
    page: String,
    query: String,
    searching: bool,
    status: String,
    focus: FocusHandle,
    system_light: Option<bool>,
    page_gen: u64,
    start_with_windows: bool,
}

impl RustyApp {
    fn pal(&self) -> Palette {
        let mut p = palette(
            self.settings.theme.is_dark(self.system_light),
            self.settings.accent_rgb(),
        );
        if self.settings.hyperglass {
            // HyperGlass frosted look (simulated, live): blur lifts and
            // softens panels/hairlines, opacity tints surfaces toward
            // the accent-tinted backdrop. Real DWM backdrop blur needs
            // a transparent window + composition APIs and is deferred;
            // this is the documented simulated equivalent.
            let blur = self.settings.blur() / 40.0; // 0..1
            let glass = 1.0 - self.settings.opacity(); // 0..0.6
            p.bg = lerp_rgb(p.bg, p.accent, glass * 0.10);
            p.panel = lerp_rgb(p.panel, 0xffffff, 0.02 + blur * 0.10 + glass * 0.08);
            p.card = lerp_rgb(p.card, 0xffffff, 0.02 + blur * 0.12 + glass * 0.10);
            p.hover = lerp_rgb(p.hover, 0xffffff, blur * 0.10);
            p.border = lerp_rgb(p.border, 0xffffff, 0.04 + blur * 0.22);
        }
        p
    }
    fn toggle_start_with_windows(&mut self) {
        #[cfg(windows)]
        {
            const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
            let res = if self.start_with_windows {
                rusty_settings::win::reg_delete(RUN, "RustySettings")
            } else {
                let exe = std::env::current_exe()
                    .map(|e| format!("\"{}\"", e.display()))
                    .unwrap_or_default();
                rusty_settings::win::reg_write(
                    RUN,
                    "RustySettings",
                    rusty_settings::model::ValueKind::String,
                    &rusty_settings::model::Value::Text(exe),
                )
            };
            match res {
                Ok(()) => {
                    self.start_with_windows = !self.start_with_windows;
                    self.status = format!(
                        "Start with Windows {}.",
                        if self.start_with_windows { "on" } else { "off" }
                    );
                }
                Err(e) => self.status = e,
            }
        }
        #[cfg(not(windows))]
        {
            self.start_with_windows = !self.start_with_windows;
            self.status = "Start with Windows toggled (mock on this OS).".into();
        }
    }
    fn feature_row(
        &self,
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        on: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.pal();
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_3()
            .hover(|st| st.bg(rgb(p.hover)))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).truncate().child(title))
                    .child(div().text_sm().text_color(rgb(p.muted)).child(desc)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("feat-{id}")))
                    .cursor_pointer()
                    .on_click(cx.listener(move |app, _, _, cx| {
                        match id {
                            "start" => app.toggle_start_with_windows(),
                            "glass" => {
                                app.settings.hyperglass = !app.settings.hyperglass;
                                app.save_settings();
                                app.status = format!(
                                    "HyperGlass {}.",
                                    if app.settings.hyperglass { "on" } else { "off" }
                                );
                            }
                            "admin" => {
                                app.settings.admin_features = !app.settings.admin_features;
                                app.save_settings();
                                app.status = if app.settings.admin_features {
                                    "Admin features on (preference saved; elevation helper arrives in v3.1).".into()
                                } else {
                                    "Admin features off.".into()
                                };
                            }
                            "density" => {
                                app.settings.compact = !app.settings.compact;
                                app.save_settings();
                            }
                            _ => {
                                app.settings.animations = !app.settings.animations;
                                app.save_settings();
                            }
                        }
                        cx.notify();
                    }))
                    .child(switch(p, on, false, id, self.settings.animations)),
            )
            .into_any_element()
    }
    fn save_settings(&self) {
        let _ = self.settings.save(&self.settings_path);
    }
    fn after_change(&mut self, id: &str, msg: String) {
        #[cfg(windows)]
        if rusty_settings::is_theme_setting(id) {
            rusty_settings::win::notify_setting_change();
        }
        let _ = id;
        self.status = msg;
    }
    fn toggle(&mut self, id: &str) {
        let Some(s) = self.engine.catalog.get(id).cloned() else {
            return;
        };
        if s.admin {
            self.status = format!(
                "{} is ADMIN - elevated helper arrives in v3.1, not applied.",
                s.title
            );
            return;
        }
        if !s.applies_to_build(self.engine.windows_build) {
            self.status = format!("{} needs a newer Windows build", s.title);
            return;
        }
        let on = matches!(self.engine.state(&s), Ok(State::On));
        match self
            .engine
            .apply_setting(id, if on { "off" } else { "on" }, false)
        {
            Ok(o) => self.after_change(
                id,
                format!(
                    "{} - {} value(s) written & verified. Undo available.",
                    o.description, o.changed_values
                ),
            ),
            Err(e) => self.status = e,
        }
    }
    fn cycle_enum(&mut self, id: &str) {
        let Some(s) = self.engine.catalog.get(id).cloned() else {
            return;
        };
        if s.admin {
            self.status = format!(
                "{} is ADMIN - elevated helper arrives in v3.1, not applied.",
                s.title
            );
            return;
        }
        if s.options.is_empty() {
            return;
        }
        let cur = match self.engine.state(&s) {
            Ok(State::Enum(o)) => o,
            _ => String::new(),
        };
        let idx = s
            .options
            .iter()
            .position(|o| o.id == cur)
            .map(|i| (i + 1) % s.options.len())
            .unwrap_or(0);
        let next = s.options[idx].id.clone();
        match self.engine.apply_setting(id, &next, false) {
            Ok(o) => self.after_change(id, format!("{} - verified.", o.description)),
            Err(e) => self.status = e,
        }
    }
    fn open_link(&mut self, s: &Setting) {
        if let Some(uri) = &s.uri {
            #[cfg(windows)]
            match rusty_settings::win::open_uri(uri) {
                Ok(()) => self.status = format!("Opened {}", s.title),
                Err(e) => self.status = e,
            }
            #[cfg(not(windows))]
            {
                self.status = format!("Would open {uri}");
            }
        }
    }
    fn visible(&self) -> Vec<Setting> {
        if !self.query.is_empty() {
            return search(&self.engine.catalog, &self.query)
                .into_iter()
                .cloned()
                .collect();
        }
        let cat = &self.engine.catalog;
        match self.page.as_str() {
            "Home" | "All settings" => cat.settings.clone(),
            "Favourites" => self
                .favourites
                .ids
                .iter()
                .filter_map(|id| cat.get(id).cloned())
                .collect(),
            "Recent" => recent_ids(&self.engine.history, 30)
                .iter()
                .filter_map(|id| cat.get(id).cloned())
                .collect(),
            p => cat
                .settings
                .iter()
                .filter(|s| s.category == p)
                .cloned()
                .collect(),
        }
    }
    fn row(&self, s: &Setting, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let gated = s.admin || !s.applies_to_build(self.engine.windows_build);
        let state = self.engine.state(s).unwrap_or(State::Unknown);
        let id = s.id.clone();
        let id2 = s.id.clone();
        let fav = self.favourites.contains(&s.id);
        let control: AnyElement = match s.kind {
            SettingKind::Toggle => {
                let on = matches!(state, State::On);
                div()
                    .id(SharedString::from(format!("sw-{id}")))
                    .cursor_pointer()
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.toggle(&id);
                        cx.notify();
                    }))
                    .child(switch(p, on, gated, &s.id, self.settings.animations))
                    .into_any_element()
            }
            SettingKind::Enum => {
                let label = match &state {
                    State::Enum(o) => s
                        .options
                        .iter()
                        .find(|x| &x.id == o)
                        .map(|x| x.label.clone())
                        .unwrap_or_else(|| o.clone()),
                    _ => "Choose".into(),
                };
                div()
                    .id(SharedString::from(format!("en-{id}")))
                    .cursor_pointer()
                    .px_3()
                    .py_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(p.border))
                    .bg(rgb(p.panel))
                    .hover(|st| st.bg(rgb(p.hover)))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.cycle_enum(&id);
                        cx.notify();
                    }))
                    .child(format!("{label}  ›"))
                    .into_any_element()
            }
            SettingKind::Link => {
                let setting = s.clone();
                div()
                    .id(SharedString::from(format!("lk-{id}")))
                    .cursor_pointer()
                    .px_3()
                    .py_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(p.border))
                    .bg(rgb(p.panel))
                    .hover(|st| st.bg(rgb(p.hover)))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.open_link(&setting);
                        cx.notify();
                    }))
                    .child("Open  ↗")
                    .into_any_element()
            }
        };
        div()
            .flex()
            .items_center()
            .min_h(px(if self.settings.compact { 52. } else { 64. }))
            .gap_3()
            .px_4()
            .py_3()
            .overflow_hidden()
            .hover(|st| st.bg(rgb(p.hover)))
            .child(
                div()
                    .id(SharedString::from(format!("fav-{id2}")))
                    .cursor_pointer()
                    .text_color(rgb(if fav { p.accent } else { p.muted }))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.favourites.toggle(&id2);
                        let _ = app.favourites.save(&app.favourites_path);
                        cx.notify();
                    }))
                    .child(if fav { "★" } else { "☆" }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .overflow_hidden()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(s.title.clone()),
                            )
                            .when(s.admin, |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .px_2()
                                        .rounded_full()
                                        .bg(rgb(lerp_rgb(p.off, p.accent, 0.35)))
                                        .text_color(rgb(p.text))
                                        .child("ADMIN"),
                                )
                            })
                            .when(!s.admin && gated, |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .px_2()
                                        .rounded_full()
                                        .bg(rgb(p.off))
                                        .text_color(rgb(p.text))
                                        .child("WINDOWS 11 ONLY"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(s.description.clone()),
                    ),
            )
            .child(div().flex_shrink_0().child(control))
            .into_any_element()
    }
    fn grouped(&self, settings: &[Setting], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.pal();
        let mut cats: Vec<String> = Vec::new();
        for s in settings {
            if !cats.contains(&s.category) {
                cats.push(s.category.clone());
            }
        }
        cats.iter()
            .map(|cat| {
                let rows: Vec<AnyElement> = settings
                    .iter()
                    .filter(|s| &s.category == cat)
                    .map(|s| self.row(s, cx))
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.muted))
                            .child(cat.to_uppercase()),
                    )
                    .child(
                        div()
                            .rounded(px(8.))
                            .border_1()
                            .border_color(rgb(p.border))
                            .bg(rgb(p.card))
                            .flex()
                            .flex_col()
                            .children(rows),
                    )
                    .into_any_element()
            })
            .collect()
    }
    fn nav(&self, label: &str, count: Option<usize>, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let active = self.page == label && self.query.is_empty();
        let page = label.to_string();
        div()
            .id(SharedString::from(format!("nav-{label}")))
            .cursor_pointer()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .rounded_lg()
            .when(active, |d| d.bg(rgb(lerp_rgb(p.card, p.accent, 0.22))))
            .hover(|st| st.bg(rgb(p.hover)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.page = page.clone();
                app.page_gen += 1;
                app.query.clear();
                app.searching = false;
                app.settings.start_page = page.clone();
                app.save_settings();
                cx.notify();
            }))
            .child(
                div()
                    .w(px(20.))
                    .text_color(rgb(if active { p.accent } else { p.muted }))
                    .child(match label {
                        "Home" => "⌂",
                        "All settings" => "▦",
                        "Favourites" => "★",
                        "Recent" => "◷",
                        "Presets" => "✦",
                        "History" => "↺",
                        "Appearance" => "◐",
                        _ => "⚙",
                    }),
            )
            .child(div().flex_1().child(label.to_string()))
            .when_some(count, |d, c| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(c.to_string()),
                )
            })
            .into_any_element()
    }
}

fn lerp_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |sh: u32| {
        let (x, y) = (((a >> sh) & 0xff) as f32, ((b >> sh) & 0xff) as f32);
        (x + (y - x) * t).round() as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// RustyFiles/iOS switch: spring knob (overshoot+squash feel via
/// stiffness/damping), track colour melts off->accent. GPUI spring
/// preserves velocity on retarget; no frames at rest.
fn switch(p: Palette, on: bool, gated: bool, id: &str, animate: bool) -> AnyElement {
    let target = if on { 1.0f32 } else { 0.0 };
    let col = if gated {
        p.off
    } else {
        lerp_rgb(p.off, p.accent, target)
    };
    let knob = div()
        .absolute()
        .top(px(3.))
        .left(px(3. + 22. * target))
        .size(px(12.))
        .rounded_full()
        .bg(rgb(0xffffff))
        .shadow_sm();
    let knob: AnyElement = if animate {
        knob.with_spring(
            SharedString::from(format!("spring-{id}")),
            SpringAnimation::new(SpringConfig::new(420.0, 27.0, 1.0))
                .to(target)
                .with_epsilon(0.001),
            |this, pos: f32| this.left(px(3. + 22. * pos)),
        )
        .into_any_element()
    } else {
        knob.into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(if on { "On" } else { "Off" }),
        )
        .child(
            div()
                .relative()
                .w(px(40.))
                .h(px(20.))
                .rounded_full()
                .bg(rgb(col))
                .border_1()
                .border_color(rgb(p.border))
                .child(knob),
        )
        .into_any_element()
}

/// Grouped section card (RustyFiles settings layout).
fn section(p: Palette, title: &str, body: Div) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(p.muted))
                .child(title.to_string()),
        )
        .child(
            div()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(p.border))
                .bg(rgb(p.card))
                .p_3()
                .overflow_hidden()
                .child(body),
        )
}

/// Segmented slider: 20 clickable segments, filled to `frac`.
/// Click/drag-position independent and exact - no bounds math.
fn slider_row(
    p: Palette,
    label: &str,
    value: String,
    frac: f32,
    id: &'static str,
    cx: &mut Context<RustyApp>,
) -> AnyElement {
    let filled = (frac.clamp(0.0, 1.0) * 20.0).round() as usize;
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_4()
        .py_3()
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(label.to_string()),
        )
        .child(div().flex().gap(px(2.)).children((0..20).map(|i| {
            div()
                .id(SharedString::from(format!("{id}-seg-{i}")))
                .cursor_pointer()
                .w(px(10.))
                .h(px(18.))
                .rounded(px(3.))
                .bg(rgb(if i < filled { p.accent } else { p.off }))
                .hover(|st| st.bg(rgb(p.hover)))
                .on_click(cx.listener(move |app, _, _, cx| {
                    let f = (i as f32 + 1.0) / 20.0;
                    if id == "blur" {
                        app.settings.hyperglass_blur = f * 40.0;
                        app.settings.hyperglass = true;
                    } else {
                        app.settings.hyperglass_opacity = 0.4 + f * 0.6;
                        app.settings.hyperglass = true;
                    }
                    app.save_settings();
                    cx.notify();
                }))
        })))
        .child(
            div()
                .w(px(48.))
                .text_sm()
                .text_color(rgb(p.muted))
                .child(value),
        )
        .into_any_element()
}

impl Render for RustyApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.pal();
        let cats = self.engine.catalog.categories();
        let total = self.engine.catalog.settings.len();
        let visible = self.visible();
        let is_home = self.page == "Home" && self.query.is_empty();

        let mut side = div()
            .w(px(232.))
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(p.panel))
            .border_r_1()
            .border_color(rgb(p.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_2()
                    .child(
                        div()
                            .size(px(26.))
                            .rounded_lg()
                            .bg(rgb(p.accent))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::BOLD)
                            .child("R"),
                    )
                    .child(div().font_weight(FontWeight::BOLD).child("Rusty Settings")),
            )
            .child(self.nav("Home", None, cx))
            .child(self.nav("All settings", Some(total), cx))
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.muted))
                    .child("PINNED"),
            )
            .child(self.nav("Favourites", Some(self.favourites.ids.len()), cx))
            .child(self.nav("Recent", None, cx))
            .child(self.nav("Presets", Some(self.engine.catalog.presets.len()), cx))
            .child(self.nav("History", Some(self.engine.history.batches.len()), cx))
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_1()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(p.muted))
                    .child("CATEGORIES"),
            );
        for cat in &cats {
            let n = self
                .engine
                .catalog
                .settings
                .iter()
                .filter(|s| &s.category == cat)
                .count();
            side = side.child(self.nav(cat, Some(n), cx));
        }
        side = side
            .child(div().flex_1())
            .child(self.nav("Appearance", None, cx))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(format!("Rusty Settings v{}", env!("CARGO_PKG_VERSION"))),
            );

        let crumb = if self.query.is_empty() {
            self.page.clone()
        } else {
            format!("Search: {}", self.query)
        };
        let search_label = if self.query.is_empty() {
            if self.searching {
                "Type to search…".to_string()
            } else {
                "Search settings".to_string()
            }
        } else {
            self.query.clone()
        };
        let top = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .pt_3()
                    .child(div().text_color(rgb(p.muted)).px_1().child("‹"))
                    .child(div().text_color(rgb(p.muted)).px_1().child("›"))
                    .child(div().text_color(rgb(p.muted)).px_1().child("↑"))
                    .child(div().text_color(rgb(p.muted)).px_1().child("⟳"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_1()
                            .rounded_lg()
                            .bg(rgb(p.card))
                            .border_1()
                            .border_color(rgb(p.border))
                            .child(div().text_color(rgb(p.accent)).child("⌂"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.page.clone()),
                            )
                            .child(div().text_color(rgb(p.muted)).child("×")),
                    )
                    .child(div().text_color(rgb(p.muted)).px_1().child("+"))
                    .child(div().flex_1())
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(p.border))
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(if self.settings.hyperglass {
                                "HyperGlass on"
                            } else {
                                "HyperGlass off"
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(p.card))
                            .border_1()
                            .border_color(rgb(p.border))
                            .child(div().text_color(rgb(p.muted)).child("⌂  ›"))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(crumb)),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("search")
                            .cursor_pointer()
                            .w(px(260.))
                            .px_3()
                            .py_2()
                            .rounded_full()
                            .bg(rgb(p.card))
                            .border_1()
                            .border_color(rgb(if self.searching { p.accent } else { p.border }))
                            .text_color(rgb(if self.query.is_empty() {
                                p.muted
                            } else {
                                p.text
                            }))
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.searching = true;
                                window.focus(&app.focus, cx);
                                cx.notify();
                            }))
                            .child(format!("⌕  {search_label}")),
                    )
                    .child(
                        div()
                            .id("undo")
                            .cursor_pointer()
                            .px_4()
                            .py_2()
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(p.border))
                            .bg(rgb(p.card))
                            .hover(|st| st.bg(rgb(p.hover)))
                            .on_click(cx.listener(|app, _, _, cx| {
                                match app.engine.undo_last() {
                                    Ok(o) => app.status = format!("Undid: {}", o.description),
                                    Err(e) => app.status = e,
                                }
                                cx.notify();
                            }))
                            .child("Undo"),
                    ),
            );

        let mut main = div().flex_1().flex().flex_col().gap_5().p_5();
        if is_home {
            let quick_ids = [
                "appearance.dark_mode",
                "appearance.transparency",
                "desktop.show_icons",
                "taskbar.clock_seconds",
                "taskbar.end_task",
                "taskbar.copilot_button",
            ];
            let quick: Vec<Setting> = quick_ids
                .iter()
                .filter_map(|id| self.engine.catalog.get(id).cloned())
                .collect();
            // Responsive 2-column grid (RustyFiles quick setup): each
            // cell flexes to half the card, text wraps inside its own
            // cell, toggle column is reserved - no overlap at any width.
            let quick_rows: Vec<Div> = quick
                .chunks(2)
                .map(|pair| {
                    div().flex().gap_2().children(
                        pair.iter()
                            .map(|s| {
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .child(self.row(s, cx))
                            })
                            .collect::<Vec<_>>(),
                    )
                })
                .collect();
            let feature_cells: Vec<(&'static str, &'static str, &'static str, bool)> = vec![
                (
                    "start",
                    "Start with Windows",
                    "Launch Rusty Settings when you sign in (HKCU Run).",
                    self.start_with_windows,
                ),
                (
                    "glass",
                    "HyperGlass frosted glass",
                    "Frosted glass window look. Blur/opacity in Appearance.",
                    self.settings.hyperglass,
                ),
                (
                    "admin",
                    "Features that need administrator rights",
                    "Preference saved now; elevation helper arrives in v3.1.",
                    self.settings.admin_features,
                ),
                (
                    "anim",
                    "Smooth animations",
                    "Spring switches, page fade/slide. Off = instant.",
                    self.settings.animations,
                ),
            ];
            let feature_rows: Vec<Div> = feature_cells
                .chunks(2)
                .map(|pair| {
                    div().flex().gap_2().children(
                        pair.iter()
                            .map(|(id, title, desc, on)| {
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .child(self.feature_row(id, title, desc, *on, cx))
                            })
                            .collect::<Vec<_>>(),
                    )
                })
                .collect();
            main = main
                .child(div().rounded(px(8.)).border_1().border_color(rgb(p.border)).bg(rgb(p.card))
                    .flex().flex_col().p_4().gap_2().overflow_hidden()
                    .child(div().flex().gap_2().items_center()
                        .child(div().font_weight(FontWeight::BOLD).text_lg().child("✦ Quick setup"))
                        .child(div().text_sm().text_color(rgb(p.muted))
                            .child(format!("{} settings · every change is undoable", total))))
                    .child(div().text_sm().text_color(rgb(p.muted))
                        .child("What we suggest to get the most out of Windows. Nothing turns on unless you turn it on."))
                    .children(quick_rows)
                    .child(div().h(px(1.)).bg(rgb(p.border)))
                    .children(feature_rows))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Quick access"))
                .child(div().flex().flex_wrap().gap_3().children(cats.iter().map(|cat| {
                    let page = cat.clone();
                    div().id(SharedString::from(format!("qa-{cat}"))).cursor_pointer()
                        .w(px(180.)).p_4().rounded(px(8.)).border_1().border_color(rgb(p.border))
                        .bg(rgb(p.card)).hover(|st| st.bg(rgb(p.hover)))
                        .flex().flex_col().gap_3()
                        .on_click(cx.listener(move |app, _, _, cx| { app.page = page.clone(); cx.notify(); }))
                        .child(div().text_lg().text_color(rgb(p.accent)).child("▦"))
                        .child(div().child(cat.clone()))
                }).collect::<Vec<_>>()));
        } else if self.page == "Presets" && self.query.is_empty() {
            let presets = self.engine.catalog.presets.clone();
            main = main
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .child("Presets"),
                )
                .children(
                    presets
                        .iter()
                        .map(|preset| {
                            let pid = preset.id.clone();
                            div()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(p.border))
                                .bg(rgb(p.card))
                                .flex()
                                .items_center()
                                .gap_3()
                                .p_4()
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.))
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(preset.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(rgb(p.muted))
                                                .child(preset.description.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("preset-{pid}")))
                                        .cursor_pointer()
                                        .px_4()
                                        .py_2()
                                        .rounded_full()
                                        .bg(rgb(p.accent))
                                        .text_color(rgb(0xffffff))
                                        .on_click(cx.listener(move |app, _, _, cx| {
                                            match app.engine.apply_preset(&pid, false) {
                                                Ok((o, skipped)) => {
                                                    app.status = format!(
                                                    "{} - {} value(s) verified, {} step(s) skipped. Undo available.",
                                                    o.description, o.changed_values, skipped.len()
                                                )
                                                }
                                                Err(e) => app.status = e,
                                            }
                                            cx.notify();
                                        }))
                                        .child("Apply"),
                                )
                        })
                        .collect::<Vec<_>>(),
                );
        } else if self.page == "History" && self.query.is_empty() {
            let batches: Vec<_> = self
                .engine
                .history
                .batches
                .iter()
                .rev()
                .take(50)
                .cloned()
                .collect();
            main = main
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .child("History"),
                )
                .children(
                    batches
                        .iter()
                        .map(|b| {
                            let bid = b.id;
                            div()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(p.border))
                                .bg(rgb(p.card))
                                .flex()
                                .items_center()
                                .gap_3()
                                .p_4()
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.))
                                        .child(div().child(b.description.clone()))
                                        .child(div().text_xs().text_color(rgb(p.muted)).child(
                                            format!(
                                                "#{} · {} change(s){}",
                                                b.id,
                                                b.changes.len(),
                                                if b.undone { " · undone" } else { "" }
                                            ),
                                        )),
                                )
                                .when(!b.undone, |d| {
                                    d.child(
                                        div()
                                            .id(SharedString::from(format!("undo-{bid}")))
                                            .cursor_pointer()
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .border_1()
                                            .border_color(rgb(p.border))
                                            .on_click(cx.listener(move |app, _, _, cx| {
                                                match app.engine.undo_batch(bid) {
                                                    Ok(o) => {
                                                        app.status =
                                                            format!("Undid: {}", o.description)
                                                    }
                                                    Err(e) => app.status = e,
                                                }
                                                cx.notify();
                                            }))
                                            .child("Undo"),
                                    )
                                })
                        })
                        .collect::<Vec<_>>(),
                );
        } else if self.page == "Appearance" && self.query.is_empty() {
            // RustyFiles-style Appearance page: theme cards, accent
            // swatches, HyperGlass blur/opacity sliders, density.
            let theme: ThemeMode = self.settings.theme;
            let accents: [(&str, &str, u32); 6] = [
                ("Rust orange", "#E8683A", 0xE8683A),
                ("Blue", "#3A7BD5", 0x3A7BD5),
                ("Green", "#3FA46A", 0x3FA46A),
                ("Purple", "#8B5CF6", 0x8B5CF6),
                ("Pink", "#E35D8F", 0xE35D8F),
                ("Grey", "#8A8378", 0x8A8378),
            ];
            main = main
                .child(div().text_xl().font_weight(FontWeight::BOLD).child("Appearance"))
                .child(section(p, "THEME", div().flex().gap_3().children(
                    [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System]
                        .iter()
                        .map(|m| {
                            let mode = *m;
                            let active = theme == mode;
                            div()
                                .id(SharedString::from(format!("theme-{}", mode.label())))
                                .cursor_pointer()
                                .flex_1()
                                .min_w(px(0.))
                                .p_4()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgb(if active { p.accent } else { p.border }))
                                .bg(rgb(if active { lerp_rgb(p.card, p.accent, 0.18) } else { p.panel }))
                                .hover(|st| st.bg(rgb(p.hover)))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    app.settings.theme = mode;
                                    app.save_settings();
                                    cx.notify();
                                }))
                                .child(div().text_lg().child(match mode {
                                    ThemeMode::Light => "☀",
                                    ThemeMode::Dark => "☾",
                                    ThemeMode::Black => "●",
                                    ThemeMode::System => "◐",
                                }))
                                .child(div().font_weight(FontWeight::SEMIBOLD).child(mode.label()))
                                .child(div().text_sm().text_color(rgb(p.muted)).child(match mode {
                                    ThemeMode::Light => "Bright surfaces",
                                    ThemeMode::Dark => "Near-black glass",
                                    ThemeMode::Black => "Pure black OLED",
                                    ThemeMode::System => "Follow Windows",
                                }))
                        })
                        .collect::<Vec<_>>(),
                )))
                .child(section(p, "ACCENT", div().flex().gap_3().flex_wrap().children(
                    accents
                        .iter()
                        .map(|(name, hex, rgbv)| {
                            let hex = hex.to_string();
                            let active = self.settings.accent.eq_ignore_ascii_case(&hex);
                            div()
                                .id(SharedString::from(format!("accent-{name}")))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .rounded_full()
                                .border_1()
                                .border_color(rgb(if active { p.accent } else { p.border }))
                                .bg(rgb(p.panel))
                                .hover(|st| st.bg(rgb(p.hover)))
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    app.settings.accent = hex.clone();
                                    app.save_settings();
                                    cx.notify();
                                }))
                                .child(div().size(px(16.)).rounded_full().bg(rgb(*rgbv)))
                                .child(div().child(name.to_string()))
                        })
                        .collect::<Vec<_>>(),
                )))
                .child(section(p, "HYPERGLASS", div().flex().flex_col().gap_1()
                    .child(self.feature_row("glass", "HyperGlass frosted glass",
                        "Simulated frosted look, applied live. Real DWM backdrop blur is a later phase.",
                        self.settings.hyperglass, cx))
                    .child(slider_row(p, "Blur intensity",
                        format!("{:.0}", self.settings.blur()),
                        self.settings.blur() / 40.0, "blur", cx))
                    .child(slider_row(p, "Surface opacity",
                        format!("{:.0}%", self.settings.opacity() * 100.0),
                        (self.settings.opacity() - 0.4) / 0.6, "opacity", cx))))
                .child(section(p, "LAYOUT & MOTION", div().flex().flex_col().gap_1()
                    .child(self.feature_row("density", "Compact density",
                        "Tighter rows (52px) instead of comfortable (64px).",
                        self.settings.compact, cx))
                    .child(self.feature_row("anim", "Smooth animations",
                        "Spring switches + page fade/slide. Frames only while moving; zero idle cost.",
                        self.settings.animations, cx))));
        } else {
            main = main.children(self.grouped(&visible, cx));
            if visible.is_empty() {
                main = main.child(
                    div()
                        .text_color(rgb(p.muted))
                        .child("Nothing here yet - star a setting to pin it, or search above."),
                );
            }
        }

        div()
            .size_full()
            .flex()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|app, event: &KeyDownEvent, _, cx| {
                if !app.searching {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "backspace" => {
                        app.query.pop();
                    }
                    "escape" => {
                        app.query.clear();
                        app.searching = false;
                    }
                    "space" => app.query.push(' '),
                    k if k.chars().count() == 1 => {
                        if let Some(c) = event
                            .keystroke
                            .key_char
                            .as_deref()
                            .and_then(|s| s.chars().next())
                        {
                            app.query.push(c);
                        } else {
                            app.query.push_str(k);
                        }
                    }
                    _ => return,
                }
                cx.notify();
            }))
            .child(side)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(top)
                    .child(div().id("main-scroll").flex_1().overflow_scroll().child(
                        if self.settings.animations {
                            main.with_animation(
                                SharedString::from(format!("page-{}", self.page_gen)),
                                Animation::new(std::time::Duration::from_millis(240))
                                    .with_easing(ease_out_quint()),
                                |this, t| this.opacity(t).mt(px(10. * (1.0 - t))),
                            )
                            .into_any_element()
                        } else {
                            main.into_any_element()
                        },
                    ))
                    .child(
                        div()
                            .px_5()
                            .py_2()
                            .border_t_1()
                            .border_color(rgb(p.border))
                            .text_sm()
                            .text_color(rgb(p.muted))
                            .child(self.status.clone()),
                    ),
            )
    }
}

fn main() {
    let state_dir = default_state_dir();
    let settings_path = state_dir.join("settings.toml");
    let settings = AppSettings::load(&settings_path);
    let (w, h) = (settings.window_width, settings.window_height);
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Rusty Settings".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                let state_dir = state_dir.clone();
                let settings = settings.clone();
                let settings_path = settings_path.clone();
                cx.new(move |cx| {
                    let catalog = Catalog::embedded().expect("embedded catalog");
                    #[cfg(windows)]
                    let (backend, build) = (
                        rusty_settings::backend::RegistryBackend::default(),
                        rusty_settings::win::windows_build(),
                    );
                    #[cfg(not(windows))]
                    let (backend, build) = (Backend::default(), rusty_settings::DEFAULT_MOCK_BUILD);
                    let mut engine =
                        Engine::new(catalog, backend, state_dir.join("history.json"), build)
                            .expect("engine");
                    let status = engine.notice.take().unwrap_or_else(|| {
                        "Ready. Every change is snapshot, verified and undoable.".into()
                    });
                    #[cfg(windows)]
                    let system_light = rusty_settings::win::reg_read(
                        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                        "AppsUseLightTheme",
                    )
                    .ok()
                    .flatten()
                    .map(|v| matches!(v, rusty_settings::model::Value::Dword(1)));
                    #[cfg(not(windows))]
                    let system_light = None;
                    #[cfg(windows)]
                    let start_with_windows = rusty_settings::win::reg_read(
                        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                        "RustySettings",
                    )
                    .ok()
                    .flatten()
                    .is_some();
                    #[cfg(not(windows))]
                    let start_with_windows = false;
                    let favourites_path = state_dir.join("favourites.json");
                    RustyApp {
                        engine,
                        page: if settings.start_page.is_empty() {
                            "Home".into()
                        } else {
                            settings.start_page.clone()
                        },
                        settings: settings.clone(),
                        settings_path: settings_path.clone(),
                        favourites: Favourites::load(&favourites_path),
                        favourites_path,
                        query: String::new(),
                        searching: false,
                        status,
                        focus: cx.focus_handle(),
                        system_light,
                        page_gen: 0,
                        start_with_windows,
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

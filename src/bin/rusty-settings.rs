//! Rusty Settings v2 — GPUI shell in the RustyFiles settings style
//! (sidebar pages, grouped card sections, title+description+control rows;
//! style adapted under MIT, see ACKNOWLEDGMENTS.md — original code).
//! Low RAM / idle CPU by design: event-driven only, NO timers, NO polling,
//! NO animation loops. Renders only on state change. No images/bitmaps.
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
            bg: 0x141210,
            panel: 0x1b1917,
            card: 0x211e1b,
            hover: 0x292522,
            border: 0x35302b,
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
}

impl RustyApp {
    fn pal(&self) -> Palette {
        palette(
            self.settings.theme.is_dark(self.system_light),
            self.settings.accent_rgb(),
        )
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
                    "{} — {} value(s) written & verified. Undo available.",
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
            Ok(o) => self.after_change(id, format!("{} — verified.", o.description)),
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
        let gated = !s.applies_to_build(self.engine.windows_build);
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
                    .child(switch(p, on, gated))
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
            .gap_3()
            .px_4()
            .py_3()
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
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(s.title.clone()),
                            )
                            .when(gated, |d| {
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
            .child(control)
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
                            .rounded_xl()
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
            .when(active, |d| d.bg(rgb(p.hover)))
            .hover(|st| st.bg(rgb(p.hover)))
            .on_click(cx.listener(move |app, _, _, cx| {
                app.page = page.clone();
                app.query.clear();
                app.searching = false;
                app.settings.start_page = page.clone();
                app.save_settings();
                cx.notify();
            }))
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

fn switch(p: Palette, on: bool, gated: bool) -> Div {
    let track = if on && !gated { p.accent } else { p.off };
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(if on { "On" } else { "Off" }),
        )
        .child(
            div()
                .w(px(46.))
                .h(px(26.))
                .rounded_full()
                .bg(rgb(track))
                .flex()
                .items_center()
                .px(px(3.))
                .when(on, |d| d.justify_end())
                .when(!on, |d| d.justify_start())
                .child(div().size(px(20.)).rounded_full().bg(rgb(0xffffff))),
        )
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
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_lg()
                            .bg(rgb(p.card))
                            .border_1()
                            .border_color(rgb(p.border))
                            .child(format!("⌂  {}", self.page)),
                    )
                    .child(div().text_color(rgb(p.muted)).child("+")),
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
            let cells: Vec<Div> = quick
                .iter()
                .map(|s| div().w(px(400.)).child(self.row(s, cx)))
                .collect();
            main = main
                .child(div().rounded_xl().border_1().border_color(rgb(p.border)).bg(rgb(p.card))
                    .flex().flex_col().p_4().gap_2()
                    .child(div().flex().gap_2().items_center()
                        .child(div().font_weight(FontWeight::BOLD).text_lg().child("✦ Quick setup"))
                        .child(div().text_sm().text_color(rgb(p.muted))
                            .child(format!("{} settings · every change is undoable", total))))
                    .child(div().text_sm().text_color(rgb(p.muted))
                        .child("What we suggest to get the most out of Windows. Nothing turns on unless you turn it on."))
                    .child(div().flex().flex_wrap().children(cells)))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Quick access"))
                .child(div().flex().flex_wrap().gap_3().children(cats.iter().map(|cat| {
                    let page = cat.clone();
                    div().id(SharedString::from(format!("qa-{cat}"))).cursor_pointer()
                        .w(px(180.)).p_4().rounded_xl().border_1().border_color(rgb(p.border))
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
                                .rounded_xl()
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
                                                Ok(o) => {
                                                    app.status = format!(
                                                    "{} — {} value(s) verified. Undo available.",
                                                    o.description, o.changed_values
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
                                .rounded_xl()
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
            let theme: ThemeMode = self.settings.theme;
            main = main.child(div().text_xl().font_weight(FontWeight::BOLD).child("Appearance"))
                .child(div().rounded_xl().border_1().border_color(rgb(p.border)).bg(rgb(p.card))
                    .flex().flex_col()
                    .child(div().flex().items_center().gap_3().px_4().py_3()
                        .child(div().flex_1().flex().flex_col().gap(px(2.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Theme"))
                            .child(div().text_sm().text_color(rgb(p.muted))
                                .child("Light, Dark, or follow Windows. Saved to settings.toml.")))
                        .child(div().id("theme").cursor_pointer().px_3().py_1().rounded_lg()
                            .border_1().border_color(rgb(p.border)).bg(rgb(p.panel))
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.settings.theme = app.settings.theme.next();
                                app.save_settings(); cx.notify();
                            }))
                            .child(format!("{}  ›", theme.label()))))
                    .child(div().flex().items_center().gap_3().px_4().py_3()
                        .child(div().flex_1().flex().flex_col().gap(px(2.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Animations"))
                            .child(div().text_sm().text_color(rgb(p.muted))
                                .child("GPUI shell runs no animation loops: zero idle CPU either way.")))
                        .child(div().id("anim").cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.settings.animations = !app.settings.animations;
                                app.save_settings(); cx.notify();
                            }))
                            .child(switch(p, self.settings.animations, false)))));
        } else {
            main = main.children(self.grouped(&visible, cx));
            if visible.is_empty() {
                main = main.child(
                    div()
                        .text_color(rgb(p.muted))
                        .child("Nothing here yet — star a setting to pin it, or search above."),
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
                    .child(
                        div()
                            .id("main-scroll")
                            .flex_1()
                            .overflow_scroll()
                            .child(main),
                    )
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
                        rusty_settings::backend::RegistryBackend,
                        rusty_settings::win::windows_build(),
                    );
                    #[cfg(not(windows))]
                    let (backend, build) = (Backend::default(), rusty_settings::DEFAULT_MOCK_BUILD);
                    let engine =
                        Engine::new(catalog, backend, state_dir.join("history.json"), build)
                            .expect("engine");
                    #[cfg(windows)]
                    let system_light = rusty_settings::win::reg_read(
                        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                        "AppsUseLightTheme",
                    )
                    .ok()
                    .flatten()
                    .map(|v| matches!(v, rusty_settings::model::Value::Dword(1)));
                    #[cfg(not(windows))]
                    let system_light = None;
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
                        status: "Ready. Every change is snapshot, verified and undoable.".into(),
                        focus: cx.focus_handle(),
                        system_light,
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

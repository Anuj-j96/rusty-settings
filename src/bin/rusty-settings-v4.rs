//! Rusty Settings v4 stage 1: exact RustyFiles UI port spike.
//! Window frame + nav + one category page on their exact stack
//! (rf-gpui fork + gpui-kit 1.0.0), copied modules in src/v4/
//! (MIT, (c) 2026 Özer Güzel, see THIRD_PARTY_NOTICES.md), rows wired
//! to our existing engine/catalog. Stage 1 only: other categories are
//! listed in nav; Explorer page is the wired proof page.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "../v4/accent.rs"]
mod accent;
#[path = "../v4/liquid.rs"]
mod liquid;
#[path = "../v4/settings_find.rs"]
#[allow(dead_code)]
mod settings_find;
#[path = "../v4/shim.rs"]
mod shim;
#[path = "../v4/theme.rs"]
mod theme;
#[path = "../v4/ui_font.rs"]
mod ui_font;

// Shim module aliases the copied files expect at crate root.
use shim::{glass, icons, look, settings, themes};

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{h_flex, v_flex, Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rusty_settings::catalog::Catalog;
use rusty_settings::engine::Engine;
use rusty_settings::history::default_state_dir;
use rusty_settings::model::{SettingKind, State};
use theme::Palette;

#[cfg(windows)]
type Backend = rusty_settings::backend::RegistryBackend;
#[cfg(not(windows))]
type Backend = rusty_settings::backend::MockBackend;

/// Nav metrics copied from settings_view.rs @35ed0f0.
const NAV_W: f32 = 232.0;
const TITLEBAR_LEAD: f32 = 32.0; // workspace.rs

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
        "Multitasking" => L::LayoutGrid,
        "Start" => L::LayoutGrid,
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
        "Widgets" => L::LayoutGrid,
        "Admin" => L::ShieldAlert,
        "Debloat" => L::Trash,
        _ => L::Settings,
    }
}

/// Windows 11 switch, copied from settings_view.rs::switch @35ed0f0
/// (state word English per brief §5.4; liquid track when p.liquid).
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

/// Card shell + body, copied from settings_view.rs::{shell,card_body}
/// @35ed0f0 (found-mark/search machinery omitted in stage 1).
fn card(
    p: &Palette,
    icon: L,
    title: String,
    desc: Option<String>,
    control: AnyElement,
) -> AnyElement {
    v_flex()
        .w_full()
        .rounded(theme::RADIUS)
        .bg(p.hover)
        .border_1()
        .border_color(p.border)
        .child(
            h_flex()
                .min_h(px(64.))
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
                            Icon::new(icon)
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
                                        .flex_1()
                                        .min_w_0()
                                        .whitespace_normal()
                                        .text_sm()
                                        .child(title),
                                )
                                .children(desc.map(|d| {
                                    div()
                                        .min_w_0()
                                        .whitespace_normal()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .child(d)
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .flex_shrink_0()
                        .max_w_full()
                        .ml_auto()
                        .child(control),
                ),
        )
        .into_any_element()
}

struct V4App {
    engine: Engine<Backend>,
    categories: Vec<String>,
    page: String,
    status: String,
    scroll: ScrollHandle,
    nav_scroll: ScrollHandle,
}

impl Render for V4App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        // Title bar: workspace.rs::render_titlebar shape — TitleBar,
        // 32px lead with panel button, one non-closable Settings tab
        // chip, no "+" (brief §5.3). Window buttons come from TitleBar.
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

        // Nav column: settings_view.rs::render nav (232px, px_3 pt_5,
        // title, search box shell, 36px rows, selection pill).
        let mut nav = v_flex()
            .id("settings-nav")
            .w(px(NAV_W))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.nav_scroll)
            .px_3()
            .pt_5()
            .gap_0p5()
            .child(
                div()
                    .px_2()
                    .pb_3()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Settings"),
            )
            .child(
                h_flex()
                    .h(px(32.))
                    .mb_2()
                    .px_2()
                    .gap_1()
                    .items_center()
                    .rounded(theme::RADIUS_SM)
                    .bg(p.hover)
                    .border_1()
                    .border_color(p.border)
                    .child(
                        Icon::new(L::Search)
                            .size(px(14.))
                            .flex_shrink_0()
                            .text_color(p.text_secondary),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_tertiary)
                            .child("Search settings"),
                    ),
            );
        for (i, cat) in self.categories.iter().enumerate() {
            let on = *cat == self.page;
            let cat_name = cat.clone();
            nav = nav.child(
                h_flex()
                    .id(("set-nav", i))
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
                        Icon::new(category_icon(cat))
                            .size(px(16.))
                            .text_color(if on { p.accent } else { p.text_secondary }),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(cat.clone()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = cat_name.clone();
                        cx.notify();
                    })),
            );
        }

        // One wired category page (Explorer default; any nav pick
        // renders its toggles through the same card/switch path).
        let mut cards: Vec<AnyElement> = Vec::new();
        for (idx, setting) in self
            .engine
            .catalog
            .settings
            .iter()
            .filter(|s| s.category == self.page)
            .enumerate()
        {
            let state = self.engine.state(setting).unwrap_or(State::Unknown);
            let control: AnyElement = match setting.kind {
                SettingKind::Toggle if !setting.admin => {
                    let on = state == State::On;
                    let id = setting.id.clone();
                    switch(("sw", idx), &p, on, {
                        let entity = cx.entity().clone();
                        move |_, cx| {
                            entity.update(cx, |this, cx| {
                                let value = if on { "off" } else { "on" };
                                this.status = match this.engine.apply_setting(&id, value, false) {
                                    Ok(out) => format!(
                                        "{} — undo available{}",
                                        out.description,
                                        out.restart_notes
                                            .first()
                                            .map(|n| format!(" ({n})"))
                                            .unwrap_or_default()
                                    ),
                                    Err(e) => format!("Failed: {e}"),
                                };
                                cx.notify();
                            });
                        }
                    })
                }
                _ => div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(if setting.admin {
                        "ADMIN".to_string()
                    } else {
                        state.to_string()
                    })
                    .into_any_element(),
            };
            cards.push(card(
                &p,
                category_icon(&setting.category),
                setting.title.clone(),
                (!setting.description.is_empty()).then(|| setting.description.clone()),
                control,
            ));
        }

        let body = h_flex().size_full().relative().child(nav).child(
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
                                        .child(self.page.clone()),
                                )
                                .children(cards)
                                .child(
                                    div()
                                        .py_2()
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

        v_flex()
            .size_full()
            .bg(p.window_bg)
            .text_color(p.text)
            .font_family(ui_font::INAL_SANS)
            .child(titlebar)
            .child(div().flex_1().min_h_0().bg(p.content_bg).child(body))
    }
}

fn main() {
    let state_dir = default_state_dir();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx: &mut App| {
        gpui_kit::init(cx);
        ui_font::register(cx);
        {
            use gpui_kit::component::theme::Theme;
            Theme::sync_system_appearance(None, cx);
            Theme::update(cx, |t| {
                t.background = transparent_black();
                t.font_family = ui_font::INAL_SANS.into();
            });
        }
        theme::follow_system_accent(cx);
        let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_background: theme::main_window_material(
                    WindowBackgroundAppearance::MicaBackdrop,
                ),
                ..TitleBar::window_options()
            },
            move |_, cx| {
                let state_dir = state_dir.clone();
                cx.new(move |_| {
                    let catalog = Catalog::embedded().expect("embedded catalog");
                    let categories = catalog.categories();
                    #[cfg(windows)]
                    let (backend, build) = (
                        rusty_settings::backend::RegistryBackend,
                        rusty_settings::win::windows_build(),
                    );
                    #[cfg(not(windows))]
                    let (backend, build) =
                        (Backend::default(), rusty_settings::DEFAULT_MOCK_BUILD);
                    let engine =
                        Engine::new(catalog, backend, state_dir.join("history.json"), build)
                            .expect("engine");
                    V4App {
                        engine,
                        categories,
                        page: "Explorer".into(),
                        status: "Stage 1 exact-ui spike. Every change is snapshot, verified and undoable.".into(),
                        scroll: ScrollHandle::new(),
                        nav_scroll: ScrollHandle::new(),
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

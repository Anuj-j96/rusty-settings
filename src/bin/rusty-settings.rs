//! Rusty Settings GUI — native Win32, direct FFI, no WebView.
//! On non-Windows this binary is a stub; use rusty-settings-cli there.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    println!(
        "Rusty Settings GUI needs Windows. On this platform use rusty-settings-cli (mock backend)."
    );
}

#[cfg(windows)]
fn main() {
    gui::run();
}

#[cfg(windows)]
mod gui {
    use rusty_settings::backend::RegistryBackend;
    use rusty_settings::catalog::Catalog;
    use rusty_settings::engine::Engine;
    use rusty_settings::history::default_state_dir;
    use rusty_settings::model::{SettingKind, State};
    use rusty_settings::search::search;
    use rusty_settings::win;
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hbrush = *mut c_void;
    type Hfont = *mut c_void;
    type Hdc = *mut c_void;
    type Wparam = usize;
    type Lparam = isize;
    type Lresult = isize;

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const BS_OWNERDRAW: u32 = 0x000B;
    const LBS_NOTIFY: u32 = 0x0001;
    const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
    const SS_LEFT: u32 = 0;
    const WM_DESTROY: u32 = 0x0002;
    const WM_SIZE: u32 = 0x0005;
    const WM_COMMAND: u32 = 0x0111;
    const WM_VSCROLL: u32 = 0x0115;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_CTLCOLORMSGBOX: u32 = 0x0132;
    const WM_CTLCOLOREDIT: u32 = 0x0133;
    const WM_CTLCOLORLISTBOX: u32 = 0x0134;
    const WM_CTLCOLORBTN: u32 = 0x0135;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const WM_DRAWITEM: u32 = 0x002B;
    const WM_SETFONT: u32 = 0x0030;
    const WM_APP_REFRESH: u32 = 0x8001;
    const EN_CHANGE: u32 = 0x0300;
    const LBN_SELCHANGE: u32 = 1;
    const LB_ADDSTRING: u32 = 0x0180;
    const LB_SETCURSEL: u32 = 0x0186;
    const LB_GETCURSEL: u32 = 0x0188;
    const SB_VERT: i32 = 1;
    const SIF_RANGE: u32 = 0x0001;
    const SIF_PAGE: u32 = 0x0002;
    const SIF_POS: u32 = 0x0004;
    const GWLP_USERDATA: i32 = -21;
    const SW_SHOW: i32 = 5;
    const CW_USEDEFAULT: i32 = i32::MIN;
    const ID_SEARCH: usize = 1001;
    const ID_UNDO: usize = 1002;
    const ID_SIDEBAR: usize = 1003;
    const ID_ACTION_BASE: usize = 2000;
    const ID_SECONDARY_BASE: usize = 3000;
    const MB_OKCANCEL: u32 = 0x0001;
    const MB_ICONINFORMATION: u32 = 0x0040;
    const IDOK: i32 = 1;

    fn rgb(r: u8, g: u8, b: u8) -> u32 {
        r as u32 | ((g as u32) << 8) | ((b as u32) << 16)
    }
    // Official Rusty Settings palette, sampled from Anuj's logo:
    // background #1C1A17, accent #E8683A, cream text #F6F1E9.
    fn col_bg() -> u32 {
        rgb(0x1C, 0x1A, 0x17)
    }
    fn col_panel() -> u32 {
        rgb(38, 35, 31)
    }
    fn col_text() -> u32 {
        rgb(0xF6, 0xF1, 0xE9)
    }
    fn col_muted() -> u32 {
        rgb(176, 168, 156)
    }
    fn col_accent() -> u32 {
        rgb(0xE8, 0x68, 0x3A)
    }
    fn col_off() -> u32 {
        rgb(96, 89, 80)
    }

    #[repr(C)]
    struct WndClassExW {
        size: u32,
        style: u32,
        wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
        cls_extra: i32,
        wnd_extra: i32,
        instance: Hinstance,
        icon: *mut c_void,
        cursor: *mut c_void,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
        icon_sm: *mut c_void,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: Wparam,
        lparam: Lparam,
        time: u32,
        pt_x: i32,
        pt_y: i32,
        private: u32,
    }

    #[repr(C)]
    struct ScrollInfo {
        size: u32,
        mask: u32,
        min: i32,
        max: i32,
        page: u32,
        pos: i32,
        track_pos: i32,
    }

    #[repr(C)]
    struct DrawItemStruct {
        ctl_type: u32,
        ctl_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        hwnd_item: Hwnd,
        hdc: Hdc,
        rc_item: Rect,
        item_data: usize,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(cls: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: *mut c_void,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> Lresult;
        fn PostQuitMessage(code: i32);
        fn PostMessageW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> i32;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn MoveWindow(hwnd: Hwnd, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetParent(hwnd: Hwnd) -> Hwnd;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
        fn LoadIconW(instance: Hinstance, name: *const u16) -> *mut c_void;
        fn LoadCursorW(instance: Hinstance, name: *const u16) -> *mut c_void;
        fn SetScrollInfo(hwnd: Hwnd, bar: i32, info: *const ScrollInfo, redraw: i32) -> i32;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, ty: u32) -> i32;
        fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
        fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn SetBkColor(hdc: Hdc, color: u32) -> u32;
        fn DrawTextW(hdc: Hdc, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn CreateFontW(
            h: i32,
            w: i32,
            esc: i32,
            orient: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike: u32,
            charset: u32,
            out_prec: u32,
            clip_prec: u32,
            quality: u32,
            pitch_family: u32,
            face: *const u16,
        ) -> Hfont;
        fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
        fn CreatePen(style: i32, width: i32, color: u32) -> *mut c_void;
        fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
        fn Ellipse(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn DeleteObject(obj: *mut c_void) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32;
    }

    #[link(name = "uxtheme")]
    extern "system" {
        fn SetWindowTheme(hwnd: Hwnd, sub_app: *const u16, sub_id: *const u16) -> i32;
    }

    #[derive(Clone)]
    enum RowKind {
        Setting(String),
        Preset(String),
    }

    struct Row {
        kind: RowKind,
        title: String,
        subtitle: String,
        action_label: String,
        secondary_label: Option<String>,
        toggle_on: Option<bool>,
        enabled: bool,
    }

    struct RowControls {
        title: Hwnd,
        subtitle: Hwnd,
        action: Hwnd,
        secondary: Option<Hwnd>,
    }

    struct App {
        engine: Engine<RegistryBackend>,
        hwnd: Hwnd,
        panel: Hwnd,
        search_edit: Hwnd,
        sidebar: Hwnd,
        status: Hwnd,
        categories: Vec<String>, // sidebar labels incl. All + Presets
        rows: Vec<Row>,
        controls: Vec<RowControls>,
        scroll: i32,
        instance: Hinstance,
        font: Hfont,
        font_bold: Hfont,
        brush_bg: Hbrush,
        brush_panel: Hbrush,
    }

    impl App {
        fn set_status(&self, text: &str) {
            let w = win::wide(text);
            unsafe { SetWindowTextW(self.status, w.as_ptr()) };
        }

        fn current_category(&self) -> String {
            let sel = unsafe { SendMessageW(self.sidebar, LB_GETCURSEL, 0, 0) };
            if sel < 0 {
                "All".to_string()
            } else {
                self.categories
                    .get(sel as usize)
                    .cloned()
                    .unwrap_or_else(|| "All".to_string())
            }
        }

        fn search_text(&self) -> String {
            let mut buf = vec![0u16; 256];
            let n = unsafe { GetWindowTextW(self.search_edit, buf.as_mut_ptr(), 256) };
            if n <= 0 {
                String::new()
            } else {
                String::from_utf16_lossy(&buf[..n as usize])
            }
        }

        fn build_rows(&mut self) {
            let category = self.current_category();
            let query = self.search_text();
            let mut rows = Vec::new();
            if category == "Presets" {
                for p in &self.engine.catalog.presets {
                    if !query.is_empty() && !p.title.to_lowercase().contains(&query.to_lowercase())
                    {
                        continue;
                    }
                    rows.push(Row {
                        kind: RowKind::Preset(p.id.clone()),
                        title: p.title.clone(),
                        subtitle: p.description.clone(),
                        action_label: "Apply".to_string(),
                        secondary_label: Some("Preview".to_string()),
                        toggle_on: None,
                        enabled: true,
                    });
                }
            } else {
                let settings: Vec<_> = if query.trim().is_empty() {
                    self.engine.catalog.settings.iter().collect()
                } else {
                    search(&self.engine.catalog, &query)
                };
                for s in settings {
                    if category != "All" && s.category != category {
                        continue;
                    }
                    let applies = s.applies_to_build(self.engine.windows_build);
                    let state = self.engine.state(s).unwrap_or(State::Unknown);
                    let (action_label, toggle_on) = match s.kind {
                        SettingKind::Toggle => (
                            match state {
                                State::On => "ON".to_string(),
                                State::Off => "OFF".to_string(),
                                _ => state.to_string(),
                            },
                            Some(state == State::On),
                        ),
                        SettingKind::Enum => {
                            let label = match &state {
                                State::Enum(id) => s
                                    .options
                                    .iter()
                                    .find(|o| &o.id == id)
                                    .map(|o| o.label.clone())
                                    .unwrap_or_else(|| id.clone()),
                                _ => "Choose…".to_string(),
                            };
                            (label, None)
                        }
                        SettingKind::Link => ("Open".to_string(), None),
                    };
                    let mut subtitle = format!("{} · {}", s.category, s.description);
                    if !applies {
                        subtitle.push_str(&format!(
                            " [needs Windows build {}+]",
                            s.min_build.unwrap_or(0)
                        ));
                    }
                    if s.risk != rusty_settings::model::Risk::Safe {
                        subtitle.push_str(&format!(" [{}]", s.risk));
                    }
                    rows.push(Row {
                        kind: RowKind::Setting(s.id.clone()),
                        title: s.title.clone(),
                        subtitle,
                        action_label,
                        secondary_label: None,
                        toggle_on,
                        enabled: applies,
                    });
                }
            }
            self.rows = rows;
            self.recreate_controls();
        }

        fn recreate_controls(&mut self) {
            for c in self.controls.drain(..) {
                unsafe {
                    DestroyWindow(c.title);
                    DestroyWindow(c.subtitle);
                    DestroyWindow(c.action);
                    if let Some(s) = c.secondary {
                        DestroyWindow(s);
                    }
                }
            }
            let static_class = win::wide("STATIC");
            let button_class = win::wide("BUTTON");
            for (i, row) in self.rows.iter().enumerate() {
                let title = create_control(
                    &static_class,
                    &row.title,
                    WS_CHILD | WS_VISIBLE | SS_LEFT,
                    self.panel,
                    0,
                    self.instance,
                );
                let subtitle = create_control(
                    &static_class,
                    &row.subtitle,
                    WS_CHILD | WS_VISIBLE | SS_LEFT,
                    self.panel,
                    0,
                    self.instance,
                );
                let action = create_control(
                    &button_class,
                    &row.action_label,
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                    self.panel,
                    ID_ACTION_BASE + i,
                    self.instance,
                );
                let secondary = row.secondary_label.as_ref().map(|label| {
                    create_control(
                        &button_class,
                        label,
                        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                        self.panel,
                        ID_SECONDARY_BASE + i,
                        self.instance,
                    )
                });
                unsafe {
                    SendMessageW(title, WM_SETFONT, self.font_bold as Wparam, 1);
                    SendMessageW(subtitle, WM_SETFONT, self.font as Wparam, 1);
                    SendMessageW(action, WM_SETFONT, self.font as Wparam, 1);
                    if let Some(s) = secondary {
                        SendMessageW(s, WM_SETFONT, self.font as Wparam, 1);
                    }
                    if !row.enabled {
                        EnableWindow(action, 0);
                    }
                }
                self.controls.push(RowControls {
                    title,
                    subtitle,
                    action,
                    secondary,
                });
            }
            self.update_scroll();
            self.layout_rows();
            unsafe { InvalidateRect(self.panel, std::ptr::null(), 1) };
        }

        fn content_height(&self) -> i32 {
            self.rows.len() as i32 * 72 + 16
        }

        fn panel_size(&self) -> (i32, i32) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.panel, &mut r) };
            (r.right - r.left, r.bottom - r.top)
        }

        fn update_scroll(&mut self) {
            let (_, h) = self.panel_size();
            let max_scroll = (self.content_height() - h).max(0);
            self.scroll = self.scroll.clamp(0, max_scroll);
            let info = ScrollInfo {
                size: std::mem::size_of::<ScrollInfo>() as u32,
                mask: SIF_RANGE | SIF_PAGE | SIF_POS,
                min: 0,
                max: self.content_height(),
                page: h.max(0) as u32,
                pos: self.scroll,
                track_pos: 0,
            };
            unsafe { SetScrollInfo(self.panel, SB_VERT, &info, 1) };
        }

        fn layout_rows(&self) {
            let (w, _) = self.panel_size();
            let btn_w = 150;
            let btn2_w = 90;
            for (i, c) in self.controls.iter().enumerate() {
                let y = 8 + i as i32 * 72 - self.scroll;
                let has_secondary = c.secondary.is_some();
                let text_w = w - btn_w - if has_secondary { btn2_w + 8 } else { 0 } - 48;
                unsafe {
                    MoveWindow(c.title, 16, y + 6, text_w.max(50), 22, 1);
                    MoveWindow(c.subtitle, 16, y + 30, text_w.max(50), 30, 1);
                    let action_x = w - btn_w - 16;
                    MoveWindow(c.action, action_x, y + 14, btn_w, 34, 1);
                    if let Some(s) = c.secondary {
                        MoveWindow(s, action_x - btn2_w - 8, y + 14, btn2_w, 34, 1);
                    }
                }
            }
        }

        fn layout_main(&mut self) {
            let mut r = Rect::default();
            unsafe { GetClientRect(self.hwnd, &mut r) };
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            unsafe {
                // Search + undo are positioned in run() via stored handles:
                // search_edit and status here; undo found by id in wnd proc.
                MoveWindow(self.search_edit, w - 380, 22, 240, 30, 1);
                MoveWindow(self.sidebar, 16, 84, 196, (h - 140).max(50), 1);
                MoveWindow(
                    self.panel,
                    228,
                    84,
                    (w - 244).max(100),
                    (h - 140).max(50),
                    1,
                );
                MoveWindow(self.status, 16, h - 42, (w - 32).max(50), 30, 1);
            }
            self.update_scroll();
            self.layout_rows();
        }

        fn on_action(&mut self, index: usize, secondary: bool) {
            let Some(row) = self.rows.get(index).cloned_kind() else {
                return;
            };
            match row {
                RowKind::Setting(id) => {
                    let Some(setting) = self.engine.catalog.get(&id).cloned() else {
                        return;
                    };
                    let result = match setting.kind {
                        SettingKind::Link => {
                            let uri = setting.uri.clone().unwrap_or_default();
                            win::open_uri(&uri).map(|()| format!("Opened {uri}"))
                        }
                        SettingKind::Toggle => {
                            let state = self.engine.state(&setting).unwrap_or(State::Unknown);
                            let next = if state == State::On { "off" } else { "on" };
                            self.engine
                                .apply_setting(&id, next, false)
                                .map(|o| outcome_text(&o))
                        }
                        SettingKind::Enum => {
                            let state = self.engine.state(&setting).unwrap_or(State::Unknown);
                            let current = match &state {
                                State::Enum(cur) => setting
                                    .options
                                    .iter()
                                    .position(|o| &o.id == cur)
                                    .map(|p| (p + 1) % setting.options.len())
                                    .unwrap_or(0),
                                _ => 0,
                            };
                            let next_id = setting.options[current].id.clone();
                            self.engine
                                .apply_setting(&id, &next_id, false)
                                .map(|o| outcome_text(&o))
                        }
                    };
                    match result {
                        Ok(msg) => {
                            win::notify_setting_change();
                            self.set_status(&msg);
                        }
                        Err(e) => self.set_status(&format!("Error: {e}")),
                    }
                }
                RowKind::Preset(id) => {
                    if secondary {
                        // Preview with confirm-to-apply.
                        let Some(preset) = self.engine.catalog.preset(&id).cloned() else {
                            return;
                        };
                        match self.engine.preset_preview(&preset) {
                            Ok(lines) => {
                                let text = format!(
                                    "{}\n\n{}\n\nApply this preset? (One Undo reverses all of it.)",
                                    preset.description,
                                    lines.join("\n")
                                );
                                let wtext = win::wide(&text);
                                let wcap = win::wide(&format!("Rusty Settings — {}", preset.title));
                                let rc = unsafe {
                                    MessageBoxW(
                                        self.hwnd,
                                        wtext.as_ptr(),
                                        wcap.as_ptr(),
                                        MB_OKCANCEL | MB_ICONINFORMATION,
                                    )
                                };
                                if rc != IDOK {
                                    self.set_status("Preset preview closed; nothing changed.");
                                    return;
                                }
                            }
                            Err(e) => {
                                self.set_status(&format!("Error: {e}"));
                                return;
                            }
                        }
                    }
                    match self.engine.apply_preset(&id, false) {
                        Ok(o) => {
                            win::notify_setting_change();
                            self.set_status(&outcome_text(&o));
                        }
                        Err(e) => self.set_status(&format!("Error: {e}")),
                    }
                }
            }
            unsafe { PostMessageW(self.hwnd, WM_APP_REFRESH, 0, 0) };
        }

        fn on_undo(&mut self) {
            match self.engine.undo_last() {
                Ok(o) => {
                    win::notify_setting_change();
                    self.set_status(&outcome_text(&o));
                }
                Err(e) => self.set_status(&format!("Undo: {e}")),
            }
            unsafe { PostMessageW(self.hwnd, WM_APP_REFRESH, 0, 0) };
        }
    }

    trait ClonedKind {
        fn cloned_kind(&self) -> Option<RowKind>;
    }
    impl ClonedKind for Option<&Row> {
        fn cloned_kind(&self) -> Option<RowKind> {
            self.map(|r| r.kind.clone())
        }
    }

    fn outcome_text(o: &rusty_settings::engine::ApplyOutcome) -> String {
        let mut s = format!(
            "{} — {} value(s) written & verified (undo batch #{}).",
            o.description, o.changed_values, o.batch_id
        );
        for note in &o.restart_notes {
            s.push(' ');
            s.push_str(note);
        }
        s
    }

    fn create_control(
        class: &[u16],
        text: &str,
        style: u32,
        parent: Hwnd,
        id: usize,
        instance: Hinstance,
    ) -> Hwnd {
        let wtext = win::wide(text);
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wtext.as_ptr(),
                style,
                0,
                0,
                10,
                10,
                parent,
                id as *mut c_void,
                instance,
                std::ptr::null_mut(),
            )
        }
    }

    unsafe fn app_from(hwnd: Hwnd) -> Option<&'static mut App> {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        if ptr == 0 {
            None
        } else {
            Some(&mut *(ptr as *mut App))
        }
    }

    unsafe extern "system" fn panel_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        match msg {
            WM_COMMAND => {
                // Forward row button clicks to the main window handler.
                let parent = GetParent(hwnd);
                SendMessageW(parent, WM_COMMAND, w, l)
            }
            WM_VSCROLL | WM_MOUSEWHEEL => {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(parent) {
                    let (_, page_h) = app.panel_size();
                    let delta = match msg {
                        WM_MOUSEWHEEL => {
                            let d = ((w >> 16) & 0xffff) as i16 as i32;
                            -d / 120 * 56
                        }
                        _ => match (w & 0xffff) as u32 {
                            0 => -56,                                             // SB_LINEUP
                            1 => 56,                                              // SB_LINEDOWN
                            2 => -page_h,                                         // SB_PAGEUP
                            3 => page_h,                                          // SB_PAGEDOWN
                            5 => ((w >> 16) & 0xffff) as i16 as i32 - app.scroll, // thumb
                            _ => 0,
                        },
                    };
                    app.scroll += delta;
                    app.update_scroll();
                    app.layout_rows();
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }
                0
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(parent) {
                    let hdc = w as Hdc;
                    SetBkMode(hdc, 1); // TRANSPARENT
                    SetTextColor(hdc, col_text());
                    return app.brush_panel as Lresult;
                }
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_DRAWITEM => {
                let parent = GetParent(hwnd);
                if let Some(app) = app_from(parent) {
                    let item = &*(l as *const DrawItemStruct);
                    draw_button(app, item);
                    return 1;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    fn draw_button(app: &App, item: &DrawItemStruct) {
        let id = item.ctl_id as usize;
        let (label, toggle_on, enabled) = if id == ID_UNDO {
            ("Undo".to_string(), None, true)
        } else if id >= ID_SECONDARY_BASE {
            let i = id - ID_SECONDARY_BASE;
            match app.rows.get(i) {
                Some(r) => (
                    r.secondary_label.clone().unwrap_or_default(),
                    None,
                    r.enabled,
                ),
                None => return,
            }
        } else if id >= ID_ACTION_BASE {
            let i = id - ID_ACTION_BASE;
            match app.rows.get(i) {
                Some(r) => (r.action_label.clone(), r.toggle_on, r.enabled),
                None => return,
            }
        } else {
            return;
        };
        let hdc = item.hdc;
        let rc = item.rc_item;
        unsafe {
            FillRect(hdc, &rc, app.brush_panel);
            let pressed = item.item_state & 0x0001 != 0; // ODS_SELECTED
            let fill = if !enabled {
                col_off()
            } else if toggle_on == Some(true) {
                col_accent()
            } else if pressed {
                rgb(74, 68, 60)
            } else {
                rgb(58, 53, 47)
            };
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(0, 1, fill);
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            if let Some(on) = toggle_on {
                // Pill toggle: track + knob, label to the left inside.
                let track_w = 52;
                let track_x = rc.right - track_w - 6;
                let track_y = rc.top + 6;
                let track_h = rc.bottom - rc.top - 12;
                RoundRect(
                    hdc,
                    track_x,
                    track_y,
                    track_x + track_w,
                    track_y + track_h,
                    track_h,
                    track_h,
                );
                let knob_d = track_h - 6;
                let knob_x = if on {
                    track_x + track_w - knob_d - 3
                } else {
                    track_x + 3
                };
                let knob_brush = CreateSolidBrush(rgb(255, 255, 255));
                SelectObject(hdc, knob_brush);
                Ellipse(
                    hdc,
                    knob_x,
                    track_y + 3,
                    knob_x + knob_d,
                    track_y + 3 + knob_d,
                );
                DeleteObject(knob_brush);
                // ON/OFF text left of the pill.
                SetBkMode(hdc, 1);
                SetTextColor(hdc, if enabled { col_text() } else { col_muted() });
                SelectObject(hdc, app.font);
                let wlabel = win::wide(&label);
                let mut text_rc = Rect {
                    left: rc.left + 4,
                    top: rc.top,
                    right: track_x - 6,
                    bottom: rc.bottom,
                };
                // DT_RIGHT | DT_VCENTER | DT_SINGLELINE
                DrawTextW(
                    hdc,
                    wlabel.as_ptr(),
                    -1,
                    &mut text_rc,
                    0x0002 | 0x0004 | 0x0020,
                );
            } else {
                RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, 12, 12);
                SetBkMode(hdc, 1);
                SetTextColor(hdc, if enabled { col_text() } else { col_muted() });
                SelectObject(hdc, app.font);
                let wlabel = win::wide(&label);
                let mut text_rc = rc;
                // DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS
                DrawTextW(
                    hdc,
                    wlabel.as_ptr(),
                    -1,
                    &mut text_rc,
                    0x0001 | 0x0004 | 0x0020 | 0x8000,
                );
            }
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
            DeleteObject(brush);
            DeleteObject(pen);
        }
    }

    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            WM_SIZE => {
                if let Some(app) = app_from(hwnd) {
                    app.layout_main();
                    // Undo button lives on the main window; keep it top-right.
                    let mut r = Rect::default();
                    GetClientRect(hwnd, &mut r);
                    if let Some(undo) = find_undo(hwnd) {
                        MoveWindow(undo, r.right - 124, 22, 108, 30, 1);
                    }
                }
                0
            }
            WM_APP_REFRESH => {
                if let Some(app) = app_from(hwnd) {
                    app.build_rows();
                }
                0
            }
            WM_COMMAND => {
                let id = w & 0xffff;
                let code = ((w >> 16) & 0xffff) as u32;
                if let Some(app) = app_from(hwnd) {
                    if (id == ID_SEARCH && code == EN_CHANGE)
                        || (id == ID_SIDEBAR && code == LBN_SELCHANGE)
                    {
                        app.scroll = 0;
                        app.build_rows();
                    } else if id == ID_UNDO {
                        app.on_undo();
                    } else if id >= ID_SECONDARY_BASE {
                        app.on_action(id - ID_SECONDARY_BASE, true);
                    } else if id >= ID_ACTION_BASE {
                        app.on_action(id - ID_ACTION_BASE, false);
                    }
                }
                0
            }
            WM_MOUSEWHEEL => {
                if let Some(app) = app_from(hwnd) {
                    SendMessageW(app.panel, WM_MOUSEWHEEL, w, l);
                }
                0
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORBTN
            | WM_CTLCOLORMSGBOX => {
                if let Some(app) = app_from(hwnd) {
                    let hdc = w as Hdc;
                    SetBkMode(hdc, 1);
                    SetTextColor(hdc, col_text());
                    SetBkColor(hdc, col_panel());
                    return app.brush_bg as Lresult;
                }
                DefWindowProcW(hwnd, msg, w, l)
            }
            WM_DRAWITEM => {
                if let Some(app) = app_from(hwnd) {
                    let item = &*(l as *const DrawItemStruct);
                    draw_button(app, item);
                    return 1;
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }

    // The undo button handle is stashed in a thread-local for WM_SIZE.
    thread_local! {
        static UNDO_HWND: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    fn find_undo(_parent: Hwnd) -> Option<Hwnd> {
        let v = UNDO_HWND.with(|c| c.get());
        if v == 0 {
            None
        } else {
            Some(v as Hwnd)
        }
    }

    fn make_font(size: i32, weight: i32) -> Hfont {
        let face = win::wide("Segoe UI");
        unsafe {
            CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            )
        }
    }

    // MAKEINTRESOURCE: Win32 resource ids are integers cast to pointers.
    #[allow(clippy::manual_dangling_ptr)]
    pub fn run() {
        let catalog = match Catalog::embedded() {
            Ok(c) => c,
            Err(e) => {
                let text = win::wide(&format!("Catalog error: {e}"));
                let cap = win::wide("Rusty Settings");
                unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x10) };
                return;
            }
        };
        let build = win::windows_build();
        let build = if build == 0 {
            rusty_settings::DEFAULT_MOCK_BUILD
        } else {
            build
        };
        let history_path = default_state_dir().join("history.json");
        let engine = match Engine::new(catalog, RegistryBackend, history_path, build) {
            Ok(e) => e,
            Err(e) => {
                let text = win::wide(&format!("Startup error: {e}"));
                let cap = win::wide("Rusty Settings");
                unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x10) };
                return;
            }
        };

        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let brush_bg = CreateSolidBrush(col_bg());
            let brush_panel = CreateSolidBrush(col_panel());

            // Icon from embedded resource (id 1) if present, else default.
            let mut icon = LoadIconW(instance, 1usize as *const u16);
            if icon.is_null() {
                icon = LoadIconW(std::ptr::null_mut(), 32512usize as *const u16);
            }
            let cursor = LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16);

            let class_name = win::wide("RustySettingsMain");
            let cls = WndClassExW {
                size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0x0003, // CS_HREDRAW | CS_VREDRAW
                wnd_proc: Some(wnd_proc),
                cls_extra: 0,
                wnd_extra: 0,
                instance,
                icon,
                cursor,
                background: brush_bg,
                menu_name: std::ptr::null(),
                class_name: class_name.as_ptr(),
                icon_sm: icon,
            };
            RegisterClassExW(&cls);

            let panel_class_name = win::wide("RustySettingsPanel");
            let panel_cls = WndClassExW {
                size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0x0003,
                wnd_proc: Some(panel_proc),
                cls_extra: 0,
                wnd_extra: 0,
                instance,
                icon: std::ptr::null_mut(),
                cursor,
                background: brush_panel,
                menu_name: std::ptr::null(),
                class_name: panel_class_name.as_ptr(),
                icon_sm: std::ptr::null_mut(),
            };
            RegisterClassExW(&panel_cls);

            let title = win::wide("Rusty Settings");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1020,
                700,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                return;
            }
            // Dark title bar (Windows 10 20H1+ / 11).
            let dark: i32 = 1;
            DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);

            let font = make_font(15, 400);
            let font_bold = make_font(16, 600);
            let font_title = make_font(26, 700);

            let static_class = win::wide("STATIC");
            let edit_class = win::wide("EDIT");
            let list_class = win::wide("LISTBOX");
            let button_class = win::wide("BUTTON");

            let title_ctl = create_control(
                &static_class,
                "Rusty Settings",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                0,
                instance,
            );
            MoveWindow(title_ctl, 16, 12, 300, 36, 1);
            SendMessageW(title_ctl, WM_SETFONT, font_title as Wparam, 1);

            let subtitle_ctl = create_control(
                &static_class,
                "Fast, safe Windows tweaks — every change is undoable. HKCU only, no admin.",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                0,
                instance,
            );
            MoveWindow(subtitle_ctl, 16, 50, 560, 22, 1);
            SendMessageW(subtitle_ctl, WM_SETFONT, font as Wparam, 1);

            let search_edit = create_control(
                &edit_class,
                "",
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
                hwnd,
                ID_SEARCH,
                instance,
            );
            SendMessageW(search_edit, WM_SETFONT, font as Wparam, 1);
            let dark_theme = win::wide("DarkMode_Explorer");
            SetWindowTheme(search_edit, dark_theme.as_ptr(), std::ptr::null());

            let undo = create_control(
                &button_class,
                "Undo",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_UNDO,
                instance,
            );
            SendMessageW(undo, WM_SETFONT, font as Wparam, 1);
            UNDO_HWND.with(|c| c.set(undo as usize));

            let sidebar = create_control(
                &list_class,
                "",
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
                hwnd,
                ID_SIDEBAR,
                instance,
            );
            SendMessageW(sidebar, WM_SETFONT, font as Wparam, 1);
            SetWindowTheme(sidebar, dark_theme.as_ptr(), std::ptr::null());

            let panel = CreateWindowExW(
                0,
                panel_class_name.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL,
                228,
                84,
                760,
                560,
                hwnd,
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );

            let status = create_control(
                &static_class,
                "Ready. Toggle a setting, or pick a preset. Undo reverses the last change exactly.",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                0,
                instance,
            );
            SendMessageW(status, WM_SETFONT, font as Wparam, 1);

            let mut categories = vec!["All".to_string()];
            categories.extend(engine.catalog.categories());
            categories.push("Presets".to_string());
            for cat in &categories {
                let w = win::wide(cat);
                SendMessageW(sidebar, LB_ADDSTRING, 0, w.as_ptr() as Lparam);
            }
            SendMessageW(sidebar, LB_SETCURSEL, 0, 0);

            let mut app = Box::new(App {
                engine,
                hwnd,
                panel,
                search_edit,
                sidebar,
                status,
                categories,
                rows: Vec::new(),
                controls: Vec::new(),
                scroll: 0,
                instance,
                font,
                font_bold,
                brush_bg,
                brush_panel,
            });
            let app_ptr = &mut *app as *mut App;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);
            // Header controls painted once before userdata was set (default
            // colours); force a repaint so dark-theme colours apply.
            for ctl in [title_ctl, subtitle_ctl, status, sidebar, search_edit] {
                InvalidateRect(ctl, std::ptr::null(), 1);
            }
            InvalidateRect(hwnd, std::ptr::null(), 1);
            app.layout_main();
            MoveWindow(undo, 1020 - 140, 22, 108, 30, 1);
            app.build_rows();
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut msg = Msg {
                hwnd: std::ptr::null_mut(),
                message: 0,
                wparam: 0,
                lparam: 0,
                time: 0,
                pt_x: 0,
                pt_y: 0,
                private: 0,
            };
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // app Box dropped here after the message loop ends.
            drop(app);
        }
    }
}

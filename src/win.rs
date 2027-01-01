//! Direct Win32 FFI - no `windows` crate, keeping the binary small.
//! Only HKCU is ever touched (v1 safety rule, enforced by catalog validation).
#![cfg(windows)]

use crate::model::{Value, ValueKind};
use std::ffi::c_void;

type Hkey = *mut c_void;
const HKEY_CURRENT_USER: Hkey = 0x8000_0001usize as Hkey;
const HKEY_LOCAL_MACHINE: Hkey = 0x8000_0002usize as Hkey;
const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;
const ERROR_SUCCESS: i32 = 0;
const ERROR_FILE_NOT_FOUND: i32 = 2;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        hkey: Hkey,
        sub_key: *const u16,
        options: u32,
        sam: u32,
        result: *mut Hkey,
    ) -> i32;
    fn RegCreateKeyExW(
        hkey: Hkey,
        sub_key: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        security: *mut c_void,
        result: *mut Hkey,
        disposition: *mut u32,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: *mut u32,
        ty: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: u32,
        ty: u32,
        data: *const u8,
        data_len: u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: Hkey, value_name: *const u16) -> i32;
    fn RegCloseKey(hkey: Hkey) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut c_void,
        operation: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> *mut c_void;
}

#[link(name = "user32")]
extern "system" {
    fn SendMessageTimeoutW(
        hwnd: *mut c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
        flags: u32,
        timeout: u32,
        result: *mut usize,
    ) -> isize;
}

#[repr(C)]
struct OsVersionInfoW {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
}

/// C:\Windows\System32. Not from %SystemRoot%, which whoever starts the app
/// can change.
pub fn system_dir() -> std::path::PathBuf {
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return std::path::PathBuf::from(r"C:\Windows\System32");
    }
    String::from_utf16_lossy(&buf[..len]).into()
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Empty value name = the key's (Default) value; pass NULL for that.
fn name_ptr(w: &[u16], name: &str) -> *const u16 {
    if name.is_empty() {
        std::ptr::null()
    } else {
        w.as_ptr()
    }
}

struct Key(Hkey);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn open_key(key: &str, write: bool, create: bool) -> Result<Option<Key>, String> {
    // HKLM\... keys (admin catalog entries) are READ-only here so state
    // can be displayed; writes wait for the elevated helper (v3.1).
    let (hive, sub) = match key.strip_prefix("HKLM\\") {
        Some(rest) => {
            if write || create {
                return Err(format!(
                    "HKLM\\{rest}: admin write blocked until the elevated helper (v3.1)"
                ));
            }
            (HKEY_LOCAL_MACHINE, rest)
        }
        None => (HKEY_CURRENT_USER, key),
    };
    let wkey = wide(sub);
    let mut handle: Hkey = std::ptr::null_mut();
    let rc = unsafe {
        if create {
            RegCreateKeyExW(
                hive,
                wkey.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_READ | KEY_WRITE,
                std::ptr::null_mut(),
                &mut handle,
                std::ptr::null_mut(),
            )
        } else {
            RegOpenKeyExW(
                hive,
                wkey.as_ptr(),
                0,
                if write {
                    KEY_READ | KEY_WRITE
                } else {
                    KEY_READ
                },
                &mut handle,
            )
        }
    };
    match rc {
        ERROR_SUCCESS => Ok(Some(Key(handle))),
        ERROR_FILE_NOT_FOUND => Ok(None),
        _ => Err(format!("open {key}: Windows error {rc}")),
    }
}

pub fn reg_read(key: &str, value_name: &str) -> Result<Option<Value>, String> {
    let Some(handle) = open_key(key, false, false)? else {
        return Ok(None);
    };
    let wname = wide(value_name);
    let mut ty: u32 = 0;
    let mut len: u32 = 0;
    let rc = unsafe {
        RegQueryValueExW(
            handle.0,
            name_ptr(&wname, value_name),
            std::ptr::null_mut(),
            &mut ty,
            std::ptr::null_mut(),
            &mut len,
        )
    };
    match rc {
        ERROR_SUCCESS => {}
        ERROR_FILE_NOT_FOUND => return Ok(None),
        _ => {
            return Err(format!(
                "query HKCU\\{key}\\{value_name}: Windows error {rc}"
            ))
        }
    }
    let mut buf = vec![0u8; len as usize];
    let rc = unsafe {
        RegQueryValueExW(
            handle.0,
            name_ptr(&wname, value_name),
            std::ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!(
            "read HKCU\\{key}\\{value_name}: Windows error {rc}"
        ));
    }
    buf.truncate(len as usize);
    match ty {
        REG_DWORD => {
            if buf.len() < 4 {
                return Err(format!("HKCU\\{key}\\{value_name}: short DWORD"));
            }
            Ok(Some(Value::Dword(u32::from_le_bytes([
                buf[0], buf[1], buf[2], buf[3],
            ]))))
        }
        REG_SZ => {
            // chunks_exact keeps compatibility with older stable Rust.
            #[allow(clippy::chunks_exact_to_as_chunks)]
            let units: Vec<u16> = buf
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            let text = String::from_utf16_lossy(&units);
            Ok(Some(Value::Text(text.trim_end_matches('\0').to_string())))
        }
        other => Err(format!(
            "HKCU\\{key}\\{value_name}: unsupported registry type {other}"
        )),
    }
}

pub fn reg_write(
    key: &str,
    value_name: &str,
    kind: ValueKind,
    value: &Value,
) -> Result<(), String> {
    let handle =
        open_key(key, true, true)?.ok_or_else(|| format!("create HKCU\\{key}: key not created"))?;
    let wname = wide(value_name);
    let (ty, data): (u32, Vec<u8>) = match (kind, value) {
        (ValueKind::Dword, Value::Dword(n)) => (REG_DWORD, n.to_le_bytes().to_vec()),
        (ValueKind::String, Value::Text(s)) => {
            let w = wide(s);
            let mut bytes = Vec::with_capacity(w.len() * 2);
            for unit in w {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            (REG_SZ, bytes)
        }
        _ => return Err(format!("value {value} does not match kind {kind:?}")),
    };
    let rc = unsafe {
        RegSetValueExW(
            handle.0,
            name_ptr(&wname, value_name),
            0,
            ty,
            data.as_ptr(),
            data.len() as u32,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!(
            "write HKCU\\{key}\\{value_name}: Windows error {rc}"
        ));
    }
    Ok(())
}

pub fn reg_delete(key: &str, value_name: &str) -> Result<(), String> {
    let Some(handle) = open_key(key, true, false)? else {
        return Ok(()); // key absent => value absent
    };
    let wname = wide(value_name);
    let rc = unsafe { RegDeleteValueW(handle.0, name_ptr(&wname, value_name)) };
    match rc {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        _ => Err(format!(
            "delete HKCU\\{key}\\{value_name}: Windows error {rc}"
        )),
    }
}

/// Real Windows build number (e.g. 22631, 26100) via RtlGetVersion,
/// which is not subject to compatibility shims.
pub fn windows_build() -> u32 {
    let mut info = OsVersionInfoW {
        size: std::mem::size_of::<OsVersionInfoW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
    };
    let rc = unsafe { RtlGetVersion(&mut info) };
    if rc == 0 && info.build > 0 {
        info.build
    } else {
        0
    }
}

/// Open an ms-settings: deep link in the native Settings app.
pub fn open_uri(uri: &str) -> Result<(), String> {
    let wop = wide("open");
    let wuri = wide(uri);
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wop.as_ptr(),
            wuri.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    if (rc as usize) > 32 {
        Ok(())
    } else {
        Err(format!(
            "could not open {uri} (ShellExecute code {})",
            rc as usize
        ))
    }
}

/// Settings whose change Windows only picks up after a theme broadcast.
/// ONLY these may trigger notify_setting_change(): broadcasting
/// WM_SETTINGCHANGE makes Explorer and every app refresh, which lags the
/// whole system when done for ordinary toggles (v1 bug, fixed in v1.1).
pub fn is_theme_setting(id: &str) -> bool {
    crate::is_theme_setting(id)
}

/// Broadcast WM_SETTINGCHANGE so Explorer/apps pick up theme-type changes.
/// Call ONLY when is_theme_setting() is true for a changed setting.
/// Best-effort; never blocks long (100 ms timeout).
pub fn notify_setting_change() {
    const HWND_BROADCAST: *mut c_void = 0xffffusize as *mut c_void;
    const WM_SETTINGCHANGE: u32 = 0x001A;
    const SMTO_ABORTIFHUNG: u32 = 0x0002;
    let area = wide("ImmersiveColorSet");
    let mut result: usize = 0;
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            area.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            100,
            &mut result,
        );
    }
}

// --- v4.4 extras: Efficiency Mode, battery, hot corners, mic hotkey ---

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn SetProcessInformation(process: *mut c_void, class: i32, info: *mut c_void, size: u32)
        -> i32;
    fn SetPriorityClass(process: *mut c_void, class: u32) -> i32;
    fn GetSystemPowerStatus(status: *mut u8) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn GetCursorPos(point: *mut i32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SendInput(count: u32, inputs: *const u8, size: i32) -> u32;
    fn RegisterHotKey(hwnd: *mut c_void, id: i32, modifiers: u32, vk: u32) -> i32;
    fn GetMessageW(msg: *mut u8, hwnd: *mut c_void, min: u32, max: u32) -> i32;
}

/// Efficiency Mode (EcoQoS) for one process. eco=false restores the
/// default QoS + normal priority: fully reversible, no admin for own
/// user's processes.
pub fn set_efficiency_mode(pid: u32, eco: bool) -> Result<(), String> {
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    const PROCESS_POWER_THROTTLING: i32 = 4;
    const EXECUTION_SPEED: u32 = 1;
    #[repr(C)]
    struct PowerThrottling {
        version: u32,
        control_mask: u32,
        state_mask: u32,
    }
    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return Err(format!("could not open process {pid}"));
        }
        let mut state = PowerThrottling {
            version: 1,
            control_mask: EXECUTION_SPEED,
            state_mask: if eco { EXECUTION_SPEED } else { 0 },
        };
        let ok = SetProcessInformation(
            handle,
            PROCESS_POWER_THROTTLING,
            &mut state as *mut _ as *mut c_void,
            std::mem::size_of::<PowerThrottling>() as u32,
        );
        // EcoQoS pairs with idle priority; restore normal on the way back.
        SetPriorityClass(handle, if eco { 0x40 } else { 0x20 });
        CloseHandle(handle);
        if ok != 0 {
            Ok(())
        } else {
            Err(format!("Windows refused Efficiency Mode for process {pid}"))
        }
    }
}

/// Battery percent 0..100, None on desktops / unknown.
pub fn battery_percent() -> Option<u8> {
    let mut status = [0u8; 12];
    let ok = unsafe { GetSystemPowerStatus(status.as_mut_ptr()) };
    // status[2] = BatteryLifePercent, 255 = unknown.
    if ok != 0 && status[2] != 255 {
        Some(status[2].min(100))
    } else {
        None
    }
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut point = [0i32; 2];
    if unsafe { GetCursorPos(point.as_mut_ptr()) } != 0 {
        Some((point[0], point[1]))
    } else {
        None
    }
}

pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) }
}

/// Press and release a Win+key chord (hot corners).
pub fn send_win_chord(vk: u16) {
    const VK_LWIN: u16 = 0x5B;
    const KEYUP: u32 = 2;
    fn key_input(vk: u16, flags: u32) -> [u8; 40] {
        // INPUT { type=INPUT_KEYBOARD(1), KEYBDINPUT { wVk, wScan, dwFlags, time, dwExtraInfo } }
        let mut input = [0u8; 40];
        input[0..4].copy_from_slice(&1u32.to_le_bytes());
        input[8..10].copy_from_slice(&vk.to_le_bytes());
        input[12..16].copy_from_slice(&flags.to_le_bytes());
        input
    }
    let inputs = [
        key_input(VK_LWIN, 0),
        key_input(vk, 0),
        key_input(vk, KEYUP),
        key_input(VK_LWIN, KEYUP),
    ];
    unsafe {
        SendInput(4, inputs.as_ptr() as *const u8, 40);
    }
}

/// Blocking Ctrl+Shift+M loop for the global mic-mute hotkey. Calls
/// `on_hotkey` per press. Err if another app already owns the chord.
pub fn mic_hotkey_loop(mut on_hotkey: impl FnMut()) -> Result<(), String> {
    const MOD_CONTROL: u32 = 2;
    const MOD_SHIFT: u32 = 4;
    const MOD_NOREPEAT: u32 = 0x4000;
    const WM_HOTKEY: u32 = 0x0312;
    unsafe {
        if RegisterHotKey(
            std::ptr::null_mut(),
            1,
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            0x4D, // M
        ) == 0
        {
            return Err("Ctrl+Shift+M is already taken by another app".into());
        }
        let mut msg = [0u8; 48];
        loop {
            let rc = GetMessageW(msg.as_mut_ptr(), std::ptr::null_mut(), 0, 0);
            if rc <= 0 {
                break;
            }
            let message = u32::from_le_bytes([msg[8], msg[9], msg[10], msg[11]]);
            if message == WM_HOTKEY {
                on_hotkey();
            }
        }
    }
    Ok(())
}

// --- Clipboard read (history watcher) + registry enum/binary (startup) ---

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd: *mut c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn GetClipboardData(format: u32) -> *mut c_void;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalLock(handle: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(handle: *mut c_void) -> i32;
    fn GlobalSize(handle: *mut c_void) -> usize;
}

fn clipboard_bytes(format: u32) -> Option<Vec<u8>> {
    unsafe {
        if IsClipboardFormatAvailable(format) == 0 || OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(format);
        let bytes = if handle.is_null() {
            None
        } else {
            let ptr = GlobalLock(handle) as *const u8;
            if ptr.is_null() {
                None
            } else {
                let size = GlobalSize(handle);
                let bytes = std::slice::from_raw_parts(ptr, size).to_vec();
                GlobalUnlock(handle);
                Some(bytes)
            }
        };
        CloseClipboard();
        bytes
    }
}

/// Clipboard text (CF_UNICODETEXT), None when the clipboard holds
/// something else (image, files...).
pub fn clipboard_text() -> Option<String> {
    let bytes = clipboard_bytes(13)?;
    let wide: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|c| *c != 0)
        .collect();
    let text = String::from_utf16_lossy(&wide);
    (!text.trim().is_empty()).then_some(text)
}

/// Clipboard screenshot as DIB bytes (CF_DIB), None when no image.
pub fn clipboard_dib() -> Option<Vec<u8>> {
    clipboard_bytes(8).filter(|b| b.len() > 40)
}

#[link(name = "advapi32")]
extern "system" {
    fn RegEnumValueW(
        hkey: Hkey,
        index: u32,
        value_name: *mut u16,
        value_name_len: *mut u32,
        reserved: *mut u32,
        ty: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
}

/// All (name, string value) pairs under a key; HKLM read-only as usual.
pub fn reg_enum_strings(key: &str) -> Vec<(String, String)> {
    let Ok(Some(handle)) = open_key(key, false, false) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for index in 0..512u32 {
        let mut name = [0u16; 512];
        let mut name_len = name.len() as u32;
        let mut ty = 0u32;
        let mut data = [0u8; 4096];
        let mut data_len = data.len() as u32;
        let rc = unsafe {
            RegEnumValueW(
                handle.0,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                std::ptr::null_mut(),
                &mut ty,
                data.as_mut_ptr(),
                &mut data_len,
            )
        };
        if rc != ERROR_SUCCESS {
            break;
        }
        if ty == REG_SZ || ty == 2 {
            // REG_SZ / REG_EXPAND_SZ
            let wide: Vec<u16> = data[..data_len as usize]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|c| *c != 0)
                .collect();
            out.push((
                String::from_utf16_lossy(&name[..name_len as usize]),
                String::from_utf16_lossy(&wide),
            ));
        }
    }
    out
}

/// Raw binary value (StartupApproved state), HKCU or HKLM read.
pub fn reg_read_binary(key: &str, value_name: &str) -> Option<Vec<u8>> {
    let handle = open_key(key, false, false).ok()??;
    let wname = wide(value_name);
    let mut ty = 0u32;
    let mut data = [0u8; 64];
    let mut len = data.len() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            handle.0,
            name_ptr(&wname, value_name),
            std::ptr::null_mut(),
            &mut ty,
            data.as_mut_ptr(),
            &mut len,
        )
    };
    (rc == ERROR_SUCCESS).then(|| data[..len as usize].to_vec())
}

/// Write a binary value under HKCU (StartupApproved enable/disable).
pub fn reg_write_binary(key: &str, value_name: &str, bytes: &[u8]) -> Result<(), String> {
    let handle = open_key(key, true, true)?.ok_or("could not create key")?;
    let wname = wide(value_name);
    let rc = unsafe {
        RegSetValueExW(
            handle.0,
            name_ptr(&wname, value_name),
            0,
            3, // REG_BINARY
            bytes.as_ptr(),
            bytes.len() as u32,
        )
    };
    if rc == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "write HKCU\\{key}\\{value_name}: Windows error {rc}"
        ))
    }
}

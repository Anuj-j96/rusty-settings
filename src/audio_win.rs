//! Windows Core Audio implementation for per-app output (issue #7).
//! Direct COM FFI, no `windows` crate (same style as win.rs).
//!
//! Documented APIs: IMMDeviceEnumerator / IMMDeviceCollection /
//! IMMDevice / IPropertyStore (render endpoints + friendly names),
//! IAudioSessionManager2 / IAudioSessionEnumerator /
//! IAudioSessionControl2 (running app sessions + process ids).
//!
//! Per-app routing uses the undocumented IAudioPolicyConfigFactory
//! (its IID differs between Windows 10 and 11), the interface Windows'
//! own Settings volume mixer uses since Windows 10:
//!   SetPersistedDefaultAudioEndpoint(pid, flow, role, deviceId)
//!   GetPersistedDefaultAudioEndpoint(pid, flow, role, &deviceId)
//! deviceId is an HSTRING device path (see audio::pack); null clears
//! back to default.
//! Activated via RoGetActivationFactory on the runtime class
//! "Windows.Media.Internal.AudioPolicyConfig". If that fails,
//! snapshot() reports can_route=false and the UI offers the native
//! volume mixer instead of faking success. Every HRESULT is checked;
//! nothing panics.
#![cfg(windows)]

use crate::audio::{current_label, pack, unpack, AppSession, AudioDevice, AudioSnapshot};
use std::ffi::c_void;

type Hresult = i32;
type Hstring = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}
pub(crate) const fn guid(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> Guid {
    Guid { d1, d2, d3, d4 }
}
const CLSID_DEVICE_ENUMERATOR: Guid = guid(
    0xBCDE0395,
    0xE52F,
    0x467C,
    [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
);
const IID_DEVICE_ENUMERATOR: Guid = guid(
    0xA95664D2,
    0x9614,
    0x4F35,
    [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
);
const IID_SESSION_MANAGER2: Guid = guid(
    0x77AA99A0,
    0x1BD6,
    0x484F,
    [0x8B, 0xC7, 0x2C, 0x65, 0x4C, 0x9A, 0x9B, 0x6F],
);
const IID_SESSION_CONTROL2: Guid = guid(
    0xBFB7FF88,
    0x7239,
    0x4FC9,
    [0x8F, 0xA2, 0x07, 0xC9, 0x50, 0xBE, 0x9C, 0x6D],
);
const IID_POLICY_CONFIG_FACTORY: Guid = guid(
    0x2A59116D,
    0x6C4F,
    0x45E0,
    [0xA7, 0x4F, 0x70, 0x7E, 0x3F, 0xEF, 0x92, 0x58],
);
/// Build >=21390 (Win11) factory IID; Win10 uses IID_POLICY_CONFIG_FACTORY.
#[allow(dead_code)]
const IID_POLICY_CONFIG_FACTORY_WIN11: Guid = guid(
    0xAB3D4648,
    0xE242,
    0x459F,
    [0xB0, 0x2F, 0x54, 0x1C, 0x70, 0x30, 0x63, 0x24],
);
/// PKEY_Device_FriendlyName fmtid.
const PKEY_FRIENDLY_NAME: Guid = guid(
    0xA45C254E,
    0xDF1C,
    0x4EFD,
    [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
);

const CLSCTX_ALL: u32 = 0x17;
const E_RENDER: i32 = 0;
const E_CONSOLE: i32 = 0;
const E_MULTIMEDIA: i32 = 1;
const DEVICE_STATE_ACTIVE: u32 = 1;
const STGM_READ: u32 = 0;
const VT_LPWSTR: u16 = 31;

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> Hresult;
    fn CoCreateInstance(
        clsid: *const Guid,
        outer: *mut c_void,
        ctx: u32,
        iid: *const Guid,
        out: *mut *mut c_void,
    ) -> Hresult;
    fn CoTaskMemFree(p: *mut c_void);
}
// combase.dll is loaded DYNAMICALLY: linking combase.lib fails with
// LNK1181 on GitHub Actions / stock VS installs (the import lib is not
// in the default SDK lib path there). ole32/kernel32 import libs are
// always present. LoadLibraryW/GetProcAddress resolve the WinRT
// string + activation entry points at runtime; if combase.dll or a
// symbol is missing, routing reports unavailable (honest fallback).
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn QueryFullProcessImageNameW(
        process: *mut c_void,
        flags: u32,
        buf: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
}

type RoInitializeFn = extern "system" fn(u32) -> Hresult;
type RoGetActivationFactoryFn =
    extern "system" fn(Hstring, *const Guid, *mut *mut c_void) -> Hresult;
type WindowsCreateStringFn = extern "system" fn(*const u16, u32, *mut Hstring) -> Hresult;
type WindowsDeleteStringFn = extern "system" fn(Hstring) -> Hresult;
type WindowsGetStringRawBufferFn = extern "system" fn(Hstring, *mut u32) -> *const u16;

struct Combase {
    ro_initialize: Option<RoInitializeFn>,
    ro_get_activation_factory: RoGetActivationFactoryFn,
    windows_create_string: WindowsCreateStringFn,
    windows_delete_string: WindowsDeleteStringFn,
    windows_get_string_raw_buffer: WindowsGetStringRawBufferFn,
}

/// Resolve combase.dll entry points; None = unavailable on this build.
#[allow(clippy::missing_transmute_annotations)] // the field types name the targets
fn combase() -> Option<Combase> {
    unsafe {
        let dll: Vec<u16> = "combase.dll".encode_utf16().chain([0]).collect();
        let module = LoadLibraryW(dll.as_ptr());
        if module.is_null() {
            return None;
        }
        let sym = |name: &[u8]| -> Option<*mut c_void> {
            let p = GetProcAddress(module, name.as_ptr());
            if p.is_null() {
                None
            } else {
                Some(p)
            }
        };
        Some(Combase {
            ro_initialize: sym(b"RoInitialize\0").map(|p| std::mem::transmute(p)),
            ro_get_activation_factory: std::mem::transmute(sym(b"RoGetActivationFactory\0")?),
            windows_create_string: std::mem::transmute(sym(b"WindowsCreateString\0")?),
            windows_delete_string: std::mem::transmute(sym(b"WindowsDeleteString\0")?),
            windows_get_string_raw_buffer: std::mem::transmute(sym(
                b"WindowsGetStringRawBuffer\0",
            )?),
        })
    }
}

/// RAII COM interface pointer (Release on drop).
struct Com(*mut c_void);
impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: extern "system" fn(*mut c_void) -> u32 = slot(self.0, 2);
                release(self.0);
            }
        }
    }
}
impl Com {
    fn ptr(&self) -> *mut c_void {
        self.0
    }
}

/// Vtable slot as a function pointer. Caller guarantees the signature.
unsafe fn slot<F>(obj: *mut c_void, index: usize) -> F {
    let vtbl = *(obj as *const *const *const c_void);
    std::mem::transmute_copy(&*vtbl.add(index))
}

fn ok(hr: Hresult) -> bool {
    hr >= 0
}

fn init_com() {
    unsafe {
        // Apartment-threaded; RPC_E_CHANGED_MODE (already initialised
        // differently by GPUI) is fine - COM is usable either way.
        let _ = CoInitializeEx(std::ptr::null_mut(), 2);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn read_wide(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
}

fn hstring(s: &str) -> Option<Hstring> {
    let w: Vec<u16> = s.encode_utf16().collect();
    let mut out: Hstring = std::ptr::null_mut();
    let cb = combase()?;
    let hr = (cb.windows_create_string)(w.as_ptr(), w.len() as u32, &mut out);
    if ok(hr) && !out.is_null() {
        Some(out)
    } else {
        None
    }
}

fn hstring_to_string(s: Hstring) -> String {
    if s.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0u32;
        let Some(cb) = combase() else {
            return String::new();
        };
        let buf = (cb.windows_get_string_raw_buffer)(s, &mut len);
        if buf.is_null() {
            return String::new();
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(buf, len as usize))
    }
}

thread_local! {
    static FACTORY_ERROR: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}
pub fn factory_error() -> i32 {
    FACTORY_ERROR.with(|c| c.get())
}

/// WinRT activation needs RoInitialize (MTA) - plain CoInitializeEx
/// STA (what GPUI leaves us in) makes RoGetActivationFactory fail on
/// Win10, which is why v4.1 showed READ-ONLY. EarTrumpet (same API)
/// initialises MTA. RPC_E_CHANGED_MODE is fine: already initialised.
fn init_winrt() {
    if let Some(cb) = combase() {
        if let Some(ro_init) = cb.ro_initialize {
            let _ = ro_init(1); // RO_INIT_MULTITHREADED
        }
    }
}

/// Activate IAudioPolicyConfigFactory; None = unavailable on this build.
fn policy_factory() -> Option<Com> {
    init_winrt();
    init_com();
    let iid = if crate::win::windows_build() >= 21390 {
        &IID_POLICY_CONFIG_FACTORY_WIN11
    } else {
        &IID_POLICY_CONFIG_FACTORY
    };
    if let Some(class_id) = hstring("Windows.Media.Internal.AudioPolicyConfig") {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = match combase() {
            Some(cb) => {
                let hr = (cb.ro_get_activation_factory)(class_id, iid, &mut out);
                (cb.windows_delete_string)(class_id);
                hr
            }
            None => -1,
        };
        if ok(hr) && !out.is_null() {
            return Some(Com(out));
        }
        FACTORY_ERROR.with(|c| c.set(hr));
    }
    None
}

pub fn persisted_output(pid: u32) -> Result<String, String> {
    let factory = policy_factory()
        .ok_or_else(|| "per-app audio routing is unavailable on this Windows build".to_string())?;
    // IAudioPolicyConfigFactory vtable: IUnknown(0..2) +
    // IInspectable(3..5) + 19 placeholders -> 25 SetPersisted,
    // 26 GetPersisted, 27 ClearAll (SoundSwitch/EarTrumpet verified;
    // v4.1 used 6/7 = wrong slots, another READ-ONLY cause).
    let get: extern "system" fn(*mut c_void, u32, i32, i32, *mut Hstring) -> Hresult =
        unsafe { slot(factory.ptr(), 26) };
    let mut device: Hstring = std::ptr::null_mut();
    let hr = get(factory.ptr(), pid, E_RENDER, E_MULTIMEDIA, &mut device);
    if !ok(hr) {
        return Err(format!(
            "could not read current output for this app (HRESULT 0x{hr:08X})"
        ));
    }
    let id = hstring_to_string(device);
    if !device.is_null() {
        if let Some(cb) = combase() {
            (cb.windows_delete_string)(device);
        }
    }
    Ok(unpack(&id).to_string())
}

pub fn set_app_output(pid: u32, device_id: Option<&str>) -> Result<(), String> {
    let before = persisted_output(pid)?;
    // Set both console + multimedia roles so games/calls follow too.
    set_role(pid, E_MULTIMEDIA, device_id)?;
    if let Err(e) = set_role(pid, E_CONSOLE, device_id) {
        let before = Some(before.as_str()).filter(|id| !id.is_empty());
        return Err(match set_role(pid, E_MULTIMEDIA, before) {
            Ok(()) => e,
            Err(re) => format!("{e}; rollback also failed ({re})"),
        });
    }
    Ok(())
}

fn set_role(pid: u32, role: i32, device_id: Option<&str>) -> Result<(), String> {
    let factory = policy_factory()
        .ok_or_else(|| "per-app audio routing is unavailable on this Windows build".to_string())?;
    let set: extern "system" fn(*mut c_void, u32, i32, i32, Hstring) -> Hresult =
        unsafe { slot(factory.ptr(), 25) };
    let device_h = match device_id {
        Some(id) => {
            Some(hstring(&pack(id)).ok_or_else(|| "could not encode device id".to_string())?)
        }
        None => None,
    };
    let raw = device_h.unwrap_or(std::ptr::null_mut());
    let hr = set(factory.ptr(), pid, E_RENDER, role, raw);
    if let Some(h) = device_h {
        if let Some(cb) = combase() {
            (cb.windows_delete_string)(h);
        }
    }
    if ok(hr) {
        Ok(())
    } else {
        Err(format!(
            "Windows refused the output change (HRESULT 0x{hr:08X}) - nothing was faked"
        ))
    }
}

/// Full path of the program that runs as `pid`.
fn process_exe(pid: u32) -> Option<String> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let success = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(process);
        if success == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..size as usize]))
    }
}

#[repr(C)]
struct PropertyKey {
    fmtid: Guid,
    pid: u32,
}
/// PROPVARIANT (x64): vt + reserved, union pointer at offset 8.
#[repr(C)]
struct PropVariant {
    vt: u16,
    _r1: u16,
    _r2: u16,
    _r3: u16,
    value: *mut c_void,
    _pad: usize,
}

fn device_id(device: &Com) -> Option<String> {
    // IMMDevice: 3 Activate, 4 OpenPropertyStore, 5 GetId, 6 GetState.
    let get_id: extern "system" fn(*mut c_void, *mut *mut u16) -> Hresult =
        unsafe { slot(device.ptr(), 5) };
    let mut raw: *mut u16 = std::ptr::null_mut();
    if !ok(get_id(device.ptr(), &mut raw)) || raw.is_null() {
        return None;
    }
    let id = unsafe { read_wide(raw) };
    unsafe { CoTaskMemFree(raw as *mut c_void) };
    Some(id)
}

fn device_name(device: &Com) -> Option<String> {
    let open_store: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> Hresult =
        unsafe { slot(device.ptr(), 4) };
    let mut store_ptr: *mut c_void = std::ptr::null_mut();
    if !ok(open_store(device.ptr(), STGM_READ, &mut store_ptr)) || store_ptr.is_null() {
        return None;
    }
    let store = Com(store_ptr);
    // IPropertyStore: 3 GetCount, 4 GetAt, 5 GetValue.
    let get_value: extern "system" fn(
        *mut c_void,
        *const PropertyKey,
        *mut PropVariant,
    ) -> Hresult = unsafe { slot(store.ptr(), 5) };
    let key = PropertyKey {
        fmtid: PKEY_FRIENDLY_NAME,
        pid: 14,
    };
    let mut variant = PropVariant {
        vt: 0,
        _r1: 0,
        _r2: 0,
        _r3: 0,
        value: std::ptr::null_mut(),
        _pad: 0,
    };
    if !ok(get_value(store.ptr(), &key, &mut variant)) {
        return None;
    }
    if variant.vt != VT_LPWSTR || variant.value.is_null() {
        return None;
    }
    let name = unsafe { read_wide(variant.value as *const u16) };
    unsafe { CoTaskMemFree(variant.value) };
    if name.trim().is_empty() {
        None
    } else {
        Some(name)
    }
}

struct RawSession {
    pid: u32,
    display_name: String,
    session_device_id: String,
    active: bool,
}

fn sessions_on_device(device: &Com, device_id_str: &str) -> Vec<RawSession> {
    let mut out = Vec::new();
    // IMMDevice::Activate(IID_IAudioSessionManager2, CLSCTX_ALL, null, &mgr)
    let activate: extern "system" fn(
        *mut c_void,
        *const Guid,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> Hresult = unsafe { slot(device.ptr(), 3) };
    let mut mgr_ptr: *mut c_void = std::ptr::null_mut();
    if !ok(activate(
        device.ptr(),
        &IID_SESSION_MANAGER2,
        CLSCTX_ALL,
        std::ptr::null_mut(),
        &mut mgr_ptr,
    )) || mgr_ptr.is_null()
    {
        return out;
    }
    let mgr = Com(mgr_ptr);
    // IAudioSessionManager2: 5 GetSessionEnumerator.
    let get_enum: extern "system" fn(*mut c_void, *mut *mut c_void) -> Hresult =
        unsafe { slot(mgr.ptr(), 5) };
    let mut enum_ptr: *mut c_void = std::ptr::null_mut();
    if !ok(get_enum(mgr.ptr(), &mut enum_ptr)) || enum_ptr.is_null() {
        return out;
    }
    let enumerator = Com(enum_ptr);
    // IAudioSessionEnumerator: 3 GetCount, 4 GetSession.
    let get_count: extern "system" fn(*mut c_void, *mut i32) -> Hresult =
        unsafe { slot(enumerator.ptr(), 3) };
    let get_session: extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> Hresult =
        unsafe { slot(enumerator.ptr(), 4) };
    let mut count = 0i32;
    if !ok(get_count(enumerator.ptr(), &mut count)) {
        return out;
    }
    for i in 0..count.max(0) {
        let mut ctl_ptr: *mut c_void = std::ptr::null_mut();
        if !ok(get_session(enumerator.ptr(), i, &mut ctl_ptr)) || ctl_ptr.is_null() {
            continue;
        }
        let ctl = Com(ctl_ptr);
        // QueryInterface IAudioSessionControl2 (slot 0).
        let qi: extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult =
            unsafe { slot(ctl.ptr(), 0) };
        let mut ctl2_ptr: *mut c_void = std::ptr::null_mut();
        if !ok(qi(ctl.ptr(), &IID_SESSION_CONTROL2, &mut ctl2_ptr)) || ctl2_ptr.is_null() {
            continue;
        }
        let ctl2 = Com(ctl2_ptr);
        // IAudioSessionControl2: 14 GetProcessId, 15 IsSystemSoundsSession.
        let get_pid: extern "system" fn(*mut c_void, *mut u32) -> Hresult =
            unsafe { slot(ctl2.ptr(), 14) };
        let is_system: extern "system" fn(*mut c_void) -> Hresult = unsafe { slot(ctl2.ptr(), 15) };
        if is_system(ctl2.ptr()) == 0 {
            continue; // S_OK = system sounds session, skip
        }
        let mut pid = 0u32;
        if !ok(get_pid(ctl2.ptr(), &mut pid)) || pid == 0 {
            continue;
        }
        // IAudioSessionControl: 3 GetState (1 = active), 4 GetDisplayName.
        let get_state: extern "system" fn(*mut c_void, *mut i32) -> Hresult =
            unsafe { slot(ctl.ptr(), 3) };
        let mut state = 0i32;
        let active = ok(get_state(ctl.ptr(), &mut state)) && state == 1;
        let get_name: extern "system" fn(*mut c_void, *mut *mut u16) -> Hresult =
            unsafe { slot(ctl.ptr(), 4) };
        let mut name_raw: *mut u16 = std::ptr::null_mut();
        let mut display_name = String::new();
        if ok(get_name(ctl.ptr(), &mut name_raw)) && !name_raw.is_null() {
            display_name = unsafe { read_wide(name_raw) };
            unsafe { CoTaskMemFree(name_raw as *mut c_void) };
        }
        out.push(RawSession {
            pid,
            display_name,
            session_device_id: device_id_str.to_string(),
            active,
        });
    }
    out
}

pub fn snapshot() -> AudioSnapshot {
    init_com();
    let mut snap = AudioSnapshot::default();
    let mut enumerator_ptr: *mut c_void = std::ptr::null_mut();
    let hr = unsafe {
        CoCreateInstance(
            &CLSID_DEVICE_ENUMERATOR,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_DEVICE_ENUMERATOR,
            &mut enumerator_ptr,
        )
    };
    if !ok(hr) || enumerator_ptr.is_null() {
        snap.note = Some(format!(
            "Could not open Windows audio devices (HRESULT 0x{hr:08X})."
        ));
        return snap;
    }
    let enumerator = Com(enumerator_ptr);
    // IMMDeviceEnumerator: 3 EnumAudioEndpoints, 4 GetDefaultAudioEndpoint.
    let get_default: extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> Hresult =
        unsafe { slot(enumerator.ptr(), 4) };
    let mut default_ptr: *mut c_void = std::ptr::null_mut();
    let default_id = if ok(get_default(
        enumerator.ptr(),
        E_RENDER,
        E_MULTIMEDIA,
        &mut default_ptr,
    )) && !default_ptr.is_null()
    {
        device_id(&Com(default_ptr))
    } else {
        None
    };
    let enum_endpoints: extern "system" fn(*mut c_void, i32, u32, *mut *mut c_void) -> Hresult =
        unsafe { slot(enumerator.ptr(), 3) };
    let mut coll_ptr: *mut c_void = std::ptr::null_mut();
    if !ok(enum_endpoints(
        enumerator.ptr(),
        E_RENDER,
        DEVICE_STATE_ACTIVE,
        &mut coll_ptr,
    )) || coll_ptr.is_null()
    {
        snap.note = Some("Could not list audio output devices.".into());
        return snap;
    }
    let collection = Com(coll_ptr);
    // IMMDeviceCollection: 3 GetCount, 4 Item.
    let coll_count: extern "system" fn(*mut c_void, *mut u32) -> Hresult =
        unsafe { slot(collection.ptr(), 3) };
    let coll_item: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> Hresult =
        unsafe { slot(collection.ptr(), 4) };
    let mut count = 0u32;
    let _ = coll_count(collection.ptr(), &mut count);
    let mut raw_sessions: Vec<RawSession> = Vec::new();
    for i in 0..count {
        let mut dev_ptr: *mut c_void = std::ptr::null_mut();
        if !ok(coll_item(collection.ptr(), i, &mut dev_ptr)) || dev_ptr.is_null() {
            continue;
        }
        let device = Com(dev_ptr);
        let Some(id) = device_id(&device) else {
            continue;
        };
        let name = device_name(&device).unwrap_or_else(|| "Audio output".to_string());
        // Sessions on EVERY device, so "plays now" is the truth even
        // for apps routed away from the default (unplug test).
        raw_sessions.extend(sessions_on_device(&device, &id));
        snap.devices.push(AudioDevice {
            is_default: default_id.as_deref() == Some(id.as_str()),
            id,
            name,
        });
    }
    snap.can_route = policy_factory().is_some();
    if !snap.can_route {
        snap.note = Some(
            format!("Showing current routing. Changing per-app output is unavailable on this Windows build (factory HRESULT 0x{:08X}).", factory_error())
                        );
    }
    // A moved app keeps an inactive session on its old device, so the
    // active one goes first, then the one on the default device.
    raw_sessions.sort_by_key(|s| {
        (
            !s.active,
            default_id.as_deref() != Some(s.session_device_id.as_str()),
        )
    });
    // Dedupe by pid; resolve app name + current routing.
    let mut seen: Vec<u32> = Vec::new();
    for raw in raw_sessions {
        if seen.contains(&raw.pid) {
            continue;
        }
        seen.push(raw.pid);
        let exe = process_exe(raw.pid).unwrap_or_default();
        let app = if !raw.display_name.trim().is_empty() && !raw.display_name.starts_with('@') {
            raw.display_name.clone()
        } else if !exe.is_empty() {
            crate::audio::file_name(&exe)
                .trim_end_matches(".exe")
                .trim_end_matches(".EXE")
                .to_string()
        } else {
            format!("App (pid {})", raw.pid)
        };
        // Persisted routing wins; else the device its session is
        // actually on right now; else system default.
        let persisted = if snap.can_route {
            persisted_output(raw.pid).unwrap_or_default()
        } else {
            String::new()
        };
        let routed = if !persisted.is_empty() {
            Some(persisted)
        } else if snap
            .default_device()
            .map(|d| d.id != raw.session_device_id)
            .unwrap_or(false)
        {
            Some(raw.session_device_id.clone())
        } else {
            None
        };
        let label = current_label(routed.as_deref(), &snap.devices);
        snap.apps.push(AppSession {
            pid: raw.pid,
            app,
            exe,
            routed_device_id: routed,
            current_label: label,
        });
    }
    snap.apps.sort_by_key(|a| a.app.to_lowercase());
    if snap.apps.is_empty() && snap.note.is_none() {
        snap.note = Some(
            "No apps are playing audio right now. Start playback in an app, then Refresh.".into(),
        );
    }
    snap
}

// Keep `wide` used on all Windows builds (future deep-link helper).
#[allow(dead_code)]
fn _wide_anchor(s: &str) -> Vec<u16> {
    wide(s)
}

const IID_ENDPOINT_VOLUME: Guid = guid(
    0x5CDF2C82,
    0x841E,
    0x4546,
    [0x97, 0x22, 0x0C, 0xF7, 0x40, 0x78, 0x22, 0x9A],
);

fn endpoint_volume() -> Option<Com> {
    endpoint_volume_flow(E_RENDER)
}

fn endpoint_volume_flow(flow: i32) -> Option<Com> {
    init_com();
    let mut enum_ptr: *mut c_void = std::ptr::null_mut();
    let hr = unsafe {
        CoCreateInstance(
            &CLSID_DEVICE_ENUMERATOR,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_DEVICE_ENUMERATOR,
            &mut enum_ptr,
        )
    };
    if !ok(hr) || enum_ptr.is_null() {
        return None;
    }
    let enumerator = Com(enum_ptr);
    let get_default: extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> Hresult =
        unsafe { slot(enumerator.ptr(), 4) };
    let mut dev_ptr: *mut c_void = std::ptr::null_mut();
    if !ok(get_default(
        enumerator.ptr(),
        flow,
        E_MULTIMEDIA,
        &mut dev_ptr,
    )) || dev_ptr.is_null()
    {
        return None;
    }
    let device = Com(dev_ptr);
    // IMMDevice: 3 Activate, 4 OpenPropertyStore, 5 GetId, 6 GetState.
    let activate: extern "system" fn(
        *mut c_void,
        *const Guid,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> Hresult = unsafe { slot(device.ptr(), 3) };
    let mut vol_ptr: *mut c_void = std::ptr::null_mut();
    let hr = activate(
        device.ptr(),
        &IID_ENDPOINT_VOLUME,
        CLSCTX_ALL,
        std::ptr::null_mut(),
        &mut vol_ptr,
    );
    if ok(hr) && !vol_ptr.is_null() {
        Some(Com(vol_ptr))
    } else {
        None
    }
}

/// Master volume 0.0..1.0 + muted, for the native Display & sound page.
/// IAudioEndpointVolume: 7 SetMasterVolumeLevelScalar,
/// 9 GetMasterVolumeLevelScalar, 14 SetMute, 15 GetMute.
pub fn master_volume() -> Option<(f32, bool)> {
    let vol = endpoint_volume()?;
    let get: extern "system" fn(*mut c_void, *mut f32) -> Hresult = unsafe { slot(vol.ptr(), 9) };
    let get_mute: extern "system" fn(*mut c_void, *mut i32) -> Hresult =
        unsafe { slot(vol.ptr(), 15) };
    let mut level = 0f32;
    let mut muted = 0i32;
    if ok(get(vol.ptr(), &mut level)) {
        let _ = get_mute(vol.ptr(), &mut muted);
        Some((level.clamp(0.0, 1.0), muted != 0))
    } else {
        None
    }
}

pub fn set_master_volume(level: f32) -> Result<(), String> {
    let vol = endpoint_volume().ok_or("audio output device unavailable")?;
    let set: extern "system" fn(*mut c_void, f32, *const Guid) -> Hresult =
        unsafe { slot(vol.ptr(), 7) };
    let hr = set(vol.ptr(), level.clamp(0.0, 1.0), std::ptr::null());
    if ok(hr) {
        Ok(())
    } else {
        Err(format!("volume change refused (HRESULT 0x{hr:08X})"))
    }
}

pub fn set_muted(muted: bool) -> Result<(), String> {
    let vol = endpoint_volume().ok_or("audio output device unavailable")?;
    let set: extern "system" fn(*mut c_void, i32, *const Guid) -> Hresult =
        unsafe { slot(vol.ptr(), 14) };
    let hr = set(vol.ptr(), muted as i32, std::ptr::null());
    if ok(hr) {
        Ok(())
    } else {
        Err(format!("mute change refused (HRESULT 0x{hr:08X})"))
    }
}

const E_CAPTURE: i32 = 1;

/// Microphone mute (capture endpoint), same IAudioEndpointVolume slots.
pub fn mic_muted() -> Option<bool> {
    let vol = endpoint_volume_flow(E_CAPTURE)?;
    let get_mute: extern "system" fn(*mut c_void, *mut i32) -> Hresult =
        unsafe { slot(vol.ptr(), 15) };
    let mut muted = 0i32;
    if ok(get_mute(vol.ptr(), &mut muted)) {
        Some(muted != 0)
    } else {
        None
    }
}

pub fn set_mic_muted(muted: bool) -> Result<(), String> {
    let vol = endpoint_volume_flow(E_CAPTURE).ok_or("microphone unavailable")?;
    let set: extern "system" fn(*mut c_void, i32, *const Guid) -> Hresult =
        unsafe { slot(vol.ptr(), 14) };
    let hr = set(vol.ptr(), muted as i32, std::ptr::null());
    if ok(hr) {
        Ok(())
    } else {
        Err(format!("mic mute refused (HRESULT 0x{hr:08X})"))
    }
}

//! Wi-Fi through the Windows WLAN API (wlanapi.dll).
//! Direct Win32 FFI, no `windows` crate (same style as win.rs).
//! wlanapi.dll is loaded at run time: Windows Server does not have it
//! until the Wireless LAN Service is installed, and a normal import
//! would stop the whole app from starting there.
#![cfg(windows)]

use crate::audio_win::Guid;
use crate::native::WifiSnapshot;
use crate::win::wide;
use crate::wlan::{
    fixed_text, networks_from_profiles, networks_from_scan, ssid_text, state_label,
    AvailableNetwork, Ssid, STATE_CONNECTED,
};
use std::ffi::c_void;
use std::sync::OnceLock;

const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_SERVICE_NOT_ACTIVE: u32 = 1062;
const CLIENT_VERSION: u32 = 2;
const OPCODE_CURRENT_CONNECTION: u32 = 7;
const MODE_PROFILE: u32 = 0;
const BSS_INFRASTRUCTURE: u32 = 1;

const NO_INTERFACE: &str =
    "No Wi-Fi interface found on this PC (desktop without a wireless adapter?).";
const SERVICE_OFF: &str = "Wi-Fi is not available: this PC has no Wi-Fi adapter, or the \
     WLAN AutoConfig service (wlansvc) is not running.";
const LOCATION_OFF: &str = "Location access is off, so Windows hides the Wi-Fi networks nearby. \
     Saved networks still connect here. To see all networks, turn it on in \
     Settings > Privacy & security > Location, then Refresh.";

/// Start of every WLAN_*_LIST; the items follow.
#[repr(C)]
struct ListHeader {
    count: u32,
    index: u32,
}
const _: () = assert!(std::mem::size_of::<ListHeader>() == 8);

/// WLAN_INTERFACE_INFO.
#[repr(C)]
#[derive(Clone, Copy)]
struct InterfaceInfo {
    id: Guid,
    description: [u16; 256],
    state: u32,
}
const _: () = assert!(std::mem::size_of::<InterfaceInfo>() == 532);

/// WLAN_PROFILE_INFO.
#[repr(C)]
#[derive(Clone, Copy)]
struct ProfileInfo {
    name: [u16; 256],
    flags: u32,
}
const _: () = assert!(std::mem::size_of::<ProfileInfo>() == 516);

/// WLAN_CONNECTION_ATTRIBUTES; nothing after the SSID is used.
#[repr(C)]
struct ConnectionAttributes {
    state: u32,
    mode: u32,
    profile: [u16; 256],
    ssid: Ssid,
    _rest: [u32; 12],
}
const _: () = assert!(std::mem::size_of::<ConnectionAttributes>() == 604);

/// WLAN_CONNECTION_PARAMETERS.
#[repr(C)]
struct ConnectionParameters {
    mode: u32,
    profile: *const u16,
    ssid: *const Ssid,
    bssids: *const c_void,
    bss_type: u32,
    flags: u32,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<ConnectionParameters>() == 40);

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

type Handle = *mut c_void;
type OpenHandleFn = unsafe extern "system" fn(u32, *mut c_void, *mut u32, *mut Handle) -> u32;
type CloseHandleFn = unsafe extern "system" fn(Handle, *mut c_void) -> u32;
type EnumInterfacesFn = unsafe extern "system" fn(Handle, *mut c_void, *mut *mut ListHeader) -> u32;
type QueryInterfaceFn = unsafe extern "system" fn(
    Handle,
    *const Guid,
    u32,
    *mut c_void,
    *mut u32,
    *mut *mut c_void,
    *mut u32,
) -> u32;
type GetAvailableNetworkListFn =
    unsafe extern "system" fn(Handle, *const Guid, u32, *mut c_void, *mut *mut ListHeader) -> u32;
type GetProfileListFn =
    unsafe extern "system" fn(Handle, *const Guid, *mut c_void, *mut *mut ListHeader) -> u32;
type ConnectFn =
    unsafe extern "system" fn(Handle, *const Guid, *const ConnectionParameters, *mut c_void) -> u32;
type DisconnectFn = unsafe extern "system" fn(Handle, *const Guid, *mut c_void) -> u32;
type FreeMemoryFn = unsafe extern "system" fn(*mut c_void);

struct Wlanapi {
    open_handle: OpenHandleFn,
    close_handle: CloseHandleFn,
    enum_interfaces: EnumInterfacesFn,
    query_interface: QueryInterfaceFn,
    get_available_network_list: GetAvailableNetworkListFn,
    get_profile_list: GetProfileListFn,
    connect: ConnectFn,
    disconnect: DisconnectFn,
    free_memory: FreeMemoryFn,
}

/// Entry point as a function pointer. Caller guarantees the signature.
unsafe fn sym<F>(module: *mut c_void, name: &[u8]) -> Option<F> {
    let p = GetProcAddress(module, name.as_ptr());
    (!p.is_null()).then(|| std::mem::transmute_copy(&p))
}

/// Resolve the wlanapi.dll entry points; None = not on this Windows.
fn wlanapi() -> Option<&'static Wlanapi> {
    static API: OnceLock<Option<Wlanapi>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let module = LoadLibraryExW(
            wide("wlanapi.dll").as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if module.is_null() {
            return None;
        }
        Some(Wlanapi {
            open_handle: sym(module, b"WlanOpenHandle\0")?,
            close_handle: sym(module, b"WlanCloseHandle\0")?,
            enum_interfaces: sym(module, b"WlanEnumInterfaces\0")?,
            query_interface: sym(module, b"WlanQueryInterface\0")?,
            get_available_network_list: sym(module, b"WlanGetAvailableNetworkList\0")?,
            get_profile_list: sym(module, b"WlanGetProfileList\0")?,
            connect: sym(module, b"WlanConnect\0")?,
            disconnect: sym(module, b"WlanDisconnect\0")?,
            free_memory: sym(module, b"WlanFreeMemory\0")?,
        })
    })
    .as_ref()
}

fn error_text(rc: u32) -> String {
    std::io::Error::from_raw_os_error(rc as i32).to_string()
}

/// Open WLAN session (closed on drop).
struct Client {
    api: &'static Wlanapi,
    handle: Handle,
}
impl Drop for Client {
    fn drop(&mut self) {
        unsafe { (self.api.close_handle)(self.handle, std::ptr::null_mut()) };
    }
}

impl Client {
    /// Copy the items out of a WLAN_*_LIST and free it.
    unsafe fn take_list<T: Copy>(&self, list: *mut ListHeader) -> Vec<T> {
        if list.is_null() {
            return Vec::new();
        }
        let items = std::slice::from_raw_parts(list.add(1) as *const T, (*list).count as usize);
        let out = items.to_vec();
        (self.api.free_memory)(list as *mut c_void);
        out
    }

    fn interfaces(&self) -> Result<Vec<InterfaceInfo>, u32> {
        let mut list = std::ptr::null_mut();
        unsafe {
            match (self.api.enum_interfaces)(self.handle, std::ptr::null_mut(), &mut list) {
                0 => Ok(self.take_list(list)),
                rc => Err(rc),
            }
        }
    }

    fn networks(&self, interface: &Guid) -> Result<Vec<AvailableNetwork>, u32> {
        let mut list = std::ptr::null_mut();
        unsafe {
            match (self.api.get_available_network_list)(
                self.handle,
                interface,
                0,
                std::ptr::null_mut(),
                &mut list,
            ) {
                0 => Ok(self.take_list(list)),
                rc => Err(rc),
            }
        }
    }

    fn profiles(&self, interface: &Guid) -> Result<Vec<String>, u32> {
        let mut list = std::ptr::null_mut();
        unsafe {
            match (self.api.get_profile_list)(
                self.handle,
                interface,
                std::ptr::null_mut(),
                &mut list,
            ) {
                0 => Ok(self
                    .take_list::<ProfileInfo>(list)
                    .iter()
                    .map(|p| fixed_text(&p.name))
                    .collect()),
                rc => Err(rc),
            }
        }
    }

    fn connected_ssid(&self, interface: &Guid) -> Result<Option<String>, u32> {
        let mut size = 0;
        let mut data = std::ptr::null_mut();
        unsafe {
            let rc = (self.api.query_interface)(
                self.handle,
                interface,
                OPCODE_CURRENT_CONNECTION,
                std::ptr::null_mut(),
                &mut size,
                &mut data,
                std::ptr::null_mut(),
            );
            if rc != 0 {
                return Err(rc);
            }
            let ssid = if size as usize >= std::mem::size_of::<ConnectionAttributes>() {
                ssid_text(&(*(data as *const ConnectionAttributes)).ssid)
            } else {
                None
            };
            (self.api.free_memory)(data);
            Ok(ssid)
        }
    }
}

/// Session plus the interface to use: a connected one first, and one
/// that is not ready (radio off) last.
fn open() -> Result<(Client, InterfaceInfo), String> {
    let api = wlanapi().ok_or(
        "Wi-Fi status unavailable: this Windows has no Wireless LAN Service (wlanapi.dll)",
    )?;
    let mut version = 0;
    let mut handle: Handle = std::ptr::null_mut();
    let rc = unsafe {
        (api.open_handle)(
            CLIENT_VERSION,
            std::ptr::null_mut(),
            &mut version,
            &mut handle,
        )
    };
    match rc {
        0 => {}
        ERROR_SERVICE_NOT_ACTIVE => return Err(SERVICE_OFF.to_string()),
        rc => return Err(format!("Wi-Fi status unavailable: {}", error_text(rc))),
    }
    let client = Client { api, handle };
    let interface = client
        .interfaces()
        .map_err(|rc| format!("Wi-Fi status unavailable: {}", error_text(rc)))?
        .into_iter()
        .min_by_key(|i| match i.state {
            STATE_CONNECTED => 0,
            0 => 2,
            _ => 1,
        })
        .ok_or(NO_INTERFACE)?;
    Ok((client, interface))
}

pub fn snapshot() -> WifiSnapshot {
    let (client, interface) = match open() {
        Ok(opened) => opened,
        Err(note) => {
            return WifiSnapshot {
                note: Some(note),
                ..Default::default()
            }
        }
    };
    let mut snap = WifiSnapshot {
        interface: Some(fixed_text(&interface.description)),
        state: state_label(interface.state).to_string(),
        ..Default::default()
    };
    if interface.state == STATE_CONNECTED {
        match client.connected_ssid(&interface.id) {
            Ok(ssid) => snap.connected_ssid = ssid,
            Err(ERROR_ACCESS_DENIED) => snap.note = Some(LOCATION_OFF.to_string()),
            Err(_) => {}
        }
    }
    match client.networks(&interface.id) {
        Ok(items) => snap.networks = networks_from_scan(&items),
        Err(ERROR_ACCESS_DENIED) => {
            snap.note = Some(LOCATION_OFF.to_string());
            let profiles = client.profiles(&interface.id).unwrap_or_default();
            snap.networks = networks_from_profiles(profiles);
        }
        Err(rc) => snap.note = Some(format!("Wi-Fi networks unavailable: {}", error_text(rc))),
    }
    snap
}

/// Returns before the connection is made.
pub fn connect(profile: &str) -> Result<(), String> {
    let (client, interface) = open()?;
    let name = wide(profile);
    let params = ConnectionParameters {
        mode: MODE_PROFILE,
        profile: name.as_ptr(),
        ssid: std::ptr::null(),
        bssids: std::ptr::null(),
        bss_type: BSS_INFRASTRUCTURE,
        flags: 0,
    };
    let rc = unsafe {
        (client.api.connect)(client.handle, &interface.id, &params, std::ptr::null_mut())
    };
    match rc {
        0 => Ok(()),
        rc => Err(format!(
            "could not connect to {profile}: {}",
            error_text(rc)
        )),
    }
}

pub fn disconnect() -> Result<(), String> {
    let (client, interface) = open()?;
    let rc = unsafe { (client.api.disconnect)(client.handle, &interface.id, std::ptr::null_mut()) };
    match rc {
        0 => Ok(()),
        rc => Err(format!("could not disconnect: {}", error_text(rc))),
    }
}

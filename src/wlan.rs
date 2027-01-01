//! Wi-Fi data from the Windows WLAN API (wlanapi.h), as plain functions
//! that every OS can test. The calls themselves are in wlan_win.rs.

use crate::native::WifiNetwork;

pub const STATE_CONNECTED: u32 = 1;
const NETWORK_CONNECTED: u32 = 1;

/// DOT11_SSID.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ssid {
    pub len: u32,
    pub bytes: [u8; 32],
}
const _: () = assert!(std::mem::size_of::<Ssid>() == 36);

/// WLAN_AVAILABLE_NETWORK.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableNetwork {
    pub profile: [u16; 256],
    pub ssid: Ssid,
    pub bss_type: u32,
    pub bssid_count: u32,
    pub connectable: i32,
    pub not_connectable_reason: u32,
    pub phy_type_count: u32,
    pub phy_types: [u32; 8],
    pub more_phy_types: i32,
    pub signal: u32,
    pub security_enabled: i32,
    pub auth: u32,
    pub cipher: u32,
    pub flags: u32,
    pub reserved: u32,
}
const _: () = assert!(std::mem::size_of::<AvailableNetwork>() == 628);

/// Text of a fixed-size, zero-terminated WCHAR field.
pub fn fixed_text(chars: &[u16]) -> String {
    let len = chars.iter().position(|c| *c == 0).unwrap_or(chars.len());
    String::from_utf16_lossy(&chars[..len])
}

/// None = hidden network. An SSID is raw bytes, UTF-8 by convention only.
pub fn ssid_text(ssid: &Ssid) -> Option<String> {
    let len = (ssid.len as usize).min(ssid.bytes.len());
    (len > 0).then(|| String::from_utf8_lossy(&ssid.bytes[..len]).into_owned())
}

/// WLAN_INTERFACE_STATE.
pub fn state_label(state: u32) -> &'static str {
    match state {
        0 => "not ready",
        STATE_CONNECTED => "connected",
        2 => "ad hoc network",
        3 => "disconnecting",
        4 => "disconnected",
        5 => "associating",
        6 => "discovering",
        7 => "authenticating",
        _ => "unknown",
    }
}

/// DOT11_AUTH_ALGORITHM.
pub fn auth_label(auth: u32) -> &'static str {
    match auth {
        1 => "Open",
        2 => "Shared key",
        3 => "WPA-Enterprise",
        4 => "WPA-Personal",
        6 => "WPA2-Enterprise",
        7 => "WPA2-Personal",
        8 => "WPA3-Enterprise 192-bit",
        9 => "WPA3-Personal",
        10 => "Enhanced Open",
        11 => "WPA3-Enterprise",
        _ => "Unknown security",
    }
}

/// One row per SSID, strongest first. Windows lists an SSID more than
/// once when its profile or security differs.
pub fn networks_from_scan(items: &[AvailableNetwork]) -> Vec<WifiNetwork> {
    let mut out: Vec<WifiNetwork> = Vec::new();
    for item in items {
        let Some(ssid) = ssid_text(&item.ssid) else {
            continue;
        };
        let network = WifiNetwork {
            ssid,
            signal: Some(item.signal.min(100) as u8),
            security: auth_label(item.auth).to_string(),
            connected: item.flags & NETWORK_CONNECTED != 0,
            profile: Some(fixed_text(&item.profile)).filter(|p| !p.is_empty()),
        };
        let rank = |n: &WifiNetwork| (n.connected, n.profile.is_some(), n.signal);
        match out.iter_mut().find(|n| n.ssid == network.ssid) {
            Some(seen) if rank(&network) > rank(seen) => *seen = network,
            Some(_) => {}
            None => out.push(network),
        }
    }
    out.sort_by_key(|n| std::cmp::Reverse(n.signal));
    out
}

/// Rows for saved profiles when Windows hides the networks in range.
pub fn networks_from_profiles(profiles: Vec<String>) -> Vec<WifiNetwork> {
    profiles
        .into_iter()
        .map(|name| WifiNetwork {
            ssid: name.clone(),
            signal: None,
            security: "Saved network".to_string(),
            connected: false,
            profile: Some(name),
        })
        .collect()
}

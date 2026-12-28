//! Native replacements for Windows Settings pages (v4.2 Phase 1).
//!
//! Directive: Rusty Settings replaces Windows Settings - changing a
//! setting must not redirect to the inbuilt Settings app. This module
//! implements the highest-value pages natively:
//!   Wi-Fi      netsh wlan (list / connect saved profile / disconnect)
//!   Bluetooth  PnP device list (pairing stays OS-only, see audit doc)
//!   Brightness WMI WmiMonitorBrightnessMethods via PowerShell CIM
//!   Volume     Core Audio master volume (audio_win)
//! Anything that cannot be done without admin or an OS dialog is
//! reported honestly in the UI, never faked and never redirected
//! silently. Parsers are pure and unit-tested with captured output.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: Option<u8>,
    pub security: String,
    pub connected: bool,
    /// A saved profile exists, so Connect works without a password.
    pub saved: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WifiSnapshot {
    pub interface: Option<String>,
    pub state: String,
    pub connected_ssid: Option<String>,
    pub networks: Vec<WifiNetwork>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtDevice {
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, Default)]
pub struct BtSnapshot {
    pub devices: Vec<BtDevice>,
    pub note: Option<String>,
}

pub type Runner<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

#[cfg_attr(not(windows), allow(dead_code))]
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let out = crate::backend::system_command(program)
        .args(args)
        .output()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if out.status.success() {
        Ok(text)
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            text.trim().to_string()
        } else {
            err
        })
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn netsh(args: &[&str]) -> Result<String, String> {
    run("netsh", args)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn powershell(script: &str) -> Result<String, String> {
    run(
        r"WindowsPowerShell\v1.0\powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
}

/// Parse `netsh wlan show interfaces`.
pub fn parse_interfaces(text: &str) -> (Option<String>, String, Option<String>) {
    let mut name = None;
    let mut state = String::new();
    let mut ssid = None;
    for line in text.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim().to_lowercase(), v.trim().to_string());
        match k.as_str() {
            "name" if name.is_none() => name = Some(v),
            "state" => state = v,
            // "SSID" but not "BSSID"
            "ssid" if !v.is_empty() => ssid = Some(v),
            _ => {}
        }
    }
    (name, state, ssid)
}

/// Parse `netsh wlan show networks mode=bssid` (SSID blocks).
pub fn parse_networks(text: &str) -> Vec<(String, Option<u8>, String)> {
    let mut out: Vec<(String, Option<u8>, String)> = Vec::new();
    let mut cur: Option<(String, Option<u8>, String)> = None;
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("SSID ") {
            if let Some(c) = cur.take() {
                if !c.0.is_empty() {
                    out.push(c);
                }
            }
            if let Some((_, ssid)) = rest.split_once(':') {
                cur = Some((ssid.trim().to_string(), None, String::new()));
            }
            continue;
        }
        let Some(c) = cur.as_mut() else { continue };
        if let Some((k, v)) = t.split_once(':') {
            match k.trim().to_lowercase().as_str() {
                "signal" => {
                    c.1 = v.trim().trim_end_matches('%').trim().parse::<u8>().ok();
                }
                "authentication" => c.2 = v.trim().to_string(),
                _ => {}
            }
        }
    }
    if let Some(c) = cur.take() {
        if !c.0.is_empty() {
            out.push(c);
        }
    }
    // Dedupe by SSID keeping strongest signal.
    let mut dedup: Vec<(String, Option<u8>, String)> = Vec::new();
    for n in out {
        if let Some(e) = dedup.iter_mut().find(|e| e.0 == n.0) {
            if n.1 > e.1 {
                *e = n;
            }
        } else {
            dedup.push(n);
        }
    }
    dedup.sort_by_key(|n| std::cmp::Reverse(n.1.unwrap_or(0)));
    dedup
}

/// Parse saved profile names from `netsh wlan show profiles`.
pub fn parse_profiles(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().to_lowercase().contains("profile") && !v.trim().is_empty() {
                out.push(v.trim().to_string());
            }
        }
    }
    out
}

pub fn wifi_snapshot_with(runner: Runner) -> WifiSnapshot {
    let interfaces = match runner(&["wlan", "show", "interfaces"]) {
        Ok(t) => t,
        Err(e) => {
            return WifiSnapshot {
                note: Some(format!("Wi-Fi status unavailable: {e}")),
                ..Default::default()
            }
        }
    };
    let (interface, state, connected_ssid) = parse_interfaces(&interfaces);
    if interface.is_none() {
        return WifiSnapshot {
            state,
            note: Some(
                "No Wi-Fi interface found on this PC (desktop without a wireless adapter?).".into(),
            ),
            ..Default::default()
        };
    }
    let profiles = runner(&["wlan", "show", "profiles"])
        .map(|t| parse_profiles(&t))
        .unwrap_or_default();
    let networks = runner(&["wlan", "show", "networks", "mode=bssid"])
        .map(|t| parse_networks(&t))
        .unwrap_or_default()
        .into_iter()
        .map(|(ssid, signal, security)| WifiNetwork {
            connected: connected_ssid.as_deref() == Some(ssid.as_str()),
            saved: profiles.iter().any(|p| p == &ssid),
            ssid,
            signal,
            security,
        })
        .collect();
    WifiSnapshot {
        interface,
        state,
        connected_ssid,
        networks,
        note: None,
    }
}

pub fn wifi_snapshot() -> WifiSnapshot {
    #[cfg(windows)]
    {
        wifi_snapshot_with(&|args| netsh(args))
    }
    #[cfg(not(windows))]
    {
        WifiSnapshot {
            note: Some("Native Wi-Fi control is a Windows feature in this build.".into()),
            ..Default::default()
        }
    }
}

/// Connect to a saved profile (no password prompt possible here;
/// first-time join with password is Phase 2 / OS dialog).
pub fn wifi_connect(ssid: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        let name = format!("name={ssid}");
        let out = netsh(&["wlan", "connect", &name])?;
        if out.to_lowercase().contains("successfully") {
            Ok(format!("Connecting to {ssid}…"))
        } else {
            Err(out.trim().to_string())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = ssid;
        Err("Wi-Fi control is only available on Windows".into())
    }
}

pub fn wifi_disconnect() -> Result<String, String> {
    #[cfg(windows)]
    {
        let out = netsh(&["wlan", "disconnect"])?;
        if out.to_lowercase().contains("successfully") {
            Ok("Wi-Fi disconnected".into())
        } else {
            Err(out.trim().to_string())
        }
    }
    #[cfg(not(windows))]
    {
        Err("Wi-Fi control is only available on Windows".into())
    }
}

/// Parse `Get-PnpDevice -Class Bluetooth` table-ish output we request
/// as `Name|Status` lines.
pub fn parse_bt_devices(text: &str) -> Vec<BtDevice> {
    text.lines()
        .filter_map(|l| {
            let (name, status) = l.trim().split_once('|')?;
            let name = name.trim();
            if name.is_empty() {
                None
            } else {
                Some(BtDevice {
                    name: name.to_string(),
                    status: status.trim().to_string(),
                })
            }
        })
        .collect()
}

pub fn bluetooth_snapshot() -> BtSnapshot {
    #[cfg(windows)]
    {
        let script = "Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | \
                      ForEach-Object { \"$($_.FriendlyName)|$($_.Status)\" }";
        match powershell(script) {
            Ok(t) => {
                let devices = parse_bt_devices(&t);
                BtSnapshot {
                    note: devices.is_empty().then(|| {
                        "No Bluetooth devices found. Pairing a new device still needs the Windows pairing dialog (Phase 2).".to_string()
                    }),
                    devices,
                }
            }
            Err(e) => BtSnapshot {
                devices: Vec::new(),
                note: Some(format!("Bluetooth list unavailable: {e}")),
            },
        }
    }
    #[cfg(not(windows))]
    {
        BtSnapshot {
            devices: Vec::new(),
            note: Some("Native Bluetooth list is a Windows feature in this build.".into()),
        }
    }
}

/// Current laptop brightness 0..100 via WMI; None on desktops.
pub fn brightness() -> Option<u8> {
    #[cfg(windows)]
    {
        let script = "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness \
                      -ErrorAction SilentlyContinue | Select-Object -First 1).CurrentBrightness";
        powershell(script).ok()?.trim().parse::<u8>().ok()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn set_brightness(level: u8) -> Result<String, String> {
    #[cfg(windows)]
    {
        let level = level.min(100);
        let script = format!(
            "$m = Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods \
             -ErrorAction Stop | Select-Object -First 1; \
             Invoke-CimMethod -InputObject $m -MethodName WmiSetBrightness \
             -Arguments @{{Timeout=0; Brightness={level}}} | Out-Null"
        );
        powershell(&script)?;
        // Read back verify - never claim a change that did not stick.
        match brightness() {
            Some(now) if now.abs_diff(level) <= 2 => Ok(format!("Brightness {now}%")),
            Some(now) => Err(format!(
                "Brightness stayed at {now}% (external monitor or driver refused)"
            )),
            None => Err("Brightness control unavailable on this display".into()),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = level;
        Err("Brightness control is only available on Windows".into())
    }
}

pub fn mock_wifi() -> WifiSnapshot {
    WifiSnapshot {
        interface: Some("Wi-Fi".into()),
        state: "connected".into(),
        connected_ssid: Some("HomeNet-5G".into()),
        networks: vec![
            WifiNetwork {
                ssid: "HomeNet-5G".into(),
                signal: Some(92),
                security: "WPA2-Personal".into(),
                connected: true,
                saved: true,
            },
            WifiNetwork {
                ssid: "HomeNet".into(),
                signal: Some(74),
                security: "WPA2-Personal".into(),
                connected: false,
                saved: true,
            },
            WifiNetwork {
                ssid: "Neighbour".into(),
                signal: Some(41),
                security: "WPA3-Personal".into(),
                connected: false,
                saved: false,
            },
        ],
        note: Some("Preview with sample data - real networks appear on Windows.".into()),
    }
}

pub fn mock_bluetooth() -> BtSnapshot {
    BtSnapshot {
        devices: vec![
            BtDevice {
                name: "ZEB-THUNDER PRO".into(),
                status: "OK".into(),
            },
            BtDevice {
                name: "Bluetooth Radio".into(),
                status: "OK".into(),
            },
        ],
        note: Some("Preview with sample data - real devices appear on Windows.".into()),
    }
}

/// Search keywords surfacing native pages instead of Windows links.
pub fn query_native_page(query: &str) -> Option<&'static str> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    if ["wifi", "wi-fi", "wireless", "network", "internet", "ssid"]
        .iter()
        .any(|k| q.contains(k))
    {
        return Some("Wi-Fi");
    }
    if q.contains("bluetooth") || q.contains("pair") {
        return Some("Bluetooth");
    }
    if q.contains("brightness") || q.contains("display") || q.contains("volume") {
        return Some("Display & sound");
    }
    None
}

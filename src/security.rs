//! Antivirus (Defender) + Firewall status (v4.4).
//!
//! Status is read-only here (`Get-MpComputerStatus`,
//! `Get-NetFirewallProfile`); the on/off toggles are catalog entries
//! (ADMIN policy, reversible, undoable through the engine). Tamper
//! Protection is reported honestly: while it is on, Windows may ignore
//! or revert Defender policy changes, and this app never tries to
//! bypass it.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefenderStatus {
    pub antivirus_enabled: Option<bool>,
    pub realtime_enabled: Option<bool>,
    pub tamper_protected: Option<bool>,
    pub signature_updated: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirewallProfile {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SecuritySnapshot {
    pub defender: DefenderStatus,
    pub firewall: Vec<FirewallProfile>,
}

/// Parse `Name=Value` lines from Get-MpComputerStatus.
pub fn parse_defender(text: &str) -> DefenderStatus {
    let mut status = DefenderStatus::default();
    for line in text.lines() {
        let Some((name, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim();
        let flag = match value.to_lowercase().as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        match name.trim() {
            "AntivirusEnabled" => status.antivirus_enabled = flag,
            "RealTimeProtectionEnabled" => status.realtime_enabled = flag,
            "IsTamperProtected" => status.tamper_protected = flag,
            "AntivirusSignatureLastUpdated" if !value.is_empty() => {
                status.signature_updated = Some(value.to_string())
            }
            _ => {}
        }
    }
    if status.antivirus_enabled.is_none() && status.realtime_enabled.is_none() {
        status.note =
            Some("Defender status unavailable (another antivirus may be in charge).".into());
    } else if status.tamper_protected == Some(true) {
        status.note = Some(
            "Tamper Protection is ON: Windows may ignore Defender policy toggles until you turn it off in Windows Security yourself. Rusty never bypasses it."
                .into(),
        );
    }
    status
}

/// Parse `Name|True` lines from Get-NetFirewallProfile.
pub fn parse_firewall(text: &str) -> Vec<FirewallProfile> {
    text.lines()
        .filter_map(|line| {
            let (name, enabled) = line.trim().split_once('|')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            Some(FirewallProfile {
                name: name.to_string(),
                enabled: enabled.trim().eq_ignore_ascii_case("true"),
            })
        })
        .collect()
}

pub fn snapshot() -> SecuritySnapshot {
    #[cfg(windows)]
    {
        let defender = powershell(
            "$s = Get-MpComputerStatus; \
             \"AntivirusEnabled=$($s.AntivirusEnabled)\"; \
             \"RealTimeProtectionEnabled=$($s.RealTimeProtectionEnabled)\"; \
             \"IsTamperProtected=$($s.IsTamperProtected)\"; \
             \"AntivirusSignatureLastUpdated=$($s.AntivirusSignatureLastUpdated)\"",
        )
        .map(|t| parse_defender(&t))
        .unwrap_or_else(|e| DefenderStatus {
            note: Some(format!("Defender status unavailable: {e}")),
            ..Default::default()
        });
        let firewall =
            powershell("Get-NetFirewallProfile | ForEach-Object { \"$($_.Name)|$($_.Enabled)\" }")
                .map(|t| parse_firewall(&t))
                .unwrap_or_default();
        SecuritySnapshot { defender, firewall }
    }
    #[cfg(not(windows))]
    {
        SecuritySnapshot {
            defender: DefenderStatus {
                note: Some("Defender/Firewall status is a Windows feature in this build.".into()),
                ..Default::default()
            },
            firewall: Vec::new(),
        }
    }
}

#[cfg(windows)]
fn powershell(script: &str) -> Result<String, String> {
    let out = crate::backend::system_command(r"WindowsPowerShell\v1.0\powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .map_err(|e| format!("could not run PowerShell: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn mock_snapshot() -> SecuritySnapshot {
    SecuritySnapshot {
        defender: DefenderStatus {
            antivirus_enabled: Some(true),
            realtime_enabled: Some(true),
            tamper_protected: Some(true),
            signature_updated: Some("preview".into()),
            note: Some(
                "Preview with sample data - real status appears on Windows. Tamper Protection is ON in this preview."
                    .into(),
            ),
        },
        firewall: ["Domain", "Private", "Public"]
            .iter()
            .map(|name| FirewallProfile {
                name: name.to_string(),
                enabled: true,
            })
            .collect(),
    }
}

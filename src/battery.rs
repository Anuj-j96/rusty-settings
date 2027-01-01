//! Battery health page data: charge, health (full vs design
//! capacity), cycle count where the firmware reports it. Read-only;
//! desktops honestly show "no battery".

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BatteryHealth {
    pub percent: Option<u8>,
    pub charging: Option<bool>,
    /// Full-charge capacity / design capacity, percent.
    pub health_percent: Option<u8>,
    pub design_mwh: Option<u32>,
    pub full_mwh: Option<u32>,
    pub cycle_count: Option<u32>,
    pub note: Option<String>,
}

/// Health percent from capacities; None when either is missing/zero.
pub fn health_percent(design_mwh: Option<u32>, full_mwh: Option<u32>) -> Option<u8> {
    let (design, full) = (design_mwh?, full_mwh?);
    if design == 0 {
        return None;
    }
    Some(((u64::from(full) * 100) / u64::from(design)).min(100) as u8)
}

/// Parse `Name=Value` lines gathered from WMI battery classes.
pub fn parse_battery(text: &str) -> BatteryHealth {
    let mut health = BatteryHealth::default();
    for line in text.lines() {
        let Some((name, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim();
        match name.trim() {
            "EstimatedChargeRemaining" => health.percent = value.parse().ok(),
            "BatteryStatus" => {
                // 1 = discharging, 2 = AC, 6/7/8/9 = charging variants.
                health.charging = value
                    .parse::<u32>()
                    .ok()
                    .map(|s| matches!(s, 2 | 6 | 7 | 8 | 9));
            }
            "DesignedCapacity" => health.design_mwh = value.parse().ok(),
            "FullChargedCapacity" => health.full_mwh = value.parse().ok(),
            "CycleCount" => health.cycle_count = value.parse().ok().filter(|c| *c > 0),
            _ => {}
        }
    }
    health.health_percent = health_percent(health.design_mwh, health.full_mwh);
    if health.percent.is_none() && health.design_mwh.is_none() {
        health.note = Some("No battery found (desktop, or firmware does not report it).".into());
    } else if health.health_percent.is_none() {
        health.note =
            Some("Charge shown; this firmware does not report design/full capacity.".into());
    }
    health
}

pub fn snapshot() -> BatteryHealth {
    let mut health = BatteryHealth {
        percent: crate::extras::battery_percent(),
        ..Default::default()
    };
    #[cfg(windows)]
    {
        let script = "$b = Get-CimInstance Win32_Battery | Select-Object -First 1; \
             if ($b) { \"EstimatedChargeRemaining=$($b.EstimatedChargeRemaining)\"; \
             \"BatteryStatus=$($b.BatteryStatus)\" } \
             $s = Get-CimInstance -Namespace root\\WMI -ClassName BatteryStaticData -ErrorAction SilentlyContinue | Select-Object -First 1; \
             if ($s) { \"DesignedCapacity=$($s.DesignedCapacity)\" } \
             $f = Get-CimInstance -Namespace root\\WMI -ClassName BatteryFullChargedCapacity -ErrorAction SilentlyContinue | Select-Object -First 1; \
             if ($f) { \"FullChargedCapacity=$($f.FullChargedCapacity)\" } \
             $c = Get-CimInstance -Namespace root\\WMI -ClassName BatteryCycleCount -ErrorAction SilentlyContinue | Select-Object -First 1; \
             if ($c) { \"CycleCount=$($c.CycleCount)\" }";
        if let Ok(text) = powershell(script) {
            let parsed = parse_battery(&text);
            health.charging = parsed.charging;
            health.design_mwh = parsed.design_mwh;
            health.full_mwh = parsed.full_mwh;
            health.cycle_count = parsed.cycle_count;
            health.health_percent = parsed.health_percent;
            health.note = parsed.note;
            if health.percent.is_none() {
                health.percent = parsed.percent;
            }
        }
    }
    #[cfg(not(windows))]
    {
        health.note = Some("Battery health is a Windows feature in this build.".into());
    }
    health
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

pub fn mock_snapshot() -> BatteryHealth {
    BatteryHealth {
        percent: Some(82),
        charging: Some(true),
        health_percent: health_percent(Some(50_000), Some(43_500)),
        design_mwh: Some(50_000),
        full_mwh: Some(43_500),
        cycle_count: Some(312),
        note: Some("Preview with sample data - real battery appears on Windows.".into()),
    }
}

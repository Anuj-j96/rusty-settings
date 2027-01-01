# Native replacement audit (v4.2 Phase 1)

Directive: Rusty Settings replaces Windows Settings - changing a
setting must not redirect to the inbuilt Settings app.

Before: 265 entries = 205 native + 60 `ms-settings:` links.
After Phase 1: **239 entries = 210 native + 29 remaining links.**
31 redirect links deleted; 5 native toggles added (microphone,
typing autocorrect/autocapitalize, online speech, lock-screen
Spotlight); native Wi-Fi / Bluetooth / Display & sound pages added;
search Enter and the volume-mixer button no longer redirect.

## Implemented natively in Phase 1
- Wi-Fi page: list networks (signal/security/saved/connected),
  connect saved profile, disconnect - Windows WLAN API, no admin.
  First-time password join = Phase 2.
- Bluetooth page: paired/PnP device list. Pairing new device =
  OS dialog (Phase 2 research: WinRT pairing APIs).
- Display & sound page: brightness (WMI, read-back verified),
  master volume + mute (Core Audio `IAudioEndpointVolume`).
- Per-app audio factory fixed: class
  `Windows.Media.Internal.AudioPolicyConfig`, vtable slots 25/26,
  device-interface path ids, `RoInitialize(MTA)` - v4.1 used wrong
  class/slots, hence READ-ONLY.
- 26 links were duplicates of existing native toggles (notifications,
  multitasking, clipboard, gaming, personalization, taskbar, mouse,
  privacy location/camera, proxy, remote desktop, pen, …) - deleted,
  search now lands on the native control.

## Remaining 29 links, classified
(a) Native-feasible, Phase 2 build: apps (uninstall list), power
(timeouts via powercfg), storage (sense + scan), about (read-only
page), focus + night light (CloudStore blob patch, fragile),
startup apps (StartupApproved blob), network status (read-only),
VPN (rasdial), airplane + hotspot (WinRT Radio/tethering,
consent-gated), language (registry), sync (SettingSync groups),
battery (energy-saver threshold), high contrast (Flags + theme).
(b) Admin helper needed: windows_update (install), ethernet
(IP/DNS), date_time, troubleshoot, optional_features (DISM),
privacy_activity, privacy_diagnostics, printers (drivers).
(c) Truly OS-only dialog: accounts, default_apps (UserChoice hash +
UCPD blocks even elevated writes), sign_in (Hello enrolment),
email_accounts (WAM broker), recovery (WinRE), find_my_device
(enrolment).

Remaining links stay visible and labelled "Remaining Windows
links (not yet native)" - never claimed as native.

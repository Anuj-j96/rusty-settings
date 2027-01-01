# Changelog

## Unreleased - v4.4 (sidebar, search, force-stop, extras)

- Sidebar arranged: Rusty custom pages top (Home, Favourites, Presets,
  Wi-Fi, Bluetooth, Display & sound, Per-app audio, Force stop,
  Clipboard, Startup, Battery health, Add-ons, Antivirus & firewall,
  Request a setting), Windows most-used categories open, less-used
  inside collapsed More/Advanced, app pages at the bottom.
- Sidebar is usage-ranked: a page/category you use moves to the top
  of its section (previous top shifts to second), less-used sink
  into the collapsed group. Order persists in settings.toml.
- Search speaks user: synonyms ("close lid", "shut laptop cover",
  "stop apps tracking me"), stopwords, typo tolerance, related
  suggestions on thin results, expanded catalog keywords.
- Request a setting in-app: describe it, open a prefilled GitHub
  issue or copy the text. Nothing is sent silently.
- Force stop page: Copilot/Recall/Widgets/OneDrive/Teams stop-now
  with history undo, durable disable toggles, ADMIN-labelled services
  (DiagTrack, Search indexing, SysMain), Efficiency Mode (EcoQoS).
- Ads + Copilot OFF preset (fully live) and Policy Pack preset
  (Pro policies on Home, ADMIN steps shown skipped until helper).
- Antivirus & firewall page: Defender status incl. Tamper Protection
  honest label, real-time/behavior/cloud + firewall profile toggles,
  ADMIN, reversible, warnings.
- Auto Dark Mode schedule, Hot Corners, global Ctrl+Shift+M mic mute,
  mic mute + battery percent on Display & sound, tray seconds on
  Windows 10 too, classic right-click findable by search.
- Clipboard history: text + screenshots saved, auto-clean
  1/3/7/30 days (default 7, pinned exempt), pin/delete/search/copy.
  Off by default, runs while the app is open.
- Startup manager (StartupApproved, HKCU live, HKLM ADMIN) and
  Battery health page (charge, health %, cycles where reported).
- Add-ons page: Rusty Taskbar + Dynamic Island listed coming soon
  with honest placeholder toggles; architecture in docs/ADDONS.md.
- Catalog 224 -> 237 settings (121 native, 76 ADMIN, 40 links),
  10 presets.

## v4.2.0 - 2026-12-26 (native replacement Phase 1: no redirects)

- Directive: Rusty Settings replaces Windows Settings. **31 redirect
  links deleted** (60 → 29 remaining, labelled honestly), catalog
  265 → 239 entries (210 native). Search Enter and the volume-mixer
  button no longer open Windows Settings.
- **Wi-Fi page**: native list/connect saved/disconnect via netsh.
- **Bluetooth page**: native device list (pairing new = Phase 2).
- **Display & sound page**: native brightness (WMI, read-back
  verified) + master volume/mute (Core Audio).
- **Per-app audio factory fixed**: correct WinRT class, vtable
  slots 25/26, device-interface ids, RoInitialize(MTA).
- New native toggles: microphone access, typing autocorrect /
  autocapitalize, online speech, lock-screen Spotlight.
- Audit + remaining classification: docs/NATIVE-AUDIT.md.
- Update popup now checks on **every app open** (24h rate limit
  removed). Buttons: Update now / **Skip for today** (returns
  tomorrow, date persisted in settings.toml) / Skip this version.
  Check stays background + fail-silent offline.

## v4.1.1 - 2026-12-26 (hotfix: Windows link failure)

- Fix `LINK : fatal error LNK1181: cannot open input file 'combase.lib'`
  on GitHub Actions and stock Visual Studio installs: combase.dll
  (RoGetActivationFactory / Windows*String) is now loaded dynamically
  via LoadLibraryW/GetProcAddress instead of linking combase.lib.
  Per-app audio behaviour unchanged; if combase.dll is unavailable,
  routing reports unavailable and offers the volume mixer.

## v4.1.0 - 2026-12-26 (lid-close + per-app audio, from Reddit feedback)

- **When I close the lid** (Power): Sleep / Hibernate / Do nothing /
  Shut down, separately **on battery** and **plugged in**, via
  `powercfg` (SUB_BUTTONS/LIDACTION). Search "close lid", "external
  monitor" or "laptop awake". Current value shows in the dropdown
  before you change it; snapshot/undo restores the exact prior index.
  No admin needed. Windows catalog is now 265 settings.
- **Per-app audio** (new page): lists apps playing audio with where
  each app plays **now** shown first (unplug the headset, Refresh,
  see the fallback), then a dropdown to send an app to headphones or
  speakers. Search "send Discord to headphones" or "volume mixer".
  Uses Core Audio sessions + the same persisted-endpoint interface as
  Windows' volume mixer; if that interface is unavailable on your
  build the page is honestly read-only with an Open volume mixer
  button - never a faked success. Changes are undoable from History.
- **History old→new labels**: rows now read e.g.
  "On battery: Sleep → Do nothing" instead of a setting id.

## v4.0.1 - 2026-12-26 (hang fix + auto-update popup)

- Auto-update popup: once a day, in the background (never blocks the
  UI, silent offline), the app checks GitHub Releases. If a newer
  version exists, a banner offers Update now / Later / Skip this
  version (skip is remembered). Nothing downloads without a click;
  Update now downloads the right asset for your OS (Windows Setup /
  Linux AppImage / macOS dmg), verifies its size, and launches the
  installer (Windows: app closes so files unlock). No new dependency -
  uses the OS curl.

- Fixed app hanging (Not responding, CPU spin) when clicking Open on a
  Windows Settings link / applying a native-page link: the cross-platform
  `open_uri` wrapper called itself infinitely on Windows instead of
  `cx.open_url`. Regression test added. That freeze also made every
  other button look dead until force-stop.
- Windows Settings category (60 link rows) now renders 24 cards at a
  time with Show more, instead of all 60 at once freezing the window.
- Theme-type settings (dark mode, transparency) now broadcast
  WM_SETTINGCHANGE after apply/preset, so Windows actually refreshes
  instead of the change looking like it did nothing.

## Unreleased - cross-platform release packaging (2026-12-25)

- Windows: Inno Setup installer (`installer/RustySettings.iss`),
  portable `RustySettings.exe` zip, GitHub Actions release workflow
  (tag `v*` builds Windows/Linux/macOS and publishes a GitHub Release
  with setup file; README Download links there). Unsigned for now -
  SmartScreen warning documented.
- Linux beta: real GNOME backend via `gsettings`/dconf, 60-entry
  catalog, same snapshot/undo model, AppImage + tar.gz + .desktop
  packaging.
- macOS beta: `defaults`/plist backend, 45-entry catalog, .app bundle
  script + CI job (zip/dmg). Unsigned, Gatekeeper warning documented.
- README rewritten in simple English + 9 translations (hi, es, fr,
  de, pt-BR, ru, ja, zh-CN, ar) with language switcher.
- Windows catalog/behaviour unchanged (263 entries).

## v4.0.0 - 2026-12-24 (exact RustyFiles UI)

- Settings UI/window rebuilt on RustyFiles' actual code + exact stack
  (rf-gpui fork + gpui-kit 1.0.0, MIT + attribution, pinned
  rustyfiles @35ed0f0): copied theme/liquid/font/Inal Sans/
  settings_find/accent/select_box, titlebar Settings chip, grouped
  collapsible nav with scroll, narrow icon-strip.
- Home/Favourites/Presets/History/Appearance/About restored in exact
  UI; all 263 catalog entries (26 categories) reachable: toggles
  apply+undo with restart hints, enums via exact dropdowns, links
  Open, ADMIN + WINDOWS 11 ONLY badges explain on click.
- Search grouped into tweaks + native Windows Settings pages;
  Enter on `bluetooth` opens the native page. Ctrl+K/Esc keyboard.
- Materials HyperGlass/Mica/Acrylic/Solid with opacity + blur
  sliders, readable default; Dark/Light/Black/System themes.
- Measured on Windows 10 by maintainer: 44.4 MB stable (Stage 1
  exact-UI build). Next: installer/GitHub Releases, then Linux/macOS.

## v3.0.0 - 2026-12-22 (catalog complete: 263 entries)

- **All remaining Windows settings ported** from the GDI line catalog:
  **263 entries** = 173 toggles + 30 enums + 60 `ms-settings:` links,
  8 presets, 25 categories (Personalization, Taskbar, Explorer,
  Privacy, System, Accessibility, Input, Gaming, Multitasking, Start,
  Notifications, Clipboard, Display, Network, Sound, Apps, Update,
  Security, Developer, Power, Lock Screen, Search, Widgets, Admin,
  Debloat, Windows Settings). Sidebar counts, search, favourites,
  presets and history work over the full catalog.
- **201 entries live now** (HKCU toggles/enums + deep links).
  **62 ADMIN entries** (HKLM policy, services, scheduled tasks, Appx
  debloat) are badged ADMIN and disabled until the elevated helper
  (v3.1): clicking one explains, presets skip them and apply the rest,
  engine/CLI reject them with a clear error - never silent, never
  written unelevated. HKLM state is read-only displayed where present.
- Catalog validation: unique ids, build gating, HKLM keys allowed only
  on admin=true entries, action entries must be admin.

## v2.0.1 - 2026-12-22 (Home overlap fix + HyperGlass controls)

- **Home Quick setup overlap fixed** (found on real Windows): fixed
  400px wrap cells replaced by a responsive 2-column grid; each cell
  flexes to half the card, text column can shrink/wrap inside its own
  cell (`min_w 0` + overflow hidden + truncated titles), toggle column
  reserved (`flex_shrink_0`). Same pattern applied to feature rows and
  every setting row - no overlap at any window width.
- **HyperGlass controls** (RustyFiles-style, in Appearance): on/off,
  blur intensity slider (0–40) and surface opacity slider (40–100%),
  persisted in settings.toml, applied live to the simulated frosted
  look (panel lift, hairlines, backdrop tint). Real DWM backdrop blur
  needs a transparent window + composition APIs - deferred, documented.
- **Appearance page like RustyFiles:** Light/Dark/System theme cards,
  accent swatches (6), HyperGlass section, compact/comfortable density
  toggle (52px/64px rows), animations toggle. Spring animation kept.

## v2.0.0 - 2026-12-22 (GPUI restart, max UI clone)

Author's priority (2026-12-22): proper RustyFiles UI clone + smooth
animation FIRST; RAM optimization is a later phase.

- **RustyFiles clone chrome** (style recreated originally, MIT - see
  ACKNOWLEDGMENTS.md): tab bar with nav arrows/tab/close/new-tab,
  breadcrumb pill, glassy near-black window, sidebar with PINNED /
  CATEGORIES sections + glyphs + accent pill selection, toolbar row,
  grouped rounded cards, Home quick-setup 2-column toggle grid +
  quick-access cards, thin borders, matched spacing/typography.
- **Smooth GPU animation:** GPUI-native spring switch knobs
  (velocity-preserving retarget), page fade/slide on navigation,
  hover transitions. Frames only while something moves; zero idle
  timers/polling; respects reduce-motion; Animations toggle in
  quick setup + Appearance.
- **Features adapted & functional:** Light/Dark/System + TOML prefs,
  Start with Windows (HKCU Run, real), HyperGlass frosted look
  toggle (simulated glass; real backdrop blur later), admin-features
  toggle (preference saved; elevation helper in v2.1), search,
  presets, favourites, history undo - 125-entry engine wired for real.
- RAM: GPUI shell will use far more than the GDI shell's measured
  1.9 MB idle; not yet measured on Windows. RAM optimization is
  explicitly deferred to a later version. **Unverified on real
  Windows yet** (rendering, animation feel, RAM, GT 730 Direct3D).
- (2026-12-21 base below.)

- **New GPUI shell** (gpui 0.3 + gpui_platform, default-features off;
  gpui-component evaluated and rejected for size) in the RustyFiles
  settings style (MIT, see ACKNOWLEDGMENTS.md): sidebar pages, grouped
  card sections, title+description+On/Off-switch rows, tab + breadcrumb
  chrome, Home quick-setup grid + quick-access cards.
- Light / Dark / System theme (System follows Windows), app settings
  persisted as TOML in `%APPDATA%\RustySettings\settings.toml`.
- Same engine/catalog as v1.3 (125 entries): search, favourites, recent,
  presets, history with per-batch undo, deep links - all wired for real.
- Low idle by design: no timers/polling, animation frames only while
  moving. See FULL-PLAN.md for targets.
- The completed GDI line (to v10) is preserved on branch `gdi-v10-line`;
  its features return version by version (admin helper in v2.1).

## v1.3.0 - 2026-12-21

- History page: every batch listed with its own Undo (CLI
  `history undo <id>`), exact absent-value restore as before.
- Profile export/import JSON (GUI Tools + CLI `profile export/import`),
  applied as one undoable batch, unknown/gated entries skipped+reported.
- Presets expanded to 7: Gaming Mode, Focus, Privacy Deep (HKCU part),
  Clean Desktop added.

## v1.2.0 - 2026-12-21

- Catalog 45 → 125 entries: new Gaming, Accessibility, Input, Start,
  Notifications, Clipboard and Multitasking categories, more
  Taskbar/Explorer/Personalization/Privacy/System settings, 29
  ms-settings deep links. Risk labels, build gating, restart notes and
  search synonyms on every entry; unknown defaults stay UNKNOWN.
- Favourites: pin any setting (Pin button / `fav toggle <id>`),
  persisted in `%APPDATA%\RustySettings\favourites.json`, own sidebar
  section. Recent section from change history.
- Keyboard navigation: arrow keys move between rows, Space/Enter
  activates, list scrolls to follow focus.
## v1.1.1 - 2026-12-22

Patch from the author's real-Windows v1.1.0 test (good, **1.9 MB RAM
idle**, but animation not smooth):

- **Animation smoothness root cause fixed.** `WM_TIMER` (16 ms) and
  `GetTickCount64` both quantize to ~15.6 ms on Windows, so frames
  stepped/jittered. Now: QueryPerformanceCounter fractional dt, 1 ms
  timer resolution (`timeBeginPeriod`) only while animating, 8 ms tick,
  `DwmFlush` vsync pacing, 240 Hz fixed-substep toggle spring, and
  dirty-rect-only repaints for status/search. Timer and raised
  resolution both die on settle - idle CPU/RAM cost unchanged (~2 MB).
- **RustyFiles-style chrome (cheap GDI):** breadcrumb pill
  (Home › Category), thin glassy window border. Grouped list, logo
  and palette unchanged. No new dependencies.

## v1.1.0 - 2026-12-20

Fixes from the first real-Windows test of v1.0.0:

- **No more blink/lag on toggle click.** v1 destroyed and recreated
  ~135 row controls and broadcast a system-wide theme-change message on
  every click. Now a click updates only that row's toggle in place,
  controls are pooled/reused, painting is double-buffered with
  background-erase suppressed, and `WM_SETTINGCHANGE` is broadcast only
  for dark mode / transparency.
- **UI polish:** card-style rows with accent bar, larger pill toggles
  with hover/pressed/focus states, owner-drawn sidebar with orange
  selection (no default blue), header accent line, search cue banner,
  outlined Undo button.
- **Smooth animation, zero idle cost:** toggle knobs slide (~140 ms,
  ease-out) with track colour blend, hover fades, sliding sidebar
  selection pill with category glyphs + counts, staggered list
  fade/slide-in, eased mouse-wheel scroll, status fade-in, gradient
  cards, gear logo mark + rounded search pill in the header. One
  shared 16 ms timer runs only while an animation is in flight and is
  killed when settled - no timer, thread, or repaint at idle, a few
  floats of state per button, no new dependencies. Respects the
  Windows "show animations" setting (snaps instantly when off).
- **Micro-interactions** (technique adapted from a reel Anuj sent,
  original GDI implementation, same zero-idle-cost timer): toggle
  squash - spring overshoot, knob stretches mid-travel, glossy
  highlight + inner track shadow; sidebar tab-pill stretches while
  gliding; search pill expands with accent ring on focus; magnetic
  hover glow follows the cursor inside buttons (content leans 1-2px,
  controls never move); preset Apply morphs to a progress sweep then
  "Done"; enum settings open an origin-aware menu growing from the
  button (checked current option, arrows/Enter/Esc, click-outside
  closes) instead of click-to-cycle. Skipped: hold-to-confirm (no
  destructive action - presets keep Preview confirm), skeleton
  handoff (no loading state), velocity tilt (hurts readability),
  liquid heart (no favourite button).
- **Apple-style design pass** (principles adapted originally, Rusty
  identity kept - burnt-orange accent, warm dark palette, same logo;
  no Apple assets/trademarks): grouped inset list like iOS Settings -
  one large rounded container per category with hairline separators
  inset from the left and letterspaced small-caps section headers
  (search results group by category too); frosted-look header/sidebar
  simulated with gradients + light top edge + soft shadow (no real
  blur, zero memory cost); iOS/macOS Settings sidebar with coloured
  rounded-square icon tiles and a soft sliding selection pill;
  typography hierarchy with generous whitespace on an 8pt grid;
  iOS-proportioned switches (orange ON, neutral grey OFF, squash
  spring kept); pill buttons, frosted enum menu with hairline
  separators; accent used sparingly (selection, ON toggles, focus).
  All animation/micro-interaction and blink/lag fixes intact, same
  single timer, idle CPU zero.
- **Dark title bar** actually applied (DWM attribute 20, fallback 19,
  plus Windows 11 caption/border colours matching the palette).
- **No clipped descriptions:** row text is painted by the panel with
  wrapping, DPI-scaled layout (100%/125%+).
- Build-gated settings show a **WINDOWS 11 ONLY** badge instead of
  looking like dead buttons.
- **Logo:** same design, recreated crisp at 1024px with SVG source
  (`assets/rusty-settings-logo.svg`, `assets/rusty-settings-icon.svg`),
  balanced lockup layout, regenerated multi-size `.ico`, no edge fringe;
  README shows it centered at width 220.
- **Exe icon:** `build.rs` now finds `rc.exe` under the Windows Kits 10
  SDK folders when it is not on PATH, so the logo embeds on a normal
  Rust + Build Tools install.

## v1.0.0 - 2026-12-20

Initial release.

- 45-entry declarative TOML catalog: 34 HKCU settings (27 toggles +
  7 enums: Personalization, Taskbar, Explorer, Privacy, System/Input)
  and 11 `ms-settings:` deep links to native Windows Settings pages.
- Snapshot/apply/verify/history/undo change engine, including
  absent-value-aware undo (a value that did not exist before is deleted
  again, not replaced with a guessed default).
- 3 presets (Clean Taskbar, Privacy Basic, Explorer Pro) with preview
  and single batch undo.
- Native Win32 GUI (direct FFI, no WebView) + CLI, search, categories,
  Windows-build gating. HKCU only, no admin. Deps: serde/toml/serde_json.

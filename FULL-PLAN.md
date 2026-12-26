# Rusty Settings - Full Plan (v2 GPUI restart, 21 Dec 2026)

Decision by Anuj: **full GPUI, with low RAM and idle CPU.** Restart from v2.
The completed GDI line (v1.1→v10) is preserved on branch `gdi-v10-line`
as fallback/reference; features return one version at a time, each pushed,
tested on Anuj's Windows 10 PC, bugs fixed as patch releases, then next.

## Evaluating the Claude / RustyFiles guide, point by point

| Guide point | Verdict | Reason |
|---|---|---|
| Copy settings layout structure | **Adopt** | Sidebar pages + grouped sections is exactly a settings app's shape. Done in v2.0. |
| Sidebar page navigation | **Adopt** | Home/All/Favourites/Recent/Presets/History/categories/Appearance. Done. |
| Grouped settings sections | **Adopt** | Category cards with hairline rows, RustyFiles/Apple style. Done. |
| Row: title + description + control | **Adopt** | Already our model; restyled with On/Off switches. Done. |
| Light / Dark / System theme | **Adopt** | System reads `AppsUseLightTheme`. Done (Appearance page). |
| TOML settings persistence | **Adopt** | `%APPDATA%\RustySettings\settings.toml` (theme/accent/animations/start page/window size), atomic write, only on change. Done. |
| Add GPUI dependency | **Adopt (Anuj's call)** | `gpui 0.3` + `gpui_platform 0.3`, default-features off. GPU rendering, event-driven. |
| gpui-component / gpui_kit | **Reject for now** | 60+ components = large extra dep tree + assets for controls we already draw in ~50 lines each. Plain GPUI keeps exe/deps down. Revisit only if a control (real text input, dropdown) proves painful. |
| Copy `crates/rf-app/src/settings.rs` code | **Adapt, not copy-paste** | Style/layout recreated originally in our code; no upstream files copied. MIT attribution kept regardless (ACKNOWLEDGMENTS.md). |
| File-manager logic / shell integration / marketplace | **Reject** | Out of scope, per guide. Dock/HyperGlass are v7 *ideas*, evaluated then. |
| MIT attribution | **Adopt** | Exact notice: Copyright (c) 2026 Özer Güzel (gelenmedya). Done. |

## Low RAM / idle CPU strategy (measurable)

Honest baseline: GDI v1.1 exe was ~735 KB. GPUI is a GPU framework -
exe will be **megabytes, RAM tens of MB**. "Low" now means low *for GPUI*
and provably zero idle work, not GDI numbers. Do not claim otherwise.

Design rules in code:
- **No timers, no polling, no animation loops, no background threads of ours.**
  Render happens only after a click/key (`cx.notify()`).
- Only the current page's rows are built; no images/bitmaps/fonts bundled.
- `default-features = false` on gpui/gpui_platform; no gpui-component.
- Release: `opt-level="z"`, `lto="fat"`, `codegen-units=1`, `strip`, `panic="abort"`.
- Engine/catalog unchanged (125 entries, snapshot/undo) - UI is a shell.

Targets for Anuj to verify on Windows 10 (Task Manager → Details):
1. Idle CPU **0%** over 60 s untouched (the hard requirement).
2. RAM recorded and compared vs Windows Settings (~50–150 MB) - aim **under it**.
3. Cold start to interactive **< 1 s** on his i5/GT 730.
4. Toggle click: no blink, no system lag (the v1 bug must stay dead).
If RAM/startup miss badly → fallback is `gdi-v10-line` (complete app) or
trim GPUI features further; decision after real numbers, not guesses.

## Risks
- **GPUI Windows maturity:** pre-1.0 (0.3), API churn between releases;
  pin exact minor, upgrade deliberately per version.
- **GPU/driver:** GT 730 is old; GPUI Windows uses Direct3D - if rendering
  glitches, that's the first suspect. Test on his PC is the gate.
- **Exe size / build time:** hundreds of transitive crates; first
  `cargo build --release` on his PC will take minutes and GBs of target/.
  C: space was tight - build on E: if needed.
- **Text input:** plain GPUI has no ready text field; v2 search is a
  key-capture box (type/backspace/Esc). IME/paste deferred.
- **Unverified:** everything GPUI on real Windows until Anuj runs it.
  Linux `cargo check`/tests passing ≠ Windows works.

## Roadmap - push → test → fix → next (patch = x.y.1)

- **v2.0.0 GPUI shell** (this): RustyFiles-style UI, themes, TOML prefs,
  quick setup, search, favourites/recent, presets, history, undo. 125 settings.
- **v2.1** Admin helper returns: elevated allowlisted helper, HKLM privacy,
  telemetry services/tasks, restore-point offer (port from gdi-v10-line).
- **v3.0** Catalog 125 → 263, 60 deep links (port catalog data).
- **v4.0** Managers: startup apps, installed apps, context menu, associations.
- **v5.0** Services/tasks manager, power plans, env editor, hosts, network tools.
- **v6.0** Opt-in debloat (restore-first, never default), optional features.
- **v7.0** Personalization studio + evaluate HyperGlass (frosted) / Dock ideas.
- **v8.0** Automation: profiles on login, CLI JSON/quiet, catalog plugins.
- **v9.0** Accessibility, keyboard-first, tray + hotkey (off default), DPI.
- **v10.0** Final: installer, GitHub Actions releases, update check, docs, QA.

Gate every version: fmt/clippy/tests here → Anuj pushes tag → builds/tests
on Windows 10 → bugs fixed as patch → only then next version starts.

# Paste-ready prompt for Claude / EDITH - second opinion on the plan

Copy everything inside the code block and paste it to Claude.

```text
You are reviewing a real project plan. Be direct, challenge weak points,
and give concrete fixes. Do not just praise it.

PROJECT: "Rusty Settings" - a lightweight Windows settings/tweak hub in
Rust (not a Windows Settings clone). Declarative TOML catalog of settings
(125 entries: HKCU toggles/enums + ms-settings deep links), snapshot ->
apply -> read-back verify -> undo engine, presets, favourites, history,
CLI. Solo student developer, Windows 10 PC (i5 12th gen, 16GB, GT 730),
pushes versions to GitHub one by one, tests each on real Windows, fixes
bugs as patch releases before the next version.

HISTORY: v1.0-v1.3 shipped with a native Win32 GDI GUI (exe ~735KB, idle
CPU 0, Apple-style grouped UI). A complete GDI version up to v10 exists
on a backup branch (admin helper, 263-entry catalog, managers, debloat,
installer) but was built without per-version Windows testing.

NEW DECISION: Restart from v2 with a full GPUI (Zed's framework, gpui
0.3 + gpui_platform, default-features off) shell copying the settings UI
style of RustyFiles (github.com/gelenmedya/rustyfiles, MIT): sidebar page
navigation, grouped card sections, title+description+control rows,
On/Off switches, quick-setup grid, Light/Dark/System theme, TOML
persistence for app settings. We rejected gpui-component (60+ components)
to keep deps/size down and drew our own controls. Hard requirements:
low RAM and 0% idle CPU (no timers/polling/animation loops, render only
on state change).

ROADMAP: v2.0 GPUI shell (125 settings) -> v2.1 elevated allowlisted
admin helper + HKLM/telemetry -> v3 catalog 263 -> v4 startup/apps/
context-menu managers -> v5 services/power/hosts -> v6 opt-in debloat
-> v7 personalization + HyperGlass/Dock ideas -> v8 automation/CLI JSON
-> v9 accessibility/tray/hotkey -> v10 installer/GitHub Actions final.
Each version: push tag, test on Windows 10, patch fixes, then next.

REVIEW THESE SPECIFICALLY:
1. Is GPUI 0.3 on Windows mature enough for this, vs staying native GDI?
   What breaks first on an old GPU (GT 730)?
2. Realistic RAM/exe-size/startup expectations for a GPUI app like this,
   and concrete ways to cut them further.
3. Plain GPUI vs gpui-component: was rejecting it right? Text input and
   dropdowns are our known weak spots.
4. Roadmap order: anything mis-sequenced, missing, or too risky for a
   solo dev? What would you cut?
5. Admin helper security: elevated process accepting only catalog IDs
   over a named pipe - holes in that design?
6. The push-test-fix gate per version: any process improvement?

Answer in sections matching the 6 questions, short and specific.
```

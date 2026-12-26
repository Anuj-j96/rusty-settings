# Differences from rustyfiles (v4 exact-ui port)

Reference: rustyfiles @ `35ed0f0`. Anything not listed here that
differs visually is a bug in the copy.

## Intentional (brief §5)

1. App name **Rusty Settings**, our gear-and-toggle logo/icon; no
   rustyfiles name, wordmark, splash or brand fonts.
2. Page contents are our catalog's settings (265 entries, 26
   categories) instead of theirs; row layout/components identical.
3. No file-manager features: no address bar, folder view, dock,
   addable/closable tabs. Title bar keeps one non-closable
   "Settings" tab chip, no "+" button.
4. English text only (upstream source strings are Turkish).

## v4.0.0 final state / remaining limitations

- Done: material modes (HyperGlass/Acrylic/Mica/Solid) with
  surface-opacity + blur sliders persisted in settings.toml, grouped
  collapsible nav with scroll, Home/Favourites/Presets/History/
  Appearance/About pages, exact `select_box.rs` dropdowns, ranked
  search grouped into tweaks + Windows Settings pages with found
  pulse, Ctrl+K/Esc keyboard basics, dark default + light/black/
  system themes, ADMIN/WINDOWS 11 ONLY badges explain on click,
  failed writes show an error status card (no freeze/crash).
- Windows Settings search: upstream `settingscat.rs` (648 lines,
  reads `%WINDIR%\ImmersiveControlPanel` XML catalogue, resolves
  indirect strings, launches Control Panel/command/shell entries via
  their `activate`/`shell` modules) was evaluated and NOT copied:
  it pulls file-manager launch machinery and a command-execution
  surface we do not want. Equivalent implemented with our own data:
  the catalog's 60 `ms-settings:` native pages are searchable beside
  our tweaks, grouped separately; Enter on an exact native keyword
  (e.g. `bluetooth`) opens that Windows page.
- HyperGlass capture engine (`rf-glass`: 23 files, ~711 KB, Windows
  Graphics Capture + HLSL lens + cross-process plumbing, plus
  `glass.rs`/`glass_watch.rs`) evaluated and NOT copied for v4.0.0:
  high integration/RAM risk on Windows 10 for blur-amount control.
  Glass material uses DWM Acrylic blur-behind + our opacity veil
  (readable default); blur slider is a saved preference, DWM blur
  amount is system-fixed. `fluent_menu.rs` not copied (select_box
  only). Registry writes are small HKCU operations done inline;
  catalog/search are in-memory.
- Accent colour read once at palette build; live registry watcher
  (`follow_system_accent`) is shimmed to a no-op watcher.
- User theme folders (`themes.rs`) not copied; palette unmodified.
- Narrow-window icon-strip nav (<760px) is our adaptation, not yet
  pixel-matched to upstream.
- Windows 10: no Mica material — palette paints its own ground /
  Acrylic fallback per upstream `window_material`; the window will
  not be pixel-identical to Windows 11 there.

## Cross-platform release (2026-12-25)

- Windows behaviour/catalog 265 entries (lid-close via powercfg added v4.1). Linux (GNOME,
  60 entries via `gsettings`/dconf) and macOS (45 entries via
  `defaults`/plist) are beta catalogs on the same engine: snapshot,
  write, read-back verify, history, undo. `key` = gsettings schema /
  defaults domain, `value_name` = key inside it.
- Linux undo note: `gsettings get` always returns the effective value
  (user or default), so snapshots hold the real prior value and undo
  writes it back; delete = `gsettings reset`.
- macOS undo note: absent keys read as absent, so absent-value-aware
  undo is exact (delete = `defaults delete`). Dword values are written
  with `-int`; most macOS apps treat `-int 1/0` and `-bool` alike.
- Packaging: Windows Inno Setup installer + portable zip, Linux
  AppImage + tar.gz + .desktop, macOS .app zip (+dmg in CI). All
  unsigned: SmartScreen (Windows) and Gatekeeper (macOS) warnings are
  expected and documented in README. No Apple notarization without a
  paid Developer ID.
- GitHub Actions `release.yml` builds all three on tag `v*` and
  attaches files to the GitHub Release; `workflow_dispatch` builds
  artifacts only.

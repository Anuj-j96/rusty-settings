# Differences from rustyfiles (v4 exact-ui port)

Reference: rustyfiles @ `35ed0f0`. Anything not listed here that
differs visually is a bug in the copy.

## Intentional (brief §5)

1. App name **Rusty Settings**, our gear-and-toggle logo/icon; no
   rustyfiles name, wordmark, splash or brand fonts.
2. Page contents are our catalog's settings (263 entries, 25
   categories) instead of theirs; row layout/components identical.
3. No file-manager features: no address bar, folder view, dock,
   addable/closable tabs. Title bar keeps one non-closable
   "Settings" tab chip, no "+" button.
4. English text only (upstream source strings are Turkish).

## Stage-2 state / remaining limitations

- Stage 2 done: material modes (HyperGlass/Acrylic/Mica/Solid) with
  surface-opacity + blur sliders persisted in settings.toml, grouped
  collapsible nav with scroll, Home/Favourites/Presets/History/
  Appearance pages, exact `select_box.rs` dropdowns, working search
  with found pulse, dark default + light/black themes.
- HyperGlass capture engine (`rf-glass`, `glass.rs`, `glass_watch.rs`)
  not copied: Glass material uses DWM Acrylic blur-behind + our
  opacity veil; blur slider is a saved preference, DWM blur amount
  is system-fixed. `fluent_menu.rs` not copied (select_box only).
- Accent colour read once at palette build; live registry watcher
  (`follow_system_accent`) is shimmed to a no-op watcher.
- User theme folders (`themes.rs`) not copied; palette unmodified.
- Narrow-window icon-strip nav (<760px) is our adaptation, not yet
  pixel-matched to upstream.
- Windows 10: no Mica material — palette paints its own ground /
  Acrylic fallback per upstream `window_material`; the window will
  not be pixel-identical to Windows 11 there.

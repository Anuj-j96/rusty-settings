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

## Stage-1 limitations (to close in later stages)

- HyperGlass engine (`rf-glass`, `glass.rs`, `glass_watch.rs`) not
  copied yet: Mica/Acrylic/Solid materials only, `p.liquid` always
  false, so liquid switch/slider rendering is compiled but inactive.
- `fluent_menu.rs` / `select_box.rs` exact Acrylic dropdown not yet
  copied: enum/link/admin rows show a state label in stage 1.
- Settings search box is a visual shell; full search
  (`collect`/`matching`) is stage 2.
- Accent colour read once at palette build; live registry watcher
  (`follow_system_accent`) is shimmed to a no-op watcher.
- User theme folders (`themes.rs`) not copied; palette unmodified.
- Narrow-window icon-strip nav (<640px pane) not yet ported.
- Windows 10: no Mica material — palette paints its own ground /
  Acrylic fallback per upstream `window_material`; the window will
  not be pixel-identical to Windows 11 there.

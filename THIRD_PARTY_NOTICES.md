# Third-party notices

Rusty Settings v4 (branch `v4-exact-ui`) reuses RustyFiles' settings
UI/window code and its exact GPUI stack, with the notices below.

## rustyfiles — MIT

Source: https://github.com/gelenmedya/rustyfiles @ `35ed0f0`
(1.3.3-beta.1). Copied files (each carries an
`Adapted from rustyfiles (MIT, (c) 2026 Özer Güzel) <path> @35ed0f0`
header; changes limited to `use` paths, shim types in
`src/v4/shim.rs`, and non-Windows stubs in `accent.rs`):

- `src/v4/theme.rs` ← `crates/rf-app/src/theme.rs`
- `src/v4/liquid.rs` ← `crates/rf-app/src/liquid.rs`
- `src/v4/ui_font.rs` ← `crates/rf-app/src/ui_font.rs`
- `src/v4/settings_find.rs` ← `crates/rf-app/src/settings_find.rs`
- `src/v4/accent.rs` ← `crates/rf-win/src/accent.rs`
- `src/v4/select_box.rs` ← `crates/rf-app/src/select_box.rs` (stage 2;
  Turkish source strings translated to English, platform-window
  dark-mode/capture calls shimmed in `src/v4/shim.rs`)
- Excerpts adapted in `src/bin/rusty-settings-v4.rs`:
  `crates/rf-app/src/settings_view.rs` (switch, card/shell/card_body,
  nav column metrics) and `crates/rf-app/src/workspace.rs`
  (render_titlebar shape), `crates/rf-app/src/lib.rs` (window options,
  application/assets/init), `crates/rf-app/src/settings.rs`
  (apply_component_theme shape)

```
MIT License

Copyright (c) 2026 Özer Güzel (gelenmedya)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## rf-gpui / GPUI — Apache-2.0

GPUI crates come from the RustyFiles fork
https://github.com/gelenmedya/rf-gpui @
`95d23998b9da22d534b9f6d49574acea7cf2dfb6` (see `[patch.crates-io]`
in Cargo.toml), a fork of Zed Industries' GPUI
(https://github.com/zed-industries/gpui), Apache License 2.0.
Copyright Zed Industries, Inc.; fork changes by gelenmedya.
Licence text: https://www.apache.org/licenses/LICENSE-2.0
(`LICENSE-APACHE` in the rf-gpui repository).

## gpui-kit / gpui-component — Apache-2.0

`gpui-kit = 1.0.0` (crates.io) and `gpui-component 1.0.0` (via the
rf-gpui `compat/` patch), Longbridge
(https://github.com/longbridge/gpui-kit), Apache License 2.0 for
software source. Licence text:
https://www.apache.org/licenses/LICENSE-2.0

## gpui-kit-assets icons — ISC / MIT

Lucide icons (https://lucide.dev), ISC License, Copyright (c) Lucide
Icons and Contributors; Feather-derived icons MIT, Copyright (c)
2013-present Cole Bemis. Attribution as in `LICENSE-LUCIDE` shipped
with gpui-kit-assets.

## Inal Sans — SIL Open Font License 1.1

`src/v4/assets/fonts/InalSans-{Regular,Medium,SemiBold,Bold}.ttf`:
Copyright (c) 2025 Mark Davis, "Cal Sans UI" renamed/hinted as
Inal Sans. Shipped with `InalSans-OFL.txt`, `OFL.txt` and
`InalSans-README.txt` beside the font files, per OFL 1.1. The font
is not sold on its own; its name is kept as is.

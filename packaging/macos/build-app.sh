#!/usr/bin/env bash
# Usage: build-app.sh <binary> <dist-dir>
# Builds "Rusty Settings.app" + RustySettings-macOS.zip (+ .dmg when
# hdiutil is present). Unsigned: Gatekeeper warns on first launch,
# right-click -> Open. No notarization without an Apple Developer ID.
set -euo pipefail
BIN="$1"; DIST="$2"
APP="$DIST/Rusty Settings.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/RustySettings"
chmod +x "$APP/Contents/MacOS/RustySettings"
cp packaging/macos/Info.plist "$APP/Contents/Info.plist"
if command -v iconutil >/dev/null && command -v sips >/dev/null; then
  ICONSET="$(mktemp -d)/rusty.iconset"; mkdir -p "$ICONSET"
  for s in 16 32 64 128 256 512; do
    sips -z $s $s assets/rusty-settings-icon.png \
      --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/rusty-settings.icns" || true
fi
(cd "$DIST" && zip -qr RustySettings-macOS.zip "Rusty Settings.app")
if command -v hdiutil >/dev/null; then
  hdiutil create -volname "Rusty Settings" -srcfolder "$APP" \
    -ov -format UDZO "$DIST/RustySettings-macOS.dmg" || true
fi

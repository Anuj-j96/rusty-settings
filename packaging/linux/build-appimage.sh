#!/usr/bin/env bash
# Usage: build-appimage.sh <binary> <dist-dir>
# Builds dist/appdir (also used for the tar.gz) and
# RustySettings-Linux-x86_64.AppImage. Uses the installed appimagetool,
# or downloads one.
set -euo pipefail
BIN="$1"; DIST="$2"
APPDIR="$DIST/appdir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp "$BIN" "$APPDIR/usr/bin/rusty-settings"
cp packaging/linux/rusty-settings.desktop "$APPDIR/usr/share/applications/"
cp packaging/linux/rusty-settings.desktop "$APPDIR/rusty-settings.desktop"
cp assets/rusty-settings-icon.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/rusty-settings.png"
cp assets/rusty-settings-icon.png "$APPDIR/rusty-settings.png"
cat > "$APPDIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/rusty-settings" "$@"
RUN
chmod +x "$APPDIR/AppRun" "$APPDIR/usr/bin/rusty-settings"
chmod -R a+rX "$APPDIR"

# Both downloads are fixed versions with a SHA-256 check: the runtime becomes
# part of the AppImage that users start. A failed check stops the script.
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fetch() { # <url> <sha256> <file>
  curl -fsSL -o "$3" "$1"
  echo "$2  $3" | sha256sum -c -
}
fetch https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
  2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d "$TMP/runtime"
TOOL="$(command -v appimagetool || true)"
if [ -z "$TOOL" ]; then
  TOOL="$TMP/appimagetool"
  fetch https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 "$TOOL"
  chmod +x "$TOOL"
fi
OUT="$DIST/RustySettings-Linux-x86_64.AppImage"
ARCH=x86_64 "$TOOL" --appimage-extract-and-run --runtime-file "$TMP/runtime" "$APPDIR" "$OUT" || \
ARCH=x86_64 "$TOOL" --runtime-file "$TMP/runtime" "$APPDIR" "$OUT"

#!/usr/bin/env bash
# Usage: build-appimage.sh <binary> <dist-dir>
# Builds dist/appdir (also used for the tar.gz) and, when appimagetool
# is available or downloadable, RustySettings-Linux-x86_64.AppImage.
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
TOOL="$(command -v appimagetool || true)"
if [ -z "$TOOL" ]; then
  curl -fsSL -o /tmp/appimagetool \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage \
    && chmod +x /tmp/appimagetool && TOOL=/tmp/appimagetool || true
fi
if [ -n "${TOOL:-}" ]; then
  ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$APPDIR" \
    "$DIST/RustySettings-Linux-x86_64.AppImage" || \
  ARCH=x86_64 "$TOOL" "$APPDIR" "$DIST/RustySettings-Linux-x86_64.AppImage"
else
  echo "appimagetool unavailable: AppDir ready at $APPDIR (tar.gz still built)" >&2
fi

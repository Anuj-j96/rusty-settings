#!/usr/bin/env bash
# Usage: build-appimage.sh <binary> <dist-dir>
# Builds dist/appdir (also used for the tar.gz) and, when appimagetool
# is available or downloadable, RustySettings-Linux-x86_64.AppImage.
#
# The binary links libxcb/libxkbcommon/libxkbcommon-x11, which are NOT
# on every system (AppImage catalog test failed with "error while
# loading shared libraries"). Bundle every non-core ldd dependency
# into usr/lib; only glibc core stays system (AppImage excludelist:
# bundling libc/libm/libgcc_s/ld-linux breaks other distros).
set -euo pipefail
BIN="$1"; DIST="$2"
APPDIR="$DIST/appdir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp "$BIN" "$APPDIR/usr/bin/rusty-settings"
cp packaging/linux/rusty-settings.desktop "$APPDIR/usr/share/applications/"
cp packaging/linux/rusty-settings.desktop "$APPDIR/rusty-settings.desktop"
cp assets/rusty-settings-icon.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/rusty-settings.png"
cp assets/rusty-settings-icon.png "$APPDIR/rusty-settings.png"

# Bundle shared libraries (transitive, via ldd), minus glibc core.
if ldd "$BIN" | grep -q 'not found'; then
  echo "ERROR: unresolved libraries on build machine:" >&2
  ldd "$BIN" | grep 'not found' >&2
  echo "Install the -dev packages (see release.yml linux job) first." >&2
  exit 1
fi
ldd "$BIN" | awk '/=> \// {print $3}' | while read -r lib; do
  case "$(basename "$lib")" in
    libc.so.*|libm.so.*|libgcc_s.so.*|ld-linux*.so.*|libpthread.so.*|libdl.so.*|librt.so.*)
      echo "system (excludelist): $lib" ;;
    *)
      echo "bundle: $lib"
      cp -L "$lib" "$APPDIR/usr/lib/" ;;
  esac
done
# dlopen'd at runtime by GPUI/wgpu/wayland-sys, so absent from ldd.
# Bundle when present on the build machine; graphics driver loaders
# (libvulkan/libEGL/libGL) stay system on purpose.
for lib in libwayland-client.so.0 libwayland-cursor.so.0 libwayland-egl.so.1; do
  path="$(ldconfig -p 2>/dev/null | awk -v l="$lib" '$1==l && !p {p=$NF} END {print p}')"
  if [ -n "${path:-}" ] && [ -e "$path" ]; then
    echo "bundle (dlopen): $path"
    cp -L "$path" "$APPDIR/usr/lib/"
  else
    echo "WARN: $lib not on build machine, Wayland session may fail" >&2
  fi
done

cat > "$APPDIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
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
# Self-contained check: every needed lib resolves from bundle or core.
echo "Bundled libs:"; ls "$APPDIR/usr/lib"
missing=0
for lib in $(readelf -d "$BIN" | sed -n 's/.*Shared library: \[\(.*\)\]/\1/p'); do
  case "$lib" in
    libc.so.*|libm.so.*|libgcc_s.so.*) ;;
    *) [ -e "$APPDIR/usr/lib/$lib" ] || { echo "MISSING from bundle: $lib" >&2; missing=1; } ;;
  esac
done
[ "$missing" = 0 ] || exit 1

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

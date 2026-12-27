#!/usr/bin/env bash
# Builds a release binary and packs it into vela-x86_64-beta.AppImage.
# Usage: ./packaging/build-appimage.sh [--skip-build]
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "${1:-}" == "--skip-build" ]] || cargo build --release
BIN="${CARGO_TARGET_DIR:-target}/release/vela"
[[ -x "$BIN" ]] || { echo "binary not found: $BIN" >&2; exit 1; }

OUT=dist
APPDIR=$OUT/AppDir
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps"
install -m755 "$BIN" "$APPDIR/usr/bin/vela"
install -m644 packaging/vela.desktop "$APPDIR/usr/share/applications/vela.desktop"
install -m644 assets/vela.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/vela.svg"
install -m644 packaging/vela.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/vela.png"
cp packaging/vela.desktop packaging/vela.png "$APPDIR/"
cp assets/vela.svg "$APPDIR/vela.svg"
ln -sf usr/bin/vela "$APPDIR/AppRun"

# GPUI talks to Vulkan, Wayland/X11, xkbcommon and fontconfig on the host, so those are
# deliberately NOT bundled: bundling GPU drivers/loaders breaks on other machines.
TOOL=$OUT/appimagetool
if [[ ! -x $TOOL ]]; then
  curl -L -o "$TOOL" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$APPDIR" "$OUT/vela-x86_64-beta.AppImage"
echo "Built $OUT/vela-x86_64-beta.AppImage"

#!/usr/bin/env bash
# Builds a release binary and packs it into vela-x86_64-beta.AppImage.
# Usage: ./packaging/build-appimage.sh [--skip-build]
set -euo pipefail
cd "$(dirname "$0")/.."

FFMPEG_URL='https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-12-28-13-27/ffmpeg-n9.1-68-g08fe207199-linux64-gpl-9.1.tar.xz'
FFMPEG_SHA256='798320a67ae8148d4e77a72fffff4382fd71bc396a40f0407735ff4995157a01'
FFMPEG_ARCHIVE='ffmpeg-n9.1-68-g08fe207199-linux64-gpl-9.1.tar.xz'
FFMPEG_DIR=dist/ffmpeg

fetch_ffmpeg() {
  mkdir -p "$FFMPEG_DIR"
  if [[ -x $FFMPEG_DIR/ffmpeg && -x $FFMPEG_DIR/ffprobe ]]; then
    return
  fi
  local archive="$FFMPEG_DIR/$FFMPEG_ARCHIVE"
  if [[ ! -f $archive ]]; then
    curl -fL --retry 3 -o "$archive" "$FFMPEG_URL"
  fi
  echo "$FFMPEG_SHA256  $archive" | sha256sum -c
  local extract
  extract=$(mktemp -d)
  tar -xJf "$archive" -C "$extract"
  local unpacked
  unpacked=$(find "$extract" -mindepth 1 -maxdepth 1 -type d | head -1)
  install -m755 "$unpacked/bin/ffmpeg" "$FFMPEG_DIR/ffmpeg"
  install -m755 "$unpacked/bin/ffprobe" "$FFMPEG_DIR/ffprobe"
  install -m644 "$unpacked/LICENSE.txt" "$FFMPEG_DIR/LICENSE.txt"
  rm -rf "$extract"
}

[[ "${1:-}" == "--skip-build" ]] || cargo build --release --locked
BIN="${CARGO_TARGET_DIR:-target}/release/vela"
[[ -x "$BIN" ]] || { echo "binary not found: $BIN" >&2; exit 1; }

fetch_ffmpeg

OUT=dist
APPDIR=$OUT/AppDir
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/licenses/ffmpeg"
install -m755 "$BIN" "$APPDIR/usr/bin/vela"
install -m755 "$FFMPEG_DIR/ffmpeg" "$APPDIR/usr/bin/ffmpeg"
install -m755 "$FFMPEG_DIR/ffprobe" "$APPDIR/usr/bin/ffprobe"
install -m644 "$FFMPEG_DIR/LICENSE.txt" "$APPDIR/usr/share/licenses/ffmpeg/LICENSE.txt"
install -m644 packaging/vela.desktop "$APPDIR/usr/share/applications/vela.desktop"
install -m644 assets/vela.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/vela.svg"
install -m644 packaging/vela.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/vela.png"
cp packaging/vela.desktop packaging/vela.png "$APPDIR/"
cp assets/vela.svg "$APPDIR/vela.svg"
install -m755 packaging/AppRun "$APPDIR/AppRun"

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

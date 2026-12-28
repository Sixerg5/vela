#!/usr/bin/env bash
# Builds Vela as a Flatpak bundle.
# Usage: ./packaging/build-flatpak.sh
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ ! -d packaging/flatpak/vendor ]]; then
  cargo vendor --locked packaging/flatpak/vendor >/dev/null
fi

BUILDER=(flatpak-builder)
if ! command -v flatpak-builder >/dev/null 2>&1; then
  BUILDER=(flatpak run org.flatpak.Builder)
fi

OUT=dist/flatpak
SRC=dist/flatpak-src
rm -rf "$OUT" "$SRC"
mkdir -p "$OUT" "$SRC"
# Keep the Flatpak source tree free of local build output.
tar -cf - \
  --exclude=./target \
  --exclude=./dist \
  --exclude=./.git \
  --exclude=./.flatpak-builder \
  . | tar -xf - -C "$SRC"

"${BUILDER[@]}" \
  --user \
  --force-clean \
  --disable-rofiles-fuse \
  --repo="$OUT/repo" \
  "$OUT/build" \
  packaging/flatpak/io.github.Sixerg5.Vela.yaml

flatpak build-bundle \
  "$OUT/repo" \
  "$OUT/vela-x86_64-beta.flatpak" \
  io.github.Sixerg5.Vela

echo "Built $OUT/vela-x86_64-beta.flatpak"

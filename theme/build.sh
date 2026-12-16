#!/bin/sh
# Redraws the MacDroid theme into ../themes (window frames, GTK stylesheets, dock style, wallpapers).
# Needs cargo, gresource (libglib2.0-bin) and ffmpeg (to turn the wallpapers into JPEG).
set -eu
cd "$(dirname "$0")"
OUT=$(cd .. && pwd)/themes
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/macdroid/theme-target}" cargo build --release
BIN="${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/macdroid/theme-target}/release/macdroid-theme"
rm -rf "$OUT"/MacDroid-* "$OUT"/wallpapers
"$BIN" "$OUT"
for p in "$OUT"/wallpapers/*.png; do
  ffmpeg -hide_banner -loglevel error -y -i "$p" -q:v 2 "${p%.png}.jpg" && rm -f "$p"
done
echo "MacDroid theme written to $OUT"

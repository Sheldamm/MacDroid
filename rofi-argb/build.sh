#!/bin/sh
# Build and install Debian's rofi with argb-visual.patch (see README.md).
#   ./build.sh            download, patch, build, install, hold
#   ./build.sh --no-build only download and apply the patch (to check it still applies)
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
WORK="${XDG_CACHE_HOME:-$HOME/.cache}/tiny-mac-style/rofi"
POOL=https://deb.debian.org/debian/pool/main/r/rofi

# Debian archive version of rofi (not a local build), without a binNMU suffix.
DEBV=$(apt-cache madison rofi | awk -F'|' '$3 ~ /Packages/ { gsub(/ /, "", $2); print $2; exit }')
[ -n "$DEBV" ] || { echo "rofi is not in your apt sources" >&2; exit 1; }
SRCV=$(echo "$DEBV" | sed 's/+b[0-9]*$//')
NEWV="$DEBV.argb1"

rm -rf "$WORK" && mkdir -p "$WORK" && cd "$WORK"
echo "==> Downloading rofi $SRCV source"
curl -fsSLO "$POOL/rofi_$SRCV.dsc"
# The .dsc lists the tarballs; dpkg-source checks their checksums.
awk '/^Files:/ { on = 1; next } on && /^ / && NF == 3 { print $3; next } { on = 0 }' "rofi_$SRCV.dsc" | while read -r f; do
  curl -fsSLO "$POOL/$f"
done
dpkg-source --no-check -x "rofi_$SRCV.dsc" src >/dev/null

cd src
cp "$HERE/argb-visual.patch" debian/patches/
echo argb-visual.patch >> debian/patches/series
QUILT_PATCHES=debian/patches quilt push -a >/dev/null 2>&1 || {
  # quilt may be missing; let dpkg-source apply the series instead
  dpkg-source --before-build . >/dev/null
}
grep -q 'v->red_mask == 0xff0000' source/xcb.c || { echo "patch did not apply" >&2; exit 1; }
echo "==> Patch applies to rofi $SRCV"

{
  echo "rofi ($NEWV) unstable; urgency=medium"
  echo
  echo "  * Pick a 32-bit visual that really is ARGB (argb-visual.patch)."
  echo
  echo " -- tiny-mac-style <noreply@localhost>  $(date -R)"
  echo
  cat debian/changelog
} > debian/changelog.new && mv debian/changelog.new debian/changelog

[ "${1:-}" = --no-build ] && exit 0

echo "==> Installing build dependencies"
DEPS=$(sed -n '/^Build-Depends:/,/^[A-Z]/p' debian/control | sed '1s/^Build-Depends://;/^[A-Z]/d' \
  | tr ',' '\n' | sed 's/([^)]*)//g;s/\[[^]]*\]//g;s/<[^>]*>//g;s/|.*//' | tr -d ' \t' | grep -v '^$' \
  | sed 's/^debhelper-compat$/debhelper/')
# shellcheck disable=SC2086
sudo apt-get install -y --no-install-recommends dpkg-dev fakeroot $DEPS

echo "==> Building (a few minutes)"
dpkg-buildpackage -b -us -uc >"$WORK/build.log" 2>&1 || { tail -30 "$WORK/build.log"; exit 1; }

echo "==> Installing"
sudo dpkg -i "$WORK/rofi_${NEWV}_"*.deb
sudo apt-mark hold rofi
echo "==> rofi $NEWV installed and held (undo: sudo apt-mark unhold rofi && sudo apt install --reinstall rofi=$DEBV)"

#!/bin/sh
# Make Chrome, Chromium, Brave, Edge and VS Code work in Tiny Container (小小容器).
#
#   curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-browsers.sh | sh
#   sh fix-browsers.sh --undo
#
# Why they crash ("Error code: 5", or every tab crashes): the container's start
# command gives PRoot the whole `uname -a` line as the kernel release, so
# programs see "Linux localhost 6.17.0-PRoot-Distro #1 SMP ..." instead of
# "6.17.0-PRoot-Distro". Chromium cannot parse that and its tabs abort.
# This script shortens it in the container's own settings file (/.tiny.yaml),
# keeps a backup next to it, and changes nothing else.
# See https://github.com/Cateners/tiny_container/issues/615
set -eu

YAML="${TINY_YAML:-/.tiny.yaml}"
BACKUP="$YAML.before-fix-browsers"

say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
die() { printf '\033[31m!! %s\033[0m\n' "$*" >&2; exit 1; }

[ -f "$YAML" ] || die "$YAML not found: this fix is for Tiny Container (小小容器) only."
[ -w "$YAML" ] || die "Cannot write $YAML. Run it as the container's normal user."

if [ "${1:-}" = --undo ]; then
  [ -f "$BACKUP" ] || die "No backup ($BACKUP): nothing to undo."
  cp -p "$BACKUP" "$YAML"
  say "Restored the original settings. Restart Tiny Container to use them."
  exit 0
fi

if ! grep -q -- '--kernel-release="Linux ' "$YAML"; then
  say "Already fixed: the kernel release in $YAML is short. Nothing to do."
  printf 'uname -r now: %s\n' "$(uname -r)"
  exit 0
fi

[ -f "$BACKUP" ] || cp -p "$YAML" "$BACKUP"
TMP="$YAML.fix-browsers.tmp"
# --kernel-release="Linux <host> <release> <rest>"  ->  --kernel-release="<release>"
sed -E 's/--kernel-release="Linux [^ "]+ ([^ "]+)[^"]*"/--kernel-release="\1"/g' "$YAML" > "$TMP"
if grep -q -- '--kernel-release="Linux ' "$TMP" || ! grep -q -- '--kernel-release="[^" ]*"' "$TMP" \
  || [ "$(wc -l < "$TMP")" != "$(wc -l < "$YAML")" ]; then
  rm -f "$TMP"
  die "The settings file looks different than expected; nothing was changed."
fi
chmod --reference="$YAML" "$TMP" 2>/dev/null || true
mv -f "$TMP" "$YAML"

say "Fixed: the kernel release is now $(grep -o -- '--kernel-release="[^"]*"' "$YAML" | head -1 | cut -d'"' -f2)"
cat <<EOF

Now restart Tiny Container completely (Android settings > Apps > Tiny Container >
Force stop, then open it again). After that Chrome, Chromium, Brave and Edge open
normally (they still need --no-sandbox, as always in PRoot).

Backup of the old settings: $BACKUP
Undo: sh fix-browsers.sh --undo

现在请完全重启小小容器（安卓设置 > 应用 > 小小容器 > 强行停止，然后重新打开）。
之后 Chrome、Chromium、Brave、Edge 就能正常打开了（和以前一样仍需 --no-sandbox）。
EOF

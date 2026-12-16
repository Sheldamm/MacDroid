#!/bin/sh
# Fix `uname -r` in Tiny Container (小小容器). That fixes:
#  - Chrome, Chromium, Brave, Edge: "Error code: 5", every tab crashes (issue #615)
#  - apt: libc6 cannot be upgraded, "preinst: arithmetic expression: expecting
#    EOF: Linux localhost 6 * 100 + 17" (issues #616, #621)
#
#   curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh
#   sh fix-uname.sh --undo
#
# Why: the container's start command gives PRoot the whole `uname -a` line as
# the kernel release, so programs see "Linux localhost 6.17.0-PRoot-Distro #1
# SMP ..." instead of "6.17.0-PRoot-Distro". Chromium and libc6's install
# scripts cannot parse that. This script shortens it in the container's own
# settings file (/.tiny.yaml), keeps a backup next to it, and changes nothing
# else. The fix stays across updates (no patched packages).
set -eu

YAML="${TINY_YAML:-/.tiny.yaml}"
BACKUP="$YAML.before-fix-uname"
[ -f "$YAML.before-fix-browsers" ] && [ ! -f "$BACKUP" ] && BACKUP="$YAML.before-fix-browsers"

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
TMP="$YAML.fix-uname.tmp"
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
Force stop, then open it again). After that:
  - Chrome, Chromium, Brave and Edge open normally (still with --no-sandbox).
  - If an earlier libc6 upgrade failed, finish it:
      sudo dpkg --configure -a && sudo apt -f install && sudo apt full-upgrade

Backup of the old settings: $BACKUP
Undo: sh fix-uname.sh --undo

现在请完全重启小小容器（安卓设置 > 应用 > 小小容器 > 强行停止，然后重新打开）。之后：
  - Chrome、Chromium、Brave、Edge 可以正常打开（仍需 --no-sandbox）。
  - 如果之前 libc6 升级失败，运行：
      sudo dpkg --configure -a && sudo apt -f install && sudo apt full-upgrade
EOF

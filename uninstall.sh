#!/bin/sh
# Put back the files that install.sh replaced (latest backup, or the one given).
#   ./uninstall.sh [--files-only] [backup folder]
#   --files-only: do not stop or restart the panel, dock and settings daemon
# Themes, icons, packages and the patched rofi stay; see README.md to remove those.
set -eu

SESSION=1
[ "${1:-}" = --files-only ] && { SESSION=0; shift; }
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
# Newest backup by its time stamp; installs from before the rename to MacDroid kept theirs in tiny-mac-style/.
B=${1:-$(for d in "$DATA"/macdroid/backup-* "$DATA"/tiny-mac-style/backup-*; do
  [ -d "$d" ] && printf '%s %s\n' "${d##*/}" "$d"
done | sort | tail -1 | cut -d' ' -f2-)}
[ -n "$B" ] && [ -d "$B/files" ] || { echo "No backup found in $DATA/macdroid" >&2; exit 1; }
echo "==> Restoring $B"

RUNNING=0
if [ $SESSION = 1 ] && pgrep -x xfconfd >/dev/null; then
  RUNNING=1
  xfce4-panel --quit 2>/dev/null || true
  pkill -x plank 2>/dev/null || true
  pkill -x dynamic-island 2>/dev/null || true
  sleep 1
  pkill -x xfconfd 2>/dev/null || true
  sleep 1
fi

# Files that did not exist before the install are removed; the others come back.
while read -r rel; do
  [ -n "$rel" ] && rm -f "$HOME/$rel"
done < "$B/added"
cp -a "$B/files/." "$HOME/"

if [ $SESSION = 1 ] && [ -f "$B/plank.dconf" ] && command -v dconf >/dev/null; then
  dconf reset -f /net/launchpad/plank/
  dconf load /net/launchpad/plank/ < "$B/plank.dconf"
fi

if [ $RUNNING = 1 ]; then
  (setsid xfce4-panel >/dev/null 2>&1 &)
  command -v plank >/dev/null && [ -f "$HOME/.config/autostart/plank.desktop" ] && (setsid plank >/dev/null 2>&1 &)
  xfdesktop --reload 2>/dev/null || true
  for n in /usr/lib/*/xfce4/notifyd/xfce4-notifyd; do
    [ -x "$n" ] && ! pgrep -x xfce4-notifyd >/dev/null && (setsid "$n" >/dev/null 2>&1 &)
  done
fi
echo "==> Done. Log out and back in if something still looks old."

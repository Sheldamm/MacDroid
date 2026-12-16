#!/bin/sh
# Shell Bot, the MacDroid robot, on its own: a desktop pet for any Linux X11 desktop.
#
#   curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh
#   sh get-shell-bot.sh --uninstall
#
# It installs one program (~/.local/bin/shell-bot), an app-menu entry and a login
# autostart, all in your home folder: no sudo. It needs GTK 3 and an X11 session
# with a compositor (most desktops have both).
set -eu

BIN="$HOME/.local/bin/shell-bot"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
AUTO="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
URL=https://github.com/Sheldamm/MacDroid/releases/latest/download

say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
die() { printf '\033[31m!! %s\033[0m\n' "$*" >&2; exit 1; }

stop_running() {
  pid=$(cat "${XDG_RUNTIME_DIR:-/tmp}/shell-bot.pid" 2>/dev/null || true)
  if [ -n "$pid" ] && [ "$(cat "/proc/$pid/comm" 2>/dev/null)" = shell-bot ]; then
    kill "$pid" 2>/dev/null || true
    sleep 1
  fi
}

if [ "${1:-}" = --uninstall ]; then
  stop_running
  rm -f "$BIN" "$APPS/shell-bot.desktop" "$APPS/shell-bot-settings.desktop" "$AUTO/shell-bot.desktop" "$ICONS/shell-bot.png"
  say "Shell Bot is gone. What it found stays in ~/.local/share/macbar/shellbot.json (delete it if you like)."
  exit 0
fi

[ "$(id -u)" -ne 0 ] || die "Run this as your normal user, not root."
case "$(uname -m)" in
  aarch64|arm64) ARCH=arm64 ;;
  x86_64|amd64) ARCH=x86_64 ;;
  *) die "There is no ready-made Shell Bot for $(uname -m) yet. Build it from source: see dynamic-island/README.md." ;;
esac
command -v curl >/dev/null || die "curl is needed."
if [ "${XDG_SESSION_TYPE:-x11}" = wayland ]; then
  printf '\033[33m!! %s\033[0m\n' "Your session is Wayland: Shell Bot runs through XWayland. It walks, talks and can be petted, but it only climbs onto X11 windows." >&2
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
say "Downloading Shell Bot ($ARCH)"
curl -fsSL --retry 2 "$URL/dynamic-island-linux-$ARCH" -o "$TMP/shell-bot"
curl -fsSL --retry 2 "$URL/dynamic-island-linux-$ARCH.sha256" -o "$TMP/sum"
[ -s "$TMP/shell-bot" ] && [ "$(cut -d' ' -f1 "$TMP/sum")" = "$(sha256sum "$TMP/shell-bot" | cut -d' ' -f1)" ] \
  || die "The download does not match its checksum; nothing was installed."
chmod 755 "$TMP/shell-bot"
if ldd "$TMP/shell-bot" 2>/dev/null | grep -q 'not found'; then
  die "GTK 3 is missing. Install it first (Debian/Ubuntu: sudo apt install libgtk-3-0; Fedora: sudo dnf install gtk3; Arch: sudo pacman -S gtk3)."
fi

stop_running
mkdir -p "$(dirname "$BIN")" "$APPS" "$ICONS" "$AUTO"
mv -f "$TMP/shell-bot" "$BIN"
# its icon: Shell Bot draws itself
GDK_BACKEND=x11 "$BIN" --portrait "$ICONS/shell-bot.png" 3 wave 2>/dev/null || true

entry() { # entry FILE NAME COMMENT EXEC [extra]
  printf '[Desktop Entry]\nType=Application\nName=%s\nComment=%s\nExec=%s\nIcon=shell-bot\nCategories=Utility;\n%b' "$2" "$3" "$4" "${5:-}" > "$1"
}
entry "$APPS/shell-bot.desktop" "Shell Bot" "A little robot that lives on your desktop" "env GDK_BACKEND=x11 $BIN"
entry "$APPS/shell-bot-settings.desktop" "Shell Bot Settings" "Name it, dress it up, set its reminders" "env GDK_BACKEND=x11 $BIN --settings"
entry "$AUTO/shell-bot.desktop" "Shell Bot" "A little robot that lives on your desktop" "env GDK_BACKEND=x11 $BIN" "NoDisplay=true\n"

say "Starting Shell Bot"
(GDK_BACKEND=x11 setsid "$BIN" >/dev/null 2>&1 &)
cat <<'EOF'

Shell Bot is at the bottom of your screen.
  - Rub the pointer over its head to pet it.
  - Right-click it: Focus (it goes exploring), its shelf, Settings, Quit.
  - It starts with your desktop; "Shell Bot Settings" is in your app menu.
  - Remove it: curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh -s -- --uninstall
EOF

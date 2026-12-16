#!/bin/sh
# MacDroid installer: a macOS-style XFCE desktop for Debian 13
# (made for Tiny Computer / PRoot on Android, works on a normal Debian XFCE too).
#
#   ./install.sh                 everything
#   ./install.sh --no-island     skip building Dynamic Island (keeps xfce4-notifyd)
#   ./install.sh --no-rofi-patch skip the patched rofi (Apps/Spotlight corners may be black)
#   ./install.sh --no-deps       do not apt-get install anything
#   ./install.sh --theme=whitesur use the WhiteSur GTK theme and wallpaper instead of MacDroid's own
#   ./install.sh --no-themes     do not download the WhiteSur icons and cursors (or the WhiteSur theme)
#   ./install.sh --files-only    only copy config files (no apt, downloads, builds, session reload)
#   ./install.sh --build         compile Dynamic Island and rofi here instead of downloading ready-made builds
#
# Your current files are backed up first; ./uninstall.sh puts them back.
set -eu

REPO=$(cd "$(dirname "$0")" && pwd)
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/macdroid"
STAMP=$(date +%Y%m%d-%H%M%S)
BACKUP="$DATA/macdroid/backup-$STAMP"

DEPS=1 THEMES=1 ISLAND=1 ROFI=1 SESSION=1 THEME=macdroid BUILD=0
for a in "$@"; do
  case "$a" in
    --no-deps) DEPS=0 ;;
    --no-themes) THEMES=0 ;;
    --theme=macdroid|--theme=whitesur) THEME=${a#--theme=} ;;
    --no-island) ISLAND=0 ;;
    --no-rofi-patch) ROFI=0 ;;
    --files-only) DEPS=0 THEMES=0 ISLAND=0 ROFI=0 SESSION=0 ;;
    --build) BUILD=1 ;;
    -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
    *) echo "unknown option: $a" >&2; exit 2 ;;
  esac
done

# The look: MacDroid's own theme (themes/, drawn by theme/), or WhiteSur.
if [ $THEME = macdroid ]; then
  GTK_THEME=MacDroid-Light WALL_DIR=MacDroid WALL_FILE=macdroid-night.jpg
else
  GTK_THEME=WhiteSur-Light WALL_DIR=WhiteSur WALL_FILE=Monterey-light.jpg
fi

# Pinned upstream versions (WhiteSur by Vince Liuice, GPL-3.0; not stored in this repo).
# MacDroid uses its icons and cursors; the WhiteSur GTK theme only with --theme=whitesur.
GTK_REV=d5782652d412137e26fb8ff55b55a5572e4c6995
ICON_TAG=2026-09-10
CURSOR_REV=e190baf618ed95ee217d2fd45589bd309b37672b
WALL_REV=5c1d7ca20b8de0a7efe443792c19e49277262e02
GH=https://raw.githubusercontent.com/vinceliuice

PKGS="rofi plank xdotool xclip libnotify-bin xfce4-screenshooter pulseaudio-utils fonts-inter
xfce4-genmon-plugin xfce4-appmenu-plugin appmenu-gtk3-module xfce4-whiskermenu-plugin
xfce4-pulseaudio-plugin xfce4-notifyd xfce4-taskmanager mousepad python3-gi python3-gi-cairo
gir1.2-gtk-3.0 dconf-cli curl xz-utils"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
warn() { printf '\033[33m!! %s\033[0m\n' "$*" >&2; }

[ "$(id -u)" -ne 0 ] || { echo "Run this as your normal user, not root (it uses sudo when needed)." >&2; exit 1; }
SUDO=sudo

in_proot() {
  case "$(uname -r)" in *PRoot*) return 0 ;; esac
  awk '/^TracerPid:/ { exit ($2 == 0) }' /proc/self/status 2>/dev/null
}

# ---------------------------------------------------------------- backup + copy
mkdir -p "$BACKUP/files"
: > "$BACKUP/added"

# put <relative path under $HOME> <source file> [raw]
# Backs up what is there, then installs the source; text files get @HOME@ replaced.
put() {
  p_rel=$1 p_src=$2 p_dst="$HOME/$1"
  if [ -e "$p_dst" ] || [ -L "$p_dst" ]; then
    if [ ! -e "$BACKUP/files/$p_rel" ]; then
      mkdir -p "$BACKUP/files/$(dirname "$p_rel")"
      cp -a "$p_dst" "$BACKUP/files/$p_rel"
    fi
  else
    echo "$p_rel" >> "$BACKUP/added"
  fi
  mkdir -p "$(dirname "$p_dst")"
  rm -f "$p_dst"
  if [ "${3:-}" = raw ]; then cp "$p_src" "$p_dst"; else sed "s|@HOME@|$HOME|g" "$p_src" > "$p_dst"; fi
  if [ -x "$p_src" ]; then chmod 755 "$p_dst"; else chmod 644 "$p_dst"; fi
}

# ---------------------------------------------------------------- 1. packages
if [ $DEPS = 1 ]; then
  say "Installing packages (sudo apt-get)"
  # shellcheck disable=SC2086
  $SUDO apt-get install -y --no-install-recommends $PKGS
fi

# ---------------------------------------------------------------- 2. themes
fetch() { curl -fsSL --retry 2 "$1" -o "$2"; }

# Ready-made builds, attached to this version's release by .github/workflows/release.yml.
# Each comes with its sha256; a download that does not match is not used.
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO/dynamic-island/Cargo.toml" | head -1)
RELEASES=https://github.com/Sheldamm/MacDroid/releases/download
ready() { # ready NAME FILE: download NAME into FILE and check it
  [ $BUILD = 0 ] || return 1
  fetch "$RELEASES/v$VERSION/$1" "$2" 2>/dev/null && fetch "$RELEASES/v$VERSION/$1.sha256" "$2.sha256" 2>/dev/null || return 1
  [ -s "$2" ] && [ -s "$2.sha256" ] || return 1
  [ "$(cut -d' ' -f1 "$2.sha256")" = "$(sha256sum "$2" | cut -d' ' -f1)" ] || { warn "$1: checksum does not match; not using it"; return 1; }
}
if [ $THEMES = 1 ]; then
  mkdir -p "$CACHE" "$HOME/.themes" "$DATA/plank/themes"
  if [ $THEME = whitesur ]; then
    say "Downloading WhiteSur GTK, xfwm4 and Plank themes"
    for v in Light Dark; do
      fetch "$GH/WhiteSur-gtk-theme/$GTK_REV/release/WhiteSur-$v.tar.xz" "$CACHE/WhiteSur-$v.tar.xz"
      rm -rf "$HOME/.themes/WhiteSur-$v"
      tar -xJf "$CACHE/WhiteSur-$v.tar.xz" -C "$HOME/.themes"
      mkdir -p "$DATA/plank/themes/WhiteSur-$v"
      fetch "$GH/WhiteSur-gtk-theme/$GTK_REV/other/plank/theme-$v/dock.theme" "$DATA/plank/themes/WhiteSur-$v/dock.theme"
    done
  fi

  say "Downloading WhiteSur icons ($ICON_TAG)"
  fetch "https://github.com/vinceliuice/WhiteSur-icon-theme/archive/refs/tags/$ICON_TAG.tar.gz" "$CACHE/icons.tar.gz"
  rm -rf "$CACHE/icons" && mkdir -p "$CACHE/icons"
  tar -xzf "$CACHE/icons.tar.gz" -C "$CACHE/icons" --strip-components=1
  (cd "$CACHE/icons" && ./install.sh -d "$DATA/icons" >/dev/null)

  say "Downloading WhiteSur cursors"
  fetch "https://github.com/vinceliuice/WhiteSur-cursors/archive/$CURSOR_REV.tar.gz" "$CACHE/cursors.tar.gz"
  rm -rf "$CACHE/cursors" && mkdir -p "$CACHE/cursors"
  tar -xzf "$CACHE/cursors.tar.gz" -C "$CACHE/cursors" --strip-components=1
  rm -rf "$DATA/icons/WhiteSur-cursors"
  cp -r "$CACHE/cursors/dist" "$DATA/icons/WhiteSur-cursors"

  if [ $THEME = whitesur ]; then
    say "Downloading the WhiteSur wallpaper"
    mkdir -p "$DATA/backgrounds/WhiteSur"
    fetch "$GH/WhiteSur-wallpapers/$WALL_REV/2k/Monterey-light.jpg" "$DATA/backgrounds/WhiteSur/Monterey-light.jpg"
  fi
fi

# ---------------------------------------------------------------- 3. Dynamic Island
case "$(uname -m)" in
  aarch64|arm64) ARCH=arm64 ;;
  x86_64|amd64) ARCH=x86_64 ;;
  *) ARCH=none ;;
esac
if [ $ISLAND = 1 ] && ready "dynamic-island-linux-$ARCH" "$TMP/dynamic-island"; then
  chmod 755 "$TMP/dynamic-island"
  if ldd "$TMP/dynamic-island" 2>/dev/null | grep -q 'not found'; then
    warn "The ready-made Dynamic Island misses libraries here; building it instead"
  else
    say "Downloaded Dynamic Island $VERSION (ready-made, checksum OK)"
    ISLAND_BIN="$TMP/dynamic-island"
  fi
fi
if [ $ISLAND = 1 ] && [ -z "${ISLAND_BIN:-}" ]; then
  if ! command -v cargo >/dev/null && [ $DEPS = 1 ]; then
    say "Installing the Rust toolchain and GTK headers for Dynamic Island"
    $SUDO apt-get install -y --no-install-recommends cargo libgtk-3-dev pkg-config
  fi
  if command -v cargo >/dev/null; then
    say "Building Dynamic Island (this takes a while the first time)"
    if (cd "$REPO/dynamic-island" && CARGO_TARGET_DIR="$CACHE/target" cargo build --release --locked); then
      ISLAND_BIN="$CACHE/target/release/dynamic-island"
    else
      warn "Dynamic Island did not build; keeping xfce4-notifyd"; ISLAND=0
    fi
  else
    warn "cargo not found; skipping Dynamic Island"; ISLAND=0
  fi
fi

# ---------------------------------------------------------------- 4. patched rofi
if [ $ROFI = 1 ]; then
  case "$(dpkg-query -W -f='${Version}' rofi 2>/dev/null)" in
    *argb*) say "Patched rofi already installed" ;;
    *) DEBV=$(apt-cache madison rofi 2>/dev/null | awk -F'|' '$3 ~ /Packages/ { gsub(/ /, "", $2); print $2; exit }')
       DEB="rofi_${DEBV#*:}.argb1_$(dpkg --print-architecture).deb"
       if [ -n "$DEBV" ] && ready "$DEB" "$TMP/$DEB"; then
         say "Installing the patched rofi (ready-made, checksum OK)"
         $SUDO apt-get install -y --allow-downgrades "$TMP/$DEB" && $SUDO apt-mark hold rofi >/dev/null \
           || warn "rofi patch failed; Apps and Spotlight may get black corners"
       else
         say "Building rofi with the ARGB visual fix"
         "$REPO/rofi-argb/build.sh" || warn "rofi patch failed; Apps and Spotlight may get black corners"
       fi ;;
  esac
fi

# ---------------------------------------------------------------- 5. stop the parts we replace
RUNNING=0
if [ $SESSION = 1 ] && pgrep -x xfconfd >/dev/null; then
  RUNNING=1
  say "Stopping panel, dock and settings daemon"
  xfce4-panel --quit 2>/dev/null || true
  pkill -x plank 2>/dev/null || true
  sleep 1
  pkill -x xfconfd 2>/dev/null || true
  sleep 1
fi

# ---------------------------------------------------------------- 6. config files
say "Installing config files (backup: $BACKUP)"
cd "$REPO/home"
find . -type f | sed 's|^\./||' | sort | while read -r rel; do
  if [ $ISLAND = 0 ]; then
    case "$rel" in
      .config/autostart/dynamic-island.desktop|.config/autostart/xfce4-notifyd.desktop|\
      .local/share/dbus-1/services/org.freedesktop.Notifications.service|\
      .local/share/applications/dynamic-island.desktop) continue ;;
    esac
  fi
  put "$rel" "$REPO/home/$rel"
done
cd "$REPO"
[ $ISLAND = 1 ] && [ -n "${ISLAND_BIN:-}" ] && put .local/bin/dynamic-island "$ISLAND_BIN" raw

# MacDroid's own theme: GTK, window frames, dock style (light and dark, 1x and 2x) and wallpapers.
# They are installed even with --theme=whitesur, so they can be picked later in the settings.
cd "$REPO/themes"
find . -type f | sed 's|^\./||' | sort | while read -r rel; do
  case "$rel" in
    wallpapers/*) put ".local/share/backgrounds/MacDroid/${rel#wallpapers/}" "$REPO/themes/$rel" raw ;;
    */plank/dock.theme) put ".local/share/plank/themes/${rel%%/*}/dock.theme" "$REPO/themes/$rel" raw ;;
    *) put ".themes/$rel" "$REPO/themes/$rel" raw ;;
  esac
done
cd "$REPO"
# --theme=whitesur: the settings that name the theme and wallpaper point to WhiteSur's
if [ $THEME = whitesur ]; then
  X="$HOME/.config/xfce4/xfconf/xfce-perchannel-xml"
  sed -i "s|MacDroid-Light|WhiteSur-Light|; s|/.local/share/backgrounds/MacDroid/macdroid-night.jpg|/.local/share/backgrounds/WhiteSur/Monterey-light.jpg|g" \
    "$X/xsettings.xml" "$X/xfwm4.xml" "$X/xfce4-desktop.xml"
fi
# The settings window is part of the island now (dynamic-island --settings).
rm -f "$HOME/.local/bin/dynamic-island-settings.py"

# Default cursor for apps that do not read xsettings.
printf '[Icon Theme]\nName=Default\nInherits=WhiteSur-cursors\n' > "$TMP/cursor.theme"
put .local/share/icons/default/index.theme "$TMP/cursor.theme"
put .icons/default/index.theme "$TMP/cursor.theme"

# ---------------------------------------------------------------- 7. app launchers
APPS="$DATA/applications"

# rebrand <system .desktop> <name or ""> <icon or ""> <WM class or ""> <extra flags or "">
rebrand() {
  r_src=/usr/share/applications/$1
  [ -f "$r_src" ] || return 1
  awk -v name="$2" -v icon="$3" -v wm="$4" -v flags="$5" '
    /^\[/ { main = ($0 == "[Desktop Entry]") }
    main && name != "" && /^Name(\[[^]]*\])?=/ { sub(/=.*/, "=" name) }
    main && icon != "" && /^Icon=/ { $0 = "Icon=" icon }
    main && wm != "" && /^StartupWMClass=/ { next }
    flags != "" && /^Exec=/ { sub(/^Exec=[^ ]+/, "& " flags) }
    { print }
    main && wm != "" && $0 == "[Desktop Entry]" { print "StartupWMClass=" wm }
  ' "$r_src" > "$TMP/$1"
  put ".local/share/applications/$1" "$TMP/$1"
}
icon_of() { f="$DATA/icons/WhiteSur/apps/scalable/$1.svg"; [ -f "$f" ] && echo "$f" || echo ""; }

rebrand thunar.desktop Finder "$(icon_of org.xfce.thunar)" Thunar "" || true
# xfdesktop draws the desktop but ships no .desktop entry, so the menu bar could only show its
# X class ("Xfdesktop"). On a Mac the desktop belongs to Finder, so describe it that way and keep
# it out of menus. The file is named after xfdesktop's GtkApplication ID, and StartupWMClass is
# its X class, so window matchers (the menu bar, BAMF) find it.
f_icon=$(icon_of org.xfce.thunar); [ -n "$f_icon" ] || f_icon=org.xfce.thunar
printf '[Desktop Entry]\nType=Application\nName=Finder\nExec=xfdesktop\nIcon=%s\nNoDisplay=true\nStartupWMClass=xfdesktop\n' \
  "$f_icon" > "$TMP/org.xfce.xfdesktop.desktop"
put .local/share/applications/org.xfce.xfdesktop.desktop "$TMP/org.xfce.xfdesktop.desktop"
rebrand xfce-settings-manager.desktop "System Settings" "$(icon_of org.xfce.settings.manager)" Xfce4-settings-manager "" || true
if in_proot; then
  # Chromium/Electron sandboxes cannot start under PRoot; VirGL has no GLES3 for Brave's GPU process.
  rebrand brave-browser.desktop "" "" "" "--no-sandbox --disable-gpu" || true
  rebrand chromium.desktop "" "" "" "--no-sandbox" || true
  rebrand com.microsoft.VSCode.desktop "" "" "" "--no-sandbox" || rebrand code.desktop "" "" "" "--no-sandbox" || true
fi

# ---------------------------------------------------------------- 8. dock
DOCK="$HOME/.config/plank/dock1/launchers"
ITEMS=""
dockitem() { # <name> <target path>
  [ -e "$2" ] || return 0
  printf '[PlankDockItemPreferences]\nLauncher=file://%s\n' "$2" > "$TMP/$1.dockitem"
  put ".config/plank/dock1/launchers/$1.dockitem" "$TMP/$1.dockitem"
  ITEMS="$ITEMS${ITEMS:+, }'$1.dockitem'"
}
first() { for f in "$@"; do [ -e "$f" ] && { echo "$f"; return; }; done; echo /nonexistent; }
U=/usr/share/applications
dockitem thunar "$(first "$APPS/thunar.desktop" $U/thunar.desktop)"
dockitem firefox-esr "$(first $U/firefox-esr.desktop $U/firefox.desktop)"
dockitem brave-browser "$(first "$APPS/brave-browser.desktop" $U/brave-browser.desktop)"
dockitem com.gexperts.Tilix "$(first $U/com.gexperts.Tilix.desktop $U/xfce4-terminal.desktop)"
dockitem com.microsoft.VSCode "$(first "$APPS/com.microsoft.VSCode.desktop" $U/com.microsoft.VSCode.desktop "$APPS/code.desktop" $U/code.desktop)"
dockitem atril "$(first $U/atril.desktop $U/org.gnome.Evince.desktop)"
dockitem org.xfce.ristretto "$(first $U/org.xfce.ristretto.desktop)"
dockitem xfce-settings-manager "$(first "$APPS/xfce-settings-manager.desktop" $U/xfce-settings-manager.desktop)"
DL=$(xdg-user-dir DOWNLOAD 2>/dev/null || true)
[ -n "$DL" ] && [ "$DL" != "$HOME" ] || DL="$HOME/Downloads"   # xdg-user-dir falls back to $HOME
dockitem downloads "$DL"
dockitem launchpad "$APPS/launchpad.desktop"
mkdir -p "$DOCK"

cat > "$BACKUP/plank-new.dconf" <<EOF
[docks/dock1]
alignment='center'
dock-items=[$ITEMS]
hide-mode='none'
icon-size=40
lock-items=false
offset=0
position='bottom'
pressure-reveal=false
show-dock-item=false
theme='$GTK_THEME'
zoom-enabled=true
zoom-percent=135
EOF
if [ $SESSION = 1 ] && command -v dconf >/dev/null; then
  dconf dump /net/launchpad/plank/ > "$BACKUP/plank.dconf" 2>/dev/null || true
  dconf load /net/launchpad/plank/ < "$BACKUP/plank-new.dconf" || warn "could not write the dock settings (dconf)"
fi

# ---------------------------------------------------------------- 9. Firefox window buttons
if [ -f "$HOME/.mozilla/firefox/profiles.ini" ]; then
  sed -n 's/^Path=//p' "$HOME/.mozilla/firefox/profiles.ini" | while read -r p; do
    case "$p" in /*) continue ;; esac          # only profiles inside ~/.mozilla/firefox
    prof=".mozilla/firefox/$p"
    [ -d "$HOME/$prof" ] || continue
    put "$prof/chrome/userChrome.css" "$REPO/extras/firefox/userChrome.css"
    pref='user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);'
    if ! grep -qF "$pref" "$HOME/$prof/user.js" 2>/dev/null; then
      { cat "$HOME/$prof/user.js" 2>/dev/null || true; echo "$pref"; } > "$TMP/user.js"
      put "$prof/user.js" "$TMP/user.js" raw
    fi
  done
fi

# ---------------------------------------------------------------- 10. restart
if [ $RUNNING = 1 ]; then
  say "Reloading the desktop"
  xfconf-query -c xsettings -p /Net/ThemeName -s $GTK_THEME
  xfconf-query -c xfwm4 -p /general/theme -s $GTK_THEME
  WALL="$DATA/backgrounds/$WALL_DIR/$WALL_FILE"
  if [ -f "$WALL" ]; then
    xfconf-query -c xfce4-desktop -l | grep '/last-image$' | while read -r p; do
      xfconf-query -c xfce4-desktop -p "$p" -s "$WALL"
    done
  fi
  (setsid xfce4-panel >/dev/null 2>&1 &)
  (XCURSOR_THEME=WhiteSur-cursors XCURSOR_SIZE=24 setsid plank >/dev/null 2>&1 &)
  xfdesktop --reload 2>/dev/null || true
  pgrep -f '[d]immer.py' >/dev/null || (setsid python3 -I "$HOME/.local/bin/dimmer.py" >/dev/null 2>&1 &)
  pgrep -f '[c]lipboard-daemon.py' >/dev/null || (setsid python3 -I "$HOME/.local/bin/clipboard-daemon.py" >/dev/null 2>&1 &)
  if [ $ISLAND = 1 ] && ! pgrep -x dynamic-island >/dev/null; then
    pkill -x xfce4-notifyd 2>/dev/null || true
    (setsid "$HOME/.local/bin/dynamic-island" >/dev/null 2>&1 &)
  fi
fi

if grep -q -- '--kernel-release="Linux ' /.tiny.yaml 2>/dev/null; then
  warn "In this Tiny Container, Chrome/Chromium/Brave crash and libc6 cannot be upgraded (uname -r is too long). Fix: sh $REPO/fix-uname.sh"
fi
say "Done. Backup of your previous files: $BACKUP"
echo "    To undo: $REPO/uninstall.sh"
[ $RUNNING = 1 ] || echo "    Log out and back in (or restart Tiny Computer) to see the new look."

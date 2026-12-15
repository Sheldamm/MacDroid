# tiny-mac-style

A macOS-style XFCE desktop for Debian 13, made for [Tiny Computer](https://github.com/Cateners/tiny_container) (Debian in PRoot on Android). It works on a normal Debian XFCE install too.

![Menu bar](screenshots/menubar.png)
![Dock](screenshots/dock.png)

## What you get

- **Menu bar** at the top. It has:
  - a Debian-logo system menu;
  - the menus of the active app;
  - Wi-Fi status;
  - brightness and Night Shift;
  - Control Center;
  - search;
  - the clock.
- **Dock** (Plank) with the WhiteSur theme and zoom. Finder and System Settings are Thunar and the XFCE Settings Manager under those names.
- **Apps**: a full-screen app grid with categories (Productivity, Internet, ...), built on rofi and cached so it opens in about half a second.
- **Spotlight**: search apps, clipboard history and emoji.
- **Dynamic Island** (Rust, GTK 3): a capsule below the menu bar. It shows:
  - media controls;
  - banners for copy, screenshot and Wi-Fi;
  - notifications (it replaces xfce4-notifyd);
  - a timer and stopwatch.

  It also has a dashboard with music, clipboard Shelf, calculator, notes and wallpapers. See [dynamic-island/README.md](dynamic-island/README.md).
- **Quick Look** in Thunar (Ctrl+Y).
- **Screenshots** in the same style as macOS shortcuts.
- **Window buttons** on the left.
- **Software brightness** overlay, because PRoot cannot reach the backlight.
- **Theme**: WhiteSur GTK, icons and cursors, the Inter font, and a WhiteSur wallpaper.

### Shortcuts

| Keys | Action |
|---|---|
| Super, F4, Ctrl+Esc | Apps |
| Alt+Space, Ctrl+Alt+Space | Spotlight |
| Ctrl+Alt+V | Clipboard history |
| Ctrl+Shift+Space | Emoji |
| Ctrl+Alt+I | Dynamic Island dashboard |
| Ctrl+Shift+3 / 4 / 5 | Screenshot: full / area / menu |
| Alt+F1 | System menu |
| Ctrl+Shift+Esc | Force Quit (task manager) |
| Ctrl+Y in Thunar | Quick Look |

## Install

Run it inside your XFCE session as your normal user (not root):

```sh
git clone https://github.com/Sheldamm/tiny-mac-style.git
cd tiny-mac-style
./install.sh
```

The script does these steps in order:

1. Installs the needed packages with `apt-get` (it asks for your sudo password).
2. Downloads the WhiteSur theme, icons, cursors and wallpaper from their upstream repositories, at pinned versions.
3. Builds Dynamic Island with cargo.
4. Builds the patched rofi (see below).
5. Backs up every file it replaces, then installs the config and reloads the panel and dock.

The first run takes a while on a phone, because it compiles Dynamic Island and rofi.

| Option | Effect |
|---|---|
| `--no-island` | skip Dynamic Island and keep xfce4-notifyd |
| `--no-rofi-patch` | skip the patched rofi |
| `--no-deps` | do not install packages |
| `--no-themes` | do not download WhiteSur |
| `--files-only` | only copy config files (no apt, downloads, builds or session reload) |

## Tiny Computer notes

- **Patched rofi.** Tiny Computer's X server (Xtigervnc) lists 32-bit visuals without alpha after the real ARGB ones. rofi takes the last one, so Apps and Spotlight get black corners. [rofi-argb/](rofi-argb/) has a small patch that picks a real ARGB visual. `install.sh` builds it from Debian's rofi source and holds the package.
- **Browsers and VS Code under PRoot.** When the installer detects PRoot, the Brave, Chromium and VS Code launchers get `--no-sandbox`. Brave also gets `--disable-gpu`, because VirGL has no GLES3.
- **Brave shows "Error code: 5" on every page.** This comes from Tiny Computer's `--kernel-release` setting, not from this theme. The fix is proposed in [tiny-computer/images#2](https://github.com/tiny-computer/images/pull/2).
- **Wi-Fi and battery.** PRoot cannot see Wi-Fi devices or the battery. The Wi-Fi icon shows only whether the internet is reachable, and there is no battery icon.

## Uninstall

```sh
./uninstall.sh
```

This brings back the files from the latest backup in `~/.local/share/tiny-mac-style/`.

These stay installed, and you can remove them by hand:

- themes in `~/.themes`, icons and cursors in `~/.local/share/icons`;
- the packages installed with apt;
- the patched rofi. To go back to Debian's version: `sudo apt-mark unhold rofi && sudo apt install --reinstall rofi=<debian version>`.

## Credits

- [WhiteSur GTK theme, icon theme, cursors and wallpapers](https://github.com/vinceliuice) by Vince Liuice (GPL-3.0). They are downloaded at install time; they are not part of this repository.
- [Inter](https://rsms.me/inter/) font (OFL), from Debian's `fonts-inter`.
- XFCE, Plank and rofi.

## License

MIT, see [LICENSE](LICENSE). This applies to the files in this repository only.

This project is not affiliated with or endorsed by Apple Inc. "macOS" is used only to describe the look.

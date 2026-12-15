# MacDroid

**Your Android device, with a Mac-style desktop.**

A complete macOS-inspired desktop for Debian 13 XFCE, set up with one command. You get a menu bar, a dock, Spotlight, an app grid and a Dynamic Island. It is made for [Tiny Computer](https://github.com/Cateners/tiny_container) (Debian in PRoot on Android), and it works on a normal Debian XFCE install too.

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Debian 13 XFCE](https://img.shields.io/badge/Debian%2013-XFCE-A81D33?logo=debian&logoColor=white)
![Tested on arm64 PRoot](https://img.shields.io/badge/tested%20on-arm64%20PRoot-3DDC84?logo=android&logoColor=white)

![MacDroid desktop: menu bar, Dynamic Island, desktop icons and the dock on Debian 13 XFCE](screenshots/desktop.png)

## Why MacDroid

Most "macOS themes" stop at colors and icons. MacDroid also brings the way a Mac works:

- **One command, fully set up.** `./install.sh` installs the packages, fetches the theme and builds the extras. Then it sets up the panel, dock and shortcuts.
- **Safe to try.** Every file it replaces is backed up first, and `./uninstall.sh` puts them back.
- **The shortcuts you already know.** Spotlight on Alt+Space, screenshots on Ctrl+Shift+3/4/5, Quick Look in the file manager, and Force Quit.
- **A Dynamic Island on Linux.** A native Rust app puts media controls, notifications, timers and a clipboard shelf in a capsule under the menu bar. A little robot lives in it, and a second one walks along the bottom of the screen.
- **Quick on a phone.** The app grid is cached and opens in about half a second, and the desktop stays on lightweight XFCE.
- **Built for PRoot.** It fixes what usually breaks on Android: black corners in rofi, browsers that refuse to start, and a backlight that PRoot cannot reach.
- **Pinned theme versions.** WhiteSur theme, icons, cursors and wallpaper are fetched at fixed versions, so every install gets the same look.
- **Open source** under the MIT license.

**[Install it in three commands →](#install)**

## What you get

![Menu bar](screenshots/menubar.png)
![Dock](screenshots/dock.png)

- **Menu bar** at the top. It has:
  - a Debian-logo system menu;
  - the menus of the active app;
  - Wi-Fi status;
  - brightness and Night Shift;
  - Control Center;
  - search;
  - the clock.
- **Dock** (Plank) with the WhiteSur theme and zoom. Finder and System Settings are Thunar and the XFCE Settings Manager under those names. As on a Mac, the menu bar shows Finder when the desktop is active.
- **Apps**: a full-screen app grid with categories (Productivity, Internet, ...), built on rofi and cached so it opens in about half a second.
- **Spotlight**: search apps, clipboard history and emoji.
- **Dynamic Island** (Rust, GTK 3): a capsule below the menu bar. It shows:
  - media controls;
  - banners for copy, screenshot and Wi-Fi;
  - notifications (it replaces xfce4-notifyd);
  - a timer and stopwatch;
  - a little robot with glowing eyes that blinks, follows the pointer, nods to music and reacts to what happens.

  A second robot walks along the bottom of the screen, hops over the dock and says notifications in a speech bubble. Over a maximized or tiled window the island moves up into the menu bar as a notch. It also has a dashboard with music, clipboard Shelf, calculator, notes and wallpapers. See [dynamic-island/README.md](dynamic-island/README.md).

  | Notch over a tiled window | The walking robot says a notification |
  |---|---|
  | ![The island as a notch at the top edge next to a window tiled to the left](screenshots/island-notch.png) | ![The small robot at the bottom of the screen with a speech bubble](screenshots/walking-robot.png) |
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
git clone https://github.com/Sheldamm/MacDroid.git
cd MacDroid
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

This brings back the files from the latest backup in `~/.local/share/macdroid/`. Backups made before the project was renamed from tiny-mac-style are in `~/.local/share/tiny-mac-style/`, and `uninstall.sh` finds those too.

These stay installed, and you can remove them by hand:

- themes in `~/.themes`, icons and cursors in `~/.local/share/icons`;
- the packages installed with apt;
- the patched rofi. To go back to Debian's version: `sudo apt-mark unhold rofi && sudo apt install --reinstall rofi=<debian version>`.

## Like it?

If MacDroid makes your device feel like a Mac, give the repository a star. Issues and pull requests are welcome.

## Credits

- [WhiteSur GTK theme, icon theme, cursors and wallpapers](https://github.com/vinceliuice) by Vince Liuice (GPL-3.0). They are downloaded at install time; they are not part of this repository.
- [Inter](https://rsms.me/inter/) font (OFL), from Debian's `fonts-inter`.
- XFCE, Plank and rofi.

## License

MIT, see [LICENSE](LICENSE). This applies to the files in this repository only.

This project is not affiliated with or endorsed by Apple Inc. "macOS" is used only to describe the look.

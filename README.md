<p align="center"><img src="screenshots/shell-bot.png" width="150" alt="Shell Bot, the MacDroid robot, waving hello"></p>

# MacDroid

**English** · [简体中文](README.zh-CN.md)

**Your Android device, with a Mac-style desktop, and Shell Bot, a little robot that lives on it.**

A macOS-style desktop for Debian 13 XFCE, set up with one command: a menu bar, a dock, Spotlight, an app grid and a Dynamic Island. It is made for [Tiny Computer](https://github.com/Cateners/tiny_container) (Debian in PRoot on Android), and it works on a normal Debian XFCE install too.

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Debian 13 XFCE](https://img.shields.io/badge/Debian%2013-XFCE-A81D33?logo=debian&logoColor=white)
![Tested on arm64 PRoot](https://img.shields.io/badge/tested%20on-arm64%20PRoot-3DDC84?logo=android&logoColor=white)

![MacDroid on Debian 13 XFCE: a message arrives in the Dynamic Island, Shell Bot hops and says it in a speech bubble, then gets picked up and dropped back on the dock](screenshots/shell-bot-demo.gif)

<sub>A message arrives: the Dynamic Island shows it, and Shell Bot hops and reads it out in a bubble. Drag Shell Bot anywhere and it falls back down.</sub>

## In short

- `./install.sh` installs the packages, the theme and the extras, and sets up the panel, dock and shortcuts. It backs up every file it replaces; `./uninstall.sh` puts them back.
- Mac shortcuts: Spotlight on Alt+Space, screenshots on Ctrl+Shift+3/4/5, Quick Look in Thunar, Force Quit.
- [Shell Bot](#meet-shell-bot), a small robot that walks along the bottom of the screen and climbs onto windows. It also runs on its own on any X11 desktop.
- A [Dynamic Island](#the-dynamic-island) written in Rust: media, notifications, timers and a clipboard shelf under the menu bar.
- Fixes for what breaks under PRoot on Android: black corners in rofi, browsers that crash on start, no backlight.
- Its [own theme](#its-own-look), light and dark. `--theme=whitesur` uses WhiteSur instead.
- The app grid opens in about half a second on an Android tablet. MIT license.

[Install (three commands)](#install)

## Meet Shell Bot

<img src="screenshots/shell-bot-closeup.gif" alt="Shell Bot on the dock: it hops, says a message in a speech bubble, is dragged up and dropped, and lands again" width="480" align="right">

Shell Bot is the little robot of MacDroid. It lives in the Dynamic Island and walks along the bottom of your screen.

Shell Bot also runs on its own on any Linux desktop (XFCE, GNOME, KDE Plasma, Cinnamon, MATE). On Wayland it runs through XWayland and climbs only onto X11 windows. This command installs it into your home folder, without sudo:

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh
```

Right-click it for Focus, its shelf, Settings and Quit. Read [get-shell-bot.sh](get-shell-bot.sh) first if you like; `sh get-shell-bot.sh --uninstall` removes it. Its own page: [sheldamm.github.io/MacDroid](https://sheldamm.github.io/MacDroid/).

What it does:

- Walks along the floor and hops up onto the dock and back down.
- Flies up onto a window's title bar now and then and walks along it. Move the window and it rides along; close it and it falls off.
- Rub the pointer over its head to pet it: hearts float up.
- While it rests it reads, draws, drinks coffee, waters a plant, juggles a ball and more (22 poses, picked by the hour).
- Start a Focus session and it walks off the screen. When the session ends it brings back something for its shelf (24 things to find).
- Calls you by your name ("Good morning, Mia!") and says notifications in a speech bubble.
- Speaks Chinese when your system language is Chinese, or when you pick 中文 in Settings › Language.
- Drag it anywhere; let go and it falls, or lands on the window under it.
- Follows the pointer with its eyes, dances to music, falls asleep at night, and reminds you to drink water, rest your eyes and stand up. On your birthday it wears a party hat.
- Uses about 1% of one CPU core on an Android tablet. It listens for window changes from the X server instead of polling.

<br clear="right">

| Up on a window: it flies there, and falls when the window goes | Pet it |
|---|---|
| ![Shell Bot flies up onto a text editor's title bar with a spinning antenna, stands there, then falls with a "Whoa!" when the window is minimized](screenshots/shell-bot-climb.gif) | ![The pointer rubs Shell Bot's head: hearts float up, it blushes with happy eyes, then says "I like you too"](screenshots/shell-bot-pet.gif) |

### Twelve faces in the island

![Shell Bot's faces in the Dynamic Island: happy, surprised, giggle, dizzy, shy, proud, sleep, music, hot, yawn, focus and charged](screenshots/shell-bot-expressions.png)

### At the bottom of the screen

![Twelve Shell Bot poses: sits down, checks its screen, wipes its face, stretches, yawns, being petted, umbrella in the rain, dances to music, flies onto windows, brings back a find, your birthday, asleep](screenshots/shell-bot-poses.png)

### Ten more while it rests

It picks one by the hour (coffee in the morning, stars at night) and never does the same thing twice in a row:

![Ten more Shell Bot poses: reads a book, draws you a heart, morning coffee, keepy-uppy with a ball on its head, waters its plant, whistles a tune, achoo, stargazing at night, gets an idea, finds something on the floor](screenshots/shell-bot-poses-2.png)

### Its shelf

On its walks it now and then spots something on the floor and picks it up (about once every half hour to an hour; a new friend gets the first find within 15 minutes). The rare things (a fallen star, a toy UFO, a golden egg) only come back from a finished focus session. Everything it brought back, and your time together, in **Dashboard › Health › Its shelf**:

![The Health tab with Shell Bot's shelf: 14 of 24 finds, such as a bolt, a paperclip, a cookie, a rubber duck and a star, and counts of time together, focus sessions, pets, glasses of water and breaks](screenshots/shell-bot-shelf.png)

### In Chinese

Its speech, reminders, menu, shelf and settings window are also in Simplified Chinese:

![Shell Bot in Chinese: the water reminder in the island, "早上好，Mia！" (good morning, Mia) in a bubble, its right-click menu and its shelf](screenshots/shell-bot-chinese.png)

Try any face or scene from **Dynamic Island Settings › Shell Bot › Try an expression**, or with `dynamic-island --robot happy` (also `pet`, `sit`, `read`, `coffee`, `ball`, `climb`, `trip`, `back`, `birthday`, `stand`). Draw Shell Bot into a picture with `dynamic-island --portrait shell-bot.png 8 wave`.

## The Dynamic Island

| A notification | Over a tiled or maximized window it becomes a notch |
|---|---|
| ![A notification in the Dynamic Island: a message from Mia](screenshots/island-notification.png) | ![The island as a notch at the top edge next to a window tiled to the left](screenshots/island-notch.png) |

![The Dynamic Island dashboard: clock and weather, calendar, media, quick toggles and CPU, memory and disk rings](screenshots/island-dashboard.png)

<img src="screenshots/island-settings.png" alt="Dynamic Island Settings window with the Shell Bot section: its name, what it calls you, and its switches" width="420" align="right">

- Notifications, media, timers, and banners for copy, screenshot and Wi-Fi.
- Over a maximized or tiled window it moves up into the menu bar as a notch, so it does not cover your tabs. It hides for full-screen videos and apps.
- Dashboard (Ctrl+Alt+I): clock and weather, calendar, music, quick toggles, system monitor, clipboard shelf, calculator, notes, alerts, health and wallpapers.
- A settings window, Shell Bot included.
- It follows screen size changes, for example when you rotate the tablet.

<br clear="right">

## Its own look

MacDroid has its own theme, drawn by a small Rust program in [theme/](theme/) (`theme/build.sh` redraws it into [themes/](themes/)). It borrows the Mac's layout, with its own colors, window buttons and wallpapers.

| Light | Dark |
|---|---|
| ![MacDroid Light: Finder and a text editor with teal selection and squircle window buttons on the Night wallpaper](screenshots/desktop.png) | ![MacDroid Dark: the same windows in the dark theme](screenshots/desktop-dark.png) |

- Window buttons are rounded squares, like Shell Bot's eyes: coral to close, amber to hide, teal to zoom. They turn grey on background windows and show ×, − and □ under the pointer.
- A teal accent for selections, switches, checkboxes, sliders and tabs, in GTK 3 apps and the window frame.
- Light and dark, switched with Dark Mode in the island dashboard or automatically at night.
- A see-through dock.
- Window frames also come at 2× for HiDPI screens (`MacDroid-Light-xhdpi`).
- Two wallpapers, Night and Dawn:

![The two MacDroid wallpapers: Night, teal and violet waves on deep blue, and Dawn, pastel waves](screenshots/wallpapers.jpg)

Icons and cursors come from WhiteSur. `./install.sh --theme=whitesur` uses the WhiteSur GTK theme and wallpaper instead; MacDroid's theme stays installed, so you can switch later in the XFCE Appearance and Window Manager settings.

## What you get

![Menu bar](screenshots/menubar.png)
![Dock](screenshots/dock.png)

- A menu bar at the top, with:
  - a Debian-logo system menu;
  - the menus of the active app;
  - Wi-Fi status;
  - brightness and Night Shift;
  - Control Center;
  - search;
  - the clock.
- A dock (Plank) with MacDroid's frosted style and zoom. Finder and System Settings are Thunar and the XFCE Settings Manager under those names. As on a Mac, the menu bar shows Finder when the desktop is active.
- A full-screen app grid with categories (Productivity, Internet, ...), built on rofi and cached so it opens in about half a second.
- Spotlight, to search apps, clipboard history and emoji.
- The Dynamic Island (Rust, GTK 3), which replaces xfce4-notifyd: see [above](#the-dynamic-island) and [dynamic-island/README.md](dynamic-island/README.md).
- Quick Look in Thunar (Ctrl+Y).
- Screenshots with the same shortcuts as macOS.
- Window buttons on the left, in MacDroid's squircle style.
- A software brightness overlay, because PRoot cannot reach the backlight.
- [MacDroid's own](#its-own-look) GTK and window theme, with WhiteSur icons and cursors, the Inter font and MacDroid wallpapers.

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
2. Downloads the WhiteSur icons and cursors from their upstream repositories, at pinned versions. MacDroid's own theme comes with the repository.
3. Downloads Dynamic Island, ready-made for your device (arm64 or x86_64), and checks its sha256. Only when no build fits does it compile with cargo.
4. Installs the patched rofi (see below), also ready-made when one fits your Debian.
5. Backs up every file it replaces, then installs the config and reloads the panel and dock.

The ready-made builds come from [GitHub Actions](.github/workflows/release.yml) and are attached to each [release](https://github.com/Sheldamm/MacDroid/releases). With them, nothing has to compile on your phone. To compile everything yourself, use `--build`.

| Option | Effect |
|---|---|
| `--no-island` | skip Dynamic Island and keep xfce4-notifyd |
| `--no-rofi-patch` | skip the patched rofi |
| `--no-deps` | do not install packages |
| `--theme=whitesur` | use the WhiteSur GTK theme and wallpaper instead of MacDroid's own |
| `--no-themes` | do not download WhiteSur icons and cursors (or theme) |
| `--files-only` | only copy config files (no apt, downloads, builds or session reload) |
| `--build` | compile Dynamic Island and rofi here instead of downloading the ready-made builds |

## Tiny Computer notes

### Patched rofi

Tiny Computer's X server (Xtigervnc) lists 32-bit visuals without alpha after the real ARGB ones. rofi takes the last one, so Apps and Spotlight get black corners. [rofi-argb/](rofi-argb/) has a small patch that picks a real ARGB visual. `install.sh` installs it (a ready-made package, or built from Debian's rofi source) and holds the package.

### Browsers and VS Code under PRoot

When the installer detects PRoot, the Brave, Chromium and VS Code launchers get `--no-sandbox`. Brave also gets `--disable-gpu`, because VirGL has no GLES3.

### Chrome, Chromium, Brave or Edge show "Error code: 5", or libc6 cannot be upgraded

Tiny Container passes the whole `uname -a` line as PRoot's `--kernel-release`, so `uname -r` says "Linux localhost 6.17.0-PRoot-Distro #1 SMP …". Chromium cannot parse it ([#615](https://github.com/Cateners/tiny_container/issues/615)), and neither can libc6's install script ([#616](https://github.com/Cateners/tiny_container/issues/616), [#621](https://github.com/Cateners/tiny_container/issues/621)). One command shortens it in `/.tiny.yaml`, with a backup and `--undo`:

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh
```

Then force-stop Tiny Container and open it again. If a libc6 upgrade had failed: `sudo dpkg --configure -a && sudo apt -f install`. The same fix is proposed upstream in [tiny-computer/images#2](https://github.com/tiny-computer/images/pull/2).

### Wi-Fi and battery

PRoot cannot see Wi-Fi devices or the battery. The Wi-Fi icon shows only whether the internet is reachable, and there is no battery icon.

## Uninstall

```sh
./uninstall.sh
```

This brings back the files from the latest backup in `~/.local/share/macdroid/`. Backups made before the project was renamed from tiny-mac-style are in `~/.local/share/tiny-mac-style/`, and `uninstall.sh` finds those too.

These stay installed, and you can remove them by hand:

- the WhiteSur themes in `~/.themes`, icons and cursors in `~/.local/share/icons`;
- the packages installed with apt;
- the patched rofi. To go back to Debian's version: `sudo apt-mark unhold rofi && sudo apt install --reinstall rofi=<debian version>`.

## Feedback

Bug reports, questions and pull requests are welcome in [Issues](https://github.com/Sheldamm/MacDroid/issues) and [Discussions](https://github.com/Sheldamm/MacDroid/discussions).

## Credits

- [WhiteSur icon theme and cursors](https://github.com/vinceliuice) by Vince Liuice (GPL-3.0), and with `--theme=whitesur` the WhiteSur GTK theme and wallpaper. They are downloaded at install time; they are not part of this repository.
- MacDroid's GTK theme builds on GTK's own Adwaita theme (LGPL-2.1), which every GTK 3 install includes. The window frames, dock style and wallpapers are drawn by [theme/](theme/).
- [Inter](https://rsms.me/inter/) font (OFL), from Debian's `fonts-inter`.
- XFCE, Plank and rofi.

## License

MIT, see [LICENSE](LICENSE). This applies to the files in this repository only.

This project is not affiliated with or endorsed by Apple Inc. "macOS" is used only to describe the look.

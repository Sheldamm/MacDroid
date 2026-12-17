<p align="center"><img src="screenshots/shell-bot.png" width="150" alt="Shell Bot, the MacDroid robot, waving hello"></p>

# MacDroid

**English** · [简体中文](README.zh-CN.md)

**Your Android device, with a Mac-style desktop, and Shell Bot, a little robot that lives on it.**

A complete macOS-inspired desktop for Debian 13 XFCE, set up with one command. You get a menu bar, a dock, Spotlight, an app grid and a Dynamic Island. It is made for [Tiny Computer](https://github.com/Cateners/tiny_container) (Debian in PRoot on Android), and it works on a normal Debian XFCE install too.

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Debian 13 XFCE](https://img.shields.io/badge/Debian%2013-XFCE-A81D33?logo=debian&logoColor=white)
![Tested on arm64 PRoot](https://img.shields.io/badge/tested%20on-arm64%20PRoot-3DDC84?logo=android&logoColor=white)

![MacDroid on Debian 13 XFCE: a message arrives in the Dynamic Island, Shell Bot hops and says it in a speech bubble, then gets picked up and dropped back on the dock](screenshots/shell-bot-demo.gif)

<sub>A message arrives: the Dynamic Island shows it, and Shell Bot hops and reads it out in a bubble. Drag Shell Bot anywhere and it falls back down.</sub>

## Why MacDroid

Most "macOS themes" stop at colors and icons. MacDroid also brings the way a Mac works:

- **One command, fully set up.** `./install.sh` installs the packages, fetches the theme and builds the extras. Then it sets up the panel, dock and shortcuts.
- **Safe to try.** Every file it replaces is backed up first, and `./uninstall.sh` puts them back.
- **The shortcuts you already know.** Spotlight on Alt+Space, screenshots on Ctrl+Shift+3/4/5, Quick Look in the file manager, and Force Quit.
- **Shell Bot, a desktop buddy.** A little robot that walks along your screen, climbs onto your windows, likes to be petted and brings back souvenirs while you focus. It also runs on its own on any Linux X11 desktop. [Meet it ↓](#meet-shell-bot)
- **A Dynamic Island on Linux.** A native Rust app puts media controls, notifications, timers and a clipboard shelf in a capsule under the menu bar.
- **Quick on a phone.** The app grid is cached and opens in about half a second, and the desktop stays on lightweight XFCE.
- **Built for PRoot.** It fixes what usually breaks on Android: black corners in rofi, browsers that refuse to start, and a backlight that PRoot cannot reach.
- **Its own look.** MacDroid draws its own theme: squircle window buttons shaped like Shell Bot's eyes, a teal accent, a frosted dock and two wallpapers, in light and dark. Prefer WhiteSur? Use `--theme=whitesur`.
- **Open source** under the MIT license.

**[Install it in three commands →](#install)**

## Meet Shell Bot

<img src="screenshots/shell-bot-closeup.gif" alt="Shell Bot on the dock: it hops, says a message in a speech bubble, is dragged up and dropped, and lands again" width="480" align="right">

Shell Bot is the little robot of MacDroid. It lives in the Dynamic Island and walks along the bottom of your screen.

**Just want Shell Bot?** It also runs on its own, on any Linux desktop (XFCE, GNOME, KDE Plasma, Cinnamon, MATE). On Wayland it runs through XWayland and climbs only onto X11 windows. One command, no sudo, everything in your home folder:

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh
```

Right-click it for Focus, its shelf, Settings and Quit. Read [get-shell-bot.sh](get-shell-bot.sh) first if you like; `sh get-shell-bot.sh --uninstall` removes it. Its own page: **[sheldamm.github.io/MacDroid](https://sheldamm.github.io/MacDroid/)**.

- **Walks and hops.** It strolls along the floor and jumps up onto the dock and back down.
- **Climbs onto your windows.** Now and then it flies up onto a window's title bar, walks along it and sometimes falls asleep there. Move the window and it rides along; close it and it falls off.
- **Likes to be petted.** Rub the pointer back and forth over its head: hearts float up and it smiles.
- **Never stands still the same way.** It sits down, checks its little screen, wipes its face, stretches and yawns.
- **Goes exploring while you focus.** Start a Focus session and it walks off the screen. When the session ends it comes back with something it found: a shiny bolt, a seashell, a rubber duck… 24 things to collect on its shelf.
- **Knows your name.** Call it what you like, and it calls you by yours: "Good morning, Mia!"
- **Talks.** Notifications and reminders come out of it in a speech bubble.
- **Picks up and drops.** Drag it anywhere. Let go and it falls down; drop it over a window and it lands on top.
- **Reacts.** It looks at your pointer, waves when you come close, dances to music, sweats when the CPU is hot and falls asleep at night.
- **Looks after you.** Water, eye-break and stand-up reminders, and a 25-minute Focus mode. On your birthday it wears a party hat.
- **Light.** About 1% of one CPU core on a phone, written in Rust. It hears window changes from the X server; it does not poll.

<br clear="right">

| Up on a window: it flies there, and falls when the window goes | Pet it |
|---|---|
| ![Shell Bot flies up onto a text editor's title bar with a spinning antenna, stands there, then falls with a "Whoa!" when the window is minimized](screenshots/shell-bot-climb.gif) | ![The pointer rubs Shell Bot's head: hearts float up, it blushes with happy eyes, then says "I like you too"](screenshots/shell-bot-pet.gif) |

**Twelve faces in the island**

![Shell Bot's faces in the Dynamic Island: happy, surprised, giggle, dizzy, shy, proud, sleep, music, hot, yawn, focus and charged](screenshots/shell-bot-expressions.png)

**At the bottom of the screen**

![Twelve Shell Bot poses: sits down, checks its screen, wipes its face, stretches, yawns, being petted, umbrella in the rain, dances to music, flies onto windows, brings back a find, your birthday, asleep](screenshots/shell-bot-poses.png)

**…and ten more while it rests.** It picks one by the hour (coffee in the morning, stars at night) and never does the same thing twice in a row:

![Ten more Shell Bot poses: reads a book, draws you a heart, morning coffee, keepy-uppy with a ball on its head, waters its plant, whistles a tune, achoo, stargazing at night, gets an idea, finds something on the floor](screenshots/shell-bot-poses-2.png)

**Its shelf.** On its walks it now and then spots something on the floor and picks it up (about once every half hour to an hour; a new friend gets the first find within 15 minutes). The rare things (a fallen star, a toy UFO, a golden egg) only come back from a finished focus session. Everything it brought back, and your time together, in **Dashboard › Health › Its shelf**:

![The Health tab with Shell Bot's shelf: 14 of 24 finds, such as a bolt, a paperclip, a cookie, a rubber duck and a star, and counts of time together, focus sessions, pets, glasses of water and breaks](screenshots/shell-bot-shelf.png)

Try any face or scene from **Dynamic Island Settings › Shell Bot › Try an expression**, or with `dynamic-island --robot happy` (also `pet`, `sit`, `climb`, `trip`, `back`, `birthday`, `stand`). Draw Shell Bot into a picture with `dynamic-island --portrait shell-bot.png 8 wave`.

## The Dynamic Island

| A notification | Over a tiled or maximized window it becomes a notch |
|---|---|
| ![A notification in the Dynamic Island: a message from Mia](screenshots/island-notification.png) | ![The island as a notch at the top edge next to a window tiled to the left](screenshots/island-notch.png) |

![The Dynamic Island dashboard: clock and weather, calendar, media, quick toggles and CPU, memory and disk rings](screenshots/island-dashboard.png)

<img src="screenshots/island-settings.png" alt="Dynamic Island Settings window with the Shell Bot section: its name, what it calls you, and its switches" width="420" align="right">

- **Notifications, media, timers and banners** for copy, screenshot and Wi-Fi.
- **A notch.** Over a maximized or tiled window it moves up into the menu bar, so it never covers your tabs.
- **Steps aside for full screen** videos and apps.
- **Dashboard** (Ctrl+Alt+I): clock and weather, calendar, music, quick toggles, system monitor, clipboard Shelf, calculator, notes, alerts, health and wallpapers.
- **Settings window** for everything, including Shell Bot.
- Follows screen size changes, for example when you rotate the tablet.

<br clear="right">

## Its own look

MacDroid has its own theme, drawn by a small Rust program in [theme/](theme/) (`theme/build.sh` redraws it into [themes/](themes/)). It is Mac-like, not a copy of macOS.

| Light | Dark |
|---|---|
| ![MacDroid Light: Finder and a text editor with teal selection and squircle window buttons on the Night wallpaper](screenshots/desktop.png) | ![MacDroid Dark: the same windows in the dark theme](screenshots/desktop-dark.png) |

- **Window buttons** are rounded squares, like Shell Bot's eyes: coral to close, amber to hide, teal to zoom. They turn grey on windows in the background, and show ×, − and □ when you point at them.
- **Teal accent** for selections, switches, checkboxes, sliders and tabs, in GTK 3 apps and in the window frame.
- **Light and Dark**, switched by Dark Mode in the island dashboard (or automatically at night).
- **A frosted dock** that lets the wallpaper show through.
- **Sharp on HiDPI.** Every window frame also comes at 2× (`MacDroid-Light-xhdpi`).
- **Two wallpapers**, Night and Dawn:

![The two MacDroid wallpapers: Night, teal and violet waves on deep blue, and Dawn, pastel waves](screenshots/wallpapers.jpg)

Icons and cursors come from WhiteSur. `./install.sh --theme=whitesur` uses the WhiteSur GTK theme and wallpaper instead; MacDroid's theme stays installed, so you can switch later in the XFCE Appearance and Window Manager settings.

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
- **Dock** (Plank) with MacDroid's frosted style and zoom. Finder and System Settings are Thunar and the XFCE Settings Manager under those names. As on a Mac, the menu bar shows Finder when the desktop is active.
- **Apps**: a full-screen app grid with categories (Productivity, Internet, ...), built on rofi and cached so it opens in about half a second.
- **Spotlight**: search apps, clipboard history and emoji.
- **Dynamic Island** (Rust, GTK 3): a capsule below the menu bar. It shows:
  - media controls;
  - banners for copy, screenshot and Wi-Fi;
  - notifications (it replaces xfce4-notifyd);
  - a timer and stopwatch;
  - [Shell Bot](#meet-shell-bot), a little robot with glowing eyes that blinks, follows the pointer, nods to music and reacts to what happens.

  Shell Bot also walks along the bottom of the screen, hops over the dock and says notifications in a speech bubble. Over a maximized or tiled window the island moves up into the menu bar as a notch. See [The Dynamic Island](#the-dynamic-island) and [dynamic-island/README.md](dynamic-island/README.md).
- **Quick Look** in Thunar (Ctrl+Y).
- **Screenshots** in the same style as macOS shortcuts.
- **Window buttons** on the left, in MacDroid's squircle style.
- **Software brightness** overlay, because PRoot cannot reach the backlight.
- **Theme**: [MacDroid's own](#its-own-look) GTK and window theme, WhiteSur icons and cursors, the Inter font and MacDroid wallpapers.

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

- **Patched rofi.** Tiny Computer's X server (Xtigervnc) lists 32-bit visuals without alpha after the real ARGB ones. rofi takes the last one, so Apps and Spotlight get black corners. [rofi-argb/](rofi-argb/) has a small patch that picks a real ARGB visual. `install.sh` installs it (a ready-made package, or built from Debian's rofi source) and holds the package.
- **Browsers and VS Code under PRoot.** When the installer detects PRoot, the Brave, Chromium and VS Code launchers get `--no-sandbox`. Brave also gets `--disable-gpu`, because VirGL has no GLES3.
- **Chrome, Chromium, Brave or Edge show "Error code: 5", or libc6 cannot be upgraded.** Tiny Container passes the whole `uname -a` line as PRoot's `--kernel-release`, so `uname -r` says "Linux localhost 6.17.0-PRoot-Distro #1 SMP …". Chromium cannot parse it ([#615](https://github.com/Cateners/tiny_container/issues/615)), and neither can libc6's install script ([#616](https://github.com/Cateners/tiny_container/issues/616), [#621](https://github.com/Cateners/tiny_container/issues/621)). One command shortens it in `/.tiny.yaml`, with a backup and `--undo`:

  ```sh
  curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh
  ```

  Then force-stop Tiny Container and open it again. If a libc6 upgrade had failed: `sudo dpkg --configure -a && sudo apt -f install`. The same fix is proposed upstream in [tiny-computer/images#2](https://github.com/tiny-computer/images/pull/2).
- **Wi-Fi and battery.** PRoot cannot see Wi-Fi devices or the battery. The Wi-Fi icon shows only whether the internet is reachable, and there is no battery icon.

## Uninstall

```sh
./uninstall.sh
```

This brings back the files from the latest backup in `~/.local/share/macdroid/`. Backups made before the project was renamed from tiny-mac-style are in `~/.local/share/tiny-mac-style/`, and `uninstall.sh` finds those too.

These stay installed, and you can remove them by hand:

- the WhiteSur themes in `~/.themes`, icons and cursors in `~/.local/share/icons`;
- the packages installed with apt;
- the patched rofi. To go back to Debian's version: `sudo apt-mark unhold rofi && sudo apt install --reinstall rofi=<debian version>`.

## Like it?

If MacDroid makes your device feel like a Mac, give the repository a star. Issues and pull requests are welcome.

## Credits

- [WhiteSur icon theme and cursors](https://github.com/vinceliuice) by Vince Liuice (GPL-3.0), and with `--theme=whitesur` the WhiteSur GTK theme and wallpaper. They are downloaded at install time; they are not part of this repository.
- MacDroid's GTK theme builds on GTK's own Adwaita theme (LGPL-2.1), which every GTK 3 install includes. The window frames, dock style and wallpapers are drawn by [theme/](theme/).
- [Inter](https://rsms.me/inter/) font (OFL), from Debian's `fonts-inter`.
- XFCE, Plank and rofi.

## License

MIT, see [LICENSE](LICENSE). This applies to the files in this repository only.

This project is not affiliated with or endorsed by Apple Inc. "macOS" is used only to describe the look.

# Dynamic Island for X11

A Dynamic Island with a dashboard for X11 desktops such as XFCE, written in Rust with gtk-rs (GTK 3).
It is modelled on [dynisland](https://github.com/cr3eperall/dynisland); the dashboard is adapted from
[Ax-Shell](https://github.com/Axenide/Ax-Shell) / [Ambxst](https://github.com/Axenide/Ambxst),
which need Wayland; this one runs on plain X11, including VNC sessions.

A small black capsule (iPhone proportions) floats just below the menu bar, at the top center:

| State | Shows |
|---|---|
| Idle | the robot, the clock and the robot, the clock alone, or a plain capsule (`idle` setting) |
| Compact | music or video playing: album art and a waveform |
| Expanded | hover or click: art, title, artist, progress bar, previous / play-pause / next |
| Banner | text copied, screenshot saved, Wi-Fi up or down, Dark Mode / Night Shift / brightness, volume |
| Split | an event while media plays appears as a small circle next to the island; click it to see the banner |
| Dashboard | click the island or press Ctrl+Alt+I (`dynamic-island --toggle`; Esc closes): Home, Music (opens by itself while something plays; click the bar to seek), Timer (timer and stopwatch), Clipboard (the Shelf of files + copied text), Calculator, Notes (type right there), Alerts (notification history), Wallpapers |
| Notifications | the island is the notification server (org.freedesktop.Notifications, in place of xfce4-notifyd): banners with the app icon, click runs the app's action; Focus (Do Not Disturb) keeps banners away except critical ones |
| Timer | a running timer or stopwatch is a Live Activity in the pill, or a ring in the circle next to music; the timer rings with a sound |
| Drop | drag files onto the island: they go on the Shelf and are copied to the clipboard |
| Drag out | drag a Shelf file, or a screenshot/file banner, out of the island into any app |
| Notch | over a maximized or tiled window the island moves up into the menu bar and hangs from the top edge, so it covers no tabs; it floats again when the window goes |
| Full screen | while a video, a game or any app fills the screen, the island and Shell Bot step out of the way; notifications still show |
| Focus | Timer › Focus: a Pomodoro session; notifications wait in Alerts until it ends |

Sizes change with a light spring animation. Only the island takes mouse clicks, so
the rest of the screen stays usable.

## Shell Bot, the robot

Shell Bot, a small robot, lives in the idle pill: two glowing rounded-square eyes (in the
style of desk robots). It blinks, glances around, follows the pointer, yawns and
stretches, gets sleepy at night and falls asleep when nobody is around (move the
mouse to wake it). It nods along to music, sweats when the machine is hot or very
busy, is startled by notifications and happy about copies and screenshots.
Right-click it to poke it. Eye colour and something to wear (glasses, a hat,
headphones) are in the settings and on the dashboard's Health tab.

Shell Bot also walks along the bottom of the screen. At the dock it hops up, walks
along the top and hops down at the other end (not while a maximized window hides
the dock). It waves when the pointer comes close, dances while music plays, and
says notifications and reminders in a speech bubble. Drag it anywhere and let
go: it falls back down. Right-click it to hide it.
When the dashboard has seen rain in the weather, it walks with an umbrella (it uses
the weather the dashboard already fetched: nothing extra goes out). It says good
morning the first time you are back in the morning, and shows z's while it sleeps.

While it rests it does something: it sits down, looks at a little screen, wipes
its face, stretches or yawns. Rub the pointer back and forth over its head to pet
it: hearts float up, it blushes and now and then says something sweet.

It climbs onto windows. Now and then it flies up (its antenna spins) onto the top
of an app window and walks along it. It only stands where it can be seen: the
island works out which parts of each window's top no other window covers. Move the
window and it rides along; when the window closes, is minimized or another window
comes over it, it falls. Drop it over a window and it lands on top. It knows the
windows from the same X events the notch uses (no polling).

While a Focus session runs it goes exploring: it walks off the screen and comes
back when the session ends, carrying something it found (24 things, some rare).
A session ended early after ten minutes or more still brings back something
ordinary. On its walks it also spots things on the floor now and then (every 30
to 60 minutes, the first within 15 minutes for a new friend) and picks them up;
the rare things only come from finished focus sessions. A running focus session
survives a restart of the island (`$XDG_RUNTIME_DIR/shellbot-focus`).
The finds go on its shelf (dashboard › Health › Its shelf) with a few counts of
your time together: minutes, focus sessions, pets, glasses of water and breaks.
These are kept in `~/.local/share/macbar/shellbot.json`.

While it rests it picks one of 22 poses, weighted by the hour (coffee in the
morning, stargazing at night) and never the same one twice in a row: sit, phone,
polish, stretch, yawn, read, draw, coffee, ball, plant, whistle, sneeze, stars,
ponder and more. Try one with `dynamic-island --robot read` (or `draw`, `coffee`,
`ball`, `plant`, `whistle`, `sneeze`, `stars`, `ponder`, `pick`).

Give it a name and tell it yours (Settings › Shell Bot): "Good morning, Mia!".

It speaks Simplified Chinese when the system language is Chinese (LANGUAGE,
LC_ALL, LC_MESSAGES or LANG starting with `zh`), or when `language` is `zh`:
what it says, the reminders, its menu, its shelf and the settings window. The
text lives in `src/i18n.rs`; anything without a translation stays in English.

Health: Shell Bot gets thirsty and reminds you to drink (click the reminder to
log a glass, with a daily goal), shows a 20-second eye workout every 20 to
60 minutes, and reminds you to stand up and stretch (it stretches too). On your
birthday (MM-DD in the settings) it wears a party hat and throws confetti.

Try an expression in the settings window (Shell Bot › Try an expression), or with
`dynamic-island --robot happy` (also blink, glance, look,
yawn, stretch, surprised, giggle, dizzy, shy, proud, wakeup, sleepy, sleep, hot,
tired, focus, music, water, eyebreak, rain; and at the bottom of the screen:
pet, sit, phone, polish, climb, trip, back, birthday, stand).

`dynamic-island --portrait FILE [SCALE] [KIND]` draws Shell Bot into a PNG
(KIND: plain, wave, sleep, pet, sit, phone, polish, stretch, yawn, rain, dance,
fly, party, carry:EMOJI, or one of the resting poses: read, draw, coffee, ball,
plant, whistle, sneeze, stars, ponder, pick). Add `@SECONDS` to draw a pose at a
moment in its animation, for example `read@3.6`.

It costs little: it looks at the pointer once a second (five times a second while
the pointer moves), draws frames only while a gesture plays, and repaints only the
face. The notch listens to the window manager's events instead of polling.

## Shell Bot on its own

Run the same program as `shell-bot` (a copy with that name, or `dynamic-island
--buddy`) and only Shell Bot comes: no island window, no notification server, no
clipboard, screenshot, Wi-Fi or volume watchers. It walks, climbs windows, can be
petted, reminds you to drink and rest, and its right-click menu has Focus (it goes
exploring), its shelf, Settings (`shell-bot --settings`, only its own options)
and Quit. It uses its own lock and pid file (`shell-bot.pid`); when the island
starts, the standalone one steps aside, and `shell-bot` does not start while the
island runs. [get-shell-bot.sh](../get-shell-bot.sh) installs it from the release.
On a Wayland session it runs through XWayland as a popup (override-redirect)
window, because Wayland compositors place normal X11 windows themselves; it
walks, talks and can be petted, and climbs onto X11 windows only (tested in
weston). Its right-click menu (Focus, its shelf, Settings, then Quit or, in
the island, Hide) is the same in both modes.
The first time it runs on its own it shows, in four speech bubbles, how to pet
it and what its right-click menu does (once; remembered as the note `tour`).

## Requirements

- An X11 session with a compositor (for transparency), e.g. xfwm4 with compositing on
- GTK 3.24, `pactl` (optional, for volume)
- Media players that speak MPRIS (Firefox, Chromium-based browsers, most music players)
- `curl` for the weather (wttr.in, located by IP address), `xfconf-query`, `mousepad`

## Build

```bash
sudo apt install libgtk-3-dev      # Debian / Ubuntu
cargo build --release
install -Dm755 target/release/dynamic-island ~/.local/bin/dynamic-island
```

## Settings

`dynamic-island --settings` opens the settings window (also in the app grid as
Dynamic Island). It writes `~/.config/macbar/island.json`, which the island
reloads while it runs:

```json
{
  "idle": "robot",
  "notch": "auto",
  "hide_when_idle": false,
  "expand_on_hover": true,
  "robot": true,
  "eye_color": "white",
  "accessory": "none",
  "follow_cursor": true,
  "robot_sleep": true,
  "robot_music": true,
  "robot_reacts": true,
  "dock_robot": true,
  "robot_talks": true,
  "bot_name": "Shell Bot",
  "user_name": "",
  "climbs": true,
  "adventures": true,
  "water_on": true,
  "water_goal": 8,
  "water_every": 60,
  "eye_break": 30,
  "stand_every": 60,
  "birthday": "",
  "reminder_sound": true,
  "focus_minutes": 25,
  "language": "auto",
  "events": { "media": true, "copy": true, "screenshot": true, "wifi": true, "display": true, "volume": true, "notifications": true, "timer": true }
}
```

`idle`: robot, clock_robot, clock or none. `notch`: auto (when a window is under
the island), always or never. `eye_color`: white, blue, mint, green, purple,
pink, orange or yellow. `accessory`: none, glasses, hat or headphones.
`eye_break` and `stand_every`: minutes, 0 for off. `birthday`: MM-DD.
`language`: auto (the system language), en or zh.

Wi-Fi and display banners read small state files written by the companion menu bar
scripts (`$XDG_RUNTIME_DIR/wifi-state-$USER`, `~/.config/macbar/display.conf`).

## License

MIT

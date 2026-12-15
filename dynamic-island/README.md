# Dynamic Island for X11

A Dynamic Island with a dashboard for X11 desktops such as XFCE, written in Rust with gtk-rs (GTK 3).
It is modelled on [dynisland](https://github.com/cr3eperall/dynisland); the dashboard is adapted from
[Ax-Shell](https://github.com/Axenide/Ax-Shell) / [Ambxst](https://github.com/Axenide/Ambxst),
which need Wayland; this one runs on plain X11, including VNC sessions.

A small black capsule (iPhone proportions) floats just below the menu bar, at the top center:

| State | Shows |
|---|---|
| Idle | a plain capsule (the time, if `show_clock` is on) |
| Compact | music or video playing: album art and a waveform |
| Expanded | hover or click: art, title, artist, progress bar, previous / play-pause / next |
| Banner | text copied, screenshot saved, Wi-Fi up or down, Dark Mode / Night Shift / brightness, volume |
| Split | an event while media plays appears as a small circle next to the island; click it to see the banner |
| Dashboard | click the island or press Ctrl+Alt+I (`dynamic-island --toggle`; Esc closes): Home, Music (opens by itself while something plays; click the bar to seek), Timer (timer and stopwatch), Clipboard (the Shelf of files + copied text), Calculator, Notes (type right there), Alerts (notification history), Wallpapers |
| Notifications | the island is the notification server (org.freedesktop.Notifications, in place of xfce4-notifyd): banners with the app icon, click runs the app's action; Focus (Do Not Disturb) keeps banners away except critical ones |
| Timer | a running timer or stopwatch is a Live Activity in the pill, or a ring in the circle next to music; the timer rings with a sound |
| Drop | drag files onto the island: they go on the Shelf and are copied to the clipboard |
| Drag out | drag a Shelf file, or a screenshot/file banner, out of the island into any app |

Sizes change with a light spring animation. Only the island takes mouse clicks, so
the rest of the screen stays usable.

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

`~/.config/macbar/island.json`, reloaded while the island runs:

```json
{
  "show_clock": false,
  "hide_when_idle": false,
  "expand_on_hover": true,
  "events": { "media": true, "copy": true, "screenshot": true, "wifi": true, "display": true, "volume": true }
}
```

Wi-Fi and display banners read small state files written by the companion menu bar
scripts (`$XDG_RUNTIME_DIR/wifi-state-$USER`, `~/.config/macbar/display.conf`).

## License

MIT

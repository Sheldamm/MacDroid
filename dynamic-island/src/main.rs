//! Dynamic Island for X11 (XFCE), modelled on dynisland and on the iPhone.
//!
//! A small black capsule floats just below the menu bar, at the top center:
//!   idle      the robot (robot.rs), the time, both, or an empty capsule
//!   compact   media playing: album art + waveform
//!   expanded  hover/click on media: art, title, artist, progress, controls
//!   banner    text copied, screenshot, Wi-Fi, Dark Mode / Night Shift, volume
//!   split     an event while media plays shows as a small circle next to the
//!             main pill; click the circle to see the whole banner
//! Sizes move with a light spring. Only the pills take clicks (input shape).
//! Click it to open the dashboard (adapted from Ax-Shell / Ambxst, dashboard.rs).
//! Drop files on it to keep them on the Shelf (shelf.rs) and copy them; drag
//! files and pictures out of it to anywhere.
//! Settings: ~/.config/macbar/island.json, reloaded live.

mod buddy;
mod calc;
mod care;
mod cover;
mod dashboard;
mod i18n;
mod notify;
mod robot;
mod settings;
mod shelf;
mod timer;

use gtk::gdk::prelude::GdkContextExt;
use gtk::gdk_pixbuf::{InterpType, Pixbuf, PixbufLoader};
use gtk::glib::{self, ControlFlow, Propagation, ToVariant, Variant, VariantDict, VariantTy};
use gtk::prelude::*;
use gtk::{cairo, gdk, gio, pango};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

const TOP: f64 = 31.0; // the menu bar is 26 px: float 5 px below it
/// Where the island hangs when it is a notch: from the screen's top edge.
const NOTCH_TOP: f64 = 0.0;
const WIN_W: i32 = 720;
const WIN_H: i32 = 440;
const CIRCLE: f64 = 28.0;
const GAP: f64 = 6.0;
const WHITE: (f64, f64, f64) = (1.0, 1.0, 1.0);
const GRAY: (f64, f64, f64) = (0.62, 0.62, 0.66);
const GREEN: (f64, f64, f64) = (0.20, 0.84, 0.42);
const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

type Rect = (f64, f64, f64, f64);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Hidden,
    Idle,
    Compact,
    Media,
    Banner,
    Shot,
    Volume,
    Dash,
    Drop,
    Notify, // a notification from an app
    Timer,  // timer / stopwatch running (Live Activity)
}

fn size_of(m: Mode) -> (f64, f64) {
    match m {
        Mode::Hidden => (0.0, 0.0),
        // iPhone proportions: a capsule about 3.5 : 1, as tall as the menu bar
        Mode::Idle => (100.0, 28.0),
        Mode::Compact => (220.0, 28.0),
        Mode::Media => (400.0, 140.0),
        Mode::Banner | Mode::Shot | Mode::Volume => (300.0, 40.0),
        Mode::Dash => (700.0, 380.0),
        Mode::Drop => (300.0, 64.0),
        Mode::Notify => (340.0, 56.0),
        Mode::Timer => (196.0, 28.0),
    }
}

// ------------------------------------------------------------------ paths
fn home() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())
}
fn run_dir() -> String {
    std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into())
}
fn conf_path() -> String {
    format!("{}/.config/macbar/island.json", home())
}
fn display_conf() -> String {
    format!("{}/.config/macbar/display.conf", home())
}
fn wifi_state() -> String {
    format!("{}/wifi-state-{}", run_dir(), std::env::var("USER").unwrap_or_default())
}
fn shots_dir() -> String {
    format!("{}/Pictures/Screenshots", home())
}
fn read_trim(p: &str) -> String {
    std::fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

// ------------------------------------------------------------------ config
pub(crate) struct Cfg {
    hide_when_idle: bool,
    expand_on_hover: bool,
    events: HashMap<String, bool>,
    /// What the idle pill shows: robot, clock_robot, clock or none.
    idle: String,
    robot: bool,
    eye_color: String,
    accessory: String,
    follow_cursor: bool,
    robot_sleep: bool,
    robot_music: bool,
    robot_reacts: bool,
    dock_robot: bool,
    robot_talks: bool,
    water_on: bool,
    water_goal: u32,
    water_every: u32,
    water_from: i32,
    water_to: i32,
    eye_break: u32,
    reminder_sound: bool,
    focus_minutes: u32,
    /// auto (a notch while a window is under it), always or never.
    notch: String,
    /// The robot's name, and what it calls you ("" : no name).
    pub bot_name: String,
    pub user_name: String,
    /// Stand up and stretch every this many minutes (0: off).
    pub stand_every: u32,
    /// Your birthday, MM-DD ("" : none).
    pub birthday: String,
    /// During a focus session Shell Bot goes exploring and brings something back.
    pub adventures: bool,
    /// Shell Bot climbs onto windows and walks along their tops.
    pub climbs: bool,
}

impl Cfg {
    fn load() -> Cfg {
        let mut c = Cfg {
            hide_when_idle: false,
            expand_on_hover: true,
            events: HashMap::new(),
            idle: "robot".into(),
            robot: true,
            eye_color: "white".into(),
            accessory: "none".into(),
            follow_cursor: true,
            robot_sleep: true,
            robot_music: true,
            robot_reacts: true,
            dock_robot: true,
            robot_talks: true,
            water_on: true,
            water_goal: 8,
            water_every: 60,
            water_from: 8,
            water_to: 22,
            eye_break: 30,
            reminder_sound: true,
            focus_minutes: 25,
            notch: "auto".into(),
            bot_name: "Shell Bot".into(),
            user_name: String::new(),
            stand_every: 60,
            birthday: String::new(),
            adventures: true,
            climbs: true,
        };
        let mut language = "auto".to_string();
        if let Ok(v) = std::fs::read_to_string(conf_path())
            .map_err(|_| ())
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).map_err(|_| ()))
        {
            let b = |k: &str, d: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(d);
            let st = |k: &str, d: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or(d).to_string();
            let n = |k: &str, d: u64| v.get(k).and_then(|x| x.as_u64()).unwrap_or(d);
            c.hide_when_idle = b("hide_when_idle", false);
            c.expand_on_hover = b("expand_on_hover", true);
            // older settings only had show_clock
            let old = if b("show_clock", false) { "clock" } else { "robot" };
            c.idle = st("idle", old);
            c.robot = b("robot", true);
            c.eye_color = st("eye_color", "white");
            c.accessory = st("accessory", "none");
            c.follow_cursor = b("follow_cursor", true);
            c.robot_sleep = b("robot_sleep", true);
            c.robot_music = b("robot_music", true);
            c.robot_reacts = b("robot_reacts", true);
            c.dock_robot = b("dock_robot", true);
            c.robot_talks = b("robot_talks", true);
            c.water_on = b("water_on", true);
            c.water_goal = n("water_goal", 8).clamp(1, 20) as u32;
            c.water_every = n("water_every", 60).clamp(10, 240) as u32;
            c.water_from = n("water_from", 8).min(23) as i32;
            c.water_to = n("water_to", 22).clamp(1, 24) as i32;
            c.eye_break = n("eye_break", 30).min(240) as u32;
            c.reminder_sound = b("reminder_sound", true);
            c.focus_minutes = n("focus_minutes", 25).clamp(5, 120) as u32;
            c.notch = st("notch", "auto");
            c.bot_name = st("bot_name", "Shell Bot").trim().chars().take(24).collect();
            if c.bot_name.is_empty() {
                c.bot_name = "Shell Bot".into();
            }
            c.user_name = st("user_name", "").trim().chars().take(24).collect();
            c.stand_every = n("stand_every", 60).min(240) as u32;
            c.birthday = valid_birthday(&st("birthday", ""));
            c.adventures = b("adventures", true);
            c.climbs = b("climbs", true);
            language = st("language", "auto");
            if let Some(ev) = v.get("events").and_then(|e| e.as_object()) {
                for (k, x) in ev {
                    if let Some(on) = x.as_bool() {
                        c.events.insert(k.clone(), on);
                    }
                }
            }
        }
        i18n::set(&language);
        c
    }
    fn on(&self, ev: &str) -> bool {
        *self.events.get(ev).unwrap_or(&true)
    }
    fn shows_robot(&self) -> bool {
        self.robot && (self.idle == "robot" || self.idle == "clock_robot")
    }
    fn shows_clock(&self) -> bool {
        self.idle == "clock" || (self.idle == "clock_robot" && self.robot)
    }
}

// ------------------------------------------------------------------ spring
struct Spring {
    v: f64,
    t: f64,
    vel: f64,
}

impl Spring {
    fn new(v: f64) -> Spring {
        Spring { v, t: v, vel: 0.0 }
    }
    /// One 1/60 s step. A little overshoot (~4 %), settles in ~0.3 s.
    fn step(&mut self) -> bool {
        self.vel = self.vel * 0.45 + (self.t - self.v) * 0.214;
        self.v = (self.v + self.vel).max(0.0);
        if (self.t - self.v).abs() < 0.4 && self.vel.abs() < 0.4 {
            self.v = self.t;
            self.vel = 0.0;
            return false;
        }
        true
    }
}

// ------------------------------------------------------------------ threads & caches
thread_local! {
    static APP: RefCell<Option<(S, gtk::Window)>> = const { RefCell::new(None) };
    static ICONS: RefCell<HashMap<(String, i32), Option<Pixbuf>>> = RefCell::new(HashMap::new());
    static FONTS: RefCell<HashMap<String, pango::FontDescription>> = RefCell::new(HashMap::new());
    /// Area of the pill + circle: the only part of the window that ever has pixels.
    static PILL: std::cell::Cell<Rect> = const { std::cell::Cell::new((0.0, 0.0, 0.0, 0.0)) };
    /// Where waveforms were drawn, so they can be repainted on their own.
    static WAVES: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
    /// Where timer digits / rings were drawn.
    static TIMERS: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
}

/// The island's state, for code that runs on the main thread but cannot hold
/// it (D-Bus handlers).
pub(crate) fn with_app<R>(f: impl FnOnce(&S, &gtk::Window) -> R) -> Option<R> {
    let app = APP.with(|a| a.borrow().clone());
    app.map(|(st, win)| f(&st, &win))
}

pub(crate) fn mark_live(r: Rect) {
    TIMERS.with(|v| {
        let mut v = v.borrow_mut();
        if !v.contains(&r) {
            v.push(r);
        }
    });
}

/// Smallest rectangle holding both, plus a margin for the hairline edge.
fn union(a: Rect, b: Rect) -> Rect {
    let rs: Vec<Rect> = [a, b].into_iter().filter(|r| r.2 > 0.0 && r.3 > 0.0).collect();
    if rs.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let x0 = rs.iter().map(|r| r.0).fold(f64::MAX, f64::min) - 3.0;
    let y0 = rs.iter().map(|r| r.1).fold(f64::MAX, f64::min) - 3.0;
    let x1 = rs.iter().map(|r| r.0 + r.2).fold(f64::MIN, f64::max) + 3.0;
    let y1 = rs.iter().map(|r| r.1 + r.3).fold(f64::MIN, f64::max) + 3.0;
    (x0, y0, x1 - x0, y1 - y0)
}

fn damage(win: &gtk::Window, r: Rect) {
    if r.2 > 0.0 && r.3 > 0.0 {
        win.queue_draw_area(r.0.floor() as i32, r.1.floor() as i32, r.2.ceil() as i32 + 1, r.3.ceil() as i32 + 1);
    }
}

/// Repaint the pill only, not the whole (mostly empty) window: VNC then sends
/// a small rectangle to the tablet instead of 720 x 440 pixels.
pub(crate) fn redraw(win: &gtk::Window) {
    damage(win, PILL.with(|p| p.get()));
}

/// Worker threads hand their results to the GTK main loop through this.
pub(crate) fn on_main<F: FnOnce(&S, &gtk::Window) + Send + 'static>(f: F) {
    glib::idle_add_once(move || {
        let app = APP.with(|a| a.borrow().clone());
        if let Some((st, win)) = app {
            f(&st, &win);
        }
    });
}

/// A decoded picture that can cross threads (a Pixbuf cannot).
pub(crate) struct RawImage {
    bytes: glib::Bytes,
    w: i32,
    h: i32,
    stride: i32,
    alpha: bool,
}

impl RawImage {
    /// Decode a file at a size, off the main thread.
    pub fn load(path: &str, w: i32, h: i32) -> Option<RawImage> {
        let pb = Pixbuf::from_file_at_scale(path, w, h, true).ok()?;
        Some(RawImage { bytes: pb.read_pixel_bytes(), w: pb.width(), h: pb.height(), stride: pb.rowstride(), alpha: pb.has_alpha() })
    }

    pub fn pixbuf(&self) -> Pixbuf {
        Pixbuf::from_bytes(&self.bytes, gtk::gdk_pixbuf::Colorspace::Rgb, self.alpha, 8, self.w, self.h, self.stride)
    }
}

// ------------------------------------------------------------------ media (MPRIS)
#[derive(Default)]
struct Media {
    player: Option<String>,
    status: String,
    title: String,
    artist: String,
    art_url: String,
    app: String,
    length: i64,
    track: String,
    pos: i64,
    pos_at: Option<Instant>,
}

fn variant_i64(v: &Variant) -> Option<i64> {
    v.get::<i64>().or_else(|| v.get::<u64>().map(|u| u as i64)).or_else(|| v.get::<i32>().map(|u| u as i64))
}

impl Media {
    fn call(bus: &gio::DBusConnection, name: &str, iface: &str, method: &str, args: Option<&Variant>, rtype: Option<&str>) -> Option<Variant> {
        let ty = rtype.and_then(|t| VariantTy::new(t).ok());
        bus.call_sync(Some(name), MPRIS_PATH, iface, method, args, ty, gio::DBusCallFlags::NONE, 400, gio::Cancellable::NONE)
            .ok()
    }

    /// Re-read every player; returns true if what we show changed.
    fn refresh(&mut self, bus: &gio::DBusConnection) -> bool {
        let names: Vec<String> = bus
            .call_sync(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
                "ListNames",
                None,
                VariantTy::new("(as)").ok(),
                gio::DBusCallFlags::NONE,
                400,
                gio::Cancellable::NONE,
            )
            .ok()
            .and_then(|v| v.child_value(0).get::<Vec<String>>())
            .unwrap_or_default();
        let mut best: Option<(i32, String, VariantDict)> = None;
        for n in names.iter().filter(|n| n.starts_with("org.mpris.MediaPlayer2.")) {
            let Some(all) = Self::call(bus, n, "org.freedesktop.DBus.Properties", "GetAll", Some(&(PLAYER,).to_variant()), Some("(a{sv})")) else {
                continue;
            };
            let d = VariantDict::new(Some(&all.child_value(0)));
            let st = d.lookup_value("PlaybackStatus", None).and_then(|v| v.str().map(String::from)).unwrap_or_default();
            let rank = match st.as_str() {
                "Playing" => 2,
                "Paused" => 1,
                _ => 0,
            };
            if rank > 0 && best.as_ref().map_or(true, |b| rank > b.0) {
                best = Some((rank, n.clone(), d));
            }
        }
        let old = (self.player.clone(), self.status.clone(), self.title.clone(), self.artist.clone(), self.art_url.clone());
        match best {
            Some((_, name, d)) => {
                self.status = d.lookup_value("PlaybackStatus", None).and_then(|v| v.str().map(String::from)).unwrap_or_default();
                let md = d.lookup_value("Metadata", None).map(|m| VariantDict::new(Some(&m))).unwrap_or_else(|| VariantDict::new(None));
                let s = |k: &str| md.lookup_value(k, None).and_then(|v| v.str().map(String::from)).unwrap_or_default();
                self.title = s("xesam:title");
                if self.title.is_empty() {
                    self.title = "Unknown".into();
                }
                self.artist = md
                    .lookup_value("xesam:artist", None)
                    .and_then(|v| v.get::<Vec<String>>().map(|a| a.join(", ")).or_else(|| v.str().map(String::from)))
                    .unwrap_or_default();
                self.art_url = s("mpris:artUrl");
                self.length = md.lookup_value("mpris:length", None).and_then(|v| variant_i64(&v)).unwrap_or(0);
                self.track = s("mpris:trackid");
                if let Some(p) = d.lookup_value("Position", None).and_then(|v| variant_i64(&v)) {
                    self.pos = p;
                    self.pos_at = Some(Instant::now());
                }
                let de = Self::call(bus, &name, "org.freedesktop.DBus.Properties", "Get",
                                    Some(&("org.mpris.MediaPlayer2", "DesktopEntry").to_variant()), Some("(v)"))
                    .and_then(|v| v.child_value(0).as_variant())
                    .and_then(|v| v.str().map(String::from))
                    .unwrap_or_default();
                self.app = if de.is_empty() { name.split('.').nth(3).unwrap_or("").to_string() } else { de };
                self.player = Some(name);
            }
            None => {
                self.player = None;
                self.status = "Stopped".into();
                self.title.clear();
                self.artist.clear();
                self.art_url.clear();
                self.length = 0;
            }
        }
        old != (self.player.clone(), self.status.clone(), self.title.clone(), self.artist.clone(), self.art_url.clone())
    }

    fn position(&self) -> i64 {
        let mut p = self.pos;
        if self.status == "Playing" {
            if let Some(at) = self.pos_at {
                p += at.elapsed().as_micros() as i64;
            }
        }
        if self.length > 0 { p.min(self.length) } else { p }
    }
}

// ------------------------------------------------------------------ events
#[derive(Clone)]
struct Event {
    kind: Mode, // Banner, Shot or Volume
    icon: String,
    title: String,
    sub: String,
    ok: bool,
    thumb: Option<Pixbuf>,
    path: String,
    paths: Vec<String>, // files that can be dragged out of the banner
    pct: i32,
    muted: bool,
    note: u32,    // notification id (Mode::Notify)
    sub2: String, // notification: the app's name
    robot: Option<robot::Act>, // the robot shows this instead of the icon
    action: String,            // what a click does (water: log a glass)
}

impl Event {
    fn banner(icon: &str, title: &str, sub: &str) -> Event {
        Event { kind: Mode::Banner, icon: icon.into(), title: title.into(), sub: sub.into(), ok: false, thumb: None, path: String::new(), paths: Vec::new(), pct: 0, muted: false, note: 0, sub2: String::new(), robot: None, action: String::new() }
    }
}

// ------------------------------------------------------------------ state
struct State {
    cfg: Cfg,
    sw: Spring,
    sh: Spring,
    sc: Spring,
    top: Spring, // the pill's top: floating, or a notch at the screen's edge
    event: Option<Event>,
    event_id: u64,
    promoted: bool,
    expanded: bool,
    hover: bool,
    ticking: bool,
    frame_at: Option<i64>,
    wave_on: bool,
    live_text: String, // last timer text drawn: repaint only when it changes
    inbox: notify::Inbox,
    notify_owner: Option<gio::OwnerId>,
    clock: timer::Clock,
    hits: Vec<(String, Rect)>,
    main_rect: Rect,
    circle_rect: Rect,
    media: Media,
    bus: Option<gio::DBusConnection>,
    art: HashMap<i32, (String, Option<Pixbuf>)>,
    wifi: String,
    display: HashMap<String, String>,
    media_tx: Option<mpsc::Sender<MediaReq>>,
    monitors: Vec<gio::FileMonitor>,
    dash: dashboard::Dash,
    dropping: bool,              // a drag hovers the island: show the drop zone
    drop_seen: Option<Instant>,  // last drag-motion
    press: Option<(f64, f64)>,   // where button 1 went down
    dragging: bool,              // we are the source of a drag
    drag_paths: Vec<String>,
    drag_icon: Option<Pixbuf>,
    quiet_clip_until: Option<Instant>, // our own clipboard change: no banner
    robot: robot::Robot,
    care: care::Care,
    focus_held: u32, // notifications kept back during a focus session
}

type S = Rc<RefCell<State>>;

impl State {
    /// The size of a mode; the idle pill grows to hold the time and the robot.
    fn size(&self, m: Mode) -> (f64, f64) {
        match m {
            Mode::Idle if self.robot.caption.is_some() && self.cfg.robot => (190.0, 28.0),
            Mode::Idle if self.cfg.idle == "clock_robot" && self.cfg.robot => (132.0, 28.0),
            Mode::Timer if self.clock.focus => (220.0, 28.0),
            Mode::Banner if self.event.as_ref().map_or(false, |e| e.robot.is_some()) => (340.0, 40.0),
            _ => size_of(m),
        }
    }
    fn media_on(&self) -> bool {
        self.media.player.is_some() && self.cfg.on("media")
    }
    fn base_mode(&self) -> Mode {
        // a video, a game or an app fills the screen: out of the way (an event
        // still shows, as macOS shows notifications over full-screen apps)
        if cover::fullscreen() && self.cfg.notch != "never" {
            return Mode::Hidden;
        }
        if self.media_on() {
            if self.expanded || (self.hover && self.cfg.expand_on_hover) { Mode::Media } else { Mode::Compact }
        } else if self.timer_on() {
            Mode::Timer
        } else if self.cfg.hide_when_idle {
            Mode::Hidden
        } else {
            Mode::Idle
        }
    }
    /// (main mode, show the small circle?)
    fn modes(&self) -> (Mode, bool) {
        if self.dash.open {
            return (Mode::Dash, false);
        }
        if self.dropping {
            return (Mode::Drop, false);
        }
        match &self.event {
            Some(e) if self.media_on() && !self.promoted && e.kind != Mode::Volume => (self.base_mode(), true),
            Some(e) => (e.kind, self.timer_on()),
            None => (self.base_mode(), self.timer_on() && self.media_on() && self.base_mode() != Mode::Hidden),
        }
    }
    /// Hang from the screen's top edge (a window is under the island).
    fn notch(&self) -> bool {
        match self.cfg.notch.as_str() {
            "always" => true,
            "never" => false,
            _ => cover::covered(),
        }
    }
    fn timer_on(&self) -> bool {
        self.clock.live() && self.cfg.on("timer")
    }
    /// The circle shows the timer (else the waiting event).
    fn circle_is_timer(&self) -> bool {
        let main = self.modes().0;
        self.timer_on() && self.event.as_ref().map_or(true, |e| e.kind == main)
    }
    /// Something on screen shows a playing waveform.
    fn wave_wanted(&self) -> bool {
        self.wave_playing() || self.timer_text().is_some()
    }
    /// A playing waveform is on screen.
    fn wave_playing(&self) -> bool {
        let m = self.modes().0;
        self.media_on()
            && self.media.status == "Playing"
            && (matches!(m, Mode::Compact | Mode::Media) || (m == Mode::Dash && (self.dash.tab == 0 || self.dash.tab == dashboard::TAB_MUSIC)))
    }
    /// The dashboard shows a running stopwatch with tenths.
    fn tenths_shown(&self) -> bool {
        self.clock.running() && self.clock.stopwatch && self.dash.open && self.dash.tab == dashboard::TAB_TIMER
    }
    /// Milliseconds until the shown seconds change.
    fn timer_next_ms(&self) -> u64 {
        let f = if self.clock.stopwatch { 1.0 - self.clock.elapsed().fract() } else { self.clock.remaining().fract() };
        let f = if f <= 0.0 { 1.0 } else { f };
        ((f * 1000.0) as u64 + 15).clamp(20, 1000)
    }
    /// The running timer text on screen now, if any.
    fn timer_text(&self) -> Option<String> {
        if !self.clock.running() {
            return None;
        }
        let (m, circle) = self.modes();
        if m == Mode::Dash && self.dash.tab == dashboard::TAB_TIMER {
            Some(self.clock.long())
        } else if m == Mode::Timer || (circle && self.circle_is_timer()) {
            Some(self.clock.short())
        } else {
            None
        }
    }

    fn layout_rects(&mut self) {
        let (w, h, c) = (self.sw.v, self.sh.v, self.sc.v);
        let gap = GAP * (c / CIRCLE).min(1.0);
        let left = (WIN_W as f64 - (w + gap + c)) / 2.0;
        let top = self.top.v;
        self.main_rect = (left, top, w, h);
        self.circle_rect = (left + w + gap, top, c, c);
        let pill = union(self.main_rect, self.circle_rect);
        PILL.with(|p| p.set(pill));
    }
}

fn inside(r: Rect, x: f64, y: f64) -> bool {
    r.2 > 0.0 && x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
}

// ------------------------------------------------------------------ animation
fn set_target(st: &S, win: &gtk::Window) {
    {
        let mut s = st.borrow_mut();
        let (m, circle) = s.modes();
        let (w, h) = s.size(m);
        s.sw.t = w;
        s.sh.t = h;
        s.sc.t = if circle { CIRCLE } else { 0.0 };
        s.top.t = if s.notch() { NOTCH_TOP } else { TOP };
    }
    start_tick(st, win);
    robot::kick(st, win);
}

fn start_tick(st: &S, win: &gtk::Window) {
    if st.borrow().ticking {
        return;
    }
    {
        let mut s = st.borrow_mut();
        s.ticking = true;
        s.frame_at = None;
    }
    let st2 = st.clone();
    // the frame clock paces the animation with the screen's redraws
    win.add_tick_callback(move |w, clock| tick(&st2, w, clock.frame_time()));
}

const STEP_US: i64 = 16_667; // the spring moves in 1/60 s steps

fn tick(st: &S, win: &gtk::Window, now_us: i64) -> ControlFlow {
    count(1);
    let (moving, wave, dmg) = {
        let mut s = st.borrow_mut();
        let before = union(s.main_rect, s.circle_rect);
        // as many 1/60 s steps as time has passed (at least one, at most 6)
        let steps = match s.frame_at {
            None => 1,
            Some(t) => (((now_us - t) as f64 / STEP_US as f64).round() as i64).clamp(1, 6),
        };
        s.frame_at = Some(now_us);
        let mut moving = false;
        for _ in 0..steps {
            moving = s.sw.step() | s.sh.step() | s.sc.step() | s.top.step();
            if !moving {
                break;
            }
        }
        s.layout_rects();
        let u = union(before, union(s.main_rect, s.circle_rect));
        // the notch's flares reach 7 px past the sides
        (moving, s.wave_wanted(), (u.0 - 8.0, u.1, u.2 + 16.0, u.3))
    };
    update_shape(st, win);
    dashboard::sync_widgets(st);
    damage(win, dmg);
    if moving {
        return ControlFlow::Continue;
    }
    st.borrow_mut().ticking = false;
    if wave {
        start_wave(st, win);
    }
    ControlFlow::Break
}

/// 3: the waveform (and the progress bar) run on their own 20 fps timer and
/// repaint only their own few pixels.
pub(crate) fn start_wave(st: &S, win: &gtk::Window) {
    if st.borrow().wave_on {
        return;
    }
    st.borrow_mut().wave_on = true;
    live_step(st.clone(), win.clone(), 0);
}

/// One beat of the live loop. A waveform needs 20 fps; timer digits only
/// change once a second, so then it sleeps until the next change.
fn live_step(st: S, win: gtk::Window, n: u32) {
    count(3);
    let (go, busy, progress, digits, delay) = {
        let mut s = st.borrow_mut();
        let t = s.timer_text();
        let changed = t.as_ref().map_or(false, |t| *t != s.live_text);
        if let Some(t) = t {
            s.live_text = t;
        }
        let delay = if s.wave_playing() || s.tenths_shown() { 50 } else { s.timer_next_ms() };
        (s.wave_wanted(), s.ticking, s.modes().0 == Mode::Media && n % 10 == 0, changed, delay)
    };
    if !go {
        st.borrow_mut().wave_on = false;
        return;
    }
    if !busy {
        if progress {
            redraw(&win); // the progress bar and times, twice a second
        } else {
            for r in WAVES.with(|v| v.borrow().clone()) {
                damage(&win, r);
            }
            if digits {
                for r in TIMERS.with(|v| v.borrow().clone()) {
                    damage(&win, r);
                }
            }
        }
    }
    glib::timeout_add_local_once(Duration::from_millis(delay), move || live_step(st, win, n + 1));
}

fn update_shape(st: &S, win: &gtk::Window) {
    let Some(gw) = win.window() else { return };
    let s = st.borrow();
    let reg = cairo::Region::create();
    for (x, y, w, h) in [s.main_rect, s.circle_rect] {
        if w >= 1.0 && h >= 1.0 {
            let _ = reg.union_rectangle(&cairo::RectangleInt::new(x as i32, y as i32, w as i32 + 1, h as i32 + 1));
        }
    }
    if reg.is_empty() {
        let _ = reg.union_rectangle(&cairo::RectangleInt::new(0, 0, 1, 1));
    }
    gw.input_shape_combine_region(&reg, 0, 0);
}

fn show_event(st: &S, win: &gtk::Window, ev: Event, secs: f64) {
    // the robot reacts in the pill first (startled, happy), then the banner
    let react = robot::reaction_for(&st.borrow(), ev.kind, &ev.title);
    if let Some(act) = react {
        robot::play(st, win, act);
        let (st2, w2) = (st.clone(), win.clone());
        glib::timeout_add_local_once(Duration::from_millis(450), move || show_event_now(&st2, &w2, ev, secs));
        return;
    }
    show_event_now(st, win, ev, secs);
}

fn show_event_now(st: &S, win: &gtk::Window, ev: Event, secs: f64) {
    if let Some(a) = ev.robot {
        st.borrow_mut().robot.play_for(a, secs);
    }
    // the walking robot says it too (not the volume: it changes in steps)
    if ev.kind != Mode::Volume && st.borrow().cfg.robot_talks {
        let line = match ev.kind {
            Mode::Notify if !ev.sub.is_empty() => {
                let title = i18n::t(&ev.title);
                let sep = if title.ends_with(['!', '?', '.', ':', '！', '？', '。', '：']) { " " } else if i18n::zh() { "：" } else { ": " };
                format!("{}{}{}", title, sep, ev.sub)
            }
            _ => i18n::t(&ev.title).to_string(),
        };
        robot::say(&line, secs);
    }
    let eid = {
        let mut s = st.borrow_mut();
        s.event_id += 1;
        s.event = Some(ev);
        s.promoted = false;
        s.event_id
    };
    set_target(st, win);
    let (st2, w2) = (st.clone(), win.clone());
    glib::timeout_add_local_once(Duration::from_millis((secs * 1000.0) as u64), move || {
        let mine = st2.borrow().event_id == eid;
        if mine {
            let mut s = st2.borrow_mut();
            if let Some(a) = s.event.as_ref().and_then(|e| e.robot) {
                s.robot.stop(a);
            }
            s.event = None;
            s.promoted = false;
        }
        if mine {
            set_target(&st2, &w2);
        }
    });
}

enum MediaReq {
    Refresh,
    Call(String, String),        // player, method
    Seek(String, String, i64),   // player, track id, position
}

/// D-Bus calls to players can take a while (a busy browser), so they run in
/// this thread; requests that pile up are answered with a single refresh.
fn media_worker() -> mpsc::Sender<MediaReq> {
    let (tx, rx) = mpsc::channel::<MediaReq>();
    std::thread::spawn(move || {
        let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else { return };
        while let Ok(first) = rx.recv() {
            std::thread::sleep(Duration::from_millis(40));
            let mut called = false;
            for req in std::iter::once(first).chain(rx.try_iter()) {
                match req {
                    MediaReq::Refresh => {}
                    MediaReq::Call(p, m) => {
                        Media::call(&bus, &p, PLAYER, &m, None, None);
                        called = true;
                    }
                    MediaReq::Seek(p, track, pos) => {
                        if let Ok(path) = glib::variant::ObjectPath::try_from(track) {
                            Media::call(&bus, &p, PLAYER, "SetPosition", Some(&(path, pos).to_variant()), None);
                        }
                    }
                }
            }
            if called {
                // give the player a moment to switch track or state
                std::thread::sleep(Duration::from_millis(200));
                rx.try_iter().for_each(drop);
            }
            let mut m = Media::default();
            m.refresh(&bus);
            on_main(move |st, win| apply_media(st, win, m));
        }
    });
    tx
}

fn apply_media(st: &S, win: &gtk::Window, m: Media) {
    let key = |m: &Media| (m.player.clone(), m.status.clone(), m.title.clone(), m.artist.clone(), m.art_url.clone());
    let (changed, has) = {
        let mut s = st.borrow_mut();
        let changed = key(&s.media) != key(&m);
        s.media = m;
        if s.media.player.is_none() {
            s.expanded = false;
        }
        (changed, s.media.player.is_some())
    };
    if changed {
        set_target(st, win);
    } else if has {
        redraw(&win);
    }
}

fn media_refresh(st: &S, _win: &gtk::Window) {
    if let Some(tx) = &st.borrow().media_tx {
        let _ = tx.send(MediaReq::Refresh);
    }
}

// ------------------------------------------------------------------ watchers
fn read_display() -> HashMap<String, String> {
    read_trim(&display_conf())
        .lines()
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
        .collect()
}

fn read_volume() -> Option<(i32, bool)> {
    let out = |a: &[&str]| Command::new("pactl").args(a).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string());
    let v = out(&["get-sink-volume", "@DEFAULT_SINK@"])?;
    let m = out(&["get-sink-mute", "@DEFAULT_SINK@"])?;
    let pct = v.split('/').nth(1)?.trim().trim_end_matches('%').parse().ok()?;
    Some((pct, m.contains("yes")))
}

fn watch_file(st: &S, path: &str, dir: bool, f: impl Fn(&gio::File, gio::FileMonitorEvent) + 'static) {
    let file = gio::File::for_path(path);
    let mon = if dir {
        file.monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
    } else {
        file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
    };
    if let Ok(m) = mon {
        m.connect_changed(move |_m, file, _other, ev| f(file, ev));
        st.borrow_mut().monitors.push(m);
    }
}

/// Switching tabs: the Timer tab needs the live digits running.
pub(crate) fn timer_changed_or_redraw(st: &S, win: &gtk::Window, timer_tab: bool) {
    if timer_tab {
        start_wave(st, win);
    }
    redraw(win);
}

/// A running focus session is kept in a small file, so that a restart (an
/// update, or Shell Bot on its own handing over to the island) carries on
/// with it: "end set" in seconds (end as Unix time).
fn focus_file() -> String {
    format!("{}/shellbot-focus", run_dir())
}

fn unix_now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn save_focus(st: &S) {
    let s = st.borrow();
    if s.clock.focus && s.clock.running() {
        let _ = std::fs::write(focus_file(), format!("{} {}", unix_now() + s.clock.remaining(), s.clock.set));
    } else {
        let _ = std::fs::remove_file(focus_file());
    }
}

/// After a restart: carry on with a focus session that is still running.
fn restore_focus(st: &S, win: &gtk::Window) {
    let text = read_trim(&focus_file());
    let mut it = text.split_whitespace().map(|v| v.parse::<f64>().unwrap_or(0.0));
    let (end, set) = (it.next().unwrap_or(0.0), it.next().unwrap_or(0.0));
    let left = end - unix_now();
    if left < 5.0 || set < left {
        let _ = std::fs::remove_file(focus_file());
        return;
    }
    {
        let mut s = st.borrow_mut();
        s.clock.stopwatch = false;
        s.clock.focus = true;
        s.clock.resume(set as u64, set - left);
    }
    timer_changed(st, win);
}

/// Start a focus session (Shell Bot goes exploring, notifications wait), or
/// end the one that runs. The dashboard's Focus button and Shell Bot's menu.
pub(crate) fn toggle_focus(st: &S, win: &gtk::Window) {
    {
        let mut s = st.borrow_mut();
        if s.clock.focus && s.clock.running() {
            s.clock.reset();
            s.clock.focus = false;
        } else {
            s.clock.reset();
            s.clock.stopwatch = false;
            s.clock.focus = true;
            s.clock.set = s.cfg.focus_minutes as u64 * 60;
            s.clock.start();
        }
    }
    timer_changed(st, win);
}

/// Called after every timer change: plan the alarm, keep the digits moving.
pub(crate) fn timer_changed(st: &S, win: &gtk::Window) {
    let plan = {
        let s = st.borrow();
        s.clock.until_done().map(|d| (d, s.clock.gen))
    };
    if let Some((d, gen)) = plan {
        let (st2, w2) = (st.clone(), win.clone());
        glib::timeout_add_local_once(d + Duration::from_millis(30), move || {
            let ring = {
                let s = st2.borrow();
                s.clock.gen == gen && s.clock.running() && s.clock.remaining() <= 0.05
            };
            if ring {
                timer_done(&st2, &w2);
            }
        });
    }
    // Shell Bot goes exploring while you focus, and comes back when it ends
    let (focus_on, idle) = {
        let s = st.borrow();
        (s.clock.focus && s.clock.running(), !s.clock.live())
    };
    save_focus(st);
    if focus_on {
        robot::trip_leave(st);
    } else if idle {
        robot::trip_home(st, false);
    }
    set_target(st, win);
    start_wave(st, win);
    redraw(win);
}

fn timer_done(st: &S, win: &gtk::Window) {
    let (focus, held) = {
        let mut s = st.borrow_mut();
        let f = s.clock.focus;
        s.clock.reset();
        (f, std::mem::take(&mut s.focus_held))
    };
    if focus {
        return focus_done(st, win, held);
    }
    let sound = "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";
    if let Ok(mut c) = Command::new("paplay").arg(sound).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
    let mut e = Event::banner("alarm-symbolic", "Timer", i18n::t("Time's up"));
    e.ok = true;
    show_event(st, win, e, 8.0);
}

/// The end of a focus session: the robot is proud, and says what waited.
fn focus_done(st: &S, win: &gtk::Window, held: u32) {
    let _ = std::fs::remove_file(focus_file());
    buddy::count("focus", 1);
    robot::trip_home(st, true);
    let sound = "/usr/share/sounds/freedesktop/stereo/complete.oga";
    if let Ok(mut c) = Command::new("paplay").arg(sound).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
    let sub = match held {
        0 => i18n::t("Well done!").to_string(),
        1 => i18n::t("1 notification is waiting").to_string(),
        n => i18n::f("{n} notifications are waiting", &[("n", &n.to_string())]),
    };
    let mut e = Event::banner("", "Focus done", &sub);
    e.robot = Some(robot::Act::Proud);
    e.ok = true;
    if held > 0 {
        e.action = "alerts".into();
    }
    show_event(st, win, e, 8.0);
}

fn volume_changed(st: &S, win: &gtk::Window, pct: i32, muted: bool) {
    if !st.borrow().cfg.on("volume") {
        return;
    }
    let mut e = Event::banner("audio-volume-high-symbolic", "Volume", "");
    e.kind = Mode::Volume;
    e.pct = pct;
    e.muted = muted;
    show_event(st, win, e, 1.6);
}

fn setup_watchers(st: &S, win: &gtk::Window) {
    APP.with(|a| *a.borrow_mut() = Some((st.clone(), win.clone())));
    // `dynamic-island --toggle` (the keyboard shortcut) sends SIGUSR1
    let (st2, w2) = (st.clone(), win.clone());
    glib::unix_signal_add_local(libc::SIGUSR1, move || {
        dashboard::toggle(&st2, &w2);
        ControlFlow::Continue
    });
    // `dynamic-island --robot NAME` sends SIGUSR2
    let (st2, w2) = (st.clone(), win.clone());
    glib::unix_signal_add_local(libc::SIGUSR2, move || {
        let name = read_trim(&robot_request());
        let _ = std::fs::remove_file(robot_request());
        if !robot::show_named(&st2, &w2, &name) {
            debug(&format!("unknown robot gesture {name:?}"));
        }
        ControlFlow::Continue
    });
    // the desktop's own events: not for Shell Bot on its own (it visits other desktops)
    if !buddy_mode() {
        system_watchers(st, win);
    }

    // settings: reload live
    let (st2, w2) = (st.clone(), win.clone());
    watch_file(st, &conf_path(), false, move |_, _| {
        let (st3, w3) = (st2.clone(), w2.clone());
        glib::timeout_add_local_once(Duration::from_millis(120), move || {
            st3.borrow_mut().cfg = Cfg::load();
            set_target(&st3, &w3);
            robot::dock_place(&st3);
            redraw(&w3);
        });
    });

    // media players
    if let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
        for (iface, sig, path) in [
            ("org.freedesktop.DBus.Properties", "PropertiesChanged", Some(MPRIS_PATH)),
            (PLAYER, "Seeked", Some(MPRIS_PATH)),
            ("org.freedesktop.DBus", "NameOwnerChanged", Some("/org/freedesktop/DBus")),
        ] {
            let (st2, w2) = (st.clone(), win.clone());
            #[allow(deprecated)]
            bus.signal_subscribe(None, Some(iface), Some(sig), path, None, gio::DBusSignalFlags::NONE,
                                 move |_, _, _, _, sig, params| {
                                     if sig == "NameOwnerChanged"
                                         && !(params.n_children() > 0 && params.child_value(0).str().map_or(false, |n| n.starts_with("org.mpris.MediaPlayer2.")))
                                     {
                                         return;
                                     }
                                     media_refresh(&st2, &w2)
                                 });
        }
        {
            let mut s = st.borrow_mut();
            s.bus = Some(bus.clone());
            s.media_tx = Some(media_worker());
        }
        if !buddy_mode() {
            let owner = notify::serve(&bus);
            st.borrow_mut().notify_owner = owner;
            notify::watch_focus(&bus);
        }
        let (st2, w2) = (st.clone(), win.clone());
        glib::timeout_add_seconds_local(3, move || {
            media_refresh(&st2, &w2);
            ControlFlow::Continue
        });
        media_refresh(st, win);
    }
}

/// Clipboard, screenshots, Wi-Fi, display and volume: banners in the island.
fn system_watchers(st: &S, win: &gtk::Window) {
    // clipboard
    let started = Instant::now();
    let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
    let (st2, w2) = (st.clone(), win.clone());
    // gtk-rs 0.18 has no typed binding for "owner-change"; connect by name
    cb.connect_local("owner-change", false, move |values| {
        let cb = values.first().and_then(|v| v.get::<gtk::Clipboard>().ok())?;
        if started.elapsed() < Duration::from_secs(2) {
            return None; // the clipboard owner is announced once at startup
        }
        clipboard_changed(&st2, &w2, &cb);
        None // the signal has no return value
    });

    // screenshots
    let _ = std::fs::create_dir_all(shots_dir());
    let (st2, w2) = (st.clone(), win.clone());
    watch_file(st, &shots_dir(), true, move |file, ev| {
        if ev != gio::FileMonitorEvent::ChangesDoneHint || !st2.borrow().cfg.on("screenshot") {
            return;
        }
        let Some(p) = file.path() else { return };
        if !p.to_string_lossy().to_lowercase().ends_with(".png") {
            return;
        }
        let mut e = Event::banner("camera-photo-symbolic", "Screenshot", i18n::t("Saved to Gallery"));
        e.kind = Mode::Shot;
        e.thumb = Pixbuf::from_file_at_scale(&p, 44, 28, true).ok();
        e.path = p.to_string_lossy().to_string();
        e.paths = vec![e.path.clone()];
        show_event(&st2, &w2, e, 3.0);
    });

    // wifi state (written by the menu bar's wifi-status script)
    st.borrow_mut().wifi = read_trim(&wifi_state());
    let (st2, w2) = (st.clone(), win.clone());
    watch_file(st, &wifi_state(), false, move |_, _| {
        let (st3, w3) = (st2.clone(), w2.clone());
        glib::timeout_add_local_once(Duration::from_millis(150), move || {
            let s_new = read_trim(&wifi_state());
            let show = {
                let mut s = st3.borrow_mut();
                if s_new.is_empty() || s_new == s.wifi {
                    return;
                }
                s.wifi = s_new.clone();
                s.cfg.on("wifi")
            };
            if show {
                let on = s_new == "online";
                let mut e = Event::banner(
                    if on { "network-wireless-symbolic" } else { "network-wireless-offline-symbolic" },
                    "Wi-Fi",
                    i18n::t(if on { "Connected" } else { "No internet" }),
                );
                e.ok = on;
                show_event(&st3, &w3, e, 2.4);
            }
        });
    });

    // display settings (brightness menu / Control Center)
    st.borrow_mut().display = read_display();
    let (st2, w2) = (st.clone(), win.clone());
    watch_file(st, &display_conf(), false, move |_, _| {
        let (st3, w3) = (st2.clone(), w2.clone());
        glib::timeout_add_local_once(Duration::from_millis(150), move || {
            let d = read_display();
            let (old, show) = {
                let mut s = st3.borrow_mut();
                (std::mem::replace(&mut s.display, d.clone()), s.cfg.on("display"))
            };
            if !show {
                return;
            }
            for (key, label, icon) in [("appearance", "Dark Mode", "weather-clear-night-symbolic"), ("nightshift", "Night Shift", "night-light-symbolic")] {
                if let Some(v) = d.get(key) {
                    if old.get(key) != Some(v) {
                        let sub = i18n::t(match v.as_str() { "dark" | "1" => "On", "light" | "0" => "Off", "auto" => "Auto", x => x });
                        show_event(&st3, &w3, Event::banner(icon, label, sub), 1.8);
                    }
                }
            }
            if let Some(b) = d.get("brightness") {
                if old.get("brightness") != Some(b) {
                    show_event(&st3, &w3, Event::banner("display-brightness-symbolic", "Display", &format!("{b}%")), 1.6);
                }
            }
        });
    });

    // volume: `pactl subscribe` wakes a second thread that reads the volume
    // (debounced, off the main loop); only real changes reach the island
    let (vtx, vrx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let mut last = read_volume();
        while vrx.recv().is_ok() {
            std::thread::sleep(Duration::from_millis(80));
            vrx.try_iter().for_each(drop);
            let v = read_volume();
            if v.is_some() && v != last {
                last = v;
                if let Some((pct, muted)) = v {
                    on_main(move |st, win| volume_changed(st, win, pct, muted));
                }
            }
        }
    });
    std::thread::spawn(move || {
        // stdbuf: pactl buffers its output when piped
        if let Ok(mut child) = Command::new("stdbuf").args(["-oL", "pactl", "subscribe"]).stdout(Stdio::piped()).spawn() {
            if let Some(out) = child.stdout.take() {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    // "on sink #N" only: not sink-input, which every playing app causes
                    if line.contains("on sink #") && vtx.send(()).is_err() {
                        break;
                    }
                }
            }
        }
    });

}

// ------------------------------------------------------------------ clipboard & files
/// Something new on the clipboard: files go to the Shelf, text shows "Copied".
fn clipboard_changed(st: &S, win: &gtk::Window, cb: &gtk::Clipboard) {
    let quiet = st.borrow().quiet_clip_until.map_or(false, |t| Instant::now() < t);
    let (st2, w2) = (st.clone(), win.clone());
    cb.request_uris(move |cb, uris| {
        let files = shelf::paths_from_uris(uris);
        if !files.is_empty() {
            return files_copied(&st2, &w2, files, quiet);
        }
        // file managers (Thunar) put copied files here
        let (st3, w3) = (st2.clone(), w2.clone());
        cb.request_contents(&gdk::Atom::intern("x-special/gnome-copied-files"), move |cb, sel| {
            let body = String::from_utf8_lossy(&sel.data()).to_string();
            let files = shelf::paths_from_uris(&body.lines().skip(1).collect::<Vec<_>>());
            if !files.is_empty() {
                return files_copied(&st3, &w3, files, quiet);
            }
            let (st4, w4) = (st3.clone(), w3.clone());
            cb.request_text(move |_, t| {
                let Some(t) = t else { return };
                if quiet || t.trim().is_empty() || !st4.borrow().cfg.on("copy") {
                    return;
                }
                let one: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
                show_event(&st4, &w4, Event::banner("edit-copy-symbolic", "Copied", &one), 1.8);
            });
        });
    });
}

fn files_copied(st: &S, win: &gtk::Window, files: Vec<String>, quiet: bool) {
    let list = shelf::add(&files);
    st.borrow_mut().dash.shelf = list;
    if !quiet && st.borrow().cfg.on("copy") {
        file_banner(st, win, &files, "Copied", 2.4);
    }
}

/// A banner for files; a single picture shows as a thumbnail. Drag it out.
fn file_banner(st: &S, win: &gtk::Window, files: &[String], title: &str, secs: f64) {
    let Some(first) = files.first() else { return };
    let sub = if files.len() == 1 { shelf::name(first) } else { i18n::f("{n} files", &[("n", &files.len().to_string())]) };
    let mut e = Event::banner("edit-copy-symbolic", title, &sub);
    e.paths = files.to_vec();
    e.path = first.clone();
    if files.len() == 1 && shelf::is_image(first) {
        e.kind = Mode::Shot;
        e.thumb = Pixbuf::from_file_at_scale(first, 44, 28, true).ok();
    }
    show_event(st, win, e, secs);
}

/// Files dropped on the island: onto the Shelf and the clipboard.
fn dropped(st: &S, win: &gtk::Window, data: &gtk::SelectionData) {
    st.borrow_mut().dropping = false;
    let files = shelf::paths_from_uris(&data.uris());
    st.borrow_mut().quiet_clip_until = Some(Instant::now() + Duration::from_millis(1500));
    if !files.is_empty() {
        let list = shelf::add(&files);
        st.borrow_mut().dash.shelf = list;
        shelf::copy_files(&files);
        file_banner(st, win, &files, "Added to Shelf", 2.6);
    } else if let Some(t) = data.text().filter(|t| !t.trim().is_empty()) {
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&t);
        let one: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
        show_event(st, win, Event::banner("edit-copy-symbolic", "Copied", &one), 1.8);
    } else {
        set_target(st, win);
    }
}

/// What can be dragged out from (x, y): Shelf tiles, or a file banner.
fn drag_item(s: &State, x: f64, y: f64) -> Option<(Vec<String>, Option<Pixbuf>)> {
    let big = |p: &str| if shelf::is_image(p) { Pixbuf::from_file_at_scale(p, 96, 96, true).ok() } else { None };
    if s.dash.open {
        if s.dash.tab != dashboard::TAB_CLIPBOARD {
            return None;
        }
        let name = s.hits.iter().find(|(_, r)| inside(*r, x, y)).map(|(n, _)| n.clone())?;
        let i: usize = name.strip_prefix("shelf:")?.parse().ok()?;
        let p = s.dash.shelf.get(i)?.clone();
        let icon = big(&p).or_else(|| s.dash.thumbs.get(&format!("{p}@48")).cloned().flatten());
        return Some((vec![p], icon));
    }
    let e = s.event.as_ref()?;
    if e.paths.is_empty() {
        return None;
    }
    if (s.modes().0 == e.kind && inside(s.main_rect, x, y)) || inside(s.circle_rect, x, y) {
        return Some((e.paths.clone(), big(&e.paths[0]).or_else(|| e.thumb.clone())));
    }
    None
}

fn draw_drop(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    let _ = cr.save();
    cr.set_dash(&[5.0, 4.0], 0.0);
    rounded(cr, x + 6.0, y + 6.0, w - 12.0, h - 12.0, (h - 12.0) / 2.0);
    cr.set_line_width(1.5);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.35 * a);
    let _ = cr.stroke();
    let _ = cr.restore();
    draw_icon(cr, "folder-download-symbolic", x + 24.0, y + (h - 20.0) / 2.0, a, 20);
    text(cr, "Drop to add to Shelf", x + 56.0, y + h / 2.0 - 17.0, w - 76.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
    text(cr, "and copy to the clipboard", x + 56.0, y + h / 2.0 + 1.0, w - 76.0, "Inter 9", GRAY, a, pango::Alignment::Left);
}

// ------------------------------------------------------------------ mouse
fn media_command(st: &S, _win: &gtk::Window, method: &str) {
    let s = st.borrow();
    if let (Some(tx), Some(p)) = (&s.media_tx, &s.media.player) {
        let _ = tx.send(MediaReq::Call(p.clone(), method.to_string()));
    }
}

/// Jump to a position (microseconds) in the current track.
fn media_seek(st: &S, win: &gtk::Window, pos: i64) {
    {
        let s = st.borrow();
        let (Some(tx), Some(p)) = (&s.media_tx, &s.media.player) else { return };
        let track = if s.media.track.is_empty() { "/org/mpris/MediaPlayer2/TrackList/NoTrack".to_string() } else { s.media.track.clone() };
        let _ = tx.send(MediaReq::Seek(p.clone(), track, pos));
    }
    {
        let mut s = st.borrow_mut();
        s.media.pos = pos;
        s.media.pos_at = Some(Instant::now());
    }
    redraw(&win);
}

fn open_shot(st: &S) {
    let path = st.borrow_mut().event.take().map(|e| e.path).unwrap_or_default();
    if !path.is_empty() {
        let _ = gio::AppInfo::launch_default_for_uri(&gio::File::for_path(&path).uri(), None::<&gio::AppLaunchContext>);
    }
}

/// Log to stderr when ISLAND_DEBUG is set.
fn debug(msg: &str) {
    if std::env::var_os("ISLAND_DEBUG").is_some() {
        eprintln!("dynamic-island: {msg}");
    }
}

fn on_click(st: &S, win: &gtk::Window, x: f64, y: f64) {
    let (in_circle, is_shot, hit, main_mode, ev_kind, media_on) = {
        let s = st.borrow();
        let hit = s.hits.iter().find(|(_, r)| inside(*r, x, y)).map(|(n, _)| n.clone());
        (inside(s.circle_rect, x, y), s.event.as_ref().map_or(false, |e| e.kind == Mode::Shot), hit, s.modes().0,
         s.event.as_ref().map(|e| e.kind), s.media_on())
    };
    debug(&format!("click ({x:.0},{y:.0}) mode {main_mode:?} hit {hit:?}"));
    if main_mode == Mode::Dash {
        if let Some(name) = hit {
            dashboard::click(st, win, &name, x);
        }
        return;
    }
    let (circle_timer, note) = {
        let s = st.borrow();
        (s.circle_is_timer(), s.event.as_ref().filter(|e| e.kind == Mode::Notify).map(|e| e.note))
    };
    let action = st.borrow().event.as_ref().filter(|e| e.kind == main_mode).map(|e| e.action.clone()).unwrap_or_default();
    if !in_circle && action == "water" {
        st.borrow_mut().event = None;
        care::glass(st, win, 1);
        return;
    }
    if !in_circle && action == "alerts" {
        st.borrow_mut().event = None;
        dashboard::open_tab(st, win, dashboard::TAB_ALERTS);
        return;
    }
    if in_circle && circle_timer {
        dashboard::open_tab(st, win, dashboard::TAB_TIMER);
        return;
    }
    if main_mode == Mode::Timer && !in_circle {
        dashboard::open_tab(st, win, dashboard::TAB_TIMER);
        return;
    }
    if main_mode == Mode::Notify && !in_circle {
        if let Some(id) = note {
            if !notify::activate(st, win, id) {
                st.borrow_mut().event = None;
                dashboard::open_tab(st, win, dashboard::TAB_ALERTS);
            }
            set_target(st, win);
            return;
        }
    }
    if in_circle {
        if is_shot { open_shot(st) } else { st.borrow_mut().promoted = true }
    } else if let Some(name) = hit {
        let m = match name.as_str() { "prev" => "Previous", "next" => "Next", _ => "PlayPause" };
        media_command(st, win, m);
        return;
    } else if ev_kind.is_some() && Some(main_mode) == ev_kind {
        if is_shot { open_shot(st) } else { st.borrow_mut().event = None }
    } else if media_on || main_mode == Mode::Idle {
        dashboard::open(st, win);
        return;
    }
    set_target(st, win);
}

// ------------------------------------------------------------------ drawing helpers
/// The pill's outline. `f` (0..1) turns it into a notch: the round top
/// corners morph into flares that curve out into the screen's top edge, as on
/// a MacBook. The bottom corners stay round.
fn pill_path(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64, f: f64) {
    if f <= 0.0 {
        rounded(cr, x, y, w, h, r);
        return;
    }
    let r = r.min(h / 2.0).min(w / 2.0);
    let f = f.min(1.0);
    let rt = r * (1.0 - f); // what is left of the round top corners
    let e = 7.0 * f; // the flares
    let side = y + rt + e; // where the sides start
    cr.new_path();
    cr.move_to(x - e + rt, y);
    cr.line_to(x + w + e - rt, y);
    // top right: convex while floating, concave (a flare) as a notch
    cr.curve_to(x + w - rt * 0.45 + e * 0.35, y, x + w, y + rt * 0.45 + e * 0.35, x + w, side);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.line_to(x, side);
    cr.curve_to(x, y + rt * 0.45 + e * 0.35, x + rt * 0.45 - e * 0.35, y, x - e + rt, y);
    cr.close_path();
}

fn rounded(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(h / 2.0).min(w / 2.0).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * PI / 2.0);
    cr.close_path();
}

/// A font from a "Inter Semi-Bold 10" string. Chinese text takes Noto Sans CJK,
/// instead of whichever CJK font fontconfig finds first (it can be a
/// monospace one); in Chinese, plain Sans uses it for everything.
fn font_desc(font: &str) -> pango::FontDescription {
    let mut fd = pango::FontDescription::from_string(font);
    match fd.family().as_deref() {
        Some("Inter") => fd.set_family("Inter,Noto Sans CJK SC"),
        Some("Sans") if i18n::zh() => fd.set_family("Noto Sans CJK SC,Sans"),
        _ => {}
    }
    fd
}

fn make_layout(cr: &cairo::Context, s: &str, font: &str) -> pango::Layout {
    let lay = pangocairo::functions::create_layout(cr);
    let key = if i18n::zh() { format!("{font}|zh") } else { font.to_string() };
    let fd = FONTS.with(|c| c.borrow_mut().entry(key).or_insert_with(|| font_desc(font)).clone());
    lay.set_font_description(Some(&fd));
    lay.set_text(s);
    lay
}

#[allow(clippy::too_many_arguments)]
fn text(cr: &cairo::Context, s: &str, x: f64, y: f64, w: f64, font: &str, rgb: (f64, f64, f64), a: f64, align: pango::Alignment) {
    let lay = make_layout(cr, s, font);
    lay.set_width((w.max(1.0) as i32) * pango::SCALE);
    lay.set_ellipsize(pango::EllipsizeMode::End);
    lay.set_alignment(align);
    cr.set_source_rgba(rgb.0, rgb.1, rgb.2, a);
    cr.move_to(x, y);
    pangocairo::functions::show_layout(cr, &lay);
}

/// White symbolic icon, rendered once per name and size (SVG rendering is slow).
fn symbolic(name: &str, size: i32) -> Option<Pixbuf> {
    ICONS.with(|c| {
        c.borrow_mut()
            .entry((name.to_string(), size))
            .or_insert_with(|| {
                let info = gtk::IconTheme::default()?.lookup_icon(name, size, gtk::IconLookupFlags::FORCE_SIZE)?;
                info.load_symbolic(&gdk::RGBA::new(1.0, 1.0, 1.0, 1.0), None, None, None).ok().map(|(p, _)| p)
            })
            .clone()
    })
}

fn app_icon(name: &str, size: i32) -> Option<Pixbuf> {
    gtk::IconTheme::default()?.load_icon(name, size, gtk::IconLookupFlags::FORCE_SIZE).ok().flatten()
}

fn draw_icon(cr: &cairo::Context, name: &str, x: f64, y: f64, a: f64, size: i32) {
    if let Some(pb) = symbolic(name, size) {
        cr.set_source_pixbuf(&pb, x, y);
        let _ = cr.paint_with_alpha(a);
    }
}

fn draw_pixbuf(cr: &cairo::Context, pb: &Option<Pixbuf>, x: f64, y: f64, size: f64, radius: f64, a: f64) {
    let Some(pb) = pb else { return };
    let _ = cr.save();
    rounded(cr, x, y, size, size, radius);
    cr.clip();
    let s = (size / pb.width() as f64).max(size / pb.height() as f64);
    cr.translate(x, y);
    cr.scale(s, s);
    cr.set_source_pixbuf(pb, 0.0, 0.0);
    let _ = cr.paint_with_alpha(a);
    let _ = cr.restore();
}

fn mmss(us: i64) -> String {
    let s = (us / 1_000_000).max(0);
    format!("{}:{:02}", s / 60, s % 60)
}

fn now_secs() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn draw_wave(cr: &cairo::Context, playing: bool, x: f64, y: f64, h: f64, a: f64) {
    let r = (x - 1.0, y - 1.0, 4.0 * 5.5 + 5.0, h + 2.0);
    WAVES.with(|v| {
        let mut v = v.borrow_mut();
        if !v.contains(&r) {
            v.push(r);
        }
    });
    let t = now_secs() % 10_000.0;
    cr.set_source_rgba(GREEN.0, GREEN.1, GREEN.2, a);
    for i in 0..5 {
        let fi = i as f64;
        let amp = if playing { 0.35 + 0.65 * (t * (3.1 + fi * 0.7) + fi * 1.3).sin().abs() } else { 0.18 };
        let bh = (h * amp).max(2.5);
        rounded(cr, x + fi * 5.5, y + (h - bh) / 2.0, 3.0, bh, 1.5);
        let _ = cr.fill();
    }
}

/// Album art (cached per size); http art is fetched in the background.
fn art_pixbuf(st: &S, win: &gtk::Window, s: &mut State, size: i32) -> Option<Pixbuf> {
    let key = format!("{}|{}", s.media.art_url, s.media.app);
    if let Some((k, pb)) = s.art.get(&size) {
        if *k == key {
            return pb.clone();
        }
    }
    let url = s.media.art_url.clone();
    let mut pb = None;
    if url.starts_with("file://") {
        if let Some(p) = gio::File::for_uri(&url).path() {
            pb = Pixbuf::from_file_at_scale(&p, size, size, false).ok();
        }
    } else if url.starts_with("http") {
        let (st2, w2, k2) = (st.clone(), win.clone(), key.clone());
        gio::File::for_uri(&url).load_contents_async(gio::Cancellable::NONE, move |res| {
            let Ok((data, _)) = res else { return };
            let loader = PixbufLoader::new();
            if loader.write(&data).is_err() || loader.close().is_err() {
                return;
            }
            if let Some(img) = loader.pixbuf().and_then(|p| p.scale_simple(size, size, InterpType::Bilinear)) {
                let mut s = st2.borrow_mut();
                if s.art.get(&size).map_or(false, |(k, _)| *k == k2) {
                    s.art.insert(size, (k2, Some(img)));
                    redraw(&w2);
                }
            }
        });
    }
    if pb.is_none() {
        pb = app_icon(&s.media.app, size).or_else(|| app_icon("multimedia-player", size));
    }
    s.art.insert(size, (key, pb.clone()));
    pb
}

// ------------------------------------------------------------------ drawing
fn draw(st: &S, win: &gtk::Window, cr: &cairo::Context) {
    count(2);
    // a partial repaint (only the waveform) runs this too: keep the old spots then
    let (cx0, cy0, cx1, cy1) = cr.clip_extents().unwrap_or((0.0, 0.0, 0.0, 0.0));
    if (cx1 - cx0) * (cy1 - cy0) > 2000.0 {
        WAVES.with(|v| v.borrow_mut().clear());
        TIMERS.with(|v| v.borrow_mut().clear());
        robot::clear_faces();
    }
    cr.set_operator(cairo::Operator::Source);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    let _ = cr.paint();
    cr.set_operator(cairo::Operator::Over);

    let mut guard = st.borrow_mut();
    let s: &mut State = &mut guard;
    s.hits.clear();
    let (m, _) = s.modes();
    let (x, y, w, h) = s.main_rect;
    if w >= 2.0 && h >= 2.0 {
        // a capsule while small, then rounded corners like the expanded iPhone island
        let r = if h <= 44.0 { h / 2.0 } else if m == Mode::Dash { 28.0 } else { 32.0 };
        // 0 floating .. 1 a notch at the screen's top edge
        let f = ((TOP - s.top.v) / (TOP - NOTCH_TOP)).clamp(0.0, 1.0);
        pill_path(cr, x, y, w, h, r, f);
        cr.set_source_rgb(0.0, 0.0, 0.0);
        let _ = cr.fill_preserve();
        // a hairline edge, so it still reads on dark windows (a notch has none:
        // it is part of the screen's edge)
        cr.set_line_width(1.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.09 * (1.0 - f));
        let _ = cr.stroke();
        let (tw, th) = s.size(m);
        let a = (1.0 - ((tw - w).abs() + (th - h).abs()) / 30.0).max(0.0);
        if a > 0.02 {
            let _ = cr.save();
            rounded(cr, x, y, w, h, r);
            cr.clip();
            match m {
                Mode::Idle => {
                    let robot = s.cfg.shows_robot();
                    if let Some((name, _)) = s.robot.caption.clone().filter(|_| s.cfg.robot) {
                        // trying a gesture out: its name, then the face
                        text(cr, &name, x + 18.0, y + (h - 16.0) / 2.0, w - 100.0, "Inter Semi-Bold 10", robot::eye_rgb(&s.cfg.eye_color), a, pango::Alignment::Left);
                        robot::face_in_island(cr, s, false, x + w - 46.0, y + 14.0, 1.0, a);
                    } else if s.cfg.shows_clock() {
                        let t = glib::DateTime::now_local().ok().and_then(|d| d.format("%H.%M").ok()).map(|g| g.to_string()).unwrap_or_default();
                        if robot {
                            text(cr, &t, x + 16.0, y + (h - 16.0) / 2.0, 50.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
                        } else {
                            text(cr, &t, x, y + (h - 16.0) / 2.0, w, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Center);
                        }
                    }
                    if robot && s.robot.caption.is_none() {
                        let fx = if s.cfg.shows_clock() { x + w - 40.0 } else { x + w / 2.0 };
                        robot::face_in_island(cr, s, false, fx, y + 14.0, 1.0, a);
                    }
                }
                Mode::Compact => {
                    let art = art_pixbuf(st, win, s, 64);
                    draw_pixbuf(cr, &art, x + 5.0, y + 4.0, h - 8.0, 6.0, a);
                    let playing = s.media.status == "Playing";
                    draw_wave(cr, playing, x + w - 34.0, y + 7.0, h - 14.0, a);
                    if s.cfg.robot && s.cfg.robot_music {
                        // the robot nods along, repainted with the waveform
                        let (fx, fy) = (x + w / 2.0, y + 14.0);
                        robot::face_in_island(cr, s, playing, fx, fy, 0.85, a);
                        if playing {
                            let r = (fx - 34.0, y + 1.0, 68.0, h - 2.0);
                            WAVES.with(|v| {
                                let mut v = v.borrow_mut();
                                if !v.contains(&r) {
                                    v.push(r);
                                }
                            });
                        }
                    }
                }
                Mode::Media => draw_media(st, win, s, cr, x, y, w, a),
                Mode::Dash => dashboard::draw(st, win, s, cr, x, y, w, h, a),
                Mode::Volume => draw_volume(s, cr, x, y, w, a),
                Mode::Banner | Mode::Shot => draw_banner(s, cr, x, y, w, h, a),
                Mode::Drop => draw_drop(cr, x, y, w, h, a),
                Mode::Notify => draw_notify(s, cr, x, y, w, h, a),
                Mode::Timer => draw_timer_pill(s, cr, x, y, w, h, a),
                Mode::Hidden => {}
            }
            let _ = cr.restore();
        }
    }
    let (cx, cy, c, _) = s.circle_rect;
    if c >= 2.0 && s.circle_is_timer() {
        cr.new_path();
        cr.arc(cx + c / 2.0, cy + c / 2.0, c / 2.0, 0.0, 2.0 * PI);
        cr.set_source_rgb(0.0, 0.0, 0.0);
        let _ = cr.fill();
        let a = (1.0 - (CIRCLE - c).abs() / 12.0).max(0.0);
        if a > 0.02 {
            ring(cr, cx + c / 2.0, cy + c / 2.0, c / 2.0 - 6.0, s.clock.progress(), timer_color(s), a);
        }
        mark_live((cx - 1.0, cy - 1.0, c + 2.0, c + 2.0));
    } else if c >= 2.0 {
        if let Some(e) = &s.event {
            cr.new_path();
            cr.arc(cx + c / 2.0, cy + c / 2.0, c / 2.0, 0.0, 2.0 * PI);
            cr.set_source_rgb(0.0, 0.0, 0.0);
            let _ = cr.fill();
            let a = (1.0 - (CIRCLE - c).abs() / 12.0).max(0.0);
            if a > 0.02 {
                match (&e.thumb, e.kind) {
                    (Some(th), Mode::Shot | Mode::Notify) => {
                        let _ = cr.save();
                        cr.new_path();
                        cr.arc(cx + c / 2.0, cy + c / 2.0, c / 2.0 - 4.0, 0.0, 2.0 * PI);
                        cr.clip();
                        let sc = (c - 8.0) / (th.width().min(th.height()) as f64);
                        cr.translate(cx + 4.0, cy + 4.0);
                        cr.scale(sc, sc);
                        cr.set_source_pixbuf(th, 0.0, 0.0);
                        let _ = cr.paint_with_alpha(a);
                        let _ = cr.restore();
                    }
                    _ => draw_icon(cr, &e.icon, cx + (c - 16.0) / 2.0, cy + (c - 16.0) / 2.0, a, 16),
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_media(st: &S, win: &gtk::Window, s: &mut State, cr: &cairo::Context, x: f64, y: f64, w: f64, a: f64) {
    let art = 56.0;
    let pb = art_pixbuf(st, win, s, 128);
    draw_pixbuf(cr, &pb, x + 18.0, y + 18.0, art, 12.0, a);
    let tx = x + 18.0 + art + 14.0;
    let tw = w - (tx - x) - 58.0;
    text(cr, &s.media.title, tx, y + 22.0, tw, "Inter Semi-Bold 11", WHITE, a, pango::Alignment::Left);
    let sub = if s.media.artist.is_empty() { s.media.app.replace('-', " ") } else { s.media.artist.clone() };
    text(cr, &sub, tx, y + 42.0, tw, "Inter 10", GRAY, a, pango::Alignment::Left);
    let playing = s.media.status == "Playing";
    draw_wave(cr, playing, x + w - 44.0, y + 29.0, 16.0, a);

    // progress
    let (py, bx, bw) = (y + 92.0, x + 66.0, w - 132.0);
    let (len, pos) = (s.media.length, s.media.position());
    if len > 0 {
        text(cr, &mmss(pos), x + 14.0, py - 8.0, 46.0, "Inter 9", GRAY, a, pango::Alignment::Right);
        text(cr, &format!("-{}", mmss(len - pos)), x + w - 60.0, py - 8.0, 46.0, "Inter 9", GRAY, a, pango::Alignment::Left);
    }
    rounded(cr, bx, py - 2.5, bw, 5.0, 2.5);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22 * a);
    let _ = cr.fill();
    if len > 0 {
        rounded(cr, bx, py - 2.5, (bw * (pos as f64 / len as f64).min(1.0)).max(5.0), 5.0, 2.5);
        cr.set_source_rgba(1.0, 1.0, 1.0, a);
        let _ = cr.fill();
    }

    // controls
    draw_controls(cr, &mut s.hits, x + w / 2.0, y + 118.0, 56.0, 0.9, playing, a);
}

/// Previous / play-pause / next, centered at (cx, cy); k scales the glyphs.
#[allow(clippy::too_many_arguments)]
fn draw_controls(cr: &cairo::Context, hits: &mut Vec<(String, Rect)>, cx: f64, cy: f64, gap: f64, k: f64, playing: bool, a: f64) {
    cr.set_source_rgba(1.0, 1.0, 1.0, a);
    for (name, ox) in [("prev", -gap), ("play", 0.0), ("next", gap)] {
        let b = cx + ox;
        hits.push((name.to_string(), (b - 18.0, cy - 15.0, 36.0, 30.0)));
        if name == "play" {
            if playing {
                rounded(cr, b - 7.0 * k, cy - 10.0 * k, 5.0 * k, 20.0 * k, 1.5 * k);
                rounded(cr, b + 2.0 * k, cy - 10.0 * k, 5.0 * k, 20.0 * k, 1.5 * k);
            } else {
                cr.move_to(b - 6.0 * k, cy - 11.0 * k);
                cr.line_to(b + 11.0 * k, cy);
                cr.line_to(b - 6.0 * k, cy + 11.0 * k);
                cr.close_path();
            }
            let _ = cr.fill();
        } else {
            let d = if name == "prev" { -1.0 } else { 1.0 };
            for j in 0..2 {
                let sx = b - d * 8.0 * k + d * j as f64 * 8.0 * k;
                cr.move_to(sx, cy - 7.0 * k);
                cr.line_to(sx + d * 8.0 * k, cy);
                cr.line_to(sx, cy + 7.0 * k);
                cr.close_path();
                let _ = cr.fill();
            }
            rounded(cr, b + d * 8.0 * k - if d > 0.0 { 2.0 * k } else { 0.0 }, cy - 7.0 * k, 2.0 * k, 14.0 * k, 1.0 * k);
            let _ = cr.fill();
        }
    }
}

fn draw_volume(s: &State, cr: &cairo::Context, x: f64, y: f64, w: f64, a: f64) {
    let Some(e) = &s.event else { return };
    let pct = if e.muted { 0 } else { e.pct };
    let h = size_of(Mode::Volume).1;
    draw_icon(cr, if pct == 0 { "audio-volume-muted-symbolic" } else { "audio-volume-high-symbolic" }, x + 16.0, y + (h - 18.0) / 2.0, a, 18);
    let (bx, bw) = (x + 46.0, w - 46.0 - 58.0);
    rounded(cr, bx, y + h / 2.0 - 3.0, bw, 6.0, 3.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22 * a);
    let _ = cr.fill();
    if pct > 0 {
        rounded(cr, bx, y + h / 2.0 - 3.0, (bw * pct.min(100) as f64 / 100.0).max(6.0), 6.0, 3.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, a);
        let _ = cr.fill();
    }
    let label = if e.muted { "Muted".to_string() } else { format!("{}%", e.pct) };
    text(cr, &label, x + w - 54.0, y + (h - 16.0) / 2.0, 40.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Right);
}

#[allow(clippy::too_many_arguments)]
fn draw_banner(s: &State, cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    let Some(e) = &s.event else { return };
    let mut tx = x + 44.0;
    let ly = y + (h - 16.0) / 2.0;
    match (&e.thumb, e.kind) {
        (Some(th), Mode::Shot) => {
            let ty = y + (h - th.height() as f64) / 2.0;
            tx = x + 10.0 + th.width() as f64 + 10.0;
            let _ = cr.save();
            rounded(cr, x + 10.0, ty, th.width() as f64, th.height() as f64, 6.0);
            cr.clip();
            cr.set_source_pixbuf(th, x + 10.0, ty);
            let _ = cr.paint_with_alpha(a);
            let _ = cr.restore();
        }
        _ if e.robot.is_some() => {
            robot::face_in_island(cr, s, false, x + 30.0, y + h / 2.0 - 1.5, 0.9, a);
            tx = x + 58.0;
        }
        _ => draw_icon(cr, &e.icon, x + 16.0, y + (h - 18.0) / 2.0, a, 18),
    }
    let title = i18n::t(&e.title);
    let tw = make_layout(cr, title, "Inter Semi-Bold 10").pixel_size().0 as f64;
    text(cr, title, tx, ly, tw + 2.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
    let col = if e.ok { GREEN } else { GRAY };
    text(cr, &e.sub, tx + tw + 8.0, ly, w - (tx - x) - tw - 24.0, "Inter 10", col, a, pango::Alignment::Left);
}

/// Orange counting down, white for the stopwatch, gray when paused.
pub(crate) fn timer_color(s: &State) -> (f64, f64, f64) {
    if !s.clock.running() {
        GRAY
    } else if s.clock.stopwatch {
        WHITE
    } else {
        (1.0, 0.62, 0.04)
    }
}

/// A progress ring: gray track, colored arc from the top.
fn ring(cr: &cairo::Context, cx: f64, cy: f64, r: f64, p: f64, col: (f64, f64, f64), a: f64) {
    cr.set_line_width(2.6);
    cr.new_path();
    cr.arc(cx, cy, r, 0.0, 2.0 * PI);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.18 * a);
    let _ = cr.stroke();
    if p > 0.0 {
        cr.new_path();
        cr.arc(cx, cy, r, -PI / 2.0, -PI / 2.0 + 2.0 * PI * p.min(1.0));
        cr.set_source_rgba(col.0, col.1, col.2, a);
        let _ = cr.stroke();
    }
}

/// Live Activity: ring on the left, the time on the right.
fn draw_timer_pill(s: &State, cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    let col = timer_color(s);
    ring(cr, x + 17.0, y + h / 2.0, 7.5, s.clock.progress(), col, a);
    if s.clock.focus && s.cfg.robot {
        // focus: the robot works along, serious
        text(cr, "Focus", x + 32.0, y + (h - 14.0) / 2.0, 60.0, "Inter 9", GRAY, a, pango::Alignment::Left);
        robot::face_in_island(cr, s, false, x + 104.0, y + 14.0, 0.85, a);
        text(cr, &s.clock.short(), x + w - 92.0, y + (h - 16.0) / 2.0, 78.0, "Inter Semi-Bold 11", col, a, pango::Alignment::Right);
        mark_live((x, y, w, h));
        return;
    }
    let label = if s.clock.stopwatch { "Stopwatch" } else if s.clock.focus { "Focus" } else { "Timer" };
    text(cr, label, x + 32.0, y + (h - 14.0) / 2.0, 80.0, "Inter 9", GRAY, a, pango::Alignment::Left);
    text(cr, &s.clock.short(), x + w - 92.0, y + (h - 16.0) / 2.0, 78.0, "Inter Semi-Bold 11", col, a, pango::Alignment::Right);
    mark_live((x, y, w, h));
}

/// A notification: picture or app icon, title, text, app name.
fn draw_notify(s: &State, cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    let Some(e) = &s.event else { return };
    let (ix, iy, isz) = (x + 14.0, y + (h - 32.0) / 2.0, 32.0);
    match &e.thumb {
        Some(pb) => draw_pixbuf(cr, &Some(pb.clone()), ix, iy, isz, 8.0, a),
        None => {
            rounded(cr, ix, iy, isz, isz, 8.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.12 * a);
            let _ = cr.fill();
            draw_icon(cr, &e.icon, ix + 8.0, iy + 8.0, a, 16);
        }
    }
    let tx = x + 58.0;
    let app_w = if e.sub2.is_empty() { 0.0 } else { (make_layout(cr, &e.sub2, "Inter 8.5").pixel_size().0 as f64 + 4.0).min(90.0) };
    text(cr, i18n::t(&e.title), tx, y + 10.0, w - (tx - x) - 18.0 - app_w, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
    if app_w > 0.0 {
        text(cr, &e.sub2, x + w - 16.0 - app_w, y + 11.0, app_w, "Inter 8.5", GRAY, a, pango::Alignment::Right);
    }
    let body = e.sub.lines().next().unwrap_or("");
    text(cr, body, tx, y + 28.0, w - (tx - x) - 18.0, "Inter 9.5", GRAY, a, pango::Alignment::Left);
}

// ------------------------------------------------------------------ main
fn single_instance() -> Option<std::fs::File> {
    let f = lock(app_name())?;
    let _ = std::fs::write(format!("{}/{}.pid", run_dir(), app_name()), std::process::id().to_string());
    Some(f)
}

/// Take NAME's lock (held while the file stays open), or None if it runs.
fn lock(name: &str) -> Option<std::fs::File> {
    let f = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(format!("{}/{name}.lock", run_dir())).ok()?;
    use std::os::unix::io::AsRawFd;
    // SAFETY: flock on a file descriptor we own; non-blocking.
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return None;
    }
    Some(f)
}

/// The running dynamic-island or shell-bot process (the pid file, checked against its name).
fn running_pid(name: &str) -> Option<i32> {
    let pid = read_trim(&format!("{}/{name}.pid", run_dir())).parse::<i32>().ok()?;
    (read_trim(&format!("/proc/{pid}/comm")) == name).then_some(pid)
}

/// Put the island window at the top centre of the screen.
fn place_window(win: &gtk::Window) {
    if let Some(g) = gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| m.geometry()) {
        let (ox, oy) = (g.x() + (g.width() - WIN_W) / 2, g.y());
        win.move_(ox, oy);
        robot::ORIGIN.with(|o| o.set((ox as f64, oy as f64)));
    }
}

/// Where the floating island sits on the screen (left, right, bottom): a
/// window reaching in there turns the island into a notch.
fn notch_zone() -> (f64, f64, f64) {
    let (ox, oy) = robot::ORIGIN.with(|o| o.get());
    let cx = ox + WIN_W as f64 / 2.0;
    (cx - 80.0, cx + 80.0, oy + TOP + size_of(Mode::Idle).1)
}

/// `--toggle`: open or close the dashboard of the running island.
fn send_toggle() -> bool {
    let Ok(pid) = read_trim(&format!("{}/dynamic-island.pid", run_dir())).parse::<i32>() else { return false };
    // only signal our own island, never a process that reused the pid
    if read_trim(&format!("/proc/{pid}/comm")) != "dynamic-island" {
        return false;
    }
    // SAFETY: kill(2) only sends a signal; the pid was checked above.
    unsafe { libc::kill(pid, libc::SIGUSR1) == 0 }
}

fn robot_request() -> String {
    format!("{}/dynamic-island.robot", run_dir())
}

/// `--robot NAME`: ask the running island's robot to show a gesture or mood.
fn send_robot(name: &str) -> bool {
    let Some(pid) = running_pid("dynamic-island").or_else(|| running_pid("shell-bot")) else { return false };
    if std::fs::write(robot_request(), name).is_err() {
        return false;
    }
    // SAFETY: kill(2) only sends a signal; the pid was checked above.
    unsafe { libc::kill(pid, libc::SIGUSR2) == 0 }
}

fn main() {
    if std::env::args().any(|a| a == "--toggle") && send_toggle() {
        return;
    }
    let args: Vec<String> = std::env::args().collect();
    let called = args.first().map(|a| a.rsplit('/').next().unwrap_or("").to_string()).unwrap_or_default();
    if called == "shell-bot" || args.iter().any(|a| a == "--buddy") {
        BUDDY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if args.iter().any(|a| a == "--settings") {
        settings::run();
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--robot") {
        let name = args.get(i + 1).cloned().unwrap_or_default();
        if !send_robot(&name) {
            eprintln!("{}: neither the island nor Shell Bot is running", app_name());
            std::process::exit(1);
        }
        return;
    }
    // --portrait FILE [SCALE] [wave|sleep]: draw Shell Bot into a PNG and quit
    let portrait = args.iter().position(|a| a == "--portrait").map(|i| {
        let path = args.get(i + 1).cloned().unwrap_or_else(|| "shell-bot.png".into());
        let scale = args.get(i + 2).and_then(|v| v.parse::<f64>().ok()).unwrap_or(8.0).clamp(1.0, 64.0);
        (path, scale, args.get(i + 3).cloned().unwrap_or_default())
    });
    let _lock = if portrait.is_some() {
        None
    } else {
        match single_instance() {
            Some(l) => Some(l),
            None => return, // already running
        }
    };
    if portrait.is_none() {
        if buddy_mode() {
            // the island already has Shell Bot
            if lock("dynamic-island").is_none() {
                eprintln!("shell-bot: Dynamic Island is running, and Shell Bot already lives in it");
                return;
            }
        } else if let Some(pid) = running_pid("shell-bot") {
            // the island brings its own Shell Bot: the one on its own goes
            // SAFETY: kill(2) only sends a signal; the pid was checked against its name.
            unsafe { libc::kill(pid, libc::SIGTERM) };
        }
    }
    if gtk::init().is_err() {
        eprintln!("dynamic-island: cannot open the display");
        std::process::exit(1);
    }

    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_title("Dynamic Island");
    win.set_type_hint(gdk::WindowTypeHint::Dock);
    win.set_decorated(false);
    win.set_keep_above(true);
    win.stick();
    win.set_skip_taskbar_hint(true);
    win.set_skip_pager_hint(true);
    win.set_accept_focus(false);
    if let Some(v) = gdk::Screen::default().and_then(|s| s.rgba_visual()) {
        win.set_visual(Some(&v));
    }
    win.set_app_paintable(true);
    win.set_size_request(WIN_W, WIN_H);
    win.resize(WIN_W, WIN_H);
    win.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::KEY_PRESS_MASK | gdk::EventMask::ENTER_NOTIFY_MASK | gdk::EventMask::LEAVE_NOTIFY_MASK | gdk::EventMask::POINTER_MOTION_MASK);
    place_window(&win);

    let (w0, h0) = size_of(Mode::Idle);
    let st: S = Rc::new(RefCell::new(State {
        cfg: Cfg::load(),
        sw: Spring::new(w0),
        sh: Spring::new(h0),
        sc: Spring::new(0.0),
        top: Spring::new(TOP),
        event: None,
        event_id: 0,
        promoted: false,
        expanded: false,
        hover: false,
        ticking: false,
        frame_at: None,
        wave_on: false,
        live_text: String::new(),
        inbox: notify::Inbox::default(),
        notify_owner: None,
        clock: timer::Clock::default(),
        hits: Vec::new(),
        main_rect: (0.0, 0.0, 0.0, 0.0),
        circle_rect: (0.0, 0.0, 0.0, 0.0),
        media: Media { status: "Stopped".into(), ..Default::default() },
        bus: None,
        art: HashMap::new(),
        wifi: String::new(),
        display: HashMap::new(),
        media_tx: None,
        monitors: Vec::new(),
        dash: Default::default(),
        dropping: false,
        drop_seen: None,
        press: None,
        dragging: false,
        drag_paths: Vec::new(),
        drag_icon: None,
        quiet_clip_until: None,
        robot: robot::Robot::default(),
        care: care::Care::load(),
        focus_held: 0,
    }));
    if let Some((path, scale, kind)) = portrait {
        if let Err(e) = robot::portrait(&st, &path, scale, &kind) {
            eprintln!("dynamic-island: {path}: {e}");
            std::process::exit(1);
        }
        return;
    }

    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_draw(move |_, cr| {
            draw(&st2, &w2, cr);
            Propagation::Proceed // then GTK draws the notes box on top
        });
    }
    {
        let st2 = st.clone();
        win.connect_button_press_event(move |_, ev| {
            if ev.button() == 1 {
                st2.borrow_mut().press = Some(ev.position());
            }
            Propagation::Stop
        });
    }
    {
        // a click is a press and release without a drag in between
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_button_release_event(move |_, ev| {
            let pressed = st2.borrow_mut().press.take();
            let dragging = st2.borrow().dragging;
            if ev.button() == 3 {
                // right-click pokes the robot
                let (x, y) = ev.position();
                let on_robot = {
                    let s = st2.borrow();
                    inside(s.main_rect, x, y) && ((s.modes().0 == Mode::Idle && s.cfg.shows_robot()) || (s.modes().0 == Mode::Compact && s.cfg.robot && s.cfg.robot_music))
                };
                if on_robot {
                    robot::poke(&st2, &w2);
                }
                return Propagation::Stop;
            }
            if ev.button() == 1 && pressed.is_some() && !dragging {
                let (x, y) = ev.position();
                on_click(&st2, &w2, x, y);
            }
            Propagation::Stop
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_key_press_event(move |_, ev| {
            if ev.keyval().name().as_deref() == Some("Escape") && st2.borrow().dash.open {
                dashboard::close(&st2, &w2);
                return Propagation::Stop;
            }
            if dashboard::calc_key(&st2, &w2, ev) { Propagation::Stop } else { Propagation::Proceed }
        });
        // opened from the keyboard: clicking another window closes it
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_focus_out_event(move |_, _| {
            let close = {
                let s = st2.borrow();
                s.dash.open && !s.dragging
            };
            if close {
                dashboard::close(&st2, &w2);
            }
            Propagation::Proceed
        });
    }

    // drag files and pictures out
    {
        let st2 = st.clone();
        win.connect_drag_begin(move |_, ctx| {
            if let Some(pb) = st2.borrow().drag_icon.clone() {
                ctx.drag_set_icon_pixbuf(&pb, pb.width() / 2, pb.height() / 2);
            }
        });
    }
    {
        let st2 = st.clone();
        win.connect_drag_data_get(move |_, _, data, _, _| {
            let uris: Vec<String> = st2.borrow().drag_paths.iter().map(|p| shelf::uri(p)).collect();
            let refs: Vec<&str> = uris.iter().map(String::as_str).collect();
            data.set_uris(&refs);
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_drag_end(move |_, _| {
            {
                let mut s = st2.borrow_mut();
                s.dragging = false;
                s.press = None;
            }
            dashboard::leave(&st2, &w2);
        });
    }

    // drop files (or text) on the island
    let drop_targets = [
        gtk::TargetEntry::new("text/uri-list", gtk::TargetFlags::OTHER_APP, 0),
        gtk::TargetEntry::new("UTF8_STRING", gtk::TargetFlags::OTHER_APP, 1),
        gtk::TargetEntry::new("text/plain", gtk::TargetFlags::OTHER_APP, 1),
    ];
    win.drag_dest_set(gtk::DestDefaults::MOTION | gtk::DestDefaults::DROP, &drop_targets, gdk::DragAction::COPY);
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_drag_motion(move |_, _, _, _, _| {
            let changed = {
                let mut s = st2.borrow_mut();
                s.drop_seen = Some(Instant::now());
                let c = !s.dropping && !s.dash.open;
                if c {
                    s.dropping = true;
                }
                c
            };
            if changed {
                set_target(&st2, &w2);
            }
            true
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_drag_leave(move |_, _, _| {
            let (st3, w3) = (st2.clone(), w2.clone());
            glib::timeout_add_local_once(Duration::from_millis(300), move || {
                let gone = {
                    let mut s = st3.borrow_mut();
                    let g = s.dropping && s.drop_seen.map_or(true, |t| t.elapsed() >= Duration::from_millis(250));
                    if g {
                        s.dropping = false;
                    }
                    g
                };
                if gone {
                    set_target(&st3, &w3);
                }
            });
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_drag_data_received(move |_, _, _, _, data, _, _| dropped(&st2, &w2, data));
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_motion_notify_event(move |w, ev| {
            let (x, y) = ev.position();
            // a press that moves more than a few pixels on a file starts a drag
            let start = {
                let s = st2.borrow();
                match s.press {
                    Some((px, py)) if !s.dragging && ev.state().contains(gdk::ModifierType::BUTTON1_MASK) && (x - px).abs() + (y - py).abs() > 8.0 => drag_item(&s, px, py),
                    _ => None,
                }
            };
            if let Some((paths, icon)) = start {
                {
                    let mut s = st2.borrow_mut();
                    s.dragging = true;
                    s.drag_paths = paths;
                    s.drag_icon = icon;
                }
                let targets = gtk::TargetList::new(&[]);
                targets.add_uri_targets(0);
                let event: &gdk::Event = ev;
                w.drag_begin_with_coordinates(&targets, gdk::DragAction::COPY, 1, Some(event), x as i32, y as i32);
                return Propagation::Stop;
            }
            let changed = {
                let mut s = st2.borrow_mut();
                let h = inside(s.main_rect, x, y);
                let c = h != s.hover;
                s.hover = h;
                c && s.media_on()
            };
            if changed {
                set_target(&st2, &w2);
            }
            Propagation::Proceed
        });
    }
    {
        let st2 = st.clone();
        win.connect_enter_notify_event(move |_, ev| {
            debug(&format!("enter {:?} {:?}", ev.mode(), ev.detail()));
            dashboard::enter(&st2);
            Propagation::Proceed
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        win.connect_leave_notify_event(move |_, ev| {
            debug(&format!("leave {:?} {:?} at {:?}", ev.mode(), ev.detail(), ev.position()));
            if ev.mode() != gdk::CrossingMode::Normal {
                return Propagation::Proceed; // grabs from clicks are not real leaves
            }
            dashboard::leave(&st2, &w2);
            let (st3, w3) = (st2.clone(), w2.clone());
            glib::timeout_add_local_once(Duration::from_millis(500), move || {
                st3.borrow_mut().hover = false;
                set_target(&st3, &w3);
            });
            Propagation::Proceed
        });
    }
    {
        let (st2, w2) = (st.clone(), win.clone());
        glib::timeout_add_seconds_local(5, move || {
            let clock = {
                let s = st2.borrow();
                s.modes().0 == Mode::Idle && s.cfg.shows_clock()
            };
            if clock {
                redraw(&w2); // the clock
            }
            ControlFlow::Continue
        });
    }

    setup_watchers(&st, &win);
    report_counts();
    if !buddy_mode() {
        dashboard::setup_notes(&st, &win);
    }
    care::setup(&st, &win);
    {
        // a window under the floating island turns it into a notch
        let (st2, w2) = (st.clone(), win.clone());
        cover::setup(notch_zone(), move || {
            set_target(&st2, &w2);
            // the walking robot steps aside while a window fills the screen
            robot::dock_place(&st2);
        });
    }
    // the screen changes size (another resolution, the tablet turned):
    // centre the island again and give the walking robot its new floor
    if let Some(screen) = gdk::Screen::default() {
        let (st2, w2) = (st.clone(), win.clone());
        screen.connect_size_changed(move |_| {
            place_window(&w2);
            cover::set_zone(notch_zone());
            robot::screen_changed(&st2);
            set_target(&st2, &w2);
        });
    }
    if !buddy_mode() {
        win.show_all();
    }
    robot::setup_dock(&st);
    robot::first_tour(&st);
    {
        // a focus session from before a restart: once the walker stands on the screen
        let (st2, w2) = (st.clone(), win.clone());
        glib::timeout_add_local_once(Duration::from_secs(2), move || restore_focus(&st2, &w2));
    }
    set_target(&st, &win);
    gtk::main();
}

/// `shell-bot` (or `dynamic-island --buddy`): only Shell Bot, on any X11
/// desktop. No island window, no notification server, no clipboard, screenshot
/// or system watchers: it does not take over anything of the desktop it visits.
static BUDDY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) fn buddy_mode() -> bool {
    BUDDY.load(std::sync::atomic::Ordering::Relaxed)
}
fn app_name() -> &'static str {
    if buddy_mode() { "shell-bot" } else { "dynamic-island" }
}

/// ISLAND_DEBUG=1: how often each loop runs (1 tick, 2 draw, 3 live, 4 robot, 5 dock), every 10 s.
static COUNTS: [std::sync::atomic::AtomicU64; 10] = [const { std::sync::atomic::AtomicU64::new(0) }; 10];
pub(crate) fn count(i: usize) {
    COUNTS[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
fn report_counts() {
    if std::env::var_os("ISLAND_DEBUG").is_none() {
        return;
    }
    glib::timeout_add_seconds_local(10, || {
        let v: Vec<u64> = COUNTS.iter().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed)).collect();
        eprintln!("dynamic-island: per 10 s: tick {} draw {} live {} robot {} dock {} xev {} xprop {} xstruct {} look {}", v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]);
        ControlFlow::Continue
    });
}

/// A birthday as MM-DD ("3-7", "03-07" and "03/07" are fine), or "" if it is not a date.
pub(crate) fn valid_birthday(s: &str) -> String {
    let parts: Vec<u32> = s.trim().split(['-', '/', '.']).filter_map(|p| p.trim().parse().ok()).collect();
    match parts[..] {
        [m, d] if (1..=12).contains(&m) && (1..=31).contains(&d) => format!("{m:02}-{d:02}"),
        _ => String::new(),
    }
}

/// "Good morning" + ", Mia" + "!" — the name only if one is set.
pub(crate) fn with_name(line: &str, name: &str) -> String {
    let (body, end) = match line.chars().last() {
        Some(c @ ('!' | '?' | '.' | '！' | '？' | '。')) => (&line[..line.len() - c.len_utf8()], c.to_string()),
        _ => (line, String::new()),
    };
    // a Chinese line takes the full-width comma
    let comma = if line.chars().any(|c| c > '\u{2e80}') { "，" } else { ", " };
    if name.is_empty() {
        line.to_string()
    } else {
        format!("{body}{comma}{name}{end}")
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn names_and_birthdays() {
        assert_eq!(with_name("Good morning!", "Mia"), "Good morning, Mia!");
        assert_eq!(with_name("Good morning!", ""), "Good morning!");
        assert_eq!(with_name("Still up? It's late", "Mia"), "Still up? It's late, Mia");
        assert_eq!(with_name("早上好！", "Mia"), "早上好，Mia！");
        assert_eq!(with_name("还没睡？已经很晚了", "Mia"), "还没睡？已经很晚了，Mia");
        assert_eq!(valid_birthday("3-7"), "03-07");
        assert_eq!(valid_birthday("12/31"), "12-31");
        assert_eq!(valid_birthday("13-01"), "");
        assert_eq!(valid_birthday(""), "");
    }
}

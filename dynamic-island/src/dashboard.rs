//! Dashboard — adapted from Ax-Shell / Ambxst. Click the island to open it.
//!
//! Tabs: Home (clock, weather, media, quick toggles, calendar, system monitor),
//! Music, Timer (timer, stopwatch, focus), Clipboard (the Shelf of files +
//! copied text), Calculator, Notes (typed right here), Alerts, Health (water,
//! eye breaks and the robot, care.rs), Wallpapers. Settings and power buttons sit in the header.
//! It closes when the pointer leaves it.

use super::*;
use std::sync::Mutex;

const BLUE: (f64, f64, f64) = (0.04, 0.52, 1.0);
const RED: (f64, f64, f64) = (1.0, 0.27, 0.23);
const ORANGE: (f64, f64, f64) = (1.0, 0.62, 0.04);
const TABS: [&str; 9] = ["Home", "Music", "Timer", "Clipboard", "Calculator", "Notes", "Alerts", "Health", "Wallpapers"];
pub const TAB_MUSIC: usize = 1;
pub const TAB_TIMER: usize = 2;
pub const TAB_CLIPBOARD: usize = 3;
pub const TAB_CALC: usize = 4;
pub const TAB_NOTES: usize = 5;
pub const TAB_ALERTS: usize = 6;
pub const TAB_HEALTH: usize = 7;
const WALL_W: i32 = 280; // thumbnail width: two pixels per point of a wallpaper tile

#[derive(Default)]
pub struct Dash {
    pub open: bool,
    pub tab: usize,
    cal_off: i32,
    gen: u64,
    leave_gen: u64,
    weather: Option<(String, String, String)>, // temperature, condition, place
    weather_at: Option<Instant>,
    weather_seen: Option<Instant>, // when the weather last came in
    weather_rx: Arc<Mutex<Option<String>>>,
    cpu_prev: Option<(Instant, HashMap<u32, u64>)>,
    cpu: f64,
    ram: f64,
    disk: f64,
    pub dnd: bool,
    walls: Vec<String>,
    current_wall: String,
    pub thumbs: HashMap<String, Option<Pixbuf>>,
    loading: std::collections::HashSet<String>, // thumbnails being decoded in a thread
    clips: Vec<String>,
    pub shelf: Vec<String>,
    pub calc: crate::calc::Calc,
    notes: String,
    notes_gen: u64,
    fixed: Option<gtk::Fixed>,
    notes_box: Option<gtk::ScrolledWindow>,
    notes_view: Option<gtk::TextView>,
}

fn notes_path() -> String {
    format!("{}/.config/macbar/notes.txt", home())
}

fn spawn(cmd: &str, args: &[&str]) {
    if let Ok(mut c) = Command::new(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
}

fn output(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

// ------------------------------------------------------------------ data
fn read_clips() -> Vec<String> {
    let s = std::fs::read_to_string(format!("{}/.cache/macbar/clipboard.json", home())).unwrap_or_default();
    serde_json::from_str::<Vec<String>>(&s).unwrap_or_default()
}

fn list_walls() -> Vec<String> {
    // the MacDroid wallpapers first, then WhiteSur's if they are installed
    let mut all = Vec::new();
    for set in ["MacDroid", "WhiteSur"] {
        let dir = format!("{}/.local/share/backgrounds/{set}", home());
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .map(|r| r.filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().to_string()).filter(|p| p.ends_with(".jpg") || p.ends_with(".png")).collect())
            .unwrap_or_default();
        v.sort();
        all.extend(v);
    }
    all
}

fn wall_props() -> Vec<String> {
    output("xfconf-query", &["-c", "xfce4-desktop", "-l"]).lines().filter(|l| l.ends_with("last-image")).map(String::from).collect()
}

fn current_wall() -> String {
    wall_props().first().map(|p| output("xfconf-query", &["-c", "xfce4-desktop", "-p", p])).unwrap_or_default()
}

fn read_dnd() -> bool {
    output("xfconf-query", &["-c", "xfce4-notifyd", "-p", "/do-not-disturb"]) == "true"
}

/// CPU time (user + system, in clock ticks) of every process we can see.
/// PRoot shows a frozen /proc/stat, so CPU use is summed from the processes.
pub(crate) fn process_ticks() -> HashMap<u32, u64> {
    let mut m = HashMap::new();
    for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { continue };
        // fields after "(comm)": state is field 3, utime 14, stime 15
        let rest = stat.rsplit_once(')').map(|(_, r)| r).unwrap_or("");
        let f: Vec<&str> = rest.split_whitespace().collect();
        if let (Some(u), Some(s)) = (f.get(11).and_then(|x| x.parse::<u64>().ok()), f.get(12).and_then(|x| x.parse::<u64>().ok())) {
            m.insert(pid, u + s);
        }
    }
    m
}

fn sample_sys(d: &mut Dash) {
    let now = (Instant::now(), process_ticks());
    if let Some((t0, prev)) = &d.cpu_prev {
        let secs = now.0.duration_since(*t0).as_secs_f64();
        if secs > 0.2 {
            let used: u64 = now.1.iter().map(|(pid, t)| t.saturating_sub(*prev.get(pid).unwrap_or(&0))).sum();
            // SAFETY: sysconf has no preconditions.
            let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f64;
            let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
            d.cpu = (used as f64 / hz / secs / cpus).clamp(0.0, 1.0);
        }
    }
    d.cpu_prev = Some(now);
    let mem = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let field = |k: &str| mem.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|x| x.parse::<f64>().ok());
    if let (Some(t), Some(a)) = (field("MemTotal:"), field("MemAvailable:")) {
        d.ram = (1.0 - a / t).clamp(0.0, 1.0);
    }
    if let Ok(path) = std::ffi::CString::new(home()) {
        // SAFETY: statvfs fills a zeroed struct we own; the path is a valid C string.
        let mut sv: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(path.as_ptr(), &mut sv) } == 0 {
            let used = (sv.f_blocks - sv.f_bfree) as f64;
            let avail = sv.f_bavail as f64;
            if used + avail > 0.0 {
                d.disk = used / (used + avail);
            }
        }
    }
}

/// Weather from wttr.in (location from the IP address), fetched in a thread.
fn fetch_weather(d: &mut Dash) {
    d.weather_at = Some(Instant::now());
    let rx = d.weather_rx.clone();
    std::thread::spawn(move || {
        if let Ok(o) = Command::new("curl").args(["-fsS", "-m", "12", "https://wttr.in/?format=%t|%C|%l"]).output() {
            if o.status.success() {
                if let Ok(mut g) = rx.lock() {
                    *g = Some(String::from_utf8_lossy(&o.stdout).trim().to_string());
                }
            }
        }
    });
}

fn poll_weather(d: &mut Dash, talks: bool) {
    let got = d.weather_rx.lock().ok().and_then(|mut g| g.take());
    if let Some(s) = got {
        let p: Vec<&str> = s.split('|').collect();
        if p.len() >= 3 && p[0].contains('°') {
            let temp = p[0].trim().trim_start_matches('+').replace("°C", "°").replace("°F", "°");
            let place = p[2].split(',').next().unwrap_or("").trim().to_string();
            let was = raining(d);
            d.weather = Some((temp, p[1].trim().to_string(), place));
            d.weather_seen = Some(Instant::now());
            // rain just started: the walking robot opens its umbrella and says so
            if raining(d) && !was && talks {
                crate::robot::say("It's raining outside", 4.0);
            }
        }
    }
    let stale = if d.weather.is_some() { 1800 } else { 60 };
    if d.weather_at.map_or(true, |t| t.elapsed() > Duration::from_secs(stale)) {
        fetch_weather(d);
    }
}

/// It rains where the computer is (as last seen, in the last 3 hours). Only
/// the dashboard asks for the weather: nothing goes out for the robot.
pub(crate) fn raining(d: &Dash) -> bool {
    let fresh = d.weather_seen.map_or(false, |t| t.elapsed() < Duration::from_secs(3 * 3600));
    fresh && d.weather.as_ref().map_or(false, |(_, c, _)| {
        let c = c.to_lowercase();
        c.contains("rain") || c.contains("drizzle") || c.contains("shower") || c.contains("thunder")
    })
}

fn weather_icon(cond: &str) -> &'static str {
    let c = cond.to_lowercase();
    let hour = glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(12);
    if c.contains("thunder") {
        "weather-storm-symbolic"
    } else if c.contains("rain") || c.contains("drizzle") || c.contains("shower") {
        "weather-showers-symbolic"
    } else if c.contains("snow") || c.contains("sleet") {
        "weather-snow-symbolic"
    } else if c.contains("fog") || c.contains("mist") || c.contains("haze") {
        "weather-fog-symbolic"
    } else if c.contains("partly") {
        "weather-few-clouds-symbolic"
    } else if c.contains("cloud") || c.contains("overcast") {
        "weather-overcast-symbolic"
    } else if !(6..18).contains(&hour) {
        "weather-clear-night-symbolic"
    } else {
        "weather-clear-symbolic"
    }
}

/// Change one key in display.conf (the brightness menu and the dimmer read it).
fn cycle_display(key: &str, values: &[&str]) {
    let p = display_conf();
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let cur = text.lines().find_map(|l| l.strip_prefix(&format!("{key}="))).unwrap_or(values[0]).trim().to_string();
    let next = values[(values.iter().position(|v| *v == cur).map_or(0, |i| i + 1)) % values.len()];
    let mut lines: Vec<String> = text.lines().filter(|l| !l.starts_with(&format!("{key}="))).map(String::from).collect();
    lines.push(format!("{key}={next}"));
    let _ = std::fs::write(&p, lines.join("\n") + "\n");
}

// ------------------------------------------------------------------ thumbnails
/// Decode the wallpaper thumbnails in a thread, so the tab never stalls.
fn preload_walls(s: &mut State) {
    let todo: Vec<String> = s.dash.walls.iter().take(8).filter(|p| !s.dash.thumbs.contains_key(*p) && !s.dash.loading.contains(*p)).cloned().collect();
    if todo.is_empty() {
        return;
    }
    s.dash.loading.extend(todo.iter().cloned());
    std::thread::spawn(move || {
        for p in todo {
            let img = RawImage::load(&p, WALL_W, -1);
            crate::on_main(move |st, win| {
                {
                    let mut s = st.borrow_mut();
                    s.dash.loading.remove(&p);
                    s.dash.thumbs.insert(p, img.map(|i| i.pixbuf()));
                }
                crate::redraw(&win);
            });
        }
    });
}

/// Shelf tile picture: file-type icons right away, photos decoded in a thread
/// (a camera photo can take a quarter of a second). None while loading.
fn shelf_thumb(s: &mut State, path: &str, size: i32) -> Option<Pixbuf> {
    let key = format!("{path}@{size}");
    if let Some(v) = s.dash.thumbs.get(&key) {
        return v.clone();
    }
    if !shelf::is_image(path) {
        let v = shelf::icon_for(path, size);
        s.dash.thumbs.insert(key, v.clone());
        return v;
    }
    if s.dash.loading.insert(key.clone()) {
        let p = path.to_string();
        std::thread::spawn(move || {
            let img = RawImage::load(&p, size * 2, size * 2);
            crate::on_main(move |st, win| {
                {
                    let mut s = st.borrow_mut();
                    s.dash.loading.remove(&key);
                    let pb = img.map(|i| i.pixbuf()).or_else(|| shelf::icon_for(&p, size));
                    s.dash.thumbs.insert(key, pb);
                }
                crate::redraw(&win);
            });
        });
    }
    None
}

// ------------------------------------------------------------------ open / close
pub fn open(st: &S, win: &gtk::Window) {
    let gen = {
        let mut s = st.borrow_mut();
        let playing = s.media_on() && s.media.status == "Playing";
        let has_media = s.media_on();
        let talks = s.cfg.robot_talks;
        let d = &mut s.dash;
        // music playing: open straight to it
        if playing {
            d.tab = TAB_MUSIC;
        } else if d.tab == TAB_MUSIC && !has_media {
            d.tab = 0;
        }
        d.open = true;
        d.cal_off = 0;
        d.gen += 1;
        d.leave_gen += 1;
        d.clips = read_clips();
        d.shelf = shelf::load();
        d.notes = std::fs::read_to_string(notes_path()).unwrap_or_default();
        if let Some(v) = &d.notes_view {
            if let Some(b) = v.buffer() {
                let cur = b.text(&b.start_iter(), &b.end_iter(), false).map(|t| t.to_string()).unwrap_or_default();
                if cur != d.notes {
                    b.set_text(&d.notes);
                }
            }
        }
        if d.walls.is_empty() {
            d.walls = list_walls();
        }
        sample_sys(d);
        poll_weather(d, talks);
        d.gen
    };
    // xfconf-query takes a moment: ask it in a thread, the dashboard opens right away
    std::thread::spawn(|| {
        let (dnd, wall) = (read_dnd(), current_wall());
        crate::on_main(move |st, win| {
            {
                let mut s = st.borrow_mut();
                s.dash.dnd = dnd;
                s.dash.current_wall = wall;
            }
            crate::redraw(&win);
        });
    });
    preload_walls(&mut st.borrow_mut());
    set_target(st, win);
    let (st2, w2) = (st.clone(), win.clone());
    let mut n = 0u32;
    glib::timeout_add_local(Duration::from_secs(1), move || {
        n += 1;
        let redraw = {
            let mut s = st2.borrow_mut();
            if !s.dash.open || s.dash.gen != gen {
                return ControlFlow::Break;
            }
            // the system monitor is on Home only, and every 2 s is plenty
            if s.dash.tab == 0 && n % 2 == 0 {
                sample_sys(&mut s.dash);
            }
            let talks = s.cfg.robot_talks;
            poll_weather(&mut s.dash, talks);
            // only Home (clock) and Music (progress) change by themselves
            s.dash.tab == 0 || s.dash.tab == TAB_MUSIC
        };
        if redraw {
            crate::redraw(&w2);
        }
        ControlFlow::Continue
    });
}

/// Open the dashboard on a given tab (from the pill: timer, notifications).
pub fn open_tab(st: &S, win: &gtk::Window, tab: usize) {
    open(st, win);
    select_tab(st, win, tab);
}

/// The keyboard shortcut: open (with keyboard focus, so Esc closes it) or close.
pub fn toggle(st: &S, win: &gtk::Window) {
    if st.borrow().dash.open {
        close(st, win);
    } else {
        open(st, win);
        win.set_accept_focus(true);
        win.present();
        take_focus(win);
    }
}

fn select_tab(st: &S, win: &gtk::Window, tab: usize) {
    {
        let mut s = st.borrow_mut();
        s.dash.tab = tab;
        if tab == TAB_ALERTS {
            s.inbox.unread = 0;
        }
    }
    if tab == TAB_CALC || tab == TAB_NOTES {
        take_focus(win);
    }
    sync_widgets(st);
    crate::timer_changed_or_redraw(st, win, tab == TAB_TIMER);
    crate::robot::kick(st, win);
}

pub fn close(st: &S, win: &gtk::Window) {
    st.borrow_mut().dash.open = false;
    sync_widgets(st);
    win.set_accept_focus(false);
    set_target(st, win);
}

// ------------------------------------------------------------------ notes editor
/// A real text box for Notes, on top of the drawn dashboard; saved as you type.
pub fn setup_notes(st: &S, win: &gtk::Window) {
    let fixed = gtk::Fixed::new();
    win.add(&fixed);
    let view = gtk::TextView::new();
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.set_left_margin(4);
    view.set_right_margin(4);
    view.set_top_margin(2);
    let sw = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    sw.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    sw.add(&view);
    let css = gtk::CssProvider::new();
    let _ = css.load_from_data(
        b"textview, textview text, scrolledwindow, scrolledwindow viewport { background-color: transparent; border: none; box-shadow: none; }
          textview, textview text { color: #ffffff; caret-color: #ffffff; font-family: Inter; font-size: 10.5pt; }
          textview text selection { background-color: rgba(10, 132, 255, 0.65); color: #ffffff; }",
    );
    for w in [view.upcast_ref::<gtk::Widget>(), sw.upcast_ref::<gtk::Widget>()] {
        w.style_context().add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
    sw.set_no_show_all(true);
    view.show();
    fixed.put(&sw, 0, 0);
    fixed.show();
    if let Some(b) = view.buffer() {
        b.set_text(&std::fs::read_to_string(notes_path()).unwrap_or_default());
        let (st2, w2) = (st.clone(), win.clone());
        b.connect_changed(move |b| {
            let text = b.text(&b.start_iter(), &b.end_iter(), false).map(|t| t.to_string()).unwrap_or_default();
            let gen = {
                let mut s = st2.borrow_mut();
                s.dash.notes = text;
                s.dash.notes_gen += 1;
                s.dash.notes_gen
            };
            crate::redraw(&w2);
            // save half a second after the last keystroke
            let st3 = st2.clone();
            glib::timeout_add_local_once(Duration::from_millis(500), move || {
                let s = st3.borrow();
                if s.dash.notes_gen == gen {
                    let p = notes_path();
                    let tmp = format!("{p}.tmp");
                    if std::fs::write(&tmp, &s.dash.notes).is_ok() {
                        let _ = std::fs::rename(tmp, p);
                    }
                }
            });
        });
    }
    let mut s = st.borrow_mut();
    s.dash.fixed = Some(fixed);
    s.dash.notes_box = Some(sw);
    s.dash.notes_view = Some(view);
}

/// Notes card rectangle (x, y, w, h) for a dashboard drawn at main.
fn notes_rect(main: Rect) -> Rect {
    let (x, y, w, h) = main;
    let (cx, cy, cw, ch) = (x + 22.0, y + 60.0, w - 44.0, h - 78.0);
    (cx, cy, cw, ch - 30.0)
}

/// Show the notes box only on the Notes tab, once the dashboard is open.
pub fn sync_widgets(st: &S) {
    let s = st.borrow();
    let (Some(fixed), Some(sw)) = (&s.dash.fixed, &s.dash.notes_box) else { return };
    let (tw, th) = size_of(Mode::Dash);
    let settled = (s.sw.v - tw).abs() < 0.5 && (s.sh.v - th).abs() < 0.5;
    if s.dash.open && s.dash.tab == TAB_NOTES && settled {
        let (x, y, w, h) = notes_rect(s.main_rect);
        fixed.move_(sw, (x + 12.0) as i32, (y + 10.0) as i32);
        sw.set_size_request((w - 24.0) as i32, (h - 20.0) as i32);
        if !sw.is_visible() {
            sw.show();
            if let Some(v) = &s.dash.notes_view {
                v.grab_focus();
            }
        }
    } else if sw.is_visible() {
        sw.hide();
    }
}

fn seek_to(st: &S, win: &gtk::Window, x: f64) {
    let r = st.borrow().hits.iter().find(|(n, _)| n == "music:seek").map(|(_, r)| *r);
    let len = st.borrow().media.length;
    if let (Some(r), true) = (r, len > 0) {
        let frac = ((x - r.0) / r.2).clamp(0.0, 1.0);
        media_seek(st, win, (frac * len as f64) as i64);
    }
}

/// Take keyboard focus (for the calculator); the island normally never does.
fn take_focus(win: &gtk::Window) {
    win.set_accept_focus(true);
    if let Some(gw) = win.window() {
        gw.focus(gtk::current_event_time());
    }
}

/// A key typed while the calculator is open; true if it was used.
pub fn calc_key(st: &S, win: &gtk::Window, ev: &gdk::EventKey) -> bool {
    {
        let s = st.borrow();
        if !s.dash.open || s.dash.tab != TAB_CALC {
            return false;
        }
    }
    let name = ev.keyval().name().map(|n| n.to_string()).unwrap_or_default();
    let ch = ev.keyval().to_unicode();
    let k: Option<String> = match (name.as_str(), ch) {
        ("Return" | "KP_Enter", _) | (_, Some('=')) => Some("=".into()),
        ("BackSpace", _) => Some("bs".into()),
        ("Escape", _) => {
            close(st, win);
            return true;
        }
        ("Delete", _) => Some("AC".into()),
        (_, Some(c)) if c.is_ascii_digit() => Some(c.to_string()),
        (_, Some('+')) => Some("+".into()),
        (_, Some('-')) => Some("−".into()),
        (_, Some('*' | 'x' | 'X')) => Some("×".into()),
        (_, Some('/' | ':')) => Some("÷".into()),
        (_, Some('%')) => Some("%".into()),
        (_, Some('.' | ',')) => Some(".".into()),
        (_, Some(c @ ('(' | ')'))) => Some(c.to_string()),
        _ => None,
    };
    let Some(k) = k else { return false };
    st.borrow_mut().dash.calc.key(&k);
    crate::redraw(&win);
    true
}

pub fn enter(st: &S) {
    st.borrow_mut().dash.leave_gen += 1;
}

/// Is the pointer inside the dashboard right now?
fn pointer_inside(st: &S, win: &gtk::Window) -> bool {
    let Some(gw) = win.window() else { return false };
    let Some(dev) = gdk::Display::default().and_then(|d| d.default_seat()).and_then(|s| s.pointer()) else { return false };
    let (_, x, y, _) = gw.device_position(&dev);
    inside(st.borrow().main_rect, x as f64, y as f64)
}

/// The pointer left: close unless it comes back within 0.7 s.
pub fn leave(st: &S, win: &gtk::Window) {
    let id = {
        let mut s = st.borrow_mut();
        if !s.dash.open {
            return;
        }
        s.dash.leave_gen += 1;
        s.dash.leave_gen
    };
    let (st2, w2) = (st.clone(), win.clone());
    glib::timeout_add_local_once(Duration::from_millis(700), move || {
        let still = {
            let s = st2.borrow();
            s.dash.open && s.dash.leave_gen == id
        };
        if still && !pointer_inside(&st2, &w2) {
            close(&st2, &w2);
        }
    });
}

// ------------------------------------------------------------------ clicks
pub fn click(st: &S, win: &gtk::Window, name: &str, x: f64) {
    if crate::care::click(st, win, name) {
        crate::redraw(win);
        return;
    }
    match name {
        "music:seek" => seek_to(st, win, x),
        "prev" => media_command(st, win, "Previous"),
        "play" => media_command(st, win, "PlayPause"),
        "next" => media_command(st, win, "Next"),
        "cal:prev" => st.borrow_mut().dash.cal_off -= 1,
        "cal:next" => st.borrow_mut().dash.cal_off += 1,
        "dark" => cycle_display("appearance", &["light", "dark", "auto"]),
        "night" => cycle_display("nightshift", &["0", "1", "auto"]),
        "focus" => {
            let (session, dnd) = {
                let s = st.borrow();
                (s.clock.focus && s.clock.running(), s.dash.dnd)
            };
            if dnd && !session {
                // Do Not Disturb left on from before: this turns it off
                spawn("xfconf-query", &["-c", "xfce4-notifyd", "-p", "/do-not-disturb", "-n", "-t", "bool", "-s", "false"]);
                st.borrow_mut().dash.dnd = false;
            } else {
                crate::toggle_focus(st, win);
            }
        }
        "shot" => {
            close(st, win);
            let tool = format!("{}/.local/bin/mac-screenshot", home());
            glib::timeout_add_local_once(Duration::from_millis(700), move || spawn(&tool, &["full"]));
        }
        "settings" => {
            close(st, win);
            spawn("xfce4-settings-manager", &[]);
        }
        "power" => {
            close(st, win);
            spawn("xfce4-session-logout", &[]);
        }
        n if n.starts_with("tab:") => select_tab(st, win, n[4..].parse().unwrap_or(0)),
        // timer tab
        n if n.starts_with("tmode:") => {
            {
                let mut s = st.borrow_mut();
                s.clock.reset();
                s.focus_held = 0;
                s.clock.stopwatch = n == "tmode:1";
                let focus = n == "tmode:2";
                if focus != s.clock.focus {
                    s.clock.set = if focus { s.cfg.focus_minutes as u64 * 60 } else { 300 };
                }
                s.clock.focus = focus;
            }
            crate::timer_changed(st, win);
        }
        n if n.starts_with("tset:") => {
            {
                let mut s = st.borrow_mut();
                s.clock.reset();
                s.clock.set = n[5..].parse().unwrap_or(300);
            }
            crate::timer_changed(st, win);
        }
        "tbtn:go" => {
            {
                let mut s = st.borrow_mut();
                if s.clock.running() { s.clock.pause() } else { s.clock.start() }
            }
            crate::timer_changed(st, win);
        }
        "tbtn:reset" => {
            {
                let mut s = st.borrow_mut();
                s.clock.reset();
                s.focus_held = 0;
            }
            crate::timer_changed(st, win);
        }
        // alerts tab
        "alerts:clear" => crate::notify::clear(st, win),
        n if n.starts_with("alert:") => {
            let id = n[6..].parse::<usize>().ok().and_then(|i| st.borrow().inbox.list.get(i).map(|n| n.id));
            if let Some(id) = id {
                if crate::notify::activate(st, win, id) {
                    close(st, win);
                }
            }
        }
        "calc:copy" => {
            let r = st.borrow().dash.calc.display();
            close(st, win);
            gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&r);
        }
        n if n.starts_with("calc:") => {
            st.borrow_mut().dash.calc.key(&n[5..]);
            take_focus(win);
        }
        "shelf:clear" => {
            shelf::clear();
            st.borrow_mut().dash.shelf.clear();
        }
        n if n.starts_with("shelf:") => {
            let p = n[6..].parse::<usize>().ok().and_then(|i| st.borrow().dash.shelf.get(i).cloned());
            if let Some(p) = p {
                close(st, win);
                shelf::copy_files(&[p]);
            }
        }
        n if n.starts_with("clip:") => {
            let t = n[5..].parse::<usize>().ok().and_then(|i| st.borrow().dash.clips.get(i).cloned());
            if let Some(t) = t {
                close(st, win);
                gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&t);
            }
        }
        n if n.starts_with("wall:") => {
            let p = n[5..].parse::<usize>().ok().and_then(|i| st.borrow().dash.walls.get(i).cloned());
            if let Some(p) = p {
                st.borrow_mut().dash.current_wall = p.clone();
                std::thread::spawn(move || {
                    for prop in wall_props() {
                        let _ = Command::new("xfconf-query").args(["-c", "xfce4-desktop", "-p", &prop, "-s", &p]).output();
                    }
                });
            }
        }
        _ => {}
    }
    crate::redraw(&win);
    // toggles change files that are read back a moment later
    let w2 = win.clone();
    glib::timeout_add_local_once(Duration::from_millis(400), move || crate::redraw(&w2));
}

// ------------------------------------------------------------------ drawing
fn card(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    rounded(cr, x, y, w, h, 18.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.07 * a);
    let _ = cr.fill();
}

fn icon_button(cr: &cairo::Context, s: &mut State, name: &str, icon: &str, x: f64, y: f64, size: f64, a: f64) {
    cr.new_path(); // text leaves a current point; an arc would draw a line from it
    cr.arc(x + size / 2.0, y + size / 2.0, size / 2.0, 0.0, 2.0 * PI);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.10 * a);
    let _ = cr.fill();
    draw_icon(cr, icon, x + (size - 16.0) / 2.0, y + (size - 16.0) / 2.0, a, 16);
    s.hits.push((name.to_string(), (x, y, size, size)));
}

/// An image filling (and cropped to) a rounded rectangle.
fn draw_cover(cr: &cairo::Context, pb: &Pixbuf, x: f64, y: f64, w: f64, h: f64, r: f64, a: f64) {
    let _ = cr.save();
    rounded(cr, x, y, w, h, r);
    cr.clip();
    let (pw, ph) = (pb.width() as f64, pb.height() as f64);
    let sc = (w / pw).max(h / ph);
    cr.translate(x + (w - pw * sc) / 2.0, y + (h - ph * sc) / 2.0);
    cr.scale(sc, sc);
    cr.set_source_pixbuf(pb, 0.0, 0.0);
    let _ = cr.paint_with_alpha(a);
    let _ = cr.restore();
}

#[allow(clippy::too_many_arguments)]
pub fn draw(st: &S, win: &gtk::Window, s: &mut State, cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    // tab bar
    let font = "Inter Semi-Bold 9.5";
    let tws: Vec<f64> = TABS.iter().map(|t| make_layout(cr, t, font).pixel_size().0 as f64 + 18.0).collect();
    let total: f64 = tws.iter().sum();
    // centered, but never under the two buttons on the right
    let (mut tx, ty) = (x + ((w - total) / 2.0).min(w - 104.0 - total).max(16.0), y + 16.0);
    rounded(cr, tx - 3.0, ty - 3.0, total + 6.0, 34.0, 17.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.07 * a);
    let _ = cr.fill();
    for (i, t) in TABS.iter().enumerate() {
        if i == s.dash.tab {
            rounded(cr, tx, ty, tws[i], 28.0, 14.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.18 * a);
            let _ = cr.fill();
        }
        let col = if i == s.dash.tab { WHITE } else { GRAY };
        text(cr, t, tx, ty + 6.0, tws[i], font, col, a, pango::Alignment::Center);
        s.hits.push((format!("tab:{i}"), (tx, ty, tws[i], 28.0)));
        // a red dot on Alerts for notifications not seen yet
        if i == TAB_ALERTS && s.inbox.unread > 0 && i != s.dash.tab {
            cr.new_path();
            cr.arc(tx + tws[i] - 7.0, ty + 7.0, 3.0, 0.0, 2.0 * PI);
            cr.set_source_rgba(RED.0, RED.1, RED.2, a);
            let _ = cr.fill();
        }
        tx += tws[i];
    }
    icon_button(cr, s, "settings", "emblem-system-symbolic", x + w - 92.0, ty - 1.0, 30.0, a);
    icon_button(cr, s, "power", "system-shutdown-symbolic", x + w - 54.0, ty - 1.0, 30.0, a);

    let (cx, cy, cw, ch) = (x + 22.0, y + 60.0, w - 44.0, h - 78.0);
    match s.dash.tab {
        0 => home_tab(st, win, s, cr, cx, cy, cw, ch, a),
        TAB_MUSIC => music_tab(st, win, s, cr, cx, cy, cw, ch, a),
        TAB_CLIPBOARD => clipboard_tab(s, cr, cx, cy, cw, ch, a),
        TAB_CALC => calc_tab(s, cr, cx, cy, cw, ch, a),
        TAB_NOTES => notes_tab(s, cr, cx, cy, cw, ch, a),
        TAB_TIMER => timer_tab(s, cr, cx, cy, cw, ch, a),
        TAB_ALERTS => alerts_tab(s, cr, cx, cy, cw, ch, a),
        TAB_HEALTH => crate::care::health_tab(s, cr, cx, cy, cw, ch, a),
        _ => walls_tab(s, cr, cx, cy, cw, ch, a),
    }
}

#[allow(clippy::too_many_arguments)]
fn home_tab(st: &S, win: &gtk::Window, s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    let lw = 290.0;
    let (rx, rw) = (cx + lw + 12.0, cw - lw - 12.0);
    let now = glib::DateTime::now_local().ok();
    let fmt = |f: &str| now.as_ref().and_then(|d| d.format(f).ok()).map(|g| g.to_string()).unwrap_or_default();

    // clock + weather
    card(cr, cx, cy, lw, 118.0, a);
    text(cr, &fmt("%H.%M"), cx + 18.0, cy + 10.0, 150.0, "Inter Light 30", WHITE, a, pango::Alignment::Left);
    text(cr, &fmt("%A, %-d %B"), cx + 18.0, cy + 60.0, lw - 36.0, "Inter 10", WHITE, 0.9 * a, pango::Alignment::Left);
    match &s.dash.weather {
        Some((temp, cond, place)) => {
            draw_icon(cr, weather_icon(cond), cx + lw - 112.0, cy + 18.0, a, 24);
            text(cr, temp, cx + lw - 82.0, cy + 15.0, 66.0, "Inter Semi-Bold 17", WHITE, a, pango::Alignment::Left);
            let line = if place.is_empty() { cond.clone() } else { format!("{cond} · {place}") };
            text(cr, &line, cx + 18.0, cy + 84.0, lw - 36.0, "Inter 10", GRAY, a, pango::Alignment::Left);
        }
        None => text(cr, "Weather loading…", cx + 18.0, cy + 84.0, lw - 36.0, "Inter 10", GRAY, a, pango::Alignment::Left),
    }

    // media
    let my = cy + 128.0;
    card(cr, cx, my, lw, 92.0, a);
    if s.media_on() {
        let art = art_pixbuf(st, win, s, 128);
        draw_pixbuf(cr, &art, cx + 14.0, my + 16.0, 60.0, 12.0, a);
        text(cr, &s.media.title.clone(), cx + 88.0, my + 14.0, lw - 102.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
        let sub = if s.media.artist.is_empty() { s.media.app.clone() } else { s.media.artist.clone() };
        text(cr, &sub, cx + 88.0, my + 32.0, lw - 102.0, "Inter 9", GRAY, a, pango::Alignment::Left);
        let playing = s.media.status == "Playing";
        draw_controls(cr, &mut s.hits, cx + 88.0 + (lw - 102.0) / 2.0, my + 68.0, 44.0, 0.7, playing, a);
    } else {
        draw_icon(cr, "audio-x-generic-symbolic", cx + 18.0, my + 35.0, 0.6 * a, 22);
        text(cr, "Nothing playing", cx + 52.0, my + 36.0, lw - 70.0, "Inter 10", GRAY, a, pango::Alignment::Left);
    }

    // quick toggles
    let ty = cy + 230.0;
    card(cr, cx, ty, lw, ch - 230.0, a);
    let disp = &s.display;
    let state = |k: &str, on: &str| match disp.get(k).map(String::as_str) {
        Some(v) if v == on => 1.0,
        Some("auto") => 0.45,
        _ => 0.0,
    };
    // Focus: the same focus session as the Timer tab and Shell Bot's menu
    let focusing = s.clock.focus && s.clock.running();
    let focus_label = if focusing { format!("Focus {}", s.clock.short()) } else { "Focus".to_string() };
    let toggles = [
        ("dark", "weather-clear-night-symbolic", "Dark Mode", state("appearance", "dark")),
        ("night", "night-light-symbolic", "Night Shift", state("nightshift", "1")),
        ("focus", "notifications-disabled-symbolic", focus_label.as_str(), if focusing || s.dash.dnd { 1.0 } else { 0.0 }),
        ("shot", "camera-photo-symbolic", "Screenshot", 0.0),
    ];
    let colw = lw / 4.0;
    for (i, (name, icon, label, on)) in toggles.iter().enumerate() {
        let bx = cx + colw * i as f64 + (colw - 40.0) / 2.0;
        cr.new_path();
        cr.arc(bx + 20.0, ty + 32.0, 20.0, 0.0, 2.0 * PI);
        if *on > 0.0 {
            cr.set_source_rgba(BLUE.0, BLUE.1, BLUE.2, on * a);
        } else {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.12 * a);
        }
        let _ = cr.fill();
        draw_icon(cr, icon, bx + 11.0, ty + 23.0, a, 18);
        let lab = if (*on - 0.45).abs() < 0.01 { format!("{label} · Auto") } else { label.to_string() };
        text(cr, &lab, cx + colw * i as f64, ty + 58.0, colw, "Inter 8", GRAY, a, pango::Alignment::Center);
        s.hits.push((name.to_string(), (bx, ty + 12.0, 40.0, 40.0)));
    }

    // calendar
    card(cr, rx, cy, rw, 204.0, a);
    if let Some(today) = now.clone() {
        let month = today.add_months(s.dash.cal_off).unwrap_or_else(|_| today.clone());
        if let Ok(first) = glib::DateTime::from_local(month.year(), month.month(), 1, 0, 0, 0.0) {
            let title = first.format("%B %Y").map(|g| g.to_string()).unwrap_or_default();
            text(cr, &title, rx + 16.0, cy + 13.0, rw - 100.0, "Inter Semi-Bold 10", WHITE, a, pango::Alignment::Left);
            icon_button(cr, s, "cal:prev", "go-previous-symbolic", rx + rw - 72.0, cy + 9.0, 26.0, a);
            icon_button(cr, s, "cal:next", "go-next-symbolic", rx + rw - 40.0, cy + 9.0, 26.0, a);
            let days = first.add_months(1).map(|n| n.difference(&first).as_days()).unwrap_or(30);
            let lead = first.day_of_week() - 1; // Monday first
            let colw = (rw - 20.0) / 7.0;
            for (i, d) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
                text(cr, d, rx + 10.0 + colw * i as f64, cy + 44.0, colw, "Inter Semi-Bold 8", GRAY, a, pango::Alignment::Center);
            }
            let is_this_month = s.dash.cal_off == 0;
            for day in 1..=days as i32 {
                let cell = lead + day - 1;
                let (col, row) = ((cell % 7) as f64, (cell / 7) as f64);
                let dx = rx + 10.0 + colw * col;
                let dy = cy + 62.0 + row * 23.0;
                if is_this_month && day == today.day_of_month() {
                    cr.new_path();
                    cr.arc(dx + colw / 2.0, dy + 8.5, 10.5, 0.0, 2.0 * PI);
                    cr.set_source_rgba(RED.0, RED.1, RED.2, a);
                    let _ = cr.fill();
                }
                text(cr, &day.to_string(), dx, dy, colw, "Inter 9", WHITE, a, pango::Alignment::Center);
            }
        }
    }

    // system monitor
    let sy = cy + 214.0;
    card(cr, rx, sy, rw, ch - 214.0, a);
    let vals = [("CPU", s.dash.cpu), ("Memory", s.dash.ram), ("Disk", s.dash.disk)];
    let colw = rw / 3.0;
    for (i, (label, v)) in vals.iter().enumerate() {
        let (ox, oy) = (rx + colw * (i as f64 + 0.5), sy + 40.0);
        cr.set_line_width(6.0);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.new_path();
        cr.arc(ox, oy, 24.0, 0.0, 2.0 * PI);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.13 * a);
        let _ = cr.stroke();
        let col = if *v < 0.6 { GREEN } else if *v < 0.85 { ORANGE } else { RED };
        if *v > 0.005 {
            cr.new_path();
            cr.arc(ox, oy, 24.0, -PI / 2.0, -PI / 2.0 + 2.0 * PI * v);
            cr.set_source_rgba(col.0, col.1, col.2, a);
            let _ = cr.stroke();
        }
        text(cr, &format!("{:.0}%", v * 100.0), ox - 24.0, oy - 8.0, 48.0, "Inter Semi-Bold 9", WHITE, a, pango::Alignment::Center);
        text(cr, label, ox - colw / 2.0, oy + 30.0, colw, "Inter 8", GRAY, a, pango::Alignment::Center);
    }
}

#[allow(clippy::too_many_arguments)]
fn clipboard_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    // the Shelf: files, drag them out or click to copy
    let shelf = s.dash.shelf.clone();
    let head = if shelf.is_empty() { "Shelf".to_string() } else { format!("Shelf · {}", shelf.len()) };
    text(cr, &head, cx + 4.0, cy - 2.0, 200.0, "Inter Semi-Bold 9", GRAY, a, pango::Alignment::Left);
    if shelf.is_empty() {
        card(cr, cx, cy + 18.0, cw, 92.0, a);
        draw_icon(cr, "folder-download-symbolic", cx + cw / 2.0 - 11.0, cy + 36.0, 0.7 * a, 22);
        text(cr, "Drag files onto the island, or copy them in Finder", cx, cy + 66.0, cw, "Inter 9", GRAY, a, pango::Alignment::Center);
    } else {
        text(cr, "Clear", cx + cw - 64.0, cy - 2.0, 60.0, "Inter Semi-Bold 9", GRAY, a, pango::Alignment::Right);
        s.hits.push(("shelf:clear".into(), (cx + cw - 64.0, cy - 4.0, 64.0, 20.0)));
        let tile = 74.0;
        let per_row = ((cw + 12.0) / (tile + 12.0)).floor() as usize;
        for (i, p) in shelf.iter().enumerate().take(per_row) {
            let (x, y) = (cx + i as f64 * (tile + 12.0), cy + 18.0);
            card(cr, x, y, tile, tile, a);
            match shelf_thumb(s, p, 48) {
                Some(pb) if shelf::is_image(p) => draw_cover(cr, &pb, x, y, tile, tile, 14.0, a),
                Some(pb) => {
                    let (iw, ih) = (pb.width() as f64, pb.height() as f64);
                    cr.set_source_pixbuf(&pb, x + (tile - iw) / 2.0, y + (tile - ih) / 2.0);
                    let _ = cr.paint_with_alpha(a);
                }
                None => draw_icon(cr, "text-x-generic-symbolic", x + tile / 2.0 - 11.0, y + tile / 2.0 - 11.0, a, 22),
            }
            text(cr, &shelf::name(p), x - 4.0, y + tile + 3.0, tile + 8.0, "Inter 8", GRAY, a, pango::Alignment::Center);
            s.hits.push((format!("shelf:{i}"), (x, y, tile, tile)));
        }
    }

    // copied text
    let ty = cy + 130.0;
    text(cr, "Text", cx + 4.0, ty - 2.0, 200.0, "Inter Semi-Bold 9", GRAY, a, pango::Alignment::Left);
    if s.dash.clips.is_empty() {
        text(cr, "Nothing copied yet", cx, ty + 40.0, cw, "Inter 10", GRAY, a, pango::Alignment::Center);
        return;
    }
    let rows = ((ch - 148.0 + 6.0) / 40.0).floor().max(0.0) as usize;
    let clips: Vec<String> = s.dash.clips.iter().take(rows).cloned().collect();
    for (i, c) in clips.iter().enumerate() {
        let ry = ty + 18.0 + 40.0 * i as f64;
        card(cr, cx, ry, cw, 34.0, a);
        draw_icon(cr, "edit-copy-symbolic", cx + 14.0, ry + 9.0, 0.7 * a, 16);
        let one: String = c.split_whitespace().collect::<Vec<_>>().join(" ");
        text(cr, &one, cx + 42.0, ry + 8.0, cw - 58.0, "Inter 10", WHITE, a, pango::Alignment::Left);
        s.hits.push((format!("clip:{i}"), (cx, ry, cw, 34.0)));
    }
}

#[allow(clippy::too_many_arguments)]
fn calc_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    // display
    let dw = 250.0;
    card(cr, cx, cy, dw, ch, a);
    for (i, (e, r)) in s.dash.calc.history.iter().enumerate().take(4) {
        text(cr, &format!("{e} = {r}"), cx + 14.0, cy + 14.0 + i as f64 * 20.0, dw - 28.0, "Inter 9", GRAY, a * (1.0 - i as f64 * 0.2), pango::Alignment::Right);
    }
    let expr = s.dash.calc.expr.clone();
    let shown = s.dash.calc.display();
    if !s.dash.calc.preview().is_empty() {
        text(cr, &expr, cx + 14.0, cy + ch - 104.0, dw - 28.0, "Inter 11", GRAY, a, pango::Alignment::Right);
    }
    let font = if shown.chars().count() > 11 { "Inter Light 20" } else { "Inter Light 30" };
    text(cr, &shown, cx + 14.0, cy + ch - 84.0, dw - 28.0, font, WHITE, a, pango::Alignment::Right);
    rounded(cr, cx + 14.0, cy + ch - 38.0, 66.0, 26.0, 13.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.12 * a);
    let _ = cr.fill();
    text(cr, "Copy", cx + 14.0, cy + ch - 33.0, 66.0, "Inter Semi-Bold 9", WHITE, a, pango::Alignment::Center);
    s.hits.push(("calc:copy".into(), (cx + 14.0, cy + ch - 38.0, 66.0, 26.0)));
    text(cr, "Keyboard works too", cx + 88.0, cy + ch - 32.0, dw - 102.0, "Inter 8", GRAY, a, pango::Alignment::Right);

    // keypad
    let (kx, kw) = (cx + dw + 12.0, cw - dw - 12.0);
    let rows: [[&str; 4]; 5] = [["AC", "bs", "%", "÷"], ["7", "8", "9", "×"], ["4", "5", "6", "−"], ["1", "2", "3", "+"], ["0", "", ".", "="]];
    let colw = kw / 4.0;
    let (bh, pitch) = (46.0, (ch - 46.0) / 4.0);
    for (r, row) in rows.iter().enumerate() {
        for (c, key) in row.iter().enumerate() {
            if key.is_empty() {
                continue; // "0" spans two columns
            }
            let wide = *key == "0";
            let bw = if wide { colw * 2.0 - 8.0 } else { colw - 8.0 };
            let (bx, by) = (kx + c as f64 * colw + 4.0, cy + r as f64 * pitch);
            rounded(cr, bx, by, bw, bh, bh / 2.0);
            let op = ["÷", "×", "−", "+", "="].contains(key);
            let func = ["AC", "bs", "%"].contains(key);
            if op {
                cr.set_source_rgba(ORANGE.0, ORANGE.1, ORANGE.2, a);
            } else {
                cr.set_source_rgba(1.0, 1.0, 1.0, if func { 0.28 } else { 0.13 } * a);
            }
            let _ = cr.fill();
            if *key == "bs" {
                draw_icon(cr, "edit-clear-symbolic", bx + bw / 2.0 - 9.0, by + bh / 2.0 - 9.0, a, 18);
            } else {
                let f = if op { "Inter Semi-Bold 15" } else { "Inter 13" };
                let lay = make_layout(cr, key, f);
                let lh = lay.pixel_size().1 as f64;
                text(cr, key, bx, by + (bh - lh) / 2.0, bw, f, WHITE, a, pango::Alignment::Center);
            }
            s.hits.push((format!("calc:{key}"), (bx, by, bw, bh)));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn notes_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    // the text box itself is a real GtkTextView placed over this card
    let (_, _, _, bh) = notes_rect((cx - 22.0, cy - 60.0, cw + 44.0, ch + 78.0));
    card(cr, cx, cy, cw, bh, a);
    if s.dash.notes.is_empty() {
        text(cr, "Start typing…", cx + 18.0, cy + 12.0, cw - 36.0, "Inter 10.5", GRAY, a, pango::Alignment::Left);
    }
    text(cr, "Saved automatically · ~/.config/macbar/notes.txt", cx + 4.0, cy + bh + 9.0, cw - 8.0, "Inter 8", GRAY, a, pango::Alignment::Left);
}

#[allow(clippy::too_many_arguments)]
fn music_tab(st: &S, win: &gtk::Window, s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    if !s.media_on() {
        draw_icon(cr, "audio-x-generic-symbolic", cx + cw / 2.0 - 16.0, cy + ch / 2.0 - 44.0, 0.6 * a, 32);
        text(cr, "Nothing playing", cx, cy + ch / 2.0, cw, "Inter Semi-Bold 11", WHITE, a, pango::Alignment::Center);
        text(cr, "Play music or a video in Firefox, Brave or a music app", cx, cy + ch / 2.0 + 22.0, cw, "Inter 9", GRAY, a, pango::Alignment::Center);
        return;
    }
    let art = 200.0;
    let ay = cy + (ch - art) / 2.0 - 4.0;
    let pb = art_pixbuf(st, win, s, 256);
    draw_pixbuf(cr, &pb, cx + 8.0, ay, art, 22.0, a);
    let (rx, rw) = (cx + art + 34.0, cw - art - 42.0);
    let app = s.media.app.replace(['-', '_'], " ").to_uppercase();
    text(cr, &app, rx, ay + 8.0, rw - 40.0, "Inter Semi-Bold 8", GRAY, a, pango::Alignment::Left);
    let playing = s.media.status == "Playing";
    draw_wave(cr, playing, rx + rw - 26.0, ay + 4.0, 18.0, a);
    text(cr, &s.media.title.clone(), rx, ay + 28.0, rw, "Inter Semi-Bold 16", WHITE, a, pango::Alignment::Left);
    let artist = s.media.artist.clone();
    text(cr, &artist, rx, ay + 60.0, rw, "Inter 11", GRAY, a, pango::Alignment::Left);

    // progress: click to jump
    let py = ay + 124.0;
    let (len, pos) = (s.media.length, s.media.position());
    rounded(cr, rx, py, rw, 6.0, 3.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22 * a);
    let _ = cr.fill();
    if len > 0 {
        rounded(cr, rx, py, (rw * (pos as f64 / len as f64).min(1.0)).max(6.0), 6.0, 3.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, a);
        let _ = cr.fill();
        text(cr, &mmss(pos), rx, py + 12.0, 80.0, "Inter 9", GRAY, a, pango::Alignment::Left);
        text(cr, &format!("-{}", mmss(len - pos)), rx + rw - 80.0, py + 12.0, 80.0, "Inter 9", GRAY, a, pango::Alignment::Right);
        s.hits.push(("music:seek".into(), (rx, py - 9.0, rw, 24.0)));
    }
    draw_controls(cr, &mut s.hits, rx + rw / 2.0, ay + 182.0, 72.0, 1.25, playing, a);
}

#[allow(clippy::too_many_arguments)]
const PRESETS: [(u64, &str); 6] = [(60, "1 min"), (180, "3 min"), (300, "5 min"), (600, "10 min"), (900, "15 min"), (1500, "25 min")];
const FOCUS_PRESETS: [(u64, &str); 4] = [(900, "15 min"), (1500, "25 min"), (2700, "45 min"), (3000, "50 min")];

#[allow(clippy::too_many_arguments)]
fn timer_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    // Timer | Stopwatch | Focus
    let (sw, sx) = (330.0, cx + (cw - 330.0) / 2.0);
    let seg = (sw - 6.0) / 3.0;
    rounded(cr, sx, cy, sw, 30.0, 15.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.07 * a);
    let _ = cr.fill();
    let mode = if s.clock.focus { 2 } else if s.clock.stopwatch { 1 } else { 0 };
    for (i, t) in ["Timer", "Stopwatch", "Focus"].iter().enumerate() {
        let bx = sx + 3.0 + i as f64 * seg;
        let on = mode == i;
        if on {
            rounded(cr, bx, cy + 3.0, seg, 24.0, 12.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.18 * a);
            let _ = cr.fill();
        }
        text(cr, t, bx, cy + 8.0, seg, "Inter Semi-Bold 9.5", if on { WHITE } else { GRAY }, a, pango::Alignment::Center);
        s.hits.push((format!("tmode:{i}"), (bx, cy + 3.0, seg, 24.0)));
    }
    // the time, big
    let col = crate::timer_color(s);
    let big = s.clock.long();
    let ty = cy + 52.0;
    text(cr, &big, cx, ty, cw, "Inter Light 50", if s.clock.live() { col } else { WHITE }, a, pango::Alignment::Center);
    if !s.clock.stopwatch {
        let (bw, bx, by) = (300.0, cx + (cw - 300.0) / 2.0, ty + 76.0);
        rounded(cr, bx, by, bw, 4.0, 2.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.15 * a);
        let _ = cr.fill();
        if s.clock.live() {
            rounded(cr, bx, by, bw * s.clock.progress(), 4.0, 2.0);
            cr.set_source_rgba(col.0, col.1, col.2, a);
            let _ = cr.fill();
        }
    }
    crate::mark_live((cx, ty - 2.0, cw, 86.0));
    // presets, before the timer starts
    if s.clock.focus && !s.clock.live() {
        text(cr, "Notifications wait in Alerts until the session ends", cx, ty + 100.0, cw, "Inter 9", GRAY, a, pango::Alignment::Center);
    }
    if !s.clock.stopwatch && !s.clock.live() {
        let (pw, gap) = (74.0, 8.0);
        let list: &[(u64, &str)] = if s.clock.focus { &FOCUS_PRESETS } else { &PRESETS };
        let mut px = cx + (cw - (list.len() as f64 * (pw + gap) - gap)) / 2.0;
        let py = ty + if s.clock.focus { 122.0 } else { 94.0 };
        for &(secs, label) in list {
            let on = s.clock.set == secs;
            rounded(cr, px, py, pw, 30.0, 15.0);
            if on {
                cr.set_source_rgba(ORANGE.0, ORANGE.1, ORANGE.2, 0.25 * a);
            } else {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.08 * a);
            }
            let _ = cr.fill();
            text(cr, label, px, py + 8.0, pw, "Inter Semi-Bold 9", if on { ORANGE } else { WHITE }, a, pango::Alignment::Center);
            s.hits.push((format!("tset:{secs}"), (px, py, pw, 30.0)));
            px += pw + gap;
        }
    }
    // Reset and Start / Pause, round like a phone's clock app
    let (d, by) = (64.0, cy + ch - 70.0);
    let (lx, rx) = (cx + cw / 2.0 - 110.0 - d / 2.0, cx + cw / 2.0 + 110.0 - d / 2.0);
    let round_btn = |cr: &cairo::Context, x: f64, label: &str, fill: (f64, f64, f64), fa: f64, fg: (f64, f64, f64)| {
        cr.new_path();
        cr.arc(x + d / 2.0, by + d / 2.0, d / 2.0, 0.0, 2.0 * PI);
        cr.set_source_rgba(fill.0, fill.1, fill.2, fa * a);
        let _ = cr.fill();
        text(cr, label, x, by + d / 2.0 - 8.0, d, "Inter Semi-Bold 10", fg, a, pango::Alignment::Center);
    };
    round_btn(cr, lx, if s.clock.stopwatch { "Reset" } else { "Cancel" }, (1.0, 1.0, 1.0), if s.clock.live() { 0.16 } else { 0.07 }, if s.clock.live() { WHITE } else { GRAY });
    s.hits.push(("tbtn:reset".into(), (lx, by, d, d)));
    let (label, c) = if s.clock.running() { ("Pause", ORANGE) } else if s.clock.live() { ("Resume", GREEN) } else { ("Start", GREEN) };
    round_btn(cr, rx, label, c, 0.25, c);
    s.hits.push(("tbtn:go".into(), (rx, by, d, d)));
}

#[allow(clippy::too_many_arguments)]
fn alerts_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    let n = s.inbox.list.len();
    text(cr, &format!("Notifications · {n}"), cx, cy - 2.0, 200.0, "Inter Semi-Bold 9", GRAY, a, pango::Alignment::Left);
    if n > 0 {
        text(cr, "Clear", cx + cw - 64.0, cy - 2.0, 60.0, "Inter Semi-Bold 9", GRAY, a, pango::Alignment::Right);
        s.hits.push(("alerts:clear".into(), (cx + cw - 64.0, cy - 4.0, 64.0, 20.0)));
    }
    let mut y = cy + 20.0;
    if s.dash.dnd {
        text(cr, "Focus is on: new notifications wait here, without banners", cx, y, cw, "Inter 9", ORANGE, a, pango::Alignment::Left);
        y += 22.0;
    }
    if n == 0 {
        draw_icon(cr, "notifications-symbolic", cx + cw / 2.0 - 16.0, cy + 90.0, 0.5 * a, 32);
        text(cr, "No notifications", cx, cy + 132.0, cw, "Inter 10", GRAY, a, pango::Alignment::Center);
        return;
    }
    let row = 52.0;
    let fit = (((cy + ch) - y + 8.0) / (row + 8.0)).floor().max(0.0) as usize;
    for i in 0..n.min(fit) {
        let note = &s.inbox.list[i];
        card(cr, cx, y, cw, row, a);
        let (ix, iy) = (cx + 12.0, y + 10.0);
        match &note.icon {
            Some(pb) => draw_pixbuf(cr, &Some(pb.clone()), ix, iy, 32.0, 8.0, a),
            None => draw_icon(cr, "preferences-system-notifications-symbolic", ix + 8.0, iy + 8.0, a, 16),
        }
        let tx = cx + 56.0;
        let meta = if note.app.is_empty() { note.time.clone() } else { format!("{} · {}", note.app, note.time) };
        let mw = (make_layout(cr, &meta, "Inter 8.5").pixel_size().0 as f64 + 4.0).min(160.0);
        text(cr, &note.summary, tx, y + 9.0, cw - 70.0 - mw, "Inter Semi-Bold 10", if note.critical { RED } else { WHITE }, a, pango::Alignment::Left);
        text(cr, &meta, cx + cw - 12.0 - mw, y + 10.0, mw, "Inter 8.5", GRAY, a, pango::Alignment::Right);
        text(cr, note.body.lines().next().unwrap_or(""), tx, y + 27.0, cw - 70.0, "Inter 9.5", GRAY, a, pango::Alignment::Left);
        s.hits.push((format!("alert:{i}"), (cx, y, cw, row)));
        y += row + 8.0;
    }
    if n > fit {
        text(cr, &format!("+{} more", n - fit), cx, cy + ch - 12.0, cw, "Inter 8.5", GRAY, a, pango::Alignment::Center);
    }
}

fn walls_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, _ch: f64, a: f64) {
    let (cols, gap) = (4usize, 12.0);
    let tw = (cw - gap * (cols as f64 - 1.0)) / cols as f64;
    let th = (tw * 0.625).round();
    preload_walls(s);
    let walls = s.dash.walls.clone();
    for (i, p) in walls.iter().enumerate().take(8) {
        let (col, row) = ((i % cols) as f64, (i / cols) as f64);
        let (x, y) = (cx + col * (tw + gap), cy + 6.0 + row * (th + 40.0));
        let pb = s.dash.thumbs.get(p).cloned().flatten();
        match pb {
            Some(pb) => draw_cover(cr, &pb, x, y, tw, th, 12.0, a),
            None => card(cr, x, y, tw, th, a),
        }
        let file = |x: &str| std::path::Path::new(x).file_name().map(|n| n.to_os_string());
        if file(p) == file(&s.dash.current_wall) {
            rounded(cr, x - 2.0, y - 2.0, tw + 4.0, th + 4.0, 14.0);
            cr.set_line_width(2.5);
            cr.set_source_rgba(1.0, 1.0, 1.0, a);
            let _ = cr.stroke();
        }
        let name = std::path::Path::new(p).file_stem().map(|n| n.to_string_lossy().replace('-', " ")).unwrap_or_default();
        text(cr, &name, x, y + th + 7.0, tw, "Inter 8", GRAY, a, pango::Alignment::Center);
        s.hits.push((format!("wall:{i}"), (x, y, tw, th)));
    }
}

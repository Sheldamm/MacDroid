//! `dynamic-island --settings`: the settings window.
//!
//! It writes ~/.config/macbar/island.json (the island reloads it live), turns
//! the island on or off, and sets whether it starts at login. It runs as its
//! own process and never takes the island's single-instance lock.

use super::*;

const COLORS: [&str; 8] = ["white", "blue", "mint", "green", "purple", "pink", "orange", "yellow"];

/// What `--robot` can show: (name, label).
const EXPRESSIONS: &[(&str, &str)] = &[
    ("hello", "Say hello"),
    ("birthday", "Birthday party"),
    ("climb", "Climb onto a window"),
    ("stand", "Stand-up reminder"),
    ("pet", "Being petted"),
    ("sit", "Sit down"),
    ("phone", "Look at its screen"),
    ("polish", "Wipe its face"),
    ("happy", "Happy"),
    ("giggle", "Giggle"),
    ("surprised", "Surprised"),
    ("shy", "Shy"),
    ("dizzy", "Dizzy"),
    ("proud", "Proud"),
    ("blink", "Blink"),
    ("glance", "Glance"),
    ("look", "Look around"),
    ("yawn", "Yawn"),
    ("stretch", "Stretch"),
    ("wakeup", "Wake up"),
    ("sleepy", "Sleepy"),
    ("sleep", "Asleep"),
    ("hot", "Hot"),
    ("tired", "Tired"),
    ("focus", "Focus"),
    ("music", "Music"),
    ("charged", "Charged"),
    ("water", "Water reminder"),
    ("eyebreak", "Eye break"),
    ("rain", "Umbrella"),
    ("read", "Read a book"),
    ("draw", "Draw"),
    ("coffee", "Morning coffee"),
    ("ball", "Keepy-uppy"),
    ("plant", "Water its plant"),
    ("whistle", "Whistle"),
    ("sneeze", "Sneeze"),
    ("stars", "Stargaze"),
    ("ponder", "Get an idea"),
    ("pick", "Find something"),
];

/// The English label of an expression `--robot` can show ("happy" -> "Happy").
pub(crate) fn expression_label(name: &str) -> Option<&'static str> {
    EXPRESSIONS.iter().find(|(n, _)| *n == name).map(|(_, l)| *l)
}

fn conf() -> serde_json::Value {
    std::fs::read_to_string(conf_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(|v: &serde_json::Value| v.is_object()).unwrap_or_else(|| serde_json::json!({}))
}

/// Change one event switch (events.<key>) in island.json.
fn set_event(key: &str, on: bool) {
    let path = conf_path();
    let mut v = conf();
    if !v["events"].is_object() {
        v["events"] = serde_json::json!({});
    }
    v["events"][key] = serde_json::Value::Bool(on);
    write_conf(&path, &v);
}

fn write_conf(path: &str, v: &serde_json::Value) {
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, serde_json::to_string_pretty(v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn set(key: &str, value: serde_json::Value) {
    if let Some(dir) = std::path::Path::new(&conf_path()).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    robot::set_conf(key, value);
}

/// What these settings start: the island, or (`shell-bot --settings`) Shell Bot on its own.
fn app() -> &'static str {
    if crate::buddy_mode() { "shell-bot" } else { "dynamic-island" }
}

/// The running island's (or Shell Bot's) pid (None: not running).
fn running() -> Option<i32> {
    let pid = read_trim(&format!("{}/{}.pid", run_dir(), app())).parse::<i32>().ok()?;
    (read_trim(&format!("/proc/{pid}/comm")) == app() && pid != std::process::id() as i32).then_some(pid)
}

fn island_exe() -> String {
    let local = format!("{}/.local/bin/{}", home(), app());
    if std::path::Path::new(&local).exists() {
        return local;
    }
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or(local)
}

fn start() {
    use std::os::unix::process::CommandExt;
    let mut c = Command::new(island_exe());
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: setsid() in the child only detaches it from our session.
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let _ = c.spawn();
}

fn stop() {
    if let Some(pid) = running() {
        // SAFETY: kill(2) only sends a signal; the pid is our island (checked).
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
}

fn autostart_path() -> String {
    format!("{}/.config/autostart/{}.desktop", home(), app())
}

fn autostart_on() -> bool {
    std::fs::read_to_string(autostart_path()).map_or(false, |s| !s.contains("Hidden=true"))
}

fn set_autostart(on: bool) {
    let p = autostart_path();
    if let Some(dir) = std::path::Path::new(&p).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let body = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nNoDisplay=true\n{}",
        if crate::buddy_mode() { "Shell Bot" } else { "Dynamic Island" },
        if crate::buddy_mode() { format!("env GDK_BACKEND=x11 {}", island_exe()) } else { island_exe() },
        if on { "" } else { "Hidden=true\n" }
    );
    let _ = std::fs::write(p, body);
}

struct Page {
    boxx: gtk::Box,
}

impl Page {
    fn section(&self, title: &str) {
        let l = gtk::Label::new(None);
        l.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(crate::i18n::t(title))));
        l.set_xalign(0.0);
        l.set_margin_top(12);
        self.boxx.pack_start(&l, false, false, 0);
    }

    fn frame(&self, title: &str, sub: &str, end: &impl IsA<gtk::Widget>) {
        let frame = gtk::Frame::new(None);
        let r = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        r.set_border_width(12);
        let t = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let a = gtk::Label::new(Some(crate::i18n::t(title)));
        a.set_xalign(0.0);
        let b = gtk::Label::new(None);
        b.set_markup(&format!("<small>{}</small>", glib::markup_escape_text(crate::i18n::t(sub))));
        b.set_xalign(0.0);
        b.set_line_wrap(true);
        b.style_context().add_class("dim-label");
        t.pack_start(&a, false, false, 0);
        t.pack_start(&b, false, false, 0);
        r.pack_start(&t, true, true, 0);
        end.set_valign(gtk::Align::Center);
        r.pack_end(end, false, false, 0);
        frame.add(&r);
        self.boxx.pack_start(&frame, false, false, 0);
    }

    fn switch(&self, title: &str, sub: &str, on: bool, f: impl Fn(bool) + 'static) -> gtk::Switch {
        let sw = gtk::Switch::new();
        sw.set_active(on);
        sw.connect_state_set(move |_, v| {
            f(v);
            Propagation::Proceed
        });
        self.frame(title, sub, &sw);
        sw
    }

    /// A short text box; `f` gets the text once typing pauses.
    fn entry(&self, title: &str, sub: &str, now: &str, hint: &str, f: impl Fn(String) + 'static) {
        let e = gtk::Entry::new();
        e.set_text(now);
        e.set_placeholder_text(Some(crate::i18n::t(hint)));
        e.set_width_chars(14);
        e.set_max_length(24);
        let f = Rc::new(f);
        let pending: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        e.connect_changed(move |e| {
            // write once typing pauses: the island reloads its settings on every write
            let gen = pending.get() + 1;
            pending.set(gen);
            let (f, p, t) = (f.clone(), pending.clone(), e.text().to_string());
            glib::timeout_add_local_once(Duration::from_millis(700), move || {
                if p.get() == gen {
                    f(t);
                }
            });
        });
        self.frame(title, sub, &e);
    }

    /// A drop-down: `options` are (value, label); `f` gets the chosen value.
    fn choice(&self, title: &str, sub: &str, options: Vec<(serde_json::Value, String)>, now: &serde_json::Value, f: impl Fn(serde_json::Value) + 'static) {
        let combo = gtk::ComboBoxText::new();
        for (i, (_, label)) in options.iter().enumerate() {
            combo.append(Some(&i.to_string()), crate::i18n::t(label));
        }
        combo.set_active(Some(options.iter().position(|(v, _)| v == now).unwrap_or(0) as u32));
        combo.connect_changed(move |c| {
            if let Some(i) = c.active_id().and_then(|s| s.parse::<usize>().ok()) {
                f(options[i].0.clone());
            }
        });
        self.frame(title, sub, &combo);
    }
}

fn opts_str(list: &[(&str, &str)]) -> Vec<(serde_json::Value, String)> {
    list.iter().map(|(v, l)| (serde_json::json!(v), l.to_string())).collect()
}

fn minutes(list: &[u64], off: bool) -> Vec<(serde_json::Value, String)> {
    let mut v: Vec<_> = list.iter().map(|m| (serde_json::json!(m), crate::i18n::f("{m} minutes", &[("m", &m.to_string())]))).collect();
    if off {
        v.push((serde_json::json!(0), "Off".into()));
    }
    v
}

pub fn run() {
    if gtk::init().is_err() {
        eprintln!("dynamic-island: cannot open the display");
        std::process::exit(1);
    }
    let c = conf();
    crate::i18n::set(c.get("language").and_then(|x| x.as_str()).unwrap_or("auto"));
    let b = |k: &str, d: bool| c.get(k).and_then(|x| x.as_bool()).unwrap_or(d);
    let s = |k: &str, d: &str| serde_json::json!(c.get(k).and_then(|x| x.as_str()).unwrap_or(d));
    let n = |k: &str, d: u64| serde_json::json!(c.get(k).and_then(|x| x.as_u64()).unwrap_or(d));
    let ev = |k: &str| c.get("events").and_then(|e| e.get(k)).and_then(|x| x.as_bool()).unwrap_or(true);
    let idle_now = if c.get("idle").is_none() && b("show_clock", false) { serde_json::json!("clock") } else { s("idle", "robot") };

    // Shell Bot on its own: only its own settings
    let solo = crate::buddy_mode();
    let title = if solo { "Shell Bot" } else { "Dynamic Island" };
    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_title(crate::i18n::t(title));
    win.set_default_size(500, 700);
    win.set_position(gtk::WindowPosition::Center);
    let _ = win.set_icon_from_file(format!("{}/.local/share/icons/macbar/dynamic-island.svg", home()));
    let hb = gtk::HeaderBar::new();
    hb.set_title(Some(crate::i18n::t(title)));
    hb.set_show_close_button(true);
    win.set_titlebar(Some(&hb));
    let boxx = gtk::Box::new(gtk::Orientation::Vertical, 6);
    boxx.set_border_width(20);
    let sc = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    sc.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    sc.add(&boxx);
    win.add(&sc);
    let p = Page { boxx: boxx.clone() };

    p.section(if solo { "Shell Bot" } else { "Island" });
    let run_sw = p.switch(
        if solo { "Show Shell Bot" } else { "Show the island" },
        if solo { "Turn Shell Bot on or off now" } else { "Turn the Dynamic Island on or off now" },
        running().is_some(),
        |on| {
            if on && running().is_none() {
                start();
            } else if !on {
                stop();
            }
        },
    );
    p.switch("Open at login", "Start automatically when the desktop starts", autostart_on(), set_autostart);
    p.choice(
        "Language",
        "What Shell Bot says, its menu and this window (reopen this window to see it)",
        opts_str(&[("auto", "Automatic (system language)"), ("en", "English"), ("zh", "中文")]),
        &s("language", "auto"),
        |v| set("language", v),
    );

    if !solo {
    p.section("Appearance");
    p.choice("When idle, show", "What the small pill shows when nothing happens", opts_str(&[("robot", "The robot"), ("clock_robot", "Time and robot"), ("clock", "The time"), ("none", "Nothing")]), &idle_now, |v| set("idle", v));
    p.choice(
        "Notch",
        "Over a maximized or tiled window, the island moves up into the menu bar so it covers no tabs",
        opts_str(&[("auto", "When a window is under it"), ("always", "Always"), ("never", "Never")]),
        &s("notch", "auto"),
        |v| set("notch", v),
    );
    p.switch("Hide when idle", "Only appear when something happens", b("hide_when_idle", false), |on| set("hide_when_idle", on.into()));
    p.switch("Expand media on hover", "Otherwise click the pill to expand", b("expand_on_hover", true), |on| set("expand_on_hover", on.into()));

    p.section("Shell Bot");
    }
    p.entry("Its name", "What the robot is called", c.get("bot_name").and_then(|x| x.as_str()).unwrap_or("Shell Bot"), "Shell Bot", |t| set("bot_name", t.trim().into()));
    p.entry("What it calls you", "Used when it says good morning and welcome back", c.get("user_name").and_then(|x| x.as_str()).unwrap_or(""), "Your name", |t| set("user_name", t.trim().into()));
    if !solo {
        p.switch("Shell Bot in the island", "A little robot with eyes that blink, look around and react", b("robot", true), |on| set("robot", on.into()));
    }
    let colors: Vec<_> = COLORS.iter().map(|c| (serde_json::json!(c), format!("{}{}", c[..1].to_uppercase(), &c[1..]))).collect();
    p.choice("Eye color", "The color of its eyes", colors, &s("eye_color", "white"), |v| set("eye_color", v));
    p.choice("Wears", "Something to put on", opts_str(&[("none", "Nothing"), ("glasses", "Glasses"), ("hat", "A hat"), ("headphones", "Headphones")]), &s("accessory", "none"), |v| set("accessory", v));
    for (key, title, sub, d) in [
        ("follow_cursor", "Eyes follow the pointer", "It looks where the mouse is", true),
        ("robot_sleep", "Sleepy at night", "Drowsy after 22:00 and asleep when nobody is around (move the mouse to wake it)", true),
        ("robot_music", "Nods along to music", "Shows in the pill while music plays", true),
        ("robot_reacts", "Reacts to things", "Startled by notifications, happy about copies and screenshots", true),
        ("dock_robot", "Walks along the bottom", "Shell Bot also walks along the screen's bottom and hops over the dock. Drag it anywhere; right-click it to hide", true),
        ("robot_talks", "Talks in bubbles", "Shell Bot says notifications and reminders in a speech bubble", true),
        ("climbs", "Climbs onto windows", "Now and then it flies up onto a window and walks along its top; it hops off when the window closes", true),
        ("adventures", "Goes exploring while you focus", "During a focus session it heads off, and comes back with something it found", true),
    ] {
        // on its own it always walks, and has no island to react in
        if solo && matches!(key, "dock_robot" | "robot_reacts") {
            continue;
        }
        let sub = if solo && key == "robot_music" { "Dances while music plays" } else { sub };
        p.switch(title, sub, b(key, d), move |on| set(key, on.into()));
    }

    {
        // try an expression on the running island
        let combo = gtk::ComboBoxText::new();
        for (name, label) in EXPRESSIONS {
            combo.append(Some(name), crate::i18n::t(label));
        }
        combo.set_active(Some(0));
        let show = gtk::Button::with_label(crate::i18n::t("Show"));
        let c2 = combo.clone();
        show.connect_clicked(move |_| {
            if let Some(name) = c2.active_id() {
                if running().is_some() {
                    let _ = Command::new(island_exe()).args(["--robot", name.as_str()]).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
                }
            }
        });
        let both = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        both.pack_start(&combo, false, false, 0);
        both.pack_start(&show, false, false, 0);
        p.frame("Try an expression", if solo { "Shell Bot shows it now" } else { "Shell Bot shows it, in the island and at the bottom" }, &both);
    }

    p.section("Health");
    p.switch("Water reminders", "Shell Bot gets thirsty: click the reminder when you drink", b("water_on", true), |on| set("water_on", on.into()));
    p.choice("Remind me to drink every", "Between 08:00 and 22:00, until the goal is reached", minutes(&[30, 45, 60, 90, 120], false), &n("water_every", 60), |v| set("water_every", v));
    let goals: Vec<_> = (4..=12).map(|g| (serde_json::json!(g), g.to_string())).collect();
    p.choice("Glasses a day", "Your daily goal", goals, &n("water_goal", 8), |v| set("water_goal", v));
    p.choice("Eye break every", "Shell Bot shows a 20-second eye workout", minutes(&[20, 30, 45, 60], true), &n("eye_break", 30), |v| set("eye_break", v));
    p.choice("Stand up every", "Shell Bot reminds you to stand up and stretch", minutes(&[30, 45, 60, 90, 120], true), &n("stand_every", 60), |v| set("stand_every", v));
    p.entry("Your birthday", "Month and day, like 03-17: Shell Bot celebrates with you", c.get("birthday").and_then(|x| x.as_str()).unwrap_or(""), "MM-DD", |t| set("birthday", valid_birthday(&t).into()));
    let focus_sub = if solo { "Right-click Shell Bot › Focus: it goes exploring until it ends" } else { "Timer tab › Focus: notifications wait until it ends" };
    p.choice("Focus session", focus_sub, minutes(&[15, 25, 45, 50], false), &n("focus_minutes", 25), |v| set("focus_minutes", v));
    p.switch("Reminder sound", "A soft chime with each reminder", b("reminder_sound", true), |on| set("reminder_sound", on.into()));

    if !solo {
    p.section("Activities");
    for (key, title, sub) in [
        ("media", "Now Playing", "Music and videos from Firefox, Brave and other players"),
        ("copy", "Copied text", "Show what you copied"),
        ("screenshot", "Screenshots", "Thumbnail after Ctrl+Shift+3 / 4"),
        ("wifi", "Wi-Fi", "Internet connected or lost"),
        ("display", "Display", "Dark Mode, Night Shift and brightness changes"),
        ("volume", "Volume", "Volume changes (if the sound device allows it)"),
        ("notifications", "Notifications", "Messages from apps, in place of the corner pop-ups"),
        ("timer", "Timer", "Timer and stopwatch in the pill (Ctrl+Alt+I opens the dashboard)"),
    ] {
        p.switch(title, sub, ev(key), move |on| set_event(key, on));
    }
    }

    let btn = gtk::Button::with_label(crate::i18n::t(if solo { "Restart Shell Bot" } else { "Restart Island" }));
    btn.set_halign(gtk::Align::End);
    btn.set_margin_top(14);
    btn.connect_clicked(move |_| {
        stop();
        let sw = run_sw.clone();
        glib::timeout_add_local_once(Duration::from_millis(700), move || {
            start();
            sw.set_active(true);
        });
    });
    boxx.pack_start(&btn, false, false, 0);
    win.connect_destroy(|_| gtk::main_quit());
    win.show_all();
    gtk::main();
}

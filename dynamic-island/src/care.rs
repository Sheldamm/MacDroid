//! Water and eye-break reminders, and the dashboard's Health tab (where the
//! robot can also be dressed up).
//!
//! A thirsty robot reminds you to drink every so often during the day; click
//! the reminder to log a glass. Every 20-60 minutes the robot shows a short
//! eye workout to follow. Both wait while a focus session runs.

use super::*;

#[derive(Default)]
pub struct Care {
    pub glasses: u32,
    day: String,
    next_water: Option<Instant>,
    next_eyes: Option<Instant>,
    next_stand: Option<Instant>,
    pub shelf: bool, // the robot card shows its shelf (what it found, your time together)
}

const WATER_EVERY: [u32; 4] = [30, 45, 60, 90];
const EYES_EVERY: [u32; 5] = [20, 30, 45, 60, 0];

fn water_path() -> String {
    format!("{}/.local/share/macbar/water.json", home())
}

fn today() -> String {
    glib::DateTime::now_local().ok().and_then(|d| d.format("%F").ok()).map(|g| g.to_string()).unwrap_or_default()
}

fn hour() -> i32 {
    glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(12)
}

impl Care {
    pub fn load() -> Care {
        let v: serde_json::Value = std::fs::read_to_string(water_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let day = v.get("day").and_then(|d| d.as_str()).unwrap_or("").to_string();
        let glasses = if day == today() { v.get("glasses").and_then(|g| g.as_u64()).unwrap_or(0) as u32 } else { 0 };
        Care { glasses, day: today(), next_water: None, next_eyes: None, next_stand: None, shelf: false }
    }

    fn save(&self) {
        let _ = std::fs::create_dir_all(format!("{}/.local/share/macbar", home()));
        let _ = std::fs::write(water_path(), serde_json::json!({ "day": self.day, "glasses": self.glasses }).to_string());
    }

    fn roll_day(&mut self) {
        let t = today();
        if t != self.day {
            self.day = t;
            self.glasses = 0;
            self.save();
        }
    }
}

fn chime(s: &State) {
    if !s.cfg.reminder_sound {
        return;
    }
    let sound = "/usr/share/sounds/freedesktop/stereo/message.oga";
    if let Ok(mut c) = Command::new("paplay").arg(sound).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || {
            let _ = c.wait();
        });
    }
}

/// Check the reminders twice a minute.
pub fn setup(st: &S, win: &gtk::Window) {
    let (st2, w2) = (st.clone(), win.clone());
    glib::timeout_add_seconds_local(30, move || {
        check(&st2, &w2);
        ControlFlow::Continue
    });
}

fn check(st: &S, win: &gtk::Window) {
    let now = Instant::now();
    // your time together: while it is awake (you are around)
    if !st.borrow().robot.asleep() {
        buddy::tick(30);
    }
    birthday_check(st, win);
    let (water, eyes, stand) = {
        let mut guard = st.borrow_mut();
        let s: &mut State = &mut guard;
        s.care.roll_day();
        let focus = s.clock.focus && s.clock.running();
        let quiet = focus || s.dash.open || s.event.is_some() || s.robot.asleep();
        let c = &s.cfg;
        // water: during the day's hours, until the goal is reached
        let mut water = false;
        if c.water_on && c.water_every > 0 {
            let due = *s.care.next_water.get_or_insert(now + Duration::from_secs(c.water_every as u64 * 60));
            let h = hour();
            if now >= due && !quiet && (c.water_from..c.water_to).contains(&h) && s.care.glasses < c.water_goal {
                water = true;
                s.care.next_water = Some(now + Duration::from_secs(c.water_every as u64 * 60));
            }
        } else {
            s.care.next_water = None;
        }
        let mut eyes = false;
        if c.eye_break > 0 {
            let due = *s.care.next_eyes.get_or_insert(now + Duration::from_secs(c.eye_break as u64 * 60));
            if now >= due && !quiet {
                eyes = true;
                s.care.next_eyes = Some(now + Duration::from_secs(c.eye_break as u64 * 60));
            }
        } else {
            s.care.next_eyes = None;
        }
        // stand up and stretch: not at night
        let mut stand = false;
        if c.stand_every > 0 {
            let due = *s.care.next_stand.get_or_insert(now + Duration::from_secs(c.stand_every as u64 * 60));
            if now >= due && !quiet && (7..23).contains(&hour()) {
                stand = true;
                s.care.next_stand = Some(now + Duration::from_secs(c.stand_every as u64 * 60));
            }
        } else {
            s.care.next_stand = None;
        }
        (water, eyes, stand)
    };
    if water {
        remind_water(st, win);
    } else if eyes {
        eye_break(st, win);
    } else if stand {
        stand_up(st, win);
    }
}

/// Time to stand up: the robot stretches, and the walker stretches with you.
pub fn stand_up(st: &S, win: &gtk::Window) {
    let sub = {
        let s = st.borrow();
        chime(&s);
        crate::i18n::f("{name} stretches too", &[("name", &s.cfg.bot_name)])
    };
    buddy::count("stand", 1);
    let mut e = Event::banner("", "Stand up", &sub);
    e.robot = Some(robot::Act::Stretch);
    show_event(st, win, e, 8.0);
    robot::walker_show(st, "stretch");
}

/// Your birthday (MM-DD in the settings): once that day, a party.
fn birthday_check(st: &S, win: &gtk::Window) {
    let on = {
        let s = st.borrow();
        let md = glib::DateTime::now_local().ok().and_then(|d| d.format("%m-%d").ok()).map(|g| g.to_string()).unwrap_or_default();
        !s.cfg.birthday.is_empty() && s.cfg.birthday == md
    };
    robot::set_party(on);
    if !on || st.borrow().robot.asleep() || st.borrow().event.is_some() {
        return;
    }
    let year = today();
    if buddy::text("birthday_seen") == year {
        return;
    }
    buddy::set_text("birthday_seen", &year);
    birthday(st, win);
}

pub fn birthday(st: &S, win: &gtk::Window) {
    let (title, sub) = {
        let s = st.borrow();
        chime(&s);
        (crate::with_name(crate::i18n::t("Happy birthday!"), &s.cfg.user_name), crate::i18n::f("{name} made you a party", &[("name", &s.cfg.bot_name)]))
    };
    let mut e = Event::banner("", &title, &sub);
    e.robot = Some(robot::Act::Proud);
    e.ok = true;
    show_event(st, win, e, 8.0);
    robot::party(st, &title);
}

pub fn remind_water(st: &S, win: &gtk::Window) {
    let sub = {
        let s = st.borrow();
        chime(&s);
        crate::i18n::f("{n} of {goal} · click to log", &[("n", &s.care.glasses.to_string()), ("goal", &s.cfg.water_goal.to_string())])
    };
    let mut e = Event::banner("", "Time for water", &sub);
    e.robot = Some(robot::Act::Thirsty);
    e.action = "water".into();
    show_event(st, win, e, 10.0);
}

pub fn eye_break(st: &S, win: &gtk::Window) {
    chime(&st.borrow());
    buddy::count("eyes", 1);
    let mut e = Event::banner("", "Rest your eyes", crate::i18n::t("Follow its eyes, 20 s"));
    e.robot = Some(robot::Act::EyeGym);
    show_event(st, win, e, 20.0);
}

/// Log a glass (or take one back).
pub fn glass(st: &S, win: &gtk::Window, delta: i32) {
    let (n, goal) = {
        let mut s = st.borrow_mut();
        s.care.roll_day();
        s.care.glasses = (s.care.glasses as i32 + delta).clamp(0, 99) as u32;
        if delta > 0 {
            buddy::count("water", 1);
        }
        s.care.save();
        let every = s.cfg.water_every as u64;
        s.care.next_water = Some(Instant::now() + Duration::from_secs(every.max(1) * 60));
        (s.care.glasses, s.cfg.water_goal)
    };
    if delta > 0 && !st.borrow().dash.open {
        let mut e = Event::banner("", if n >= goal { "Goal reached!" } else { "Nice!" }, &crate::i18n::f("{n} of {goal} glasses today", &[("n", &n.to_string()), ("goal", &goal.to_string())]));
        e.robot = Some(if n >= goal { robot::Act::Proud } else { robot::Act::Happy });
        e.ok = true;
        show_event(st, win, e, 2.4);
    } else {
        redraw(win);
    }
}

fn mins_left(t: Option<Instant>) -> Option<u64> {
    t.map(|t| t.saturating_duration_since(Instant::now()).as_secs().div_ceil(60))
}

// ------------------------------------------------------------------ the Health tab
fn chip(cr: &cairo::Context, hits: &mut Vec<(String, Rect)>, name: String, label: &str, x: f64, y: f64, w: f64, on: bool, col: (f64, f64, f64), a: f64) {
    rounded(cr, x, y, w, 24.0, 12.0);
    if on {
        cr.set_source_rgba(col.0, col.1, col.2, 0.28 * a);
    } else {
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.08 * a);
    }
    let _ = cr.fill();
    text(cr, crate::i18n::t(label), x, y + 5.0, w, "Inter Semi-Bold 8.5", if on { col } else { WHITE }, a, pango::Alignment::Center);
    hits.push((name, (x, y, w, 24.0)));
}

fn card(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, a: f64) {
    rounded(cr, x, y, w, h, 18.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.07 * a);
    let _ = cr.fill();
}

fn mood_text(s: &State) -> &'static str {
    if s.robot.act.map_or(false, |a| a.0 == robot::Act::EyeGym) {
        return "Follow my eyes…";
    }
    match robot::mood(s) {
        robot::Mood::Awake => "Feeling good",
        robot::Mood::Sleepy => "Getting sleepy",
        robot::Mood::Asleep => "Sleeping",
        robot::Mood::Hot => "Busy and hot",
        robot::Mood::Tired => "Low battery…",
        robot::Mood::Focus => "Focusing",
        robot::Mood::Music => "Enjoying the music",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn health_tab(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    let w1 = 236.0;

    // the robot: big face, colors and things to wear (or its shelf)
    card(cr, cx, cy, w1, ch, a);
    if s.care.shelf {
        shelf(s, cr, cx, cy, w1, ch, a);
    } else {
        robot_card(s, cr, cx, cy, w1, a);
    }
    health_cards(s, cr, cx, cy, cw, ch, a);
}

fn shelf(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, w1: f64, ch: f64, a: f64) {
    shelf_view(s, cr, cx, cy, w1, ch, a, true);
}

/// Its shelf: what it brought back from its trips, and your time together
/// (with a Back button in the dashboard).
#[allow(clippy::too_many_arguments)]
pub(crate) fn shelf_view(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, w1: f64, ch: f64, a: f64, back: bool) {
    text(cr, &crate::i18n::f("{name}'s shelf", &[("name", &s.cfg.bot_name)]), cx + 16.0, cy + 14.0, w1 - 32.0, "Inter Semi-Bold 11", WHITE, a, pango::Alignment::Left);
    let found = buddy::found();
    let total = buddy::TREASURES.len();
    if back {
        chip(cr, &mut s.hits, "robot:shelf".into(), "Back", cx + w1 - 14.0 - 54.0, cy + 12.0, 54.0, false, WHITE, a);
    }
    // a grid of six by four: found things, and dim slots for the rest
    let (cols, cell) = (6usize, (w1 - 28.0) / 6.0);
    let gy = cy + 40.0;
    for i in 0..total {
        let (r, c) = (i / cols, i % cols);
        let (x, y) = (cx + 14.0 + c as f64 * cell, gy + r as f64 * 30.0);
        rounded(cr, x + 2.0, y, cell - 4.0, 26.0, 8.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.06 * a);
        let _ = cr.fill();
        let (emoji, _, _) = buddy::TREASURES[i];
        if let Some((_, _, n)) = found.iter().find(|f| f.0 == emoji) {
            text(cr, emoji, x, y + 3.0, cell, "Noto Color Emoji 11", WHITE, a, pango::Alignment::Center);
            if *n > 1 {
                text(cr, &format!("{n}"), x, y + 14.0, cell - 3.0, "Inter Bold 6.5", GRAY, a, pango::Alignment::Right);
            }
        } else {
            text(cr, "?", x, y + 6.0, cell, "Inter Semi-Bold 9", (0.45, 0.45, 0.5), a, pango::Alignment::Center);
        }
    }
    // your time together
    let rows = [
        ("Together", buddy::together()),
        ("Focus sessions", buddy::get("focus").to_string()),
        ("Pets", buddy::get("pets").to_string()),
        ("Glasses of water", buddy::get("water").to_string()),
        ("Breaks taken", (buddy::get("eyes") + buddy::get("stand")).to_string()),
    ];
    let mut y = gy + 4.0 * 30.0 + 8.0;
    for (k, v) in rows {
        text(cr, crate::i18n::t(k), cx + 16.0, y, w1 - 32.0, "Inter 9", GRAY, a, pango::Alignment::Left);
        text(cr, &v, cx + 16.0, y, w1 - 32.0, "Inter Semi-Bold 9", WHITE, a, pango::Alignment::Right);
        y += 19.0;
    }
    let since = buddy::since();
    let (n, total) = (found.len().to_string(), total.to_string());
    let args = [("n", n.as_str()), ("total", total.as_str()), ("since", since.as_str())];
    let foot = if found.len() < 3 {
        // a new shelf: say where finds come from
        crate::i18n::f("{n} of {total} found · more come on walks", &args)
    } else if since.is_empty() {
        crate::i18n::f("{n} of {total} found", &args)
    } else {
        crate::i18n::f("{n} of {total} found · friends since {since}", &args)
    };
    text(cr, &foot, cx, (y + 4.0).min(cy + ch - 22.0), w1, "Inter 8", GRAY, a, pango::Alignment::Center);
}

fn robot_card(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, w1: f64, a: f64) {
    let (sx, sy, sw, sh) = (cx + 14.0, cy + 14.0, w1 - 28.0, 116.0);
    rounded(cr, sx, sy, sw, sh, 22.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, a);
    let _ = cr.fill();
    robot::face_in_island(cr, s, false, sx + sw / 2.0, sy + sh / 2.0 - 4.0, 2.6, a);
    s.hits.push(("robot:poke".into(), (sx, sy, sw, sh)));
    text(cr, crate::i18n::t(mood_text(s)), cx, sy + sh + 8.0, w1, "Inter 9.5", GRAY, a, pango::Alignment::Center);
    let mut x = cx + (w1 - (robot::COLORS.len() as f64 * 24.0 - 6.0)) / 2.0;
    let y = sy + sh + 32.0;
    for c in robot::COLORS {
        let rgb = robot::eye_rgb(c);
        cr.new_path();
        cr.arc(x + 9.0, y + 9.0, 8.0, 0.0, 2.0 * PI);
        cr.set_source_rgba(rgb.0, rgb.1, rgb.2, a);
        let _ = cr.fill();
        if s.cfg.eye_color == c {
            cr.new_path();
            cr.arc(x + 9.0, y + 9.0, 10.5, 0.0, 2.0 * PI);
            cr.set_line_width(1.5);
            cr.set_source_rgba(1.0, 1.0, 1.0, a);
            let _ = cr.stroke();
        }
        s.hits.push((format!("robot:color:{c}"), (x - 1.0, y - 1.0, 20.0, 20.0)));
        x += 24.0;
    }
    let labels = [("none", "None"), ("glasses", "Glasses"), ("hat", "Hat"), ("headphones", "Phones")];
    let cwid = (w1 - 28.0 - 3.0 * 5.0) / 4.0;
    for (i, (k, l)) in labels.iter().enumerate() {
        let on = s.cfg.accessory == *k;
        chip(cr, &mut s.hits, format!("robot:acc:{k}"), l, cx + 14.0 + i as f64 * (cwid + 5.0), y + 30.0, cwid, on, WHITE, a);
    }
    let on = s.cfg.dock_robot;
    let half = (w1 - 28.0 - 5.0) / 2.0;
    chip(cr, &mut s.hits, "robot:dock".into(), if on { "Walks: on" } else { "Walks: off" }, cx + 14.0, y + 62.0, half, on, GREEN, a);
    chip(cr, &mut s.hits, "robot:shelf".into(), "Its shelf", cx + 19.0 + half, y + 62.0, half, false, WHITE, a);
}

fn health_cards(s: &mut State, cr: &cairo::Context, cx: f64, cy: f64, cw: f64, ch: f64, a: f64) {
    let gap = 12.0;
    let w1 = 236.0;
    let w2 = (cw - w1 - 2.0 * gap) / 2.0;
    let blue = (0.40, 0.72, 1.0);

    // water
    let wx = cx + w1 + gap;
    card(cr, wx, cy, w2, ch, a);
    text(cr, crate::i18n::t("Water"), wx + 16.0, cy + 14.0, w2 - 32.0, "Inter Semi-Bold 11", WHITE, a, pango::Alignment::Left);
    let goal = s.cfg.water_goal.max(1);
    text(cr, &format!("{} / {}", s.care.glasses, goal), wx, cy + 40.0, w2, "Inter Light 30", WHITE, a, pango::Alignment::Center);
    text(cr, crate::i18n::t("glasses today"), wx, cy + 84.0, w2, "Inter 9", GRAY, a, pango::Alignment::Center);
    // a row of drops
    let n = goal.min(10) as f64;
    let mut dx = wx + (w2 - (n * 15.0 - 5.0)) / 2.0;
    for i in 0..goal.min(10) {
        let full = i < s.care.glasses;
        let (x, y) = (dx + 5.0, cy + 112.0);
        cr.new_path();
        cr.move_to(x, y - 6.0);
        cr.curve_to(x + 5.0, y + 0.5, x + 4.0, y + 5.0, x, y + 5.0);
        cr.curve_to(x - 4.0, y + 5.0, x - 5.0, y + 0.5, x, y - 6.0);
        if full {
            cr.set_source_rgba(blue.0, blue.1, blue.2, a);
        } else {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16 * a);
        }
        let _ = cr.fill();
        dx += 15.0;
    }
    // − and +
    let by = cy + 132.0;
    for (i, (name, label)) in [("water:-", "−"), ("water:+", "+ Glass")].iter().enumerate() {
        let bw = if i == 0 { 40.0 } else { 90.0 };
        let bx = if i == 0 { wx + w2 / 2.0 - 70.0 } else { wx + w2 / 2.0 - 24.0 };
        rounded(cr, bx, by, bw, 30.0, 15.0);
        if i == 1 {
            cr.set_source_rgba(blue.0, blue.1, blue.2, 0.3 * a);
        } else {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.1 * a);
        }
        let _ = cr.fill();
        text(cr, crate::i18n::t(label), bx, by + 7.0, bw, "Inter Semi-Bold 10", if i == 1 { blue } else { WHITE }, a, pango::Alignment::Center);
        s.hits.push((name.to_string(), (bx, by, bw, 30.0)));
    }
    text(cr, crate::i18n::t("Remind me every"), wx + 16.0, by + 44.0, w2 - 32.0, "Inter 9", GRAY, a, pango::Alignment::Left);
    let cw4 = (w2 - 32.0 - 3.0 * 5.0) / 4.0;
    for (i, m) in WATER_EVERY.iter().enumerate() {
        let on = s.cfg.water_on && s.cfg.water_every == *m;
        chip(cr, &mut s.hits, format!("water:every:{m}"), &crate::i18n::f("{m}m", &[("m", &m.to_string())]), wx + 16.0 + i as f64 * (cw4 + 5.0), by + 64.0, cw4, on, blue, a);
    }
    let on = s.cfg.water_on;
    chip(cr, &mut s.hits, "water:toggle".into(), if on { "Reminders on" } else { "Reminders off" }, wx + 16.0, by + 96.0, w2 - 32.0, on, GREEN, a);
    if on {
        if let Some(m) = mins_left(s.care.next_water) {
            text(cr, &crate::i18n::f("Next in {m} min · {from}:00–{to}:00", &[("m", &m.to_string()), ("from", &s.cfg.water_from.to_string()), ("to", &s.cfg.water_to.to_string())]), wx, cy + ch - 22.0, w2, "Inter 8.5", GRAY, a, pango::Alignment::Center);
        }
    }

    // eye break
    let ex = wx + w2 + gap;
    card(cr, ex, cy, w2, ch, a);
    text(cr, crate::i18n::t("Eye break"), ex + 16.0, cy + 14.0, w2 - 32.0, "Inter Semi-Bold 11", WHITE, a, pango::Alignment::Left);
    let every = s.cfg.eye_break;
    let big = if every == 0 { crate::i18n::t("Off").to_string() } else { crate::i18n::f("{m} min", &[("m", &every.to_string())]) };
    text(cr, &big, ex, cy + 40.0, w2, "Inter Light 30", WHITE, a, pango::Alignment::Center);
    text(cr, crate::i18n::t("a short eye workout"), ex + 12.0, cy + 84.0, w2 - 24.0, "Inter 9", GRAY, a, pango::Alignment::Center);
    let cw5 = (w2 - 32.0 - 2.0 * 5.0) / 3.0;
    for (i, m) in EYES_EVERY.iter().enumerate() {
        let (row, col) = (i / 3, i % 3);
        let label = if *m == 0 { "Off".to_string() } else { crate::i18n::f("{m}m", &[("m", &m.to_string())]) };
        chip(cr, &mut s.hits, format!("eyes:every:{m}"), &label, ex + 16.0 + col as f64 * (cw5 + 5.0), cy + 110.0 + row as f64 * 30.0, cw5, every == *m, (0.36, 0.95, 0.78), a);
    }
    let (bx, bw) = (ex + 16.0, w2 - 32.0);
    rounded(cr, bx, by + 64.0, bw, 30.0, 15.0);
    cr.set_source_rgba(0.36, 0.95, 0.78, 0.22 * a);
    let _ = cr.fill();
    text(cr, crate::i18n::t("Start now"), bx, by + 71.0, bw, "Inter Semi-Bold 10", (0.36, 0.95, 0.78), a, pango::Alignment::Center);
    s.hits.push(("eyes:now".into(), (bx, by + 64.0, bw, 30.0)));
    if every > 0 {
        if let Some(m) = mins_left(s.care.next_eyes) {
            text(cr, &crate::i18n::f("Next in {m} min", &[("m", &m.to_string())]), ex, cy + ch - 22.0, w2, "Inter 8.5", GRAY, a, pango::Alignment::Center);
        }
    }
}

/// Clicks in the Health tab; true if it was one of ours.
pub fn click(st: &S, win: &gtk::Window, name: &str) -> bool {
    match name {
        "robot:poke" => robot::poke(st, win),
        "robot:shelf" => {
            let mut s = st.borrow_mut();
            s.care.shelf = !s.care.shelf;
        }
        "robot:dock" => {
            let on = !st.borrow().cfg.dock_robot;
            robot::set_conf("dock_robot", on.into());
        }
        n if n.starts_with("robot:color:") => robot::set_conf("eye_color", n[12..].into()),
        n if n.starts_with("robot:acc:") => robot::set_conf("accessory", n[10..].into()),
        "water:+" => glass(st, win, 1),
        "water:-" => glass(st, win, -1),
        "water:toggle" => {
            let on = !st.borrow().cfg.water_on;
            robot::set_conf("water_on", on.into());
            st.borrow_mut().care.next_water = None;
        }
        n if n.starts_with("water:every:") => {
            robot::set_conf("water_every", n[12..].parse::<u32>().unwrap_or(60).into());
            robot::set_conf("water_on", true.into());
            st.borrow_mut().care.next_water = None;
        }
        n if n.starts_with("eyes:every:") => {
            robot::set_conf("eye_break", n[11..].parse::<u32>().unwrap_or(0).into());
            st.borrow_mut().care.next_eyes = None;
        }
        "eyes:now" => {
            st.borrow_mut().robot.play(robot::Act::EyeGym);
            robot::kick(st, win);
        }
        _ => return false,
    }
    true
}

//! A small robot that lives in the island (and a second one that walks along
//! the bottom of the screen).
//!
//! Two glowing rounded-square eyes. They blink, look around, follow the
//! pointer, yawn and stretch, get sleepy at night and fall asleep when nobody
//! is around. The robot reacts to the computer: it nods along to music, sweats
//! when the CPU is busy or hot, droops on a low battery, smiles when the
//! charger goes in, is startled by notifications and happy about copies and
//! screenshots. Right-click pokes it.
//!
//! Cost: under PRoot every system call is expensive, so the robot makes few.
//! It looks at the pointer once a second, and five times a second for three
//! seconds after the pointer moves. Frames (20 fps) are drawn only while a
//! gesture plays (one every 5-11 s, mostly blinks), and only the few pixels of
//! the face are repainted. Asleep, it redraws once a second.

use super::*;

// ------------------------------------------------------------------ what it does
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Blink,
    Glance,
    LookTwice,
    Yawn,
    Stretch,
    Happy,
    Surprised,
    Giggle,
    Dizzy,
    Shy,
    Thirsty,
    EyeGym,
    Charged,
    Proud,
    WakeUp,
}

impl Act {
    fn secs(self) -> f64 {
        match self {
            Act::Blink => 0.18,
            Act::Glance => 1.4,
            Act::LookTwice => 1.7,
            Act::Yawn => 2.2,
            Act::Stretch => 1.6,
            Act::Happy => 1.4,
            Act::Surprised => 1.0,
            Act::Giggle => 1.3,
            Act::Dizzy => 1.8,
            Act::Shy => 1.8,
            Act::Thirsty => 10.0,
            Act::EyeGym => 20.0,
            Act::Charged => 1.8,
            Act::Proud => 2.0,
            Act::WakeUp => 1.6,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Awake,
    Sleepy, // at night
    Asleep,
    Hot,    // CPU busy or hot
    Tired,  // low battery
    Focus,  // a focus session runs
    Music,  // music plays
}

pub struct Robot {
    pub act: Option<(Act, Instant, f64)>,
    next_idle: Instant,
    ptr: (f64, f64),   // pointer on screen
    eye: (f64, f64),   // where the eyes look (eases toward ptr)
    last_move: Instant,
    asleep_since: Option<Instant>,
    loop_on: bool,
    next_sample: Instant,
    cpu_prev: Option<(Instant, HashMap<u32, u64>)>,
    pub hot: bool,
    cpu_busy: bool, // the last minute's CPU use was high
    battery: Option<(u8, bool)>, // percent, charging
    next_battery: Instant,
    poke: u32,
    rng: u64,
    born: Instant,
    glance: f64, // -1 left, 1 right
    force: Option<(Mood, Instant)>, // `--robot hot` etc.: show a mood for a while
    fast_until: Instant, // the pointer moved lately: watch it closely
    greeted: i32,        // the day (of the year) it last said good morning
    rain_until: Option<Instant>, // `--robot rain`: the umbrella, to try it out
    pub caption: Option<(String, Instant)>, // `--robot`: the gesture's name, beside the face
}

impl Default for Robot {
    fn default() -> Robot {
        let now = Instant::now();
        Robot {
            act: None,
            next_idle: now + Duration::from_secs(3),
            ptr: (0.0, 0.0),
            eye: (0.0, 0.0),
            last_move: now,
            asleep_since: None,
            loop_on: false,
            next_sample: now + Duration::from_secs(5),
            cpu_prev: None,
            hot: false,
            cpu_busy: false,
            battery: None,
            next_battery: now,
            poke: 0,
            rng: (now_secs() * 1000.0) as u64 | 1,
            born: now,
            glance: 1.0,
            force: None,
            fast_until: now,
            greeted: 0,
            rain_until: None,
            caption: None,
        }
    }
}

impl Robot {
    fn rand(&mut self) -> f64 {
        // xorshift: plenty for picking gestures
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % 10_000) as f64 / 10_000.0
    }
    pub fn play(&mut self, a: Act) {
        if a == Act::Glance {
            self.glance = if self.rand() < 0.5 { -1.0 } else { 1.0 };
        }
        self.act = Some((a, Instant::now(), a.secs()));
    }
    pub fn play_for(&mut self, a: Act, secs: f64) {
        self.act = Some((a, Instant::now(), secs));
    }
    pub fn stop(&mut self, a: Act) {
        if self.act.map_or(false, |(x, _, _)| x == a) {
            self.act = None;
        }
    }
    pub fn asleep(&self) -> bool {
        self.asleep_since.is_some()
    }
    /// Seconds since the robot was made: drives the small loops (Zz, notes).
    fn t(&self) -> f64 {
        self.born.elapsed().as_secs_f64()
    }
}

// ------------------------------------------------------------------ settings
pub fn eye_rgb(name: &str) -> (f64, f64, f64) {
    match name {
        "blue" => (0.30, 0.62, 1.0),
        "mint" => (0.36, 0.95, 0.78),
        "green" => (0.30, 0.86, 0.40),
        "purple" => (0.70, 0.52, 1.0),
        "pink" => (1.0, 0.45, 0.70),
        "orange" => (1.0, 0.62, 0.20),
        "yellow" => (1.0, 0.85, 0.25),
        _ => (0.96, 0.96, 0.98),
    }
}

pub const COLORS: [&str; 8] = ["white", "blue", "mint", "green", "purple", "pink", "orange", "yellow"];

fn night() -> bool {
    let h = glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(12);
    !(5..22).contains(&h)
}

// ------------------------------------------------------------------ the face
#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Lens,
    Happy,  // ∩
    Closed, // ∪
    Squint, // > <
    Spiral,
}

#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    None,
    Smile,
    O(f64),
    Flat,
    Wavy,
}

#[derive(Clone, Copy, PartialEq)]
enum Extra {
    None,
    Sweat,
    Zz,
    Note,
    Drop,
    Bolt,
    Blush,
    Sparkle,
}

#[derive(Clone, Copy)]
pub struct Pose {
    eyes: Eyes,
    open: f64,  // 1 open .. 0 shut (blink)
    lid: f64,   // part of the eye covered from the top
    tilt: f64,  // lids: + angry/determined, - sad
    look: (f64, f64),
    ring: f64,
    off: (f64, f64),
    sx: f64,
    mouth: Mouth,
    extra: Extra,
    extra2: Extra,
    spin: f64,
    t: f64,
}

fn ease(p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// 0 → 1 → hold → 0 over the act.
fn env(p: f64, inn: f64, out: f64) -> f64 {
    if p < inn {
        ease(p / inn)
    } else if p > 1.0 - out {
        ease((1.0 - p) / out)
    } else {
        1.0
    }
}

/// The mood now, from the most to the least important.
pub fn mood(s: &State) -> Mood {
    let r = &s.robot;
    if let Some((m, until)) = r.force {
        if Instant::now() < until {
            return m;
        }
    }
    if r.asleep() {
        Mood::Asleep
    } else if s.clock.focus && s.clock.running() {
        Mood::Focus
    } else if r.hot {
        Mood::Hot
    } else if r.battery.map_or(false, |(p, ch)| p <= 15 && !ch) {
        Mood::Tired
    } else if s.cfg.robot_sleep && night() {
        Mood::Sleepy
    } else {
        Mood::Awake
    }
}

/// The face at this moment, for a face whose eyes are at (fx, fy) on screen.
pub fn pose(s: &State, music: bool, fx: f64, fy: f64) -> Pose {
    let r = &s.robot;
    let t = r.t();
    let forced = r.force.filter(|(_, u)| Instant::now() < *u).map(|f| f.0);
    let m = if forced.is_none() && music && !r.asleep() { Mood::Music } else { mood(s) };
    let look = if s.cfg.follow_cursor {
        (((r.eye.0 - fx) / 320.0).clamp(-1.0, 1.0), ((r.eye.1 - fy) / 260.0).clamp(-1.0, 1.0))
    } else {
        (0.0, 0.0)
    };
    let mut p = Pose {
        eyes: Eyes::Lens,
        open: 1.0,
        lid: 0.0,
        tilt: 0.0,
        look,
        ring: 1.0,
        off: (0.0, 0.0),
        sx: 1.0,
        mouth: Mouth::None,
        extra: Extra::None,
        extra2: Extra::None,
        spin: 0.0,
        t,
    };
    match m {
        Mood::Awake => {}
        Mood::Sleepy => {
            p.lid = 0.42;
            p.look.1 = p.look.1 * 0.5 + 0.3;
        }
        Mood::Asleep => {
            p.eyes = Eyes::Closed;
            p.extra = Extra::Zz;
        }
        Mood::Hot => {
            p.eyes = Eyes::Squint;
            p.mouth = Mouth::Wavy;
            p.extra = Extra::Sweat;
        }
        Mood::Tired => {
            p.lid = 0.5;
            p.tilt = -0.7;
            p.look.1 = 0.6;
            p.mouth = Mouth::Flat;
        }
        Mood::Focus => {
            p.lid = 0.36;
            p.tilt = 0.95;
            p.look = (0.0, 0.1);
        }
        Mood::Music => {
            p.eyes = Eyes::Happy;
            p.extra = Extra::Note;
            let beat = t * 2.0 * PI * 1.8; // about 108 bpm
            p.off = (beat.sin() * 1.2, -(beat * 2.0).sin().abs() * 1.6);
        }
    }
    let Some((a, at, dur)) = r.act else { return p };
    let q = (at.elapsed().as_secs_f64() / dur).clamp(0.0, 1.0);
    let e = env(q, 0.2, 0.25);
    match a {
        Act::Blink => p.open = 1.0 - (1.0 - (q * 2.0 - 1.0).abs()) * 0.92,
        Act::Glance => p.look = (p.look.0 * (1.0 - e) + r.glance * e, p.look.1 * (1.0 - e) - 0.25 * e),
        Act::LookTwice => {
            let w = (q * 4.0 * PI).sin();
            p.look = (w, p.look.1 * 0.3);
            p.off.0 += w * 2.2;
        }
        Act::Yawn => {
            p.open = 1.0 - 0.85 * e;
            p.mouth = Mouth::O(1.2 + 3.0 * e);
            p.off.1 -= 0.8 * e;
        }
        Act::Stretch => {
            p.eyes = Eyes::Happy;
            p.sx = 1.0 + 0.28 * e;
            p.off.1 -= 1.4 * e;
            p.mouth = Mouth::Smile;
        }
        Act::Happy | Act::Proud | Act::Charged => {
            p.eyes = Eyes::Happy;
            p.mouth = Mouth::Smile;
            p.off.1 = -((q * 3.0 * PI).sin().abs()) * 1.8 * (1.0 - q);
            p.extra = match a {
                Act::Charged => Extra::Bolt,
                Act::Proud => Extra::Sparkle,
                _ => Extra::None,
            };
        }
        Act::Surprised | Act::WakeUp => {
            p.eyes = Eyes::Lens;
            p.lid = 0.0;
            p.tilt = 0.0;
            p.ring = 1.0 + 0.16 * e;
            p.look = (0.0, -0.2 * e);
            p.mouth = Mouth::O(2.2 * e);
            p.off.1 = -0.6 * e;
            p.extra = Extra::None;
        }
        Act::Giggle => {
            p.eyes = Eyes::Happy;
            p.mouth = Mouth::Smile;
            p.off.0 += (q * 34.0).sin() * 1.3 * (1.0 - q);
            p.extra = Extra::Blush;
        }
        Act::Dizzy => {
            p.eyes = Eyes::Spiral;
            p.spin = q * 6.0 * PI;
            p.mouth = Mouth::Wavy;
            p.off.0 += (q * 10.0).sin() * 1.2;
        }
        Act::Shy => {
            p.extra = Extra::Blush;
            p.lid = 0.25;
            p.look = (0.5, 0.7);
        }
        Act::Thirsty => {
            p.eyes = Eyes::Lens;
            p.lid = 0.35;
            p.tilt = -0.5;
            p.mouth = Mouth::O(1.6 + 0.5 * (q * 30.0).sin().abs());
            p.extra = Extra::Drop;
            p.extra2 = Extra::Sweat;
        }
        Act::EyeGym => {
            // circles, then left-right, then up-down, then a happy blink
            p.eyes = Eyes::Lens;
            p.lid = 0.0;
            p.tilt = 0.0;
            p.look = if q < 0.4 {
                let a = q / 0.4 * 4.0 * PI;
                (a.cos(), a.sin())
            } else if q < 0.65 {
                (((q - 0.4) / 0.25 * 6.0 * PI).sin(), 0.0)
            } else if q < 0.9 {
                (0.0, ((q - 0.65) / 0.25 * 6.0 * PI).sin())
            } else {
                p.eyes = Eyes::Happy;
                p.mouth = Mouth::Smile;
                (0.0, 0.0)
            };
        }
    }
    p
}

/// Draw the face with its eyes centred at (cx, cy); k scales it (1 = 28 px pill).
///
/// The eyes are two glowing rounded squares with no pupils, like a desk robot's
/// screen: they slide and lean toward where it looks, and every expression is
/// made by squashing them or cutting them with a lid.
pub fn draw_face(cr: &cairo::Context, p: &Pose, cx: f64, cy: f64, k: f64, col: (f64, f64, f64), acc: &str, a: f64) {
    let _ = cr.save();
    // a hat needs a little room above the eyes
    let hat = if acc == "hat" { 2.0 * k } else { 0.0 };
    let (lx, ly) = (p.look.0.clamp(-1.0, 1.0), p.look.1.clamp(-1.0, 1.0));
    let (cx, cy) = (cx + p.off.0 * k + lx * 3.4 * k, cy + p.off.1 * k + ly * 2.2 * k + hat);
    let (ew, eh) = (12.0 * k * p.ring, 16.0 * k * p.ring); // one eye
    let gap = 10.8 * k * p.sx; // centre to each eye
    let lw = 2.2 * k;
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);

    if acc == "headphones" {
        cr.new_path();
        let _ = cr.save();
        cr.translate(cx, cy + 1.0 * k);
        cr.scale(1.0, 0.62);
        cr.arc(0.0, 0.0, gap + ew / 2.0 + 3.6 * k, PI, 2.0 * PI);
        let _ = cr.restore();
        cr.set_line_width(2.0 * k);
        cr.set_source_rgba(0.78, 0.78, 0.82, a);
        let _ = cr.stroke();
    }

    for side in [-1.0f64, 1.0] {
        // the eye on the side it looks toward is a little bigger
        let lean = 1.0 + 0.1 * lx * side;
        let (w, h) = (ew * lean, eh * lean);
        let (ex, ey) = (cx + side * gap, cy);
        let glow = |cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64| {
            rounded(cr, x - 1.8 * k, y - 1.8 * k, w + 3.6 * k, h + 3.6 * k, r + 1.8 * k);
            cr.set_source_rgba(col.0, col.1, col.2, 0.22 * a);
            let _ = cr.fill();
            rounded(cr, x, y, w, h, r);
            cr.set_source_rgba(col.0, col.1, col.2, a);
            let _ = cr.fill();
        };
        match p.eyes {
            Eyes::Lens => {
                let _ = cr.save();
                // blink: squash toward the middle
                let hh = (h * p.open).max(2.2 * k);
                let top = ey - hh / 2.0;
                if p.lid > 0.0 || p.tilt != 0.0 {
                    // the lid: keep only what is below a (tilted) line
                    let base = top + p.lid * hh;
                    let (xo, xi) = (ex - side * (w / 2.0 + 3.0 * k), ex + side * (w / 2.0 + 3.0 * k));
                    let slope = p.tilt * hh * 0.32;
                    cr.new_path();
                    cr.move_to(xo, base - slope);
                    cr.line_to(xi, base + slope);
                    cr.line_to(xi, ey + h);
                    cr.line_to(xo, ey + h);
                    cr.close_path();
                    cr.clip();
                }
                glow(cr, ex - w / 2.0, top, w, hh, (3.6 * k).min(hh / 2.0));
                let _ = cr.restore();
            }
            Eyes::Happy => {
                // ^ ^ : the eye with its lower part cut away in a curve
                let _ = cr.save();
                cr.new_path();
                cr.rectangle(ex - w, ey - h, 2.0 * w, 2.0 * h);
                cr.new_sub_path();
                let _ = cr.save();
                cr.translate(ex, ey + h * 0.5);
                cr.scale(w * 0.5, h * 0.48);
                cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
                let _ = cr.restore();
                cr.set_fill_rule(cairo::FillRule::EvenOdd);
                cr.clip();
                cr.set_fill_rule(cairo::FillRule::Winding);
                glow(cr, ex - w / 2.0, ey - h / 2.0, w, h * 0.8, 3.6 * k);
                let _ = cr.restore();
            }
            Eyes::Closed => {
                // asleep: a thin bar, a little low
                glow(cr, ex - w / 2.0, ey + h * 0.18, w, 2.4 * k, 1.2 * k);
            }
            Eyes::Squint => {
                // > on the left, < on the right
                let d = -side;
                cr.new_path();
                cr.move_to(ex - d * w * 0.38, ey - h * 0.36);
                cr.line_to(ex + d * w * 0.38, ey);
                cr.line_to(ex - d * w * 0.38, ey + h * 0.36);
                cr.set_line_width(lw * 2.6);
                cr.set_source_rgba(col.0, col.1, col.2, 0.22 * a);
                let _ = cr.stroke_preserve();
                cr.set_line_width(lw * 1.15);
                cr.set_source_rgba(col.0, col.1, col.2, a);
                let _ = cr.stroke();
            }
            Eyes::Spiral => {
                cr.new_path();
                let steps = 40;
                for i in 0..=steps {
                    let f = i as f64 / steps as f64;
                    let ang = p.spin * side + f * 4.0 * PI;
                    let rad = f * w * 0.5;
                    let (x, y) = (ex + ang.cos() * rad, ey + ang.sin() * rad);
                    if i == 0 { cr.move_to(x, y) } else { cr.line_to(x, y) }
                }
                cr.set_line_width(lw * 0.75);
                cr.set_source_rgba(col.0, col.1, col.2, a);
                let _ = cr.stroke();
            }
        }
    }

    // a mouth only where the eyes cannot say it alone
    let my = cy + eh / 2.0 + 3.2 * k;
    cr.set_line_width(lw * 0.8);
    cr.set_source_rgba(col.0, col.1, col.2, a);
    match p.mouth {
        Mouth::O(sz) if sz > 0.3 => {
            cr.new_path();
            let _ = cr.save();
            cr.translate(cx, my);
            cr.scale(0.85, 1.0);
            cr.arc(0.0, 0.0, sz.min(4.2) * 0.55 * k, 0.0, 2.0 * PI);
            let _ = cr.restore();
            let _ = cr.fill();
        }
        Mouth::Wavy => {
            cr.new_path();
            for i in 0..=12 {
                let f = i as f64 / 12.0;
                let (x, y) = (cx - 3.5 * k + f * 7.0 * k, my + (f * 3.0 * PI).sin() * 0.8 * k);
                if i == 0 { cr.move_to(x, y) } else { cr.line_to(x, y) }
            }
            let _ = cr.stroke();
        }
        _ => {}
    }

    // accessories in front
    match acc {
        "glasses" => {
            cr.set_line_width(1.2 * k);
            cr.set_source_rgba(0.92, 0.92, 0.95, 0.9 * a);
            for side in [-1.0f64, 1.0] {
                rounded(cr, cx + side * gap - ew / 2.0 - 2.4 * k, cy - eh / 2.0 - 2.2 * k, ew + 4.8 * k, eh + 4.4 * k, 4.0 * k);
                let _ = cr.stroke();
            }
            cr.move_to(cx - gap + ew / 2.0 + 2.4 * k, cy - 1.5 * k);
            cr.line_to(cx + gap - ew / 2.0 - 2.4 * k, cy - 1.5 * k);
            let _ = cr.stroke();
        }
        "hat" => {
            // a low beanie with a bobble
            let top = cy - eh / 2.0 - 1.4 * k;
            cr.new_path();
            let _ = cr.save();
            cr.translate(cx, top);
            cr.scale(1.0, 0.5);
            cr.arc(0.0, 0.0, 10.5 * k, PI, 2.0 * PI);
            let _ = cr.restore();
            cr.close_path();
            cr.set_source_rgba(0.95, 0.33, 0.36, a);
            let _ = cr.fill();
            rounded(cr, cx - 12.5 * k, top - 0.6 * k, 25.0 * k, 2.4 * k, 1.2 * k);
            cr.set_source_rgba(0.98, 0.98, 0.98, a);
            let _ = cr.fill();
            cr.new_path();
            cr.arc(cx, top - 5.6 * k, 1.8 * k, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
        "headphones" => {
            for side in [-1.0f64, 1.0] {
                rounded(cr, cx + side * (gap + ew / 2.0 + 3.6 * k) - 2.6 * k, cy - 4.5 * k, 5.2 * k, 9.0 * k, 2.4 * k);
                cr.set_source_rgba(0.78, 0.78, 0.82, a);
                let _ = cr.fill();
            }
        }
        _ => {}
    }

    // little extras on the right
    let r = eh / 2.0;
    let (xx, xy) = (cx + gap + ew / 2.0 + 5.0 * k, cy - r * 0.6);
    for extra in [p.extra, p.extra2] {
        draw_extra(cr, extra, p, cx, cy, gap, r, k, xx, xy, a);
    }
    let _ = cr.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_extra(cr: &cairo::Context, extra: Extra, p: &Pose, cx: f64, cy: f64, gap: f64, r: f64, k: f64, xx: f64, xy: f64, a: f64) {
    let blue = (0.40, 0.72, 1.0);
    let drop = |cr: &cairo::Context, x: f64, y: f64, s: f64, c: (f64, f64, f64)| {
        cr.new_path();
        cr.move_to(x, y - 2.6 * s);
        cr.curve_to(x + 2.2 * s, y + 0.2 * s, x + 1.8 * s, y + 2.0 * s, x, y + 2.0 * s);
        cr.curve_to(x - 1.8 * s, y + 2.0 * s, x - 2.2 * s, y + 0.2 * s, x, y - 2.6 * s);
        cr.set_source_rgba(c.0, c.1, c.2, a);
        let _ = cr.fill();
    };
    match extra {
        Extra::None => {}
        Extra::Sweat => {
            let f = (p.t * 0.9).fract();
            drop(cr, cx - gap - r - 3.0 * k, cy - r * 0.4 + f * 4.0 * k, k * 0.95, blue);
        }
        Extra::Zz => {
            // z, zz, zzz: one step per redraw while asleep (about once a second)
            let n = (p.t / ZZ_STEP_MS as f64 * 1000.0) as u64 % 3 + 1;
            for i in 0..n {
                let f = i as f64;
                let size = format!("Inter Semi-Bold {:.1}", (5.0 + f * 1.3) * k);
                text(cr, "z", xx - 2.0 * k + f * 3.2 * k, xy + 2.5 * k - f * 4.2 * k, 12.0 * k, &size, WHITE, a * (0.95 - f * 0.2), pango::Alignment::Left);
            }
        }
        Extra::Note => {
            let f = (p.t * 0.6).fract();
            text(cr, "♪", xx - 1.0 * k, xy - 3.0 * k - f * 4.0 * k, 12.0 * k, &format!("Inter {:.1}", 7.5 * k), WHITE, a * (1.0 - f * 0.8), pango::Alignment::Left);
        }
        Extra::Drop => drop(cr, xx + 1.0 * k, xy + 3.0 * k, k * 1.2, blue),
        Extra::Bolt => {
            let (x, y) = (xx, xy);
            cr.new_path();
            cr.move_to(x + 1.5 * k, y - 4.0 * k);
            cr.line_to(x - 1.8 * k, y + 0.8 * k);
            cr.line_to(x + 0.4 * k, y + 0.8 * k);
            cr.line_to(x - 1.0 * k, y + 5.0 * k);
            cr.line_to(x + 2.6 * k, y - 0.6 * k);
            cr.line_to(x + 0.4 * k, y - 0.6 * k);
            cr.close_path();
            cr.set_source_rgba(1.0, 0.84, 0.2, a);
            let _ = cr.fill();
        }
        Extra::Blush => {
            for side in [-1.0f64, 1.0] {
                cr.new_path();
                let _ = cr.save();
                cr.translate(cx + side * (gap + 1.0 * k), cy + r + 1.2 * k);
                cr.scale(1.0, 0.5);
                cr.arc(0.0, 0.0, 3.0 * k, 0.0, 2.0 * PI);
                let _ = cr.restore();
                cr.set_source_rgba(1.0, 0.45, 0.6, 0.55 * a);
                let _ = cr.fill();
            }
        }
        Extra::Sparkle => {
            let f = (p.t * 2.0).sin().abs() * 0.5 + 0.6;
            let (x, y, s) = (xx, xy, 4.6 * k * f);
            cr.new_path();
            cr.move_to(x, y - s);
            cr.line_to(x + s * 0.25, y - s * 0.25);
            cr.line_to(x + s, y);
            cr.line_to(x + s * 0.25, y + s * 0.25);
            cr.line_to(x, y + s);
            cr.line_to(x - s * 0.25, y + s * 0.25);
            cr.line_to(x - s, y);
            cr.line_to(x - s * 0.25, y - s * 0.25);
            cr.close_path();
            cr.set_source_rgba(1.0, 0.9, 0.4, a);
            let _ = cr.fill();
        }
    }
}

// ------------------------------------------------------------------ where faces are
thread_local! {
    /// Faces drawn in the island window (window coordinates), repainted while they move.
    static FACES: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
    /// The island window's top-left corner on the screen.
    pub static ORIGIN: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((0.0, 0.0)) };
    static DOCK: RefCell<Option<Dock>> = const { RefCell::new(None) };
}

pub fn clear_faces() {
    FACES.with(|f| f.borrow_mut().clear());
}

/// Draw a face in the island window and remember where, so it can be repainted alone.
pub fn face_in_island(cr: &cairo::Context, s: &State, music: bool, cx: f64, cy: f64, k: f64, a: f64) {
    let (ox, oy) = ORIGIN.with(|o| o.get());
    let p = pose(s, music, ox + cx, oy + cy);
    draw_face(cr, &p, cx, cy, k, eye_rgb(&s.cfg.eye_color), &s.cfg.accessory, a);
    let rect = (cx - 36.0 * k, cy - 17.0 * k, 72.0 * k, 34.0 * k);
    FACES.with(|f| {
        let mut f = f.borrow_mut();
        if !f.contains(&rect) {
            f.push(rect);
        }
    });
}

/// Is a robot face on screen now (in the island, a banner, or on the dock)?
fn visible(s: &State) -> bool {
    if !s.cfg.robot {
        return false;
    }
    let (m, _) = s.modes();
    let in_island = match m {
        Mode::Idle => s.cfg.idle == "robot" || s.cfg.idle == "clock_robot",
        Mode::Compact => s.cfg.robot_music,
        Mode::Timer => s.clock.focus,
        Mode::Banner => s.event.as_ref().map_or(false, |e| e.robot.is_some()),
        Mode::Dash => s.dash.tab == dashboard::TAB_HEALTH,
        _ => false,
    };
    in_island || DOCK.with(|d| d.borrow().as_ref().map_or(false, |d| d.shown))
}

// ------------------------------------------------------------------ the loop
/// Frames while a blink plays (20 fps).
const FRAME_MS: u64 = 50;
/// Slow gestures (glance, yawn, stretch) need fewer frames.
const SLOW_FRAME_MS: u64 = 80;
/// Asleep: one z more every this long.
const ZZ_STEP_MS: u64 = 900;
/// How often the CPU use is summed over all processes (costly under PRoot).
const CPU_EVERY_SECS: u64 = 60;

/// Make sure the robot's timer runs (call after anything that may show a face).
pub fn kick(st: &S, win: &gtk::Window) {
    {
        let mut s = st.borrow_mut();
        if s.robot.loop_on || !visible(&s) {
            return;
        }
        s.robot.loop_on = true;
    }
    let (st2, w2) = (st.clone(), win.clone());
    glib::idle_add_local_once(move || step(st2, w2));
}

pub fn play(st: &S, win: &gtk::Window, a: Act) {
    st.borrow_mut().robot.play(a);
    kick(st, win);
    repaint(win);
}

fn repaint(win: &gtk::Window) {
    FACES.with(|f| {
        for r in f.borrow().iter() {
            damage(win, *r);
        }
    });
    // the dock robot skips the long idle gestures: it shows where they end
    let long = APP.with(|a| {
        a.borrow().as_ref().and_then(|(st, _)| st.try_borrow().ok().map(|s| {
            matches!(s.robot.act.map(|a| a.0), Some(Act::Glance | Act::LookTwice | Act::Yawn | Act::Stretch | Act::EyeGym | Act::Thirsty))
        }))
    });
    if long != Some(true) {
        dock_repaint();
    }
}

fn pointer() -> Option<(f64, f64)> {
    let seat = gdk::Display::default()?.default_seat()?;
    let (_, x, y) = seat.pointer()?.position();
    Some((x as f64, y as f64))
}

fn step(st: S, win: gtk::Window) {
    crate::count(4);
    let now = Instant::now();
    let (delay, draw) = {
        let mut guard = st.borrow_mut();
        let s: &mut State = &mut guard;
        if !visible(s) {
            s.robot.loop_on = false;
            return;
        }
        let mut draw = false;
        let follow = s.cfg.follow_cursor;
        let sleep_on = s.cfg.robot_sleep;
        let busy = s.dash.open || s.media.status == "Playing" || (s.clock.focus && s.clock.running());

        // the pointer: wakes the robot, and the eyes follow it
        if let Some(p) = pointer() {
            let r = &mut s.robot;
            if (p.0 - r.ptr.0).abs() + (p.1 - r.ptr.1).abs() > 2.0 {
                let idle_for = r.last_move.elapsed();
                r.ptr = p;
                r.last_move = now;
                r.fast_until = now + Duration::from_secs(3);
                let mut line = None;
                if let Some(since) = r.asleep_since.take() {
                    let a = if since.elapsed() > Duration::from_secs(20) { Act::WakeUp } else { Act::Blink };
                    r.play(a);
                    // back after a long time away: the walking robot says hello
                    if since.elapsed() > Duration::from_secs(300) {
                        let late = glib::DateTime::now_local().map_or(false, |d| d.hour() < 5);
                        line = Some(if late { "Still up? It's late" } else { "Welcome back!" });
                    }
                }
                // the first time someone is here in the morning: good morning
                if idle_for > Duration::from_secs(60) {
                    if let Ok(d) = glib::DateTime::now_local() {
                        if (5..12).contains(&d.hour()) && r.greeted != d.day_of_year() {
                            r.greeted = d.day_of_year();
                            line = Some("Good morning!");
                        }
                    }
                }
                if let Some(l) = line.filter(|_| s.cfg.robot_talks) {
                    say(l, 3.5);
                }
            }
        }
        if busy {
            s.robot.last_move = now;
        }
        // fall asleep after a while (sooner at night)
        let after = if night() { 120 } else { 360 };
        if sleep_on && !s.robot.asleep() && s.robot.last_move.elapsed() > Duration::from_secs(after) && s.robot.act.is_none() {
            s.robot.play(Act::Yawn);
            s.robot.asleep_since = Some(now + Duration::from_secs_f64(Act::Yawn.secs()));
        }
        if !sleep_on {
            s.robot.asleep_since = None;
        }
        // CPU and temperature, now and then
        if now >= s.robot.next_sample {
            s.robot.next_sample = now + Duration::from_secs(15);
            let was = s.robot.hot;
            s.robot.hot = sample_hot(&mut s.robot);
            draw |= was != s.robot.hot;
        }
        if now >= s.robot.next_battery {
            let b = read_battery();
            s.robot.next_battery = now + Duration::from_secs(if b.is_some() { 60 } else { 600 });
            if let (Some((_, was)), Some((_, ch))) = (s.robot.battery, b) {
                if ch && !was {
                    s.robot.play(Act::Charged);
                }
            }
            draw |= s.robot.battery.map(|b| b.0 <= 15) != b.map(|b| b.0 <= 15);
            s.robot.battery = b;
        }
        // eyes ease toward the pointer
        let r = &mut s.robot;
        let (dx, dy) = (r.ptr.0 - r.eye.0, r.ptr.1 - r.eye.1);
        let gaze_moving = follow && (dx.abs() > 6.0 || dy.abs() > 6.0);
        if gaze_moving {
            r.eye = (r.eye.0 + dx * 0.35, r.eye.1 + dy * 0.35);
            draw = true;
        } else if follow {
            r.eye = r.ptr;
        }
        // an act ends
        if let Some((_, at, dur)) = r.act {
            if at.elapsed().as_secs_f64() >= dur {
                r.act = None;
                draw = true;
            }
        }
        // an idle gesture now and then
        let asleep = r.asleep();
        if r.act.is_none() && !asleep && now >= r.next_idle {
            let x = r.rand();
            let tired = night() || r.last_move.elapsed() > Duration::from_secs(90);
            let a = if x < 0.75 {
                Act::Blink
            } else if x < 0.87 {
                Act::Glance
            } else if x < 0.92 {
                Act::LookTwice
            } else if x < if tired { 0.985 } else { 0.96 } {
                Act::Yawn
            } else {
                Act::Stretch
            };
            r.play(a);
            let wait = 5.0 + r.rand() * 6.0;
            r.next_idle = now + Duration::from_secs_f64(wait);
            draw = true;
        }
        let caption_over = r.caption.as_ref().map_or(false, |(_, u)| now >= *u);
        if caption_over {
            r.caption = None;
            let (st2, w2) = (st.clone(), win.clone());
            glib::idle_add_local_once(move || set_target(&st2, &w2));
        }
        let r = &mut s.robot;
        let forced = r.force.map_or(false, |(_, u)| now < u);
        if r.force.is_some() && !forced {
            r.force = None;
            draw = true;
        }
        let acting = r.act.is_some() || forced;
        // moving: 20 fps; asleep: z, zz, zzz once a second; else just watch the pointer
        // the pointer: 5 times a second while it moves, else once a second
        let poll = if follow && !asleep && now < r.fast_until { 200 } else { 1000 };
        let delay = if acting || gaze_moving {
            // a blink needs 20 fps; slow gestures look fine at 12
            if r.act.map_or(true, |a| a.0 == Act::Blink) { FRAME_MS } else { SLOW_FRAME_MS }
        } else if asleep {
            ZZ_STEP_MS
        } else {
            let to_idle = r.next_idle.saturating_duration_since(now).as_millis() as u64;
            to_idle.clamp(16, poll)
        };
        let music_face = s.modes().0 == Mode::Compact && s.media.status == "Playing";
        (delay, (draw || acting || asleep) && !music_face)
    };
    if draw {
        repaint(&win);
    }
    glib::timeout_add_local_once(Duration::from_millis(delay), move || step(st, win));
}

/// `dynamic-island --robot NAME`: show one gesture or mood now (for trying them out).
pub fn show_named(st: &S, win: &gtk::Window, name: &str) -> bool {
    let act = match name {
        "blink" => Some(Act::Blink),
        "glance" => Some(Act::Glance),
        "look" => Some(Act::LookTwice),
        "yawn" => Some(Act::Yawn),
        "stretch" => Some(Act::Stretch),
        "happy" => Some(Act::Happy),
        "surprised" => Some(Act::Surprised),
        "giggle" => Some(Act::Giggle),
        "dizzy" => Some(Act::Dizzy),
        "shy" => Some(Act::Shy),
        "thirsty" => Some(Act::Thirsty),
        "eyegym" => Some(Act::EyeGym),
        "charged" => Some(Act::Charged),
        "proud" => Some(Act::Proud),
        "wakeup" => Some(Act::WakeUp),
        _ => None,
    };
    let mood = match name {
        "sleepy" => Some(Mood::Sleepy),
        "sleep" => Some(Mood::Asleep),
        "hot" => Some(Mood::Hot),
        "tired" => Some(Mood::Tired),
        "focus" => Some(Mood::Focus),
        "music" => Some(Mood::Music),
        _ => None,
    };
    // the reminders, to try them out
    match name {
        "water" => {
            care::remind_water(st, win);
            return true;
        }
        "eyebreak" => {
            care::eye_break(st, win);
            return true;
        }
        "rain" => {
            // the walking robot shows its umbrella for a while
            st.borrow_mut().robot.rain_until = Some(Instant::now() + Duration::from_secs(8));
            if st.borrow().cfg.robot_talks {
                say("It's raining outside", 4.0);
            }
            dock_repaint();
            let st2 = st.clone();
            glib::timeout_add_local_once(Duration::from_secs(8), move || {
                st2.borrow_mut().robot.rain_until = None;
                dock_repaint();
            });
            return true;
        }
        _ => {}
    }
    {
        let mut s = st.borrow_mut();
        s.robot.last_move = Instant::now();
        s.robot.asleep_since = None;
        match (act, mood) {
            (Some(a), _) => s.robot.play(a),
            (_, Some(m)) => {
                s.robot.act = None;
                s.robot.force = Some((m, Instant::now() + Duration::from_secs(6)));
            }
            _ => return false,
        }
        let secs = act.map_or(6.0, |a| a.secs().max(2.5));
        s.robot.caption = Some((name.to_string(), Instant::now() + Duration::from_secs_f64(secs)));
        if s.cfg.robot_talks {
            say(name, secs);
        }
    }
    set_target(st, win);
    kick(st, win);
    repaint(win);
    true
}

/// Right-click on the robot.
pub fn poke(st: &S, win: &gtk::Window) {
    let a = {
        let mut s = st.borrow_mut();
        s.robot.last_move = Instant::now();
        if s.robot.asleep_since.take().is_some() {
            Act::WakeUp
        } else {
            s.robot.poke += 1;
            match s.robot.poke % 3 {
                1 => Act::Giggle,
                2 => Act::Dizzy,
                _ => Act::Shy,
            }
        }
    };
    play(st, win, a);
}

/// A reaction shown in the pill just before a banner, if the robot is in view.
pub fn reaction_for(s: &State, kind: Mode, title: &str) -> Option<Act> {
    if !s.cfg.robot || !s.cfg.robot_reacts || s.modes().0 != Mode::Idle || !(s.cfg.idle == "robot" || s.cfg.idle == "clock_robot") {
        return None;
    }
    match kind {
        Mode::Notify => Some(Act::Surprised),
        Mode::Shot => Some(Act::Happy),
        Mode::Banner if title == "Copied" || title == "Added to Shelf" => Some(Act::Happy),
        _ => None,
    }
}

// ------------------------------------------------------------------ the computer's state
/// Busy (over 60 % of all cores for 12 s) or hot (SoC at 70 °C or more).
/// Is the machine hot or very busy? The temperature (one small file) is read
/// every time; the CPU use only once a minute: under PRoot /proc/stat does
/// not move, so it is summed over every process (hundreds of file reads),
/// and a minute's average is what "busy" should mean anyway.
fn sample_hot(r: &mut Robot) -> bool {
    let due = r.cpu_prev.as_ref().map_or(true, |(t0, _)| t0.elapsed() >= Duration::from_secs(CPU_EVERY_SECS));
    if due {
        let now = (Instant::now(), dashboard::process_ticks());
        r.cpu_busy = false;
        if let Some((t0, prev)) = &r.cpu_prev {
            let secs = now.0.duration_since(*t0).as_secs_f64();
            let used: u64 = now.1.iter().map(|(pid, t)| t.saturating_sub(*prev.get(pid).unwrap_or(&0))).sum();
            // SAFETY: sysconf has no preconditions.
            let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f64;
            let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
            r.cpu_busy = secs > 0.5 && used as f64 / hz / secs / cpus > 0.6;
        }
        r.cpu_prev = Some(now);
    }
    let busy = r.cpu_busy;
    let temp = read_trim("/sys/class/thermal/thermal_zone0/temp").parse::<f64>().unwrap_or(0.0) / 1000.0;
    busy || temp >= 70.0
}

/// Battery percent and charging, if this system lets us read them.
pub fn read_battery() -> Option<(u8, bool)> {
    let mut names: Vec<String> = std::fs::read_dir("/sys/class/power_supply")
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    for n in ["BAT0", "BAT1", "battery", "Battery"] {
        if !names.iter().any(|x| x == n) {
            names.push(n.to_string());
        }
    }
    for n in names {
        let base = format!("/sys/class/power_supply/{n}");
        if let Ok(p) = read_trim(&format!("{base}/capacity")).parse::<u8>() {
            let st = read_trim(&format!("{base}/status"));
            return Some((p.min(100), st == "Charging" || st == "Full"));
        }
    }
    None
}

// ------------------------------------------------------------------ the walking robot
// A second, small robot lives along the bottom of the screen. Now and then it
// walks a little; when it reaches the dock it hops up, walks along the dock's
// top and hops down at the other end. Between walks it stands and blinks (the
// island robot's face), and at night it sits down and sleeps.
//
// It is a small window moved while it walks (10 fps), kept below other
// windows so it never covers an app. Most of the time it rests: then it costs
// nothing beyond the island robot's blinks.

const BOT_W: i32 = 56;
const BOT_H: i32 = 54;
const WALK_MS: u64 = 100;
const SPEED: f64 = 38.0; // px per second
const HOP_SECS: f64 = 0.55;
const WAVE_MS: u64 = 1600;
const DANCE_MS: u64 = 320; // about 94 steps a minute

#[derive(Clone, Copy, PartialEq)]
enum Gait {
    Rest,
    Walk,
    Hop { from: f64, to: f64, x0: f64, x1: f64, at: Instant },
    Drag,                         // held by the pointer
    Fall { vy: f64, from: f64 },  // let go in the air
}

struct Dock {
    win: gtk::Window,
    shown: bool,
    x: f64,       // centre, on the screen
    feet: f64,    // y of its feet
    dir: f64,     // -1 left, 1 right
    target: f64,  // where it walks to
    gait: Gait,
    step: u32,    // leg animation
    until: Instant,
    dock: Option<(f64, f64, f64)>, // the dock: left, right, top
    floor: f64,
    width: f64,
    loop_on: bool,
    rng: u64,
    press: Option<(f64, f64, f64, f64)>, // pointer and robot where button 1 went down
    gen: u64,                            // the walk loop now running
    wave_at: Option<Instant>,            // waving hello since
    last_wave: Instant,
    beat: u32,                           // dance steps while music plays
    dancing: bool,
}

impl Dock {
    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % 10_000) as f64 / 10_000.0
    }
    /// The ground under x: the dock's top over the dock, else the screen's bottom.
    fn ground(&self, x: f64) -> f64 {
        match self.dock {
            Some((l, r, top)) if x > l + 6.0 && x < r - 6.0 => top,
            _ => self.floor,
        }
    }
    fn place(&self) {
        self.win.move_((self.x - BOT_W as f64 / 2.0).round() as i32, (self.feet - BOT_H as f64).round() as i32);
        bubble_follow(self.x, self.feet);
    }
}

/// Where Plank's dock is: (left, right, top), asked from Plank.
fn plank_span() -> Option<(f64, f64, f64)> {
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    let call = |m: &str, args: Option<&Variant>, ty: &str| {
        bus.call_sync(Some("net.launchpad.plank"), "/net/launchpad/plank/dock1", "net.launchpad.plank.Items", m, args, VariantTy::new(ty).ok(), gio::DBusCallFlags::NONE, 300, gio::Cancellable::NONE).ok()
    };
    let mut items = call("GetPersistentApplications", None, "(as)")?.child_value(0).get::<Vec<String>>()?;
    items.extend(call("GetTransientApplications", None, "(as)").and_then(|v| v.child_value(0).get::<Vec<String>>()).unwrap_or_default());
    let pos = |uri: &str| -> Option<(f64, f64)> {
        let p = call("GetHoverPosition", Some(&(uri,).to_variant()), "(iiib)")?;
        p.child_value(3).get::<bool>().filter(|ok| *ok)?;
        Some((p.child_value(0).get::<i32>()? as f64, p.child_value(1).get::<i32>()? as f64))
    };
    let (first, last) = (pos(items.first()?)?, pos(items.last()?)?);
    // the points are where tooltips go: just above the icons
    Some((first.0 - 30.0, last.0 + 30.0, first.1 + 14.0))
}

pub fn setup_dock(st: &S) {
    let w = gtk::Window::new(gtk::WindowType::Toplevel);
    w.set_title("Shell Bot");
    // a dock window: the window manager keeps normal windows out of the dock's
    // strip at the bottom and would push a normal window up out of it (the
    // robot floated); a dock window may stand there. Below other windows: it
    // never covers an app.
    w.set_type_hint(gdk::WindowTypeHint::Dock);
    w.set_keep_below(true);
    w.set_decorated(false);
    w.stick();
    w.set_skip_taskbar_hint(true);
    w.set_skip_pager_hint(true);
    w.set_accept_focus(false);
    if let Some(v) = gdk::Screen::default().and_then(|s| s.rgba_visual()) {
        w.set_visual(Some(&v));
    }
    w.set_app_paintable(true);
    w.set_size_request(BOT_W, BOT_H);
    w.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::BUTTON1_MOTION_MASK);
    {
        let st2 = st.clone();
        w.connect_draw(move |_, cr| {
            dock_draw(&st2, cr);
            Propagation::Stop
        });
    }
    // drag it around: press, move, let go (it falls back to the ground)
    w.connect_button_press_event(|_, ev| {
        if ev.button() == 1 {
            let (px, py) = ev.root();
            DOCK.with(|d| {
                if let Some(d) = d.borrow_mut().as_mut() {
                    d.press = Some((px, py, d.x, d.feet));
                }
            });
        }
        Propagation::Stop
    });
    {
        let st2 = st.clone();
        w.connect_motion_notify_event(move |_, ev| {
            let (px, py) = ev.root();
            let started = DOCK.with(|d| {
                let mut b = d.borrow_mut();
                let Some(d) = b.as_mut() else { return false };
                let Some((sx, sy, x0, f0)) = d.press else { return false };
                if d.gait != Gait::Drag && (px - sx).abs() + (py - sy).abs() < 6.0 {
                    return false;
                }
                let first = d.gait != Gait::Drag;
                d.gait = Gait::Drag;
                d.x = (x0 + px - sx).clamp(BOT_W as f64 / 2.0, d.width - BOT_W as f64 / 2.0);
                d.feet = (f0 + py - sy).clamp(BOT_H as f64, d.floor);
                d.place();
                d.win.queue_draw();
                first
            });
            if started {
                if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
                    st2.borrow_mut().robot.play_for(Act::Surprised, 3600.0);
                    kick(&st2, &win);
                }
            }
            Propagation::Stop
        });
    }
    {
        let st2 = st.clone();
        w.connect_button_release_event(move |_, ev| {
            let Some((_, win)) = APP.with(|a| a.borrow().clone()) else { return Propagation::Stop };
            let dropped = DOCK.with(|d| {
                let mut b = d.borrow_mut();
                let Some(d) = b.as_mut() else { return false };
                d.press = None;
                if d.gait == Gait::Drag {
                    d.gait = Gait::Fall { vy: 0.0, from: d.feet };
                    return true;
                }
                false
            });
            if dropped {
                st2.borrow_mut().robot.stop(Act::Surprised);
                walk_kick(&st2);
                return Propagation::Stop;
            }
            if ev.button() == 3 {
                let menu = gtk::Menu::new();
                let hide = gtk::MenuItem::with_label("Hide Shell Bot");
                hide.connect_activate(|_| set_conf("dock_robot", serde_json::Value::Bool(false)));
                menu.append(&hide);
                menu.show_all();
                menu.popup_at_pointer(Some(ev));
            } else {
                poke(&st2, &win);
                // a happy little hop on the spot
                DOCK.with(|d| {
                    if let Some(d) = d.borrow_mut().as_mut() {
                        if d.gait == Gait::Rest {
                            let g = d.feet;
                            d.gait = Gait::Hop { from: g, to: g, x0: d.x, x1: d.x, at: Instant::now() };
                            d.wave_at = Some(Instant::now());
                            d.last_wave = Instant::now();
                        }
                    }
                });
                walk_kick(&st2);
            }
            Propagation::Stop
        });
    }
    let (sw, sh) = gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| (m.geometry().width() as f64, m.geometry().height() as f64)).unwrap_or((1228.0, 800.0));
    let now = Instant::now();
    DOCK.with(|d| {
        *d.borrow_mut() = Some(Dock {
            win: w,
            shown: false,
            x: 60.0,
            feet: sh,
            dir: 1.0,
            target: 60.0,
            gait: Gait::Rest,
            step: 0,
            until: now + Duration::from_secs(4),
            dock: None,
            floor: sh,
            width: sw,
            loop_on: false,
            rng: (now_secs() * 7919.0) as u64 | 1,
            press: None,
            gen: 0,
            wave_at: None,
            last_wave: now,
            beat: 0,
            dancing: false,
        })
    });
    let st2 = st.clone();
    dock_place(&st2);
    glib::timeout_add_seconds_local(20, move || {
        dock_place(&st2);
        ControlFlow::Continue
    });
}

/// Show or hide the walking robot to follow the settings, and learn where the dock is.
pub fn dock_place(st: &S) {
    let want = {
        let s = st.borrow();
        s.cfg.robot && s.cfg.dock_robot && !cover::fullscreen()
    };
    let span = if want { plank_span() } else { None };
    let shown_now = DOCK.with(|d| {
        let mut d = d.borrow_mut();
        let Some(d) = d.as_mut() else { return false };
        d.dock = span;
        if want && !d.shown {
            // start on the floor, left of the dock
            d.x = span.map_or(80.0, |(l, _, _)| (l - 60.0).max(30.0));
            d.feet = d.ground(d.x);
            d.place();
            d.win.show_all();
            if let Some(gw) = d.win.window() {
                let reg = cairo::Region::create_rectangle(&cairo::RectangleInt::new(6, 2, BOT_W - 12, BOT_H - 2));
                gw.input_shape_combine_region(&reg, 0, 0);
            }
            d.shown = true;
            return true;
        }
        if !want && d.shown {
            d.win.hide();
            d.shown = false;
        }
        false
    });
    if shown_now {
        walk_kick(st);
        if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
            kick(st, &win);
        }
    }
}

/// The screen changed size: a new floor and width; the robot stays on screen.
pub fn screen_changed(st: &S) {
    let Some(g) = gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| m.geometry()) else { return };
    DOCK.with(|d| {
        if let Some(d) = d.borrow_mut().as_mut() {
            d.width = g.width() as f64;
            d.floor = g.height() as f64;
            d.x = d.x.clamp(30.0, d.width - 30.0);
            d.dock = None; // asked again below
            d.feet = d.floor;
            if d.shown {
                d.place();
            }
        }
    });
    dock_place(st);
    walk_kick(st);
}

/// Run the walk now: a waiting rest timer is dropped (its generation is old).
fn walk_kick(st: &S) {
    let gen = DOCK.with(|d| {
        let mut d = d.borrow_mut();
        match d.as_mut() {
            Some(d) if d.shown => {
                d.loop_on = true;
                d.gen += 1;
                Some(d.gen)
            }
            _ => None,
        }
    });
    if let Some(gen) = gen {
        let st2 = st.clone();
        glib::idle_add_local_once(move || walk_step(st2, gen));
    }
}

/// One beat of the walk: rest, walk a little, hop at the dock's ends.
fn walk_step(st: S, gen: u64) {
    let now = Instant::now();
    let (asleep, night_now, music, ptr, ptr_active) = {
        let s = st.borrow();
        let asleep = s.robot.asleep() || mood(&s) == Mood::Asleep;
        let music = s.cfg.robot_music && s.media.status == "Playing" && !asleep;
        (asleep, s.cfg.robot_sleep && night(), music, s.robot.ptr, now < s.robot.fast_until)
    };
    // the dock's top is behind a window (one is maximized): do not climb it
    let dock_hidden = cover::covered();
    let mut landed: Option<f64> = None; // a fall ended: how far it fell
    let delay = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut() else { return None };
        if d.gen != gen {
            return None; // a newer loop runs
        }
        if !d.shown {
            d.loop_on = false;
            return None;
        }
        match d.gait {
            Gait::Rest => {
                // waving hello: frames until the wave is over
                if let Some(at) = d.wave_at {
                    if at.elapsed() < Duration::from_millis(WAVE_MS) {
                        d.win.queue_draw();
                        return Some(90);
                    }
                    d.wave_at = None;
                    d.win.queue_draw();
                }
                // the pointer comes close: wave (now and then)
                let near = (ptr.0 - d.x).abs() < 70.0 && (ptr.1 - (d.feet - 27.0)).abs() < 60.0;
                if near && !asleep && d.last_wave.elapsed() > Duration::from_secs(40) {
                    d.wave_at = Some(now);
                    d.last_wave = now;
                    return Some(10);
                }
                // music: it stays and dances to the beat
                if music {
                    d.dancing = true;
                    d.beat = d.beat.wrapping_add(1);
                    d.win.queue_draw();
                    return Some(DANCE_MS);
                }
                if d.dancing {
                    d.dancing = false;
                    d.win.queue_draw();
                }
                if asleep || now < d.until {
                    // nothing moves: come back when the rest is over (sooner
                    // while the pointer moves: it may come to say hello)
                    let cap = if ptr_active { 700 } else { 5000 };
                    let wait = if asleep { 5000 } else { d.until.saturating_duration_since(now).as_millis() as u64 };
                    return Some(wait.clamp(50, cap));
                }
                // pick somewhere to go: sometimes across the dock
                let r = d.rand();
                let span = 90.0 + r * 260.0;
                let mut dir = if d.rand() < 0.5 { -1.0 } else { 1.0 };
                if d.x + dir * span < 30.0 || d.x + dir * span > d.width - 30.0 {
                    dir = -dir;
                }
                d.dir = dir;
                d.target = (d.x + dir * span).clamp(30.0, d.width - 30.0);
                d.gait = Gait::Walk;
                Some(WALK_MS)
            }
            Gait::Walk => {
                let nx = d.x + SPEED * WALK_MS as f64 / 1000.0 * d.dir;
                let g1 = d.ground(nx);
                if g1 < d.feet - 1.0 && dock_hidden {
                    // the dock is behind a window: turn around
                    d.dir = -d.dir;
                    d.target = (d.x + d.dir * 120.0).clamp(30.0, d.width - 30.0);
                } else if (g1 - d.feet).abs() > 1.0 {
                    // the dock's edge (or it stands behind the dock): hop
                    let x1 = d.x + d.dir * 26.0;
                    d.gait = Gait::Hop { from: d.feet, to: d.ground(x1), x0: d.x, x1, at: now };
                } else {
                    d.x = nx;
                    d.step = d.step.wrapping_add(1);
                    if (d.target - d.x) * d.dir <= 0.0 {
                        d.gait = Gait::Rest;
                        let rest = if night_now { 45.0 } else { 20.0 } + d.rand() * 40.0;
                        d.until = now + Duration::from_secs_f64(rest);
                    }
                }
                d.place();
                // moving the window needs no repaint: the pose changes every 2nd step
                if d.step % 2 == 0 || d.gait != Gait::Walk {
                    d.win.queue_draw();
                }
                Some(WALK_MS)
            }
            Gait::Hop { from, to, x0, x1, at } => {
                let p = (at.elapsed().as_secs_f64() / HOP_SECS).min(1.0);
                d.x = x0 + (x1 - x0) * p;
                // a parabola from one ground to the other, 22 px above the higher one
                let peak = from.min(to) - 22.0;
                let a = from + (to - from) * p;
                d.feet = a - (4.0 * p * (1.0 - p)) * (a - peak).max(0.0);
                if p >= 1.0 {
                    d.feet = to;
                    let still = (x1 - x0).abs() < 1.0;
                    d.gait = if still { Gait::Rest } else { Gait::Walk };
                    if still {
                        d.until = d.until.max(now + Duration::from_secs(3));
                    }
                }
                d.place();
                d.win.queue_draw();
                Some(40)
            }
            // held: the pointer moves it; just keep an eye on it
            Gait::Drag => Some(250),
            Gait::Fall { vy, from } => {
                let dt = 0.04;
                let vy = vy + 1800.0 * dt;
                // over the dock it lands on top; let go below the dock's top, on the floor
                let ground = match d.dock {
                    Some((l, r, top)) if d.x > l + 6.0 && d.x < r - 6.0 && from <= top + 2.0 => top,
                    _ => d.floor,
                };
                let nf = d.feet + vy * dt;
                if nf >= ground {
                    d.feet = ground;
                    d.gait = Gait::Rest;
                    d.until = now + Duration::from_secs(5);
                    landed = Some(ground - from);
                    d.wave_at = Some(now);
                    d.last_wave = now;
                } else {
                    d.feet = nf;
                    d.gait = Gait::Fall { vy, from };
                }
                d.place();
                d.win.queue_draw();
                Some(40)
            }
        }
    });
    if let Some(h) = landed {
        if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
            // a long fall makes it dizzy, a short one is fun
            play(&st, &win, if h > 140.0 { Act::Dizzy } else { Act::Happy });
        }
    }
    match delay {
        Some(ms) => {
            glib::timeout_add_local_once(Duration::from_millis(ms), move || walk_step(st, gen));
        }
        None => {}
    }
}

// ------------------------------------------------------------------ the speech bubble
// When something happens (a notification, a reminder, a copied text) the
// walking robot says it in a bubble over its head, as if it talks.

const BUBBLE_MAX_W: f64 = 240.0;
const BUBBLE_FONT: &str = "Sans 9";
const TAIL: f64 = 7.0;

struct Bubble {
    win: gtk::Window,
    text: String,
    size: (i32, i32),
    gen: u64,
    at: (i32, i32), // where we put it (asking the window would ask the X server)
}

thread_local! {
    static BUBBLE: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

fn bubble_window() -> gtk::Window {
    // a popup: above everything while it talks, and the window manager does not move it
    let w = gtk::Window::new(gtk::WindowType::Popup);
    w.set_type_hint(gdk::WindowTypeHint::Tooltip);
    if let Some(v) = gdk::Screen::default().and_then(|s| s.rgba_visual()) {
        w.set_visual(Some(&v));
    }
    w.set_app_paintable(true);
    w.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    w.connect_draw(|_, cr| {
        bubble_draw(cr);
        Propagation::Stop
    });
    // a click on the bubble closes it
    w.connect_button_press_event(|w, _| {
        w.hide();
        Propagation::Stop
    });
    w
}

/// The walking robot says `text` for `secs` (nothing if it is hidden).
pub fn say(text: &str, secs: f64) {
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return;
    }
    let Some((x, feet)) = DOCK.with(|d| d.borrow().as_ref().filter(|d| d.shown).map(|d| (d.x, d.feet))) else { return };
    // a little hop on the spot as it starts to talk
    let hop = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut() else { return false };
        if d.gait != Gait::Rest || d.dancing {
            return false;
        }
        d.gait = Gait::Hop { from: d.feet, to: d.feet, x0: d.x, x1: d.x, at: Instant::now() };
        true
    });
    if hop {
        if let Some((st, _)) = APP.with(|a| a.borrow().clone()) {
            walk_kick(&st);
        }
    }
    // measure the text: at most two lines, BUBBLE_MAX_W wide
    let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).ok();
    let Some(cr) = surf.as_ref().and_then(|s| cairo::Context::new(s).ok()) else { return };
    let lay = make_layout(&cr, &text, BUBBLE_FONT);
    lay.set_width(((BUBBLE_MAX_W - 20.0) as i32) * pango::SCALE);
    lay.set_wrap(pango::WrapMode::WordChar);
    lay.set_height(-2);
    lay.set_ellipsize(pango::EllipsizeMode::End);
    let (_, ink) = lay.pixel_extents();
    let (tw, th) = (ink.width().max(10) as f64, ink.height().max(10) as f64);
    let size = ((tw + 22.0).ceil() as i32, (th + 14.0 + TAIL).ceil() as i32);
    let gen = BUBBLE.with(|b| {
        let mut b = b.borrow_mut();
        let b = b.get_or_insert_with(|| Bubble { win: bubble_window(), text: String::new(), size: (0, 0), gen: 0, at: (-1, -1) });
        b.text = text;
        b.size = size;
        b.gen += 1;
        // a shown popup shrinks late (it was drawn left of the robot): resize it hidden
        if b.win.size() != size {
            b.win.hide();
        }
        b.win.resize(size.0, size.1);
        b.win.set_size_request(size.0, size.1);
        b.gen
    });
    BUBBLE.with(|b| {
        if let Some(b) = b.borrow_mut().as_mut() {
            b.at = (-1, -1); // place it again
            b.win.show_all();
            b.win.queue_draw();
        }
    });
    bubble_follow(x, feet);
    glib::timeout_add_local_once(Duration::from_secs_f64(secs.clamp(2.5, 8.0)), move || {
        BUBBLE.with(|b| {
            if let Some(b) = b.borrow().as_ref().filter(|b| b.gen == gen) {
                b.win.hide();
            }
        })
    });
}

/// Keep the bubble over the robot's head (it may walk or be dragged while it talks).
fn bubble_follow(x: f64, feet: f64) {
    BUBBLE.with(|b| {
        let mut b = b.borrow_mut();
        let Some(b) = b.as_mut() else { return };
        if !b.win.is_visible() {
            return; // placed when it shows
        }
        let sw = gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| m.geometry().width()).unwrap_or(1228);
        let (w, h) = b.size;
        let bx = ((x - w as f64 / 2.0).round() as i32).clamp(2, sw - w - 2);
        let by = (feet - BOT_H as f64 - h as f64 + 6.0).round() as i32;
        if b.at != (bx, by) {
            b.at = (bx, by);
            b.win.move_(bx, by);
            // the tail points at the robot even when the bubble is pushed in at an edge
            b.win.queue_draw();
        }
    });
}

fn bubble_draw(cr: &cairo::Context) {
    cr.set_operator(cairo::Operator::Source);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    let _ = cr.paint();
    cr.set_operator(cairo::Operator::Over);
    let Some((text, (w, h), bx)) = BUBBLE.with(|b| b.borrow().as_ref().map(|b| (b.text.clone(), b.size, b.at.0))) else { return };
    let Some(x) = DOCK.with(|d| d.borrow().as_ref().map(|d| d.x)) else { return };
    let (w, h) = (w as f64, h as f64);
    let bh = h - TAIL;
    // the tail's tip: over the robot
    let tip = (x - bx as f64).clamp(14.0, w - 14.0);
    rounded(cr, 0.5, 0.5, w - 1.0, bh - 1.0, 10.0);
    cr.move_to(tip - 6.0, bh - 1.5);
    cr.line_to(tip, h - 0.5);
    cr.line_to(tip + 6.0, bh - 1.5);
    cr.close_path();
    cr.set_source_rgba(0.98, 0.98, 0.99, 0.97);
    let _ = cr.fill_preserve();
    cr.set_line_width(1.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.16);
    let _ = cr.stroke();
    let lay = make_layout(cr, &text, BUBBLE_FONT);
    lay.set_width(((w - 20.0) as i32) * pango::SCALE);
    lay.set_wrap(pango::WrapMode::WordChar);
    lay.set_height(-2);
    lay.set_ellipsize(pango::EllipsizeMode::End);
    lay.set_alignment(pango::Alignment::Center);
    let (_, ink) = lay.pixel_extents();
    cr.set_source_rgba(0.1, 0.1, 0.12, 1.0);
    cr.move_to(10.0, (bh - ink.height() as f64) / 2.0 - ink.y() as f64);
    pangocairo::functions::show_layout(cr, &lay);
}

fn dock_repaint() {
    DOCK.with(|d| {
        if let Some(d) = d.borrow().as_ref().filter(|d| d.shown) {
            d.win.queue_draw();
        }
    });
}

fn dock_draw(st: &S, cr: &cairo::Context) {
    crate::count(5);
    cr.set_operator(cairo::Operator::Source);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    let _ = cr.paint();
    cr.set_operator(cairo::Operator::Over);
    let Some((x, feet, dir, gait, step, wave_at, dancing, beat)) = DOCK.with(|d| d.borrow().as_ref().map(|d| (d.x, d.feet, d.dir, d.gait, d.step, d.wave_at, d.dancing, d.beat))) else { return };
    let s = st.borrow();
    let asleep = s.robot.asleep() || mood(&s) == Mood::Asleep;
    let w = BOT_W as f64;
    let h = BOT_H as f64;
    let col = eye_rgb(&s.cfg.eye_color);
    let walking = gait == Gait::Walk;
    let hopping = matches!(gait, Gait::Hop { .. });
    let held = matches!(gait, Gait::Drag | Gait::Fall { .. });
    // sitting down to sleep: the body sinks onto its legs
    let sink = if asleep { 5.0 } else { 0.0 };
    let dance = dancing && gait == Gait::Rest;
    let waving = wave_at.map(|t| t.elapsed().as_secs_f64()).filter(|t| *t < WAVE_MS as f64 / 1000.0 && gait == Gait::Rest);
    let bob = if walking && (step / 2) % 2 == 1 { -1.0 } else if dance && beat % 2 == 0 { -2.5 } else { 0.0 };
    // dancing sways side to side
    let sway = if dance { if beat % 4 < 2 { -1.5 } else { 1.5 } } else { 0.0 };
    let _ = cr.save();
    cr.translate(sway, 0.0);
    let dark = (0.07, 0.07, 0.08);

    // legs
    for (i, lx) in [w / 2.0 - 7.0, w / 2.0 + 3.0].iter().enumerate() {
        let lift = if walking && (step / 2 + i as u32) % 2 == 0 { 2.5 } else { 0.0 };
        let lh = if held { 9.0 } else if asleep { 2.0 } else if hopping { 4.0 } else { 7.0 - lift };
        rounded(cr, *lx, h - lh - 0.5 - lift * 0.3, 4.0, lh, 2.0);
        cr.set_source_rgba(0.30, 0.30, 0.34, 1.0);
        let _ = cr.fill();
    }
    // body
    let by = h - 7.0 - 9.0 + sink + bob;
    rounded(cr, w / 2.0 - 11.0, by, 22.0, 10.0, 4.0);
    cr.set_source_rgba(0.20, 0.20, 0.23, 1.0);
    let _ = cr.fill();
    // rain outside: it holds an umbrella in its right hand, behind its head
    let rain = dashboard::raining(&s.dash) || s.robot.rain_until.map_or(false, |t| Instant::now() < t);
    let umbrella = rain && !held && !hopping;
    if umbrella {
        let hand = (w / 2.0 + 12.5 + UMBRELLA_ARM.sin() * 9.0, by + 3.0 + UMBRELLA_ARM.cos() * 9.0);
        draw_umbrella(cr, hand, w);
    }
    // head: a dark screen with the eyes
    let (hw, hh) = (42.0, 30.0);
    let (hx, hy) = (w / 2.0 - hw / 2.0, by - hh + 2.0);
    rounded(cr, hx, hy, hw, hh, 10.0);
    cr.set_source_rgba(dark.0, dark.1, dark.2, 0.97);
    let _ = cr.fill_preserve();
    cr.set_line_width(1.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.16);
    let _ = cr.stroke();
    // antenna
    cr.move_to(w / 2.0, hy);
    cr.line_to(w / 2.0 - dir * 1.5, hy - 4.5);
    cr.set_line_width(1.5);
    cr.set_source_rgba(0.55, 0.55, 0.6, 1.0);
    let _ = cr.stroke();
    cr.new_path();
    cr.arc(w / 2.0 - dir * 1.5, hy - 5.5, 2.0, 0.0, 2.0 * PI);
    cr.set_source_rgba(col.0, col.1, col.2, 1.0);
    let _ = cr.fill();
    // the face looks where it goes
    let (fx, fy) = (w / 2.0, hy + hh / 2.0);
    let mut p = pose(&s, false, x - w / 2.0 + fx, feet - h + fy);
    if walking || hopping {
        p.look = (dir * 0.9, 0.0);
    }
    let _ = cr.save();
    rounded(cr, hx + 2.0, hy + 2.0, hw - 4.0, hh - 4.0, 8.0);
    cr.clip();
    if dance || waving.is_some() {
        p.eyes = Eyes::Happy;
    }
    draw_face(cr, &p, fx, fy, 0.68, col, &s.cfg.accessory, 1.0);
    let _ = cr.restore();
    if asleep {
        // z z over its head (still: nothing has to move while it sleeps)
        // (the head sits low while it sleeps: there is room above it)
        for (zx, zy, font) in [(hx + hw - 9.0, (hy - 11.0).max(2.0), "Inter Bold 6"), (hx + hw - 2.0, (hy - 15.0).max(0.0), "Inter Bold 8")] {
            let lay = make_layout(cr, "z", font);
            cr.set_source_rgba(col.0, col.1, col.2, 0.85);
            cr.move_to(zx, zy);
            pangocairo::functions::show_layout(cr, &lay);
        }
    }

    // arms: angle from hanging straight down, outwards
    let (left, right) = if held {
        // held up in the air: both arms up, flailing a little
        let f = (now_secs() * 18.0).sin() * 0.25;
        (2.2 + f, 2.2 - f)
    } else if hopping {
        (2.0, 2.0)
    } else if let Some(t) = waving {
        // one arm up, waving (the one on the side it faces)
        let wv = 1.9 + (t * 13.0).sin() * 0.45;
        if dir > 0.0 { (0.25, wv) } else { (wv, 0.25) }
    } else if dance {
        if beat % 2 == 0 { (2.1, 0.5) } else { (0.5, 2.1) }
    } else if walking {
        let sw = if step % 4 < 2 { 0.45 } else { -0.15 };
        (0.15 + sw, 0.3 - sw)
    } else if asleep {
        (0.05, 0.05)
    } else {
        (0.18, 0.18)
    };
    let right = if umbrella { UMBRELLA_ARM } else { right };
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_width(3.2);
    cr.set_source_rgba(0.34, 0.34, 0.38, 1.0);
    for (side, a) in [(-1.0, left), (1.0, right)] {
        let (sx, sy) = (w / 2.0 + side * 12.5, by + 3.0);
        cr.move_to(sx, sy);
        cr.line_to(sx + side * a.sin() * 9.0, sy + a.cos() * 9.0);
        let _ = cr.stroke();
    }
    cr.set_line_cap(cairo::LineCap::Butt);
    let _ = cr.restore();
}

/// An umbrella held at `hand` (the right hand), its canopy over the head.
/// The arm that holds the umbrella: nearly straight up.
const UMBRELLA_ARM: f64 = 2.9;

fn draw_umbrella(cr: &cairo::Context, hand: (f64, f64), w: f64) {
    let cx = (hand.0 - 2.0).min(w - 17.0);
    let (top, rx, ry) = (0.5, 16.0, 9.0);
    // the shaft, from the hand up to the canopy, with a hook at the bottom
    cr.set_line_width(1.4);
    cr.set_source_rgba(0.75, 0.75, 0.8, 1.0);
    cr.move_to(cx, top + ry);
    cr.line_to(cx, hand.1 + 2.0);
    cr.arc_negative(cx - 2.0, hand.1 + 2.0, 2.0, 0.0, PI);
    let _ = cr.stroke();
    // the canopy: half an ellipse with a scalloped edge
    cr.new_path();
    let _ = cr.save();
    cr.translate(cx, top + ry);
    cr.scale(rx, ry);
    cr.arc(0.0, 0.0, 1.0, PI, 2.0 * PI);
    let _ = cr.restore();
    // shallow scallops between the ribs
    let base = top + ry;
    for i in (0..4).rev() {
        let xa = cx - rx + (i as f64 + 1.0) * rx / 2.0;
        let xb = xa - rx / 2.0;
        cr.curve_to(xa - rx / 8.0, base - 2.6, xb + rx / 8.0, base - 2.6, xb, base);
    }
    cr.close_path();
    cr.set_source_rgba(0.96, 0.36, 0.40, 1.0);
    let _ = cr.fill_preserve();
    cr.set_line_width(1.0);
    cr.set_source_rgba(0.45, 0.08, 0.12, 0.6);
    let _ = cr.stroke();
}

/// Change one setting in island.json (the island reloads it).
pub fn set_conf(key: &str, value: serde_json::Value) {
    let path = conf_path();
    let mut v: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| serde_json::json!({}));
    if !v.is_object() {
        v = serde_json::json!({});
    }
    v[key] = value;
    let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_rises_holds_and_falls() {
        assert!(env(0.0, 0.2, 0.2) < 0.01);
        assert!((env(0.5, 0.2, 0.2) - 1.0).abs() < 1e-9);
        assert!(env(1.0, 0.2, 0.2) < 0.01);
    }

    #[test]
    fn colors_have_a_default() {
        assert_eq!(eye_rgb("nope"), eye_rgb("white"));
        for c in COLORS {
            let (r, g, b) = eye_rgb(c);
            assert!(r <= 1.0 && g <= 1.0 && b <= 1.0);
        }
    }
}

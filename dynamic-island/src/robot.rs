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
                    say(&with_name(crate::i18n::t(l), &s.cfg.user_name), 3.5);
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
    // a trip, as while you focus (for trying it out)
    if name == "trip" {
        trip_leave(st);
        return true;
    }
    if name == "back" {
        trip_home(st, true);
        return true;
    }
    if name == "stand" {
        crate::care::stand_up(st, win);
        return true;
    }
    if name == "climb" {
        return climb_now(st);
    }
    if name == "birthday" {
        let wish = {
            let s = st.borrow();
            with_name(crate::i18n::t("Happy birthday!"), &s.cfg.user_name)
        };
        party(st, &wish);
        return true;
    }
    // the walker's own poses (stretch and yawn also show in the island)
    let walker = (matches!(name, "pet") || Idle::from_name(name).is_some()) && walker_show(st, name);
    if name != "stretch" && name != "yawn" && (name == "pet" || Idle::from_name(name).is_some()) {
        return walker;
    }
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
        "hello" => {
            // the greeting of the moment, with your name
            let h = glib::DateTime::now_local().map_or(12, |d| d.hour());
            let line = match h {
                5..=11 => "Good morning!",
                12..=17 => "Good afternoon!",
                18..=21 => "Good evening!",
                _ => "Still up? It's late",
            };
            let s = st.borrow();
            say(&with_name(crate::i18n::t(line), &s.cfg.user_name), 3.5);
            return true;
        }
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
                say(crate::i18n::t("It's raining outside"), 4.0);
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
        let label = crate::settings::expression_label(name).map_or(name, crate::i18n::t);
        s.robot.caption = Some((label.to_string(), Instant::now() + Duration::from_secs_f64(secs)));
        if s.cfg.robot_talks {
            say(label, secs);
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
/// Room over its head (hearts, what it carries, a party hat): the window is this much taller.
const PAD: i32 = 24;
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
    Fly { x0: f64, x1: f64, from: f64, to: f64, at: Instant, secs: f64 }, // its antenna spins: up onto a window
}

/// What it does while it rests.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Idle {
    Stand,
    Sit,
    Phone,   // looks at a little screen in its hands
    Polish,  // wipes its antenna
    Stretch, // arms up (then it stands)
    Yawn,    // (then it stands)
    Read,     // sits with a book, turns a page
    Ball,     // bounces a ball on its head
    Water,    // waters a little plant, which grows
    Draw,     // sits and draws a heart on a pad
    Whistle,  // notes float up
    Sneeze,   // achoo!
    Coffee,   // a morning cup, with sips
    Stargaze, // at night: looks up at twinkling stars
    Ponder,   // hand on chin, ... then an idea
    Pick,     // bends down for something it found on the floor
}

impl Idle {
    /// The short ones end by themselves.
    fn secs(self) -> Option<f64> {
        match self {
            Idle::Polish => Some(2.4),
            Idle::Stretch => Some(1.8),
            Idle::Yawn => Some(2.2),
            Idle::Read => Some(7.0),
            Idle::Ball => Some(4.0),
            Idle::Water => Some(4.5),
            Idle::Draw => Some(6.5),
            Idle::Whistle => Some(3.6),
            Idle::Sneeze => Some(2.2),
            Idle::Coffee => Some(7.0),
            Idle::Stargaze => Some(6.0),
            Idle::Ponder => Some(3.6),
            Idle::Pick => Some(1.8),
            _ => None,
        }
    }
    /// It sits down for these.
    fn sits(self) -> bool {
        matches!(self, Idle::Sit | Idle::Phone | Idle::Read | Idle::Draw | Idle::Coffee)
    }
    /// These need both hands (no umbrella).
    fn props(self) -> bool {
        matches!(self, Idle::Read | Idle::Draw | Idle::Coffee | Idle::Ball | Idle::Water)
    }
    /// Something to say when it is done (now and then).
    fn line(self, r: f64) -> Option<&'static str> {
        let lines: &[&str] = match self {
            Idle::Read => &["Just one more chapter", "This book is so good", "A book about robots. Of course"],
            Idle::Ball => &["Did you see that?", "Seven in a row!"],
            Idle::Water => &["Grow, little plant", "Plants need water. So do you!"],
            Idle::Draw => &["I drew you something", "Do you like my drawing?"],
            Idle::Sneeze => &["Excuse me!", "Dusty in here"],
            Idle::Coffee => &["Coffee first, then everything else", "Mmm, morning coffee"],
            Idle::Stargaze => &["So many stars tonight", "I made a wish"],
            Idle::Ponder => &["I have an idea!", "Hmm... snacks. That's the idea"],
            _ => return None,
        };
        Some(lines[(r * lines.len() as f64) as usize % lines.len()])
    }
    fn from_name(n: &str) -> Option<Idle> {
        Some(match n {
            "sit" => Idle::Sit,
            "phone" => Idle::Phone,
            "polish" => Idle::Polish,
            "stretch" => Idle::Stretch,
            "yawn" => Idle::Yawn,
            "read" => Idle::Read,
            "ball" => Idle::Ball,
            // "water" is the drink reminder; this is the pose with the plant
            "plant" => Idle::Water,
            "draw" => Idle::Draw,
            "whistle" => Idle::Whistle,
            "sneeze" => Idle::Sneeze,
            "coffee" => Idle::Coffee,
            "stars" => Idle::Stargaze,
            "ponder" => Idle::Ponder,
            "pick" => Idle::Pick,
            _ => return None,
        })
    }
}

/// A trip while you focus: out of the screen, and back with something.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Trip {
    Home,
    Leaving,
    Away,
    Back,
}

/// Rubbing the pointer back and forth over its head pets it.
#[derive(Clone, Copy)]
struct Rub {
    last_x: f64,
    dir: f64,
    flips: u32,
    since: Instant,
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
    idle: Idle,
    idle_at: Instant,
    rub: Option<Rub>,
    pet_at: Option<Instant>,    // being petted since
    pet_until: Instant,         // petting goes on until (each rub moves it on)
    last_pet_line: Option<Instant>,
    carry: Option<String>,        // something it found, on its head
    party: bool,                  // your birthday: a party hat
    confetti_at: Option<Instant>, // confetti since
    carry_until: Option<Instant>,  // puts what it found away then
    trip: Trip,
    trip_side: f64,               // -1 it left on the left, 1 on the right
    found: Option<(&'static str, &'static str)>,
    perch: Option<cover::Ledge>,  // it stands on a window's top (or flies there)
    last_climb_line: Option<Instant>,
    above: bool, // over the windows (in the air, or up on one), else under them
    recent: [Idle; 2],                        // the last two poses (not again so soon)
    next_find: Instant,                       // it may find something on its walks from then
    pick: Option<(&'static str, &'static str)>, // what it bends down for
    trip_at: Instant,                         // the focus trip started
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
        if let Some(p) = self.perch.filter(|p| x >= p.x0 - 1.0 && x <= p.x1 + 1.0) {
            return p.y;
        }
        self.ground_below(x)
    }
    /// The dock or the floor (not a window).
    fn ground_below(&self, x: f64) -> f64 {
        match self.dock {
            Some((l, r, top)) if x > l + 6.0 && x < r - 6.0 => top,
            _ => self.floor,
        }
    }
    fn place(&self) {
        self.win.move_((self.x - BOT_W as f64 / 2.0).round() as i32, (self.feet - (BOT_H + PAD) as f64).round() as i32);
        bubble_follow(self.x, self.feet);
    }
    /// On the floor it stays under the windows; in the air or up on a window
    /// it is over them (it would fly behind the window it climbs).
    fn layer(&mut self) {
        let above = self.perch.is_some() || matches!(self.gait, Gait::Fly { .. } | Gait::Fall { .. } | Gait::Drag);
        if above != self.above {
            self.above = above;
            if on_wayland() {
                // a popup is not stacked by the window manager: raise it ourselves
                if above {
                    if let Some(g) = self.win.window() {
                        g.raise();
                    }
                }
                return;
            }
            self.win.set_keep_below(!above);
            self.win.set_keep_above(above);
        }
    }
    fn petted(&self) -> bool {
        self.pet_at.is_some() && Instant::now() < self.pet_until
    }
    fn set_idle(&mut self, i: Idle) {
        self.idle = i;
        self.idle_at = Instant::now();
    }
    /// What to do while it rests: weighted by the hour, never the same pose twice in a row.
    fn next_idle(&mut self, sleepy: bool) -> Idle {
        let hour = glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(12);
        let morning = (5..11).contains(&hour);
        let late = night();
        let n = |night_w: f64, day_w: f64| if sleepy || late { night_w } else { day_w };
        let table = [
            (Idle::Stand, 16.0),
            (Idle::Sit, n(14.0, 6.0)),
            (Idle::Phone, 8.0),
            (Idle::Polish, 5.0),
            (Idle::Stretch, 5.0),
            (Idle::Yawn, n(8.0, 2.5)),
            (Idle::Read, n(10.0, 7.0)),
            (Idle::Ball, n(1.5, 7.0)),
            (Idle::Water, n(1.0, 5.0)),
            (Idle::Draw, 6.0),
            (Idle::Whistle, n(1.0, 5.0)),
            (Idle::Sneeze, 2.0),
            (Idle::Ponder, 5.0),
            (Idle::Coffee, if morning { 9.0 } else { 0.0 }),
            (Idle::Stargaze, if late { 10.0 } else { 0.0 }),
        ];
        let recent = self.recent;
        let ok = |i: Idle| i == Idle::Stand || !recent.contains(&i);
        let total: f64 = table.iter().filter(|t| ok(t.0)).map(|t| t.1).sum();
        let mut r = self.rand() * total;
        let mut pick = Idle::Stand;
        for (i, w) in table {
            if !ok(i) || w <= 0.0 {
                continue;
            }
            if r < w {
                pick = i;
                break;
            }
            r -= w;
        }
        if pick == Idle::Ball && self.carry.is_some() {
            pick = Idle::Whistle; // its head is busy
        }
        if pick != Idle::Stand {
            self.recent = [self.recent[1], pick];
        }
        pick
    }
}

/// When it may first find something on its walks: kept across restarts; a
/// new friend gets the first find soon (in 8 to 15 minutes).
fn first_find_at(now: Instant) -> Instant {
    let left = match buddy::text("next_find").parse::<f64>() {
        Ok(at) => (at - crate::unix_now()).clamp(60.0, 3600.0),
        Err(_) => {
            let secs = 480.0 + (now_secs() * 7.0) % 420.0;
            buddy::set_text("next_find", &format!("{:.0}", crate::unix_now() + secs));
            secs
        }
    };
    now + Duration::from_secs_f64(left)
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

/// A Wayland session (Shell Bot then runs through XWayland). Wayland
/// compositors place normal X11 windows themselves and ignore where the robot
/// asks to be; a popup (override-redirect) window stays where it is put.
pub fn on_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland")
}

pub fn setup_dock(st: &S) {
    let w = gtk::Window::new(if on_wayland() { gtk::WindowType::Popup } else { gtk::WindowType::Toplevel });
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
    w.set_size_request(BOT_W, BOT_H + PAD);
    w.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::POINTER_MOTION_MASK);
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
            // no button down: rubbing back and forth over its head pets it
            if !ev.state().contains(gdk::ModifierType::BUTTON1_MASK) {
                if rub(px, py) {
                    pet_start(&st2);
                }
                return Propagation::Stop;
            }
            let started = DOCK.with(|d| {
                let mut b = d.borrow_mut();
                let Some(d) = b.as_mut() else { return false };
                let Some((sx, sy, x0, f0)) = d.press else { return false };
                if d.gait != Gait::Drag && (px - sx).abs() + (py - sy).abs() < 6.0 {
                    return false;
                }
                let first = d.gait != Gait::Drag;
                d.gait = Gait::Drag;
                d.perch = None;
                d.layer();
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
                let menu = bot_menu(&st2, &win);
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
            idle: Idle::Stand,
            idle_at: now,
            rub: None,
            pet_at: None,
            pet_until: now,
            last_pet_line: None,
            carry: None,
            party: false,
            confetti_at: None,
            carry_until: None,
            trip: Trip::Home,
            trip_side: -1.0,
            found: None,
            perch: None,
            last_climb_line: None,
            above: false,
            recent: [Idle::Stand; 2],
            next_find: first_find_at(now),
            pick: None,
            trip_at: now,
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
    perch_check(st);
    let want = {
        let s = st.borrow();
        (crate::buddy_mode() || s.cfg.robot && s.cfg.dock_robot) && !cover::fullscreen()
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
            if d.trip != Trip::Away {
                d.win.show_all();
            } else {
                d.win.realize();
            }
            if let Some(gw) = d.win.window() {
                // only the robot takes clicks, not the room over its head
                let reg = cairo::Region::create_rectangle(&cairo::RectangleInt::new(6, PAD + 2, BOT_W - 12, BOT_H - 2));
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
            d.perch = None;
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
    let (asleep, night_now, music, ptr, ptr_active, climbs) = {
        let s = st.borrow();
        let asleep = s.robot.asleep() || mood(&s) == Mood::Asleep;
        let music = s.cfg.robot_music && s.media.status == "Playing" && !asleep;
        (asleep, s.cfg.robot_sleep && night(), music, s.robot.ptr, now < s.robot.fast_until, s.cfg.climbs)
    };
    let ledges = if climbs { cover::ledges() } else { Vec::new() };
    let mut climbed = false; // it just got onto a window
    // the dock's top is behind a window (one is maximized): do not climb it
    let dock_hidden = cover::covered();
    let mut landed: Option<f64> = None; // a fall ended: how far it fell
    let mut pet_over = false; // the petting just ended
    let mut came_back = false; // back from a trip
    let mut arrived: Option<(&'static str, &'static str)> = None; // with this
    let mut picked: Option<((&'static str, &'static str), f64)> = None; // found on a walk (and the wait for the next)
    let mut pose_line: Option<&'static str> = None; // a pose ended: it says this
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
                // out exploring: nothing to do until the focus session ends
                if d.trip == Trip::Away {
                    return Some(5000);
                }
                // confetti falling
                if d.confetti_at.map_or(false, |t| t.elapsed().as_secs_f64() < CONFETTI_SECS) {
                    d.win.queue_draw();
                    return Some(60);
                }
                // what it brought back goes away after a while
                if d.carry_until.map_or(false, |t| now >= t) {
                    d.carry = None;
                    d.carry_until = None;
                    d.win.queue_draw();
                }
                // petted: hearts float up while the rubbing goes on
                if d.pet_at.is_some() {
                    if d.petted() {
                        d.win.queue_draw();
                        return Some(70);
                    }
                    d.pet_at = None;
                    d.rub = None;
                    pet_over = true;
                    d.until = d.until.max(now + Duration::from_secs(4));
                    d.win.queue_draw();
                }
                // a short idle pose (stretch, yawn, wiping its screen): frames until it is over
                if let Some(secs) = d.idle.secs() {
                    if asleep {
                        d.set_idle(Idle::Stand);
                    } else if d.idle_at.elapsed().as_secs_f64() < secs {
                        d.win.queue_draw();
                        return Some(90);
                    } else {
                        if d.idle == Idle::Pick {
                            // it picked it up: on its head, then on its shelf
                            if let Some(f) = d.pick.take() {
                                d.carry = Some(f.0.to_string());
                                d.carry_until = Some(now + Duration::from_secs(30));
                                let gap = 1800.0 + d.rand() * 1800.0;
                                d.next_find = now + Duration::from_secs_f64(gap);
                                picked = Some((f, gap));
                            }
                        } else if d.rand() < 0.25 {
                            pose_line = d.idle.line(d.rand());
                        }
                        d.set_idle(Idle::Stand);
                        d.win.queue_draw();
                    }
                }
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
                // sitting: get up first (sometimes with a stretch)
                if matches!(d.idle, Idle::Sit | Idle::Phone) {
                    let stretch = d.rand() < 0.5;
                    d.set_idle(if stretch { Idle::Stretch } else { Idle::Stand });
                    d.win.queue_draw();
                    if stretch {
                        return Some(90);
                    }
                }
                // on a trip: keep going where it was going
                if matches!(d.trip, Trip::Leaving | Trip::Back) {
                    let out = d.trip == Trip::Leaving;
                    d.dir = if out { d.trip_side } else { -d.trip_side };
                    d.target = trip_target(d.trip, d.trip_side, d.width);
                    d.set_idle(Idle::Stand);
                    d.gait = Gait::Walk;
                    return Some(WALK_MS);
                }
                // up on a window: walk along it, or (now and then) fly back down
                if let Some(p) = d.perch {
                    if d.rand() < 0.3 || !climbs {
                        let x1 = (d.x + if d.rand() < 0.5 { -50.0 } else { 50.0 }).clamp(30.0, d.width - 30.0);
                        d.perch = None;
                        let to = d.ground_below(x1);
                        d.dir = if x1 < d.x { -1.0 } else { 1.0 };
                        d.set_idle(Idle::Stand);
                        d.gait = Gait::Fly { x0: d.x, x1, from: d.feet, to, at: now, secs: ((to - d.feet).abs() / 260.0).clamp(0.9, 2.4) };
                        return Some(50);
                    }
                    let (a, b) = (p.x0 + 6.0, p.x1 - 6.0);
                    d.target = a + d.rand() * (b - a).max(0.0);
                    d.dir = if d.target < d.x { -1.0 } else { 1.0 };
                    d.set_idle(Idle::Stand);
                    d.gait = Gait::Walk;
                    return Some(WALK_MS);
                }
                // now and then it flies up onto a window's top (its title bar)
                if !ledges.is_empty() && d.rand() < 0.22 {
                    let l = ledges[(d.rand() * ledges.len() as f64) as usize % ledges.len()];
                    let x1 = landing(&l, d.x);
                    let secs = (((x1 - d.x).powi(2) + (l.y - d.feet).powi(2)).sqrt() / 240.0).clamp(1.0, 2.8);
                    d.dir = if x1 < d.x { -1.0 } else { 1.0 };
                    d.perch = Some(l);
                    d.set_idle(Idle::Stand);
                    d.gait = Gait::Fly { x0: d.x, x1, from: d.feet, to: l.y, at: now, secs };
                    return Some(50);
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
                d.set_idle(Idle::Stand);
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
                    if (d.target - d.x) * d.dir <= 0.0 && d.trip == Trip::Leaving {
                        // out of the screen: away until the focus session ends
                        d.trip = Trip::Away;
                        d.gait = Gait::Rest;
                        d.win.hide();
                        return Some(5000);
                    }
                    if (d.target - d.x) * d.dir <= 0.0 && d.trip == Trip::Back {
                        d.trip = Trip::Home;
                        arrived = d.found.take();
                        if arrived.is_some() {
                            d.carry_until = Some(now + Duration::from_secs(30));
                        }
                        came_back = true;
                    }
                    if (d.target - d.x) * d.dir <= 0.0 {
                        d.gait = Gait::Rest;
                        let rest = if night_now { 45.0 } else { 20.0 } + d.rand() * 40.0;
                        d.until = now + Duration::from_secs_f64(rest);
                        // now and then something lies on the floor where it stops
                        if d.trip == Trip::Home && !came_back && d.perch.is_none() && d.carry.is_none() && !night_now && now >= d.next_find {
                            let r = d.rand();
                            d.pick = Some(buddy::pick_common(r));
                            d.set_idle(Idle::Pick);
                        } else {
                            // what it does while it rests (at night it sits down more)
                            let i = d.next_idle(night_now);
                            d.set_idle(i);
                        }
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
                let mut ground = match d.dock {
                    Some((l, r, top)) if d.x > l + 6.0 && d.x < r - 6.0 && from <= top + 2.0 => top,
                    _ => d.floor,
                };
                // dropped over a window: it lands on its top
                let mut on: Option<cover::Ledge> = None;
                for l in &ledges {
                    if d.x >= l.x0 && d.x <= l.x1 && l.y >= from - 2.0 && l.y < ground {
                        ground = l.y;
                        on = Some(*l);
                    }
                }
                let nf = d.feet + vy * dt;
                if nf >= ground {
                    d.feet = ground;
                    d.perch = on;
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
            Gait::Fly { x0, x1, from, to, at, secs } => {
                // its antenna spins: it rises (or sinks) onto where it goes, smoothly
                let p = (at.elapsed().as_secs_f64() / secs).min(1.0);
                let e = ease(p);
                d.x = x0 + (x1 - x0) * e;
                d.feet = from + (to - from) * e;
                if p >= 1.0 {
                    d.feet = to;
                    d.gait = Gait::Rest;
                    d.until = now + Duration::from_secs(6);
                    climbed = d.perch.is_some();
                }
                d.place();
                d.win.queue_draw();
                Some(50)
            }
        }
    });
    DOCK.with(|d| {
        if let Some(d) = d.borrow_mut().as_mut() {
            d.layer();
        }
    });
    if pet_over {
        pet_line(&st);
    }
    if came_back {
        trip_over(&st, arrived);
    }
    if let Some(((emoji, name), gap)) = picked {
        buddy::keep(emoji);
        buddy::count("walkfinds", 1);
        buddy::set_text("next_find", &format!("{:.0}", crate::unix_now() + gap));
        if st.borrow().cfg.robot_talks {
            let r = (now_secs() * 10.0) as usize % 3;
            let (big, name) = (capital(name), crate::i18n::t(name));
            let args = [("name", name), ("Name", big.as_str()), ("emoji", emoji)];
            let line = match r {
                0 => crate::i18n::f("Ooh, look what I found: {name} {emoji}", &args),
                1 => crate::i18n::f("Finders keepers! {name} {emoji}", &args),
                _ => crate::i18n::f("{Name} {emoji} for my shelf!", &args),
            };
            say(&line, 4.5);
        }
        if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
            play(&st, &win, Act::Proud);
        }
    }
    if let Some(line) = pose_line {
        if st.borrow().cfg.robot_talks {
            say(crate::i18n::t(line), 3.5);
        }
    }
    if climbed {
        climb_line(&st);
    }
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

/// "a shiny bolt" -> "A shiny bolt".
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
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
    let Some((x, feet)) = DOCK.with(|d| d.borrow().as_ref().filter(|d| d.shown && d.trip != Trip::Away).map(|d| (d.x, d.feet))) else { return };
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

/// What the walker looks like this frame.
struct BotView {
    x: f64,
    feet: f64,
    dir: f64,
    gait: Gait,
    step: u32,
    wave_at: Option<Instant>,
    dancing: bool,
    beat: u32,
    front: bool, // looking straight at you (the portrait)
    idle: Idle,
    idle_t: f64,           // seconds into the idle pose
    pick: Option<&'static str>, // what it bends down for
    pet_t: Option<f64>,    // being petted: seconds since it began
    carry: Option<String>, // something it found, on its head
    party: bool,           // a party hat (your birthday)
    confetti_t: Option<f64>,
    fly: bool,             // its antenna spins like a propeller
}

impl BotView {
    fn of(d: &Dock) -> BotView {
        let now = Instant::now();
        BotView {
            x: d.x,
            feet: d.feet,
            dir: d.dir,
            gait: d.gait,
            step: d.step,
            wave_at: d.wave_at,
            dancing: d.dancing,
            beat: d.beat,
            front: false,
            idle: d.idle,
            idle_t: d.idle_at.elapsed().as_secs_f64(),
            pick: d.pick.map(|p| p.0),
            pet_t: d.pet_at.filter(|_| d.petted()).map(|t| t.elapsed().as_secs_f64()),
            carry: d.carry.clone(),
            party: d.party,
            confetti_t: d.confetti_at.map(|t| now.duration_since(t).as_secs_f64()).filter(|t| *t < CONFETTI_SECS),
            fly: matches!(d.gait, Gait::Fly { .. }),
        }
    }
    fn still(x: f64, feet: f64) -> BotView {
        BotView {
            x,
            feet,
            dir: 1.0,
            gait: Gait::Rest,
            step: 0,
            wave_at: None,
            dancing: false,
            beat: 0,
            front: true,
            idle: Idle::Stand,
            idle_t: 0.0,
            pick: None,
            pet_t: None,
            carry: None,
            party: false,
            confetti_t: None,
            fly: false,
        }
    }
}

const CONFETTI_SECS: f64 = 4.0;

fn dock_draw(st: &S, cr: &cairo::Context) {
    crate::count(5);
    cr.set_operator(cairo::Operator::Source);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    let _ = cr.paint();
    cr.set_operator(cairo::Operator::Over);
    let Some(v) = DOCK.with(|d| d.borrow().as_ref().map(BotView::of)) else {
        return;
    };
    // the robot stands at the bottom; the room over its head is above it
    cr.translate(0.0, PAD as f64);
    draw_bot(cr, &st.borrow(), &v);
}

/// A small heart, its point at the bottom, centred on (x, y).
fn heart(cr: &cairo::Context, x: f64, y: f64, r: f64) {
    cr.new_path();
    cr.move_to(x, y + r);
    cr.curve_to(x - r * 1.6, y - r * 0.2, x - r * 0.6, y - r * 1.4, x, y - r * 0.45);
    cr.curve_to(x + r * 0.6, y - r * 1.4, x + r * 1.6, y - r * 0.2, x, y + r);
    cr.close_path();
}

/// Shell Bot standing, at BOT_W x BOT_H (with up to PAD of room above, at negative y).
fn draw_bot(cr: &cairo::Context, s: &State, v: &BotView) {
    let BotView { x, feet, dir, gait, step, wave_at, dancing, beat, front, idle, idle_t, pet_t, .. } = *v;
    let asleep = s.robot.asleep() || mood(s) == Mood::Asleep;
    let w = BOT_W as f64;
    let h = BOT_H as f64;
    let col = eye_rgb(&s.cfg.eye_color);
    let walking = gait == Gait::Walk;
    let hopping = matches!(gait, Gait::Hop { .. });
    let held = matches!(gait, Gait::Drag | Gait::Fall { .. });
    let flying = v.fly;
    let resting = gait == Gait::Rest && !asleep && !dancing;
    // what it does while it rests (petting comes first)
    let petted = pet_t.is_some() && gait == Gait::Rest;
    // rain outside: it holds an umbrella (and puts away what needs both hands)
    let rain = dashboard::raining(&s.dash) || s.robot.rain_until.map_or(false, |t| Instant::now() < t);
    let umbrella = rain && !held && !hopping && !flying;
    let pose_now = if resting && !petted && !(umbrella && idle.props()) { idle } else { Idle::Stand };
    let sitting = asleep || pose_now.sits() && resting;
    // sitting down (or asleep): the body sinks onto its legs
    let sink = if sitting { 5.0 } else { 0.0 };
    let dance = dancing && gait == Gait::Rest;
    let waving = wave_at.map(|t| t.elapsed().as_secs_f64()).filter(|t| *t < WAVE_MS as f64 / 1000.0 && gait == Gait::Rest);
    let stretch_up = if pose_now == Idle::Stretch { (idle_t / 1.8 * PI).sin().max(0.0) } else { 0.0 };
    let bob = if walking && (step / 2) % 2 == 1 {
        -1.0
    } else if dance && beat % 2 == 0 {
        -2.5
    } else if pose_now == Idle::Pick {
        // bends down to the floor
        3.5 * (idle_t / 1.8 * PI).sin().max(0.0)
    } else if pose_now == Idle::Sneeze {
        if idle_t < 1.0 { -1.2 * idle_t } else if idle_t < 1.25 { 1.5 } else { 0.0 }
    } else {
        -1.5 * stretch_up
    };
    // dancing sways side to side; petted, it wiggles happily
    let sway = if dance {
        if beat % 4 < 2 { -1.5 } else { 1.5 }
    } else if let Some(t) = pet_t.filter(|_| petted) {
        (t * 16.0).sin() * 1.0
    } else if pose_now == Idle::Whistle {
        (idle_t * 5.0).sin() * 0.8
    } else if pose_now == Idle::Sneeze && (1.0..1.3).contains(&idle_t) {
        dir * 1.5
    } else {
        0.0
    };
    let _ = cr.save();
    cr.translate(sway, 0.0);
    let dark = (0.07, 0.07, 0.08);

    // legs
    for (i, lx) in [w / 2.0 - 7.0, w / 2.0 + 3.0].iter().enumerate() {
        let lift = if walking && (step / 2 + i as u32) % 2 == 0 { 2.5 } else { 0.0 };
        let lh = if held || flying { 9.0 } else if sitting { 2.0 } else if hopping { 4.0 } else { 7.0 - lift };
        rounded(cr, *lx, h - lh - 0.5 - lift * 0.3, 4.0, lh, 2.0);
        cr.set_source_rgba(0.30, 0.30, 0.34, 1.0);
        let _ = cr.fill();
    }
    // body
    let by = h - 7.0 - 9.0 + sink + bob;
    rounded(cr, w / 2.0 - 11.0, by, 22.0, 10.0, 4.0);
    cr.set_source_rgba(0.20, 0.20, 0.23, 1.0);
    let _ = cr.fill();
    // the umbrella in its right hand, behind its head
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
    // antenna (a propeller while it flies)
    let tip = (w / 2.0 - dir * 1.5, hy - 5.5);
    cr.move_to(w / 2.0, hy);
    cr.line_to(tip.0, hy - 4.5);
    cr.set_line_width(1.5);
    cr.set_source_rgba(0.55, 0.55, 0.6, 1.0);
    let _ = cr.stroke();
    if flying {
        // two blades seen from the side: they look shorter and longer as they turn
        let turn = (now_secs() * 30.0).sin();
        for side in [-1.0, 1.0] {
            let len = 4.0 + 9.0 * (turn * side).abs();
            cr.new_path();
            cr.save().ok();
            cr.translate(tip.0 + side * len / 2.0, tip.1 - 1.0);
            cr.scale(len / 2.0, 1.4);
            cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
            cr.restore().ok();
            cr.set_source_rgba(0.75, 0.75, 0.8, 0.9);
            let _ = cr.fill();
        }
    }
    cr.new_path();
    cr.arc(tip.0, tip.1, 2.0, 0.0, 2.0 * PI);
    cr.set_source_rgba(col.0, col.1, col.2, 1.0);
    let _ = cr.fill();
    // the face looks where it goes
    let (fx, fy) = (w / 2.0, hy + hh / 2.0);
    let mut p = pose(s, false, x - w / 2.0 + fx, feet - h + fy);
    if walking || hopping || flying {
        p.look = (dir * 0.9, 0.0);
    }
    if front {
        p.look = (0.0, 0.0);
        p.open = 1.0;
    }
    if !asleep {
        match pose_now {
            Idle::Phone => {
                p.look = (dir * 0.15, 0.9);
                p.lid = p.lid.max(0.18);
            }
            Idle::Polish => p.eyes = Eyes::Squint,
            Idle::Stretch => p.eyes = Eyes::Closed,
            Idle::Yawn => {
                p.eyes = Eyes::Closed;
                p.mouth = Mouth::O((idle_t / 2.2 * PI).sin().max(0.15));
            }
            Idle::Read => {
                p.look = (dir * 0.1, 0.9);
                p.lid = p.lid.max(0.2);
            }
            Idle::Draw => {
                if idle_t > 5.2 {
                    p.eyes = Eyes::Happy;
                } else {
                    p.look = (dir * 0.3, 0.9);
                    p.lid = p.lid.max(0.15);
                }
            }
            Idle::Ball => p.look = (dir * 0.15, -0.45 - 0.55 * ball_height(idle_t)),
            Idle::Water => {
                if idle_t > 3.8 {
                    p.eyes = Eyes::Happy;
                } else {
                    p.look = (dir * 0.9, 0.8);
                }
            }
            Idle::Whistle => {
                p.eyes = Eyes::Happy;
                p.mouth = Mouth::O(0.3);
            }
            Idle::Sneeze => {
                if idle_t < 1.0 {
                    p.eyes = Eyes::Squint;
                    p.mouth = Mouth::O(0.2 + 0.6 * idle_t);
                } else if idle_t < 1.5 {
                    p.eyes = Eyes::Closed;
                    p.mouth = Mouth::O(0.9);
                } else {
                    p.mouth = Mouth::Smile;
                    p.extra = Extra::Blush;
                }
            }
            Idle::Coffee => {
                if coffee_sip(idle_t) > 0.5 {
                    p.eyes = Eyes::Closed;
                } else {
                    p.look = (dir * 0.2, 0.5);
                    p.lid = p.lid.max(0.3);
                }
            }
            Idle::Stargaze => {
                p.look = (dir * 0.25, -1.0);
                p.open = 1.0;
            }
            Idle::Ponder => {
                if idle_t > 2.4 {
                    p.eyes = Eyes::Happy;
                } else {
                    p.look = (-dir * 0.6, -0.8);
                }
            }
            Idle::Pick => {
                if idle_t > 1.1 {
                    p.eyes = Eyes::Happy;
                } else {
                    p.look = (dir * 0.4, 1.0);
                }
            }
            _ => {}
        }
    }
    if dance || waving.is_some() || petted {
        p.eyes = Eyes::Happy;
    }
    if petted {
        p.extra = Extra::Blush;
    }
    let _ = cr.save();
    rounded(cr, hx + 2.0, hy + 2.0, hw - 4.0, hh - 4.0, 8.0);
    cr.clip();
    let acc = if v.party { "none" } else { s.cfg.accessory.as_str() };
    draw_face(cr, &p, fx, fy, 0.68, col, acc, 1.0);
    let _ = cr.restore();
    if asleep {
        // z z over its head (still: nothing has to move while it sleeps)
        for (zx, zy, font) in [(hx + hw - 9.0, hy - 11.0, "Inter Bold 6"), (hx + hw - 2.0, hy - 15.0, "Inter Bold 8")] {
            let lay = make_layout(cr, "z", font);
            cr.set_source_rgba(col.0, col.1, col.2, 0.85);
            cr.move_to(zx, zy);
            pangocairo::functions::show_layout(cr, &lay);
        }
    }
    // a party hat, on the side of its head away from the antenna
    if v.party {
        let (bx, bt) = (w / 2.0 + dir * 9.0, hy + 1.0);
        cr.new_path();
        cr.move_to(bx - 6.5, bt);
        cr.line_to(bx + dir * 2.0, bt - 15.0);
        cr.line_to(bx + 6.5, bt);
        cr.close_path();
        cr.set_source_rgba(1.0, 0.42, 0.42, 1.0);
        let _ = cr.fill_preserve();
        let _ = cr.save();
        cr.clip();
        cr.set_source_rgba(1.0, 0.85, 0.3, 1.0);
        for k in 0..3 {
            let yy = bt - 3.5 - k as f64 * 4.5;
            cr.rectangle(bx - 8.0, yy, 16.0, 1.6);
        }
        let _ = cr.fill();
        let _ = cr.restore();
        cr.new_path();
        cr.arc(bx + dir * 2.0, bt - 15.5, 2.0, 0.0, 2.0 * PI);
        cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
        let _ = cr.fill();
    }
    // something it found, balanced on its head
    if let Some(item) = v.carry.as_deref() {
        let lay = make_layout(cr, item, "Noto Color Emoji 11");
        let (_, ink) = lay.pixel_extents();
        cr.move_to(w / 2.0 + dir * 8.0 - ink.width() as f64 / 2.0 - ink.x() as f64, hy - 2.0 - ink.height() as f64 - ink.y() as f64);
        pangocairo::functions::show_layout(cr, &lay);
    }
    // hearts float up while it is petted
    if let Some(t) = pet_t.filter(|_| petted) {
        for i in 0..3 {
            let ph = (t * 0.8 + i as f64 / 3.0).fract();
            let hx2 = w / 2.0 + [-13.0, 12.0, -2.0][i] + (ph * 9.0 + i as f64).sin() * 2.5;
            let hy2 = hy + 4.0 - ph * (hh * 0.6 + PAD as f64 - 4.0);
            heart(cr, hx2, hy2, 3.2 + ph * 1.2);
            cr.set_source_rgba(1.0, 0.42, 0.62, (1.0 - ph).min(ph * 4.0).min(1.0));
            let _ = cr.fill();
        }
    }

    // arms: angle from hanging straight down, outwards (more than PI: up and inwards)
    let (left, right) = if held || flying {
        // held up in the air (or flying): both arms up, flailing a little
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
    } else if petted {
        (0.9, 0.9)
    } else {
        match pose_now {
            Idle::Sit => (0.55, 0.55),
            Idle::Stretch => (0.18 + 2.8 * stretch_up, 0.18 + 2.8 * stretch_up),
            // one hand wipes its screen, back and forth
            Idle::Polish => {
                let wipe = 3.55 + (idle_t * 12.0).sin() * 0.3;
                if dir > 0.0 { (0.2, wipe) } else { (wipe, 0.2) }
            }
            // a hand over its mouth
            Idle::Yawn => {
                let up = (idle_t / 2.2 * PI).sin().max(0.0);
                if dir > 0.0 { (0.18, 0.18 + 3.4 * up) } else { (0.18 + 3.4 * up, 0.18) }
            }
            // arms out, for balance
            Idle::Ball => {
                let wob = (idle_t * 4.0).sin() * 0.15;
                (1.0 + wob, 1.0 - wob)
            }
            Idle::Water => {
                if dir > 0.0 { (0.25, WATER_ARM) } else { (WATER_ARM, 0.25) }
            }
            // a hand on its chin
            Idle::Ponder => {
                let a = 0.2 + 3.1 * (idle_t / 0.5).min(1.0);
                if dir > 0.0 { (0.2, a) } else { (a, 0.2) }
            }
            // it points up at a star for a moment
            Idle::Stargaze => {
                let pt = ((idle_t - 2.0) / 0.4).clamp(0.0, 1.0).min(((4.2 - idle_t) / 0.4).clamp(0.0, 1.0));
                let a = 0.2 + 2.5 * pt;
                if dir > 0.0 { (0.2, a) } else { (a, 0.2) }
            }
            // achoo into its hand
            Idle::Sneeze => {
                let a = if (0.5..1.3).contains(&idle_t) { 3.4 } else { 0.18 };
                if dir > 0.0 { (0.18, a) } else { (a, 0.18) }
            }
            Idle::Pick => (0.3, 0.3),
            Idle::Whistle => (0.1, 0.1),
            _ => (0.18, 0.18),
        }
    };
    let right = if umbrella { UMBRELLA_ARM } else { right };
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_width(3.2);
    cr.set_source_rgba(0.34, 0.34, 0.38, 1.0);
    if pose_now == Idle::Phone && resting && !umbrella {
        // both hands hold a little screen in front of it
        let (px, py) = (w / 2.0 + dir * 2.0, by + 1.0);
        for side in [-1.0, 1.0] {
            cr.move_to(w / 2.0 + side * 12.5, by + 3.0);
            cr.line_to(px + side * 5.0, py + 7.0);
            let _ = cr.stroke();
        }
        rounded(cr, px - 5.0, py - 2.0, 10.0, 13.0, 2.5);
        cr.set_source_rgba(0.12, 0.12, 0.14, 1.0);
        let _ = cr.fill();
        rounded(cr, px - 3.8, py - 0.8, 7.6, 10.6, 1.5);
        cr.set_source_rgba(col.0, col.1, col.2, 0.85);
        let _ = cr.fill();
    } else if resting && matches!(pose_now, Idle::Read | Idle::Draw | Idle::Coffee) {
        draw_held(cr, pose_now, idle_t, w, by, dir);
    } else {
        for (side, a) in [(-1.0, left), (1.0, right)] {
            let (sx, sy) = (w / 2.0 + side * 12.5, by + 3.0);
            cr.move_to(sx, sy);
            cr.line_to(sx + side * a.sin() * 9.0, sy + a.cos() * 9.0);
            let _ = cr.stroke();
        }
    }
    cr.set_line_cap(cairo::LineCap::Butt);
    // a sparkle when the screen is clean
    if pose_now == Idle::Polish && idle_t > 1.8 {
        let a = ((2.4 - idle_t) / 0.6).clamp(0.0, 1.0);
        let (sx, sy) = (hx + hw - 6.0, hy + 4.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, a);
        cr.set_line_width(1.2);
        cr.move_to(sx - 3.5, sy);
        cr.line_to(sx + 3.5, sy);
        cr.move_to(sx, sy - 3.5);
        cr.line_to(sx, sy + 3.5);
        let _ = cr.stroke();
    }
    draw_props(cr, v, pose_now, idle_t, w, h, by, hy, dir, col);
    let _ = cr.restore();
    // confetti falls around it (your birthday)
    if let Some(t) = v.confetti_t {
        let colors = [(1.0, 0.42, 0.42), (0.96, 0.72, 0.24), (0.07, 0.72, 0.53), (0.40, 0.72, 1.0), (0.70, 0.52, 1.0)];
        for i in 0..18 {
            let fi = i as f64;
            let x0 = (fi * 37.0) % w;
            let fall = (t * (22.0 + (fi * 13.0) % 18.0) + fi * 9.0) % (h + PAD as f64);
            let y0 = fall - PAD as f64;
            let c = colors[i % colors.len()];
            let fade = (1.0 - t / CONFETTI_SECS).clamp(0.0, 1.0);
            let _ = cr.save();
            cr.translate(x0 + (t * 3.0 + fi).sin() * 3.0, y0);
            cr.rotate(t * 4.0 + fi);
            cr.rectangle(-1.5, -0.8, 3.0, 1.6);
            cr.set_source_rgba(c.0, c.1, c.2, fade);
            let _ = cr.fill();
            let _ = cr.restore();
        }
    }
}

/// The arm that holds the watering can: forward and a little up.
const WATER_ARM: f64 = 1.9;

/// 0..1: how high the ball is (six bounces in 4 s, back in its hand at the end).
fn ball_height(t: f64) -> f64 {
    if t >= 4.0 { 0.0 } else { (t * PI * 1.5).sin().abs() }
}

/// 0..1: the cup at its mouth (two sips).
fn coffee_sip(t: f64) -> f64 {
    let one = |a: f64| ((t - a) / 0.35).clamp(0.0, 1.0).min(((a + 1.4 - t) / 0.35).clamp(0.0, 1.0));
    one(1.8).max(one(4.6))
}

/// A four-pointed twinkle centred on (x, y).
fn sparkle4(cr: &cairo::Context, x: f64, y: f64, r: f64) {
    cr.new_path();
    cr.move_to(x, y - r);
    cr.curve_to(x, y, x, y, x + r, y);
    cr.curve_to(x, y, x, y, x, y + r);
    cr.curve_to(x, y, x, y, x - r, y);
    cr.curve_to(x, y, x, y, x, y - r);
    cr.close_path();
}

/// An emoji centred on x, standing on `bottom`.
fn emoji_at(cr: &cairo::Context, e: &str, font: &str, x: f64, bottom: f64) {
    let lay = make_layout(cr, e, font);
    let (_, ink) = lay.pixel_extents();
    cr.move_to(x - ink.width() as f64 / 2.0 - ink.x() as f64, bottom - ink.height() as f64 - ink.y() as f64);
    pangocairo::functions::show_layout(cr, &lay);
}

const ARM_RGB: (f64, f64, f64) = (0.34, 0.34, 0.38);

/// Something held in both hands while it sits: a book, a drawing pad, a cup.
fn draw_held(cr: &cairo::Context, pose: Idle, t: f64, w: f64, by: f64, dir: f64) {
    let arm = |side: f64, to: (f64, f64)| {
        cr.set_line_width(3.2);
        cr.set_source_rgba(ARM_RGB.0, ARM_RGB.1, ARM_RGB.2, 1.0);
        cr.move_to(w / 2.0 + side * 12.5, by + 3.0);
        cr.line_to(to.0, to.1);
        let _ = cr.stroke();
    };
    match pose {
        Idle::Read => {
            let (px, py) = (w / 2.0 + dir, by + 1.0);
            rounded(cr, px - 9.0, py - 1.5, 18.0, 11.5, 1.5);
            cr.set_source_rgba(0.62, 0.24, 0.24, 1.0);
            let _ = cr.fill();
            cr.set_source_rgba(0.95, 0.93, 0.86, 1.0);
            cr.rectangle(px - 8.0, py - 0.5, 7.6, 9.5);
            cr.rectangle(px + 0.4, py - 0.5, 7.6, 9.5);
            let _ = cr.fill();
            cr.set_source_rgba(0.45, 0.45, 0.48, 0.8);
            cr.set_line_width(0.7);
            for k in 0..3 {
                let yy = py + 1.8 + k as f64 * 2.2;
                cr.move_to(px - 6.8, yy);
                cr.line_to(px - 1.6, yy);
                cr.move_to(px + 1.6, yy);
                cr.line_to(px + 6.8, yy);
            }
            let _ = cr.stroke();
            // a page turns over
            if (3.2..4.0).contains(&t) {
                let pw = 7.6 * ((t - 3.2) / 0.8 * PI).cos();
                cr.rectangle(px + pw.min(0.0), py - 0.5, pw.abs(), 9.5);
                cr.set_source_rgba(1.0, 1.0, 0.97, 1.0);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(0.55, 0.55, 0.55, 0.7);
                cr.set_line_width(0.5);
                let _ = cr.stroke();
            }
            arm(-1.0, (px - 8.0, py + 6.0));
            arm(1.0, (px + 8.0, py + 6.0));
        }
        Idle::Draw => {
            let (px, py) = (w / 2.0 - dir, by + 1.0);
            rounded(cr, px - 8.0, py - 1.0, 16.0, 11.0, 1.2);
            cr.set_source_rgba(0.97, 0.97, 0.95, 1.0);
            let _ = cr.fill();
            // a heart, a little more of it each moment
            let n = ((t / 5.0).min(1.0) * 40.0) as usize;
            let (cx, cy, k) = (px, py + 4.2, 0.22);
            let pt = |i: usize| {
                let a = i as f64 / 40.0 * 2.0 * PI;
                let x = 16.0 * a.sin().powi(3);
                let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
                (cx + x * k, cy - y * k)
            };
            cr.set_source_rgba(1.0, 0.36, 0.45, 1.0);
            cr.set_line_width(1.0);
            let p0 = pt(0);
            cr.move_to(p0.0, p0.1);
            for i in 1..=n {
                let q = pt(i);
                cr.line_to(q.0, q.1);
            }
            let _ = cr.stroke();
            let tip = pt(n);
            arm(-dir, (px - dir * 8.0, py + 6.0));
            arm(dir, (tip.0 + dir * 2.5, tip.1 - 3.5));
            // the pencil
            cr.set_line_cap(cairo::LineCap::Butt);
            cr.set_line_width(1.6);
            cr.move_to(tip.0, tip.1);
            cr.line_to(tip.0 + dir * 3.0, tip.1 - 4.5);
            cr.set_source_rgba(0.98, 0.78, 0.25, 1.0);
            let _ = cr.stroke();
            cr.set_line_cap(cairo::LineCap::Round);
        }
        Idle::Coffee => {
            let lift = coffee_sip(t);
            let (px, py) = (w / 2.0 + dir * 2.0, by + 3.0 - lift * 8.0);
            if lift < 0.1 {
                cr.set_line_width(0.9);
                for k in 0..2 {
                    let ph = (t * 0.7 + k as f64 * 0.5).fract();
                    let x0 = px - 1.2 + k as f64 * 2.4;
                    let y0 = py - 1.0 - ph * 7.0;
                    cr.move_to(x0, y0);
                    cr.curve_to(x0 - 1.2, y0 - 1.3, x0 + 1.2, y0 - 2.6, x0, y0 - 3.9);
                    cr.set_source_rgba(1.0, 1.0, 1.0, 0.55 * (1.0 - ph));
                    let _ = cr.stroke();
                }
            }
            cr.new_path();
            cr.arc(px + dir * 4.0, py + 3.6, 1.8, 0.0, 2.0 * PI);
            cr.set_line_width(1.1);
            cr.set_source_rgba(0.93, 0.93, 0.95, 1.0);
            let _ = cr.stroke();
            rounded(cr, px - 3.5, py, 7.0, 7.5, 1.6);
            let _ = cr.fill();
            cr.rectangle(px - 2.6, py + 0.6, 5.2, 1.3);
            cr.set_source_rgba(0.45, 0.28, 0.16, 1.0);
            let _ = cr.fill();
            arm(-1.0, (px - 4.0, py + 4.5));
            arm(1.0, (px + 4.0, py + 4.5));
        }
        _ => {}
    }
}

/// What goes with a pose, drawn over everything: a ball, a plant, notes, stars, ideas.
#[allow(clippy::too_many_arguments)]
fn draw_props(cr: &cairo::Context, v: &BotView, pose: Idle, t: f64, w: f64, h: f64, by: f64, hy: f64, dir: f64, col: (f64, f64, f64)) {
    // where the hand on the side it faces is, for an arm at angle `a`
    let hand = |a: f64| (w / 2.0 + dir * (12.5 + a.sin() * 9.0), by + 3.0 + a.cos() * 9.0);
    match pose {
        Idle::Ball => {
            let up = ball_height(t);
            let (bx, bally) = (w / 2.0 + dir * 6.0, hy - 3.0 - up * 18.0);
            cr.new_path();
            cr.arc(bx, bally, 2.7, 0.0, 2.0 * PI);
            cr.set_source_rgba(1.0, 0.55, 0.22, 1.0);
            let _ = cr.fill();
            cr.set_line_width(0.7);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
            cr.move_to(bx - 2.5, bally - 0.6);
            cr.curve_to(bx - 0.8, bally + 0.9, bx + 0.8, bally + 0.9, bx + 2.5, bally - 0.6);
            let _ = cr.stroke();
        }
        Idle::Water => {
            let px = w / 2.0 + dir * 23.0;
            let grow = 1.5 + 3.0 * ((t - 0.8) / 3.0).clamp(0.0, 1.0);
            let soil = h - 4.0;
            // the sprout grows as it is watered
            cr.set_line_width(1.0);
            cr.set_source_rgba(0.30, 0.72, 0.35, 1.0);
            cr.move_to(px, soil);
            cr.line_to(px, soil - grow);
            let _ = cr.stroke();
            for side in [-1.0, 1.0] {
                let _ = cr.save();
                cr.translate(px + side * 1.5, soil - grow + 0.8);
                cr.rotate(-side * 0.5);
                cr.scale(1.6, 0.85);
                cr.new_path();
                cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
                let _ = cr.restore();
                let _ = cr.fill();
            }
            // the pot
            cr.move_to(px - 2.8, soil);
            cr.line_to(px + 2.8, soil);
            cr.line_to(px + 2.0, h);
            cr.line_to(px - 2.0, h);
            cr.close_path();
            cr.set_source_rgba(0.80, 0.45, 0.30, 1.0);
            let _ = cr.fill();
            cr.rectangle(px - 3.2, soil - 0.8, 6.4, 1.3);
            cr.set_source_rgba(0.68, 0.36, 0.24, 1.0);
            let _ = cr.fill();
            // the can, and drops from its spout
            let hd = hand(WATER_ARM);
            rounded(cr, hd.0 - 2.75, hd.1 - 2.0, 5.5, 4.2, 1.0);
            cr.set_source_rgba(0.45, 0.68, 0.88, 1.0);
            let _ = cr.fill();
            let spout = (hd.0 + dir * 4.6, hd.1 + 1.4);
            cr.set_line_width(1.0);
            cr.move_to(hd.0 + dir * 2.2, hd.1 - 0.2);
            cr.line_to(spout.0, spout.1);
            let _ = cr.stroke();
            if (0.8..3.8).contains(&t) {
                let end = (px, soil - grow - 0.5);
                for k in 0..3 {
                    let ph = (t * 2.2 + k as f64 / 3.0).fract();
                    cr.new_path();
                    cr.arc(spout.0 + (end.0 - spout.0) * ph, spout.1 + (end.1 - spout.1) * ph, 0.7, 0.0, 2.0 * PI);
                    cr.set_source_rgba(0.55, 0.80, 1.0, 0.9);
                    let _ = cr.fill();
                }
            }
        }
        Idle::Whistle => {
            for k in 0..2 {
                let ph = (t * 0.6 + k as f64 * 0.5).fract();
                let x = w / 2.0 + dir * (15.0 + ph * 6.0) + (ph * 9.0).sin();
                let y = hy + 16.0 - ph * 30.0;
                let lay = make_layout(cr, if k == 0 { "♪" } else { "♫" }, "Inter Bold 7");
                cr.set_source_rgba(col.0, col.1, col.2, (1.0 - ph).min(ph * 4.0).min(1.0));
                cr.move_to(x - 3.0, y);
                pangocairo::functions::show_layout(cr, &lay);
            }
        }
        Idle::Stargaze => {
            for (sx, sy, ph, r) in [(w / 2.0 - 18.0, hy - 11.0, 0.0, 3.6), (w / 2.0 + 2.0, hy - 19.0, 2.1, 4.2), (w / 2.0 + 19.0, hy - 8.0, 4.2, 3.2), (w / 2.0 - 7.0, hy - 21.0, 1.0, 2.4)] {
                let a = 0.5 + 0.5 * ((t * 3.0 + ph).sin() * 0.5 + 0.5);
                sparkle4(cr, sx, sy, r * (0.7 + 0.3 * a));
                cr.set_source_rgba(1.0, 0.95, 0.7, a);
                let _ = cr.fill();
            }
            // a shooting star
            if (2.6..3.4).contains(&t) {
                let f = (t - 2.6) / 0.8;
                let (x, y) = (w * (0.92 - 0.8 * f), hy - 22.0 + 12.0 * f);
                let g = cairo::LinearGradient::new(x, y, x + 9.0, y - 4.5);
                g.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 1.0 - f * 0.5);
                g.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
                let _ = cr.set_source(&g);
                cr.set_line_width(1.2);
                cr.move_to(x, y);
                cr.line_to(x + 9.0, y - 4.5);
                let _ = cr.stroke();
            }
        }
        Idle::Ponder => {
            if t < 2.4 {
                let (bx, top) = (w / 2.0 - dir * 15.0, hy - 1.0);
                for k in 0..3 {
                    if t > 0.4 + k as f64 * 0.5 {
                        let kf = k as f64;
                        cr.new_path();
                        cr.arc(bx - dir * kf * 2.5, top - kf * 4.5, 1.0 + kf * 0.5, 0.0, 2.0 * PI);
                        cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
                        let _ = cr.fill();
                    }
                }
            } else {
                emoji_at(cr, "💡", "Noto Color Emoji 9", w / 2.0 - dir * 15.0, hy - 1.0);
            }
        }
        Idle::Pick => {
            if t < 1.1 {
                if let Some(item) = v.pick {
                    emoji_at(cr, item, "Noto Color Emoji 8", w / 2.0 + dir * 15.0, h);
                }
            }
            if t < 0.7 {
                let lay = make_layout(cr, "!", "Inter Black 9");
                cr.set_source_rgba(1.0, 0.8, 0.25, 1.0);
                cr.move_to(w / 2.0 + dir * 17.0 - 1.5, hy - 12.0);
                pangocairo::functions::show_layout(cr, &lay);
            }
        }
        Idle::Sneeze => {
            if (1.0..1.6).contains(&t) {
                let f = (t - 1.0) / 0.6;
                for k in 0..4 {
                    let a = -0.5 + k as f64 * 0.33;
                    let r = 3.0 + f * 8.0;
                    cr.new_path();
                    cr.arc(w / 2.0 + dir * (16.0 + r * a.cos()), hy + 21.0 + r * a.sin(), 0.8, 0.0, 2.0 * PI);
                    cr.set_source_rgba(1.0, 1.0, 1.0, 1.0 - f);
                    let _ = cr.fill();
                }
            }
        }
        _ => {}
    }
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

/// `dynamic-island --portrait FILE [SCALE] [wave|sleep]`: Shell Bot drawn large,
/// on a transparent background, for the README and social previews.
pub fn portrait(st: &S, path: &str, scale: f64, kind: &str) -> Result<(), String> {
    let pad = 6.0;
    let top = PAD as f64; // room for a party hat or what it carries
    let (w, h) = (BOT_W as f64 + 2.0 * pad, BOT_H as f64 + top + pad);
    let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, (w * scale).ceil() as i32, (h * scale).ceil() as i32).map_err(|e| e.to_string())?;
    let cr = cairo::Context::new(&surf).map_err(|e| e.to_string())?;
    cr.scale(scale, scale);
    cr.translate(pad, top);
    if kind == "sleep" {
        st.borrow_mut().robot.force = Some((Mood::Asleep, Instant::now() + Duration::from_secs(60)));
    }
    let mut v = BotView::still(BOT_W as f64 / 2.0, BOT_H as f64);
    match kind {
        // the arm is up, about a third of the way into a wave
        "wave" => v.wave_at = Some(Instant::now() - Duration::from_millis(120)),
        "pet" => v.pet_t = Some(0.55),
        "rain" => st.borrow_mut().robot.rain_until = Some(Instant::now() + Duration::from_secs(60)),
        "dance" => v.dancing = true,
        "party" => {
            v.party = true;
            v.wave_at = Some(Instant::now() - Duration::from_millis(120));
        }
        "fly" => {
            v.fly = true;
            v.gait = Gait::Fly { x0: 0.0, x1: 0.0, from: 0.0, to: 0.0, at: Instant::now(), secs: 1.0 };
        }
        n => {
            if let Some(i) = Idle::from_name(n) {
                v.idle = i;
                v.idle_t = i.secs().map_or(0.0, |s| s * 0.45);
                if i == Idle::Pick {
                    v.pick = Some("🌰");
                }
            }
            // a moment of a pose: "read@3.5"
            if let Some((name, at)) = n.split_once('@') {
                if let (Some(i), Ok(t)) = (Idle::from_name(name), at.parse::<f64>()) {
                    v.idle = i;
                    v.idle_t = t;
                    if i == Idle::Pick {
                        v.pick = Some("🌰");
                    }
                }
            }
            if let Some(item) = n.strip_prefix("carry:") {
                v.carry = Some(item.to_string());
            }
        }
    }
    draw_bot(&cr, &st.borrow(), &v);
    drop(cr);
    let pb = gdk::pixbuf_get_from_surface(&surf, 0, 0, surf.width(), surf.height()).ok_or("cannot read the drawing")?;
    pb.savev(path, "png", &[]).map_err(|e| e.to_string())
}

// ------------------------------------------------------------------ petting
/// The pointer moved over the walker with no button down. True when that turns
/// into petting: four changes of direction over its head within 1.6 s.
fn rub(px: f64, py: f64) -> bool {
    DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut() else { return false };
        // its head is the top 30 px of the robot; a drag or a fall is no petting
        let head = py <= d.feet - 20.0 && py >= d.feet - BOT_H as f64 - 4.0;
        if !head || !matches!(d.gait, Gait::Rest | Gait::Walk) || d.trip != Trip::Home {
            d.rub = None;
            return false;
        }
        let now = Instant::now();
        let mut r = match d.rub {
            Some(r) if r.since.elapsed() < Duration::from_millis(1600) => r,
            _ => Rub { last_x: px, dir: 0.0, flips: 0, since: now },
        };
        let dx = px - r.last_x;
        if dx.abs() >= 3.0 {
            let dir = dx.signum();
            if r.dir != 0.0 && dir != r.dir {
                r.flips += 1;
            }
            r.dir = dir;
            r.last_x = px;
        }
        if d.petted() {
            // going on: each change of direction keeps it happy a little longer
            if r.flips >= 1 {
                d.pet_until = now + Duration::from_millis(1300);
                r = Rub { last_x: px, dir: r.dir, flips: 0, since: now };
            }
            d.rub = Some(r);
            return false;
        }
        if r.flips >= 4 {
            d.rub = Some(Rub { last_x: px, dir: r.dir, flips: 0, since: now });
            d.pet_at = Some(now);
            d.pet_until = now + Duration::from_millis(1300);
            return true;
        }
        d.rub = Some(r);
        false
    })
}

/// Petting began: it stops, wiggles and smiles (the island robot smiles too).
fn pet_start(st: &S) {
    DOCK.with(|d| {
        if let Some(d) = d.borrow_mut().as_mut() {
            if d.gait == Gait::Walk {
                d.gait = Gait::Rest;
            }
            d.set_idle(Idle::Stand);
            d.until = d.until.max(Instant::now() + Duration::from_secs(6));
        }
    });
    {
        let mut s = st.borrow_mut();
        s.robot.asleep_since = None;
        s.robot.last_move = Instant::now();
        s.robot.play(Act::Happy);
    }
    crate::buddy::count("pets", 1);
    if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
        kick(st, &win);
    }
    walk_kick(st);
}

/// After a good petting it says something sweet (now and then, not every time).
fn pet_line(st: &S) {
    let line = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let d = b.as_mut()?;
        if d.last_pet_line.map_or(false, |t| t.elapsed() < Duration::from_secs(90)) {
            return None;
        }
        d.last_pet_line = Some(Instant::now());
        let lines = ["That tickles!", "Hehe, more please", "I like you too", "Bzzt… happy beeps", "Aww, thanks"];
        Some(lines[(d.rand() * lines.len() as f64) as usize % lines.len()])
    });
    let s = st.borrow();
    if let Some(l) = line.filter(|_| s.cfg.robot_talks) {
        say(crate::i18n::t(l), 3.0);
    }
}

/// `--robot sit|phone|polish|stretch|yawn|pet`: the walker does it now.
pub fn walker_show(st: &S, name: &str) -> bool {
    let shown = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut().filter(|d| d.shown) else { return false };
        if !matches!(d.gait, Gait::Rest | Gait::Walk) {
            return false;
        }
        d.gait = Gait::Rest;
        d.until = Instant::now() + Duration::from_secs(12);
        if name == "pet" {
            let now = Instant::now();
            d.pet_at = Some(now);
            d.pet_until = now + Duration::from_secs(3);
        } else if let Some(i) = Idle::from_name(name) {
            d.set_idle(i);
        } else {
            return false;
        }
        d.win.queue_draw();
        true
    });
    if shown {
        if name == "pet" {
            pet_start(st);
        } else {
            walk_kick(st);
        }
    }
    shown
}

// ------------------------------------------------------------------ trips while you focus
/// Where a trip walks to: just off the screen, or back in from its side.
fn trip_target(t: Trip, side: f64, width: f64) -> f64 {
    match (t, side < 0.0) {
        (Trip::Leaving, true) => -40.0,
        (Trip::Leaving, false) => width + 40.0,
        (_, true) => 150.0,
        (_, false) => width - 150.0,
    }
}

/// A focus session started: it says good luck and walks off the screen (the nearer side).
pub fn trip_leave(st: &S) {
    if !st.borrow().cfg.adventures {
        return;
    }
    let left = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut().filter(|d| d.shown && d.trip == Trip::Home) else { return false };
        if !matches!(d.gait, Gait::Rest | Gait::Walk) {
            return false;
        }
        if d.perch.take().is_some() {
            // down from the window first
            d.gait = Gait::Fall { vy: 0.0, from: d.feet };
        }
        d.trip = Trip::Leaving;
        d.trip_at = Instant::now();
        d.pick = None;
        d.trip_side = if d.x < d.width / 2.0 { -1.0 } else { 1.0 };
        d.dir = d.trip_side;
        d.target = trip_target(Trip::Leaving, d.trip_side, d.width);
        d.carry = None;
        d.carry_until = None;
        d.pet_at = None;
        d.set_idle(Idle::Stand);
        if !matches!(d.gait, Gait::Fall { .. }) {
            d.gait = Gait::Walk;
        }
        true
    });
    if left {
        let s = st.borrow();
        if s.cfg.robot_talks {
            say(&with_name(crate::i18n::t("Good luck! I'll go exploring"), &s.cfg.user_name), 3.5);
        }
        drop(s);
        walk_kick(st);
    }
}

/// The focus session ended (`done`: it ran to the end). It comes back, with
/// something it found if the session was finished.
pub fn trip_home(st: &S, done: bool) {
    let r = DOCK.with(|d| d.borrow_mut().as_mut().map(|d| d.rand())).unwrap_or(0.5);
    let back = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut() else { return false };
        match d.trip {
            Trip::Leaving => {
                // it had not left yet: it just turns around
                d.trip = Trip::Home;
                d.gait = Gait::Rest;
                d.until = Instant::now() + Duration::from_secs(3);
                false
            }
            Trip::Away => {
                d.trip = Trip::Back;
                // a finished session: anything (the rare things too); ended
                // early after ten minutes or more: something ordinary
                d.found = if done {
                    Some(buddy::pick(r))
                } else if d.trip_at.elapsed() >= Duration::from_secs(600) {
                    Some(buddy::pick_common(r))
                } else {
                    None
                };
                d.carry = d.found.map(|f| f.0.to_string());
                d.x = if d.trip_side < 0.0 { -24.0 } else { d.width + 24.0 };
                d.feet = d.floor;
                d.dir = -d.trip_side;
                d.target = trip_target(Trip::Back, d.trip_side, d.width);
                d.set_idle(Idle::Stand);
                d.gait = Gait::Walk;
                d.place();
                if d.shown {
                    d.win.show_all();
                }
                d.win.queue_draw();
                true
            }
            _ => false,
        }
    });
    if back {
        walk_kick(st);
    }
}

/// Home again: it shows what it found (kept in its collection) or says it is back.
fn trip_over(st: &S, found: Option<(&'static str, &'static str)>) {
    buddy::count("trips", 1);
    let talks = st.borrow().cfg.robot_talks;
    match found {
        Some((emoji, name)) => {
            buddy::keep(emoji);
            if talks {
                say(&crate::i18n::f("I'm back! I found {name} {emoji}", &[("name", crate::i18n::t(name)), ("emoji", emoji)]), 5.0);
            }
            if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
                play(st, &win, Act::Proud);
            }
        }
        None => {
            if talks {
                say(crate::i18n::t("Back already? Next time, then"), 3.5);
            }
        }
    }
}

// ------------------------------------------------------------------ your birthday
/// It wears a party hat all day on your birthday.
pub fn set_party(on: bool) {
    DOCK.with(|d| {
        if let Some(d) = d.borrow_mut().as_mut() {
            if d.party != on {
                d.party = on;
                d.win.queue_draw();
            }
        }
    });
}

/// The party: confetti around the walker, a wave and the wish.
pub fn party(st: &S, wish: &str) {
    let here = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut().filter(|d| d.shown && d.trip != Trip::Away) else { return false };
        d.party = true;
        d.confetti_at = Some(Instant::now());
        if matches!(d.gait, Gait::Walk) {
            d.gait = Gait::Rest;
        }
        d.set_idle(Idle::Stand);
        d.wave_at = Some(Instant::now());
        d.until = d.until.max(Instant::now() + Duration::from_secs(8));
        d.win.queue_draw();
        true
    });
    if here {
        say(wish, 5.0);
        walk_kick(st);
    }
}

// ------------------------------------------------------------------ up on a window
/// Up on a window: now and then it says so.
fn climb_line(st: &S) {
    let line = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let d = b.as_mut()?;
        if d.last_climb_line.map_or(false, |t| t.elapsed() < Duration::from_secs(600)) || d.rand() < 0.5 {
            return None;
        }
        d.last_climb_line = Some(Instant::now());
        let lines = ["Nice view up here!", "I can see everything from here", "Wheee!", "Don't close this one, okay?"];
        Some(lines[(d.rand() * lines.len() as f64) as usize % lines.len()])
    });
    if let Some(l) = line.filter(|_| st.borrow().cfg.robot_talks) {
        say(crate::i18n::t(l), 3.0);
    }
}

/// The windows changed (one moved, closed, or another came over it): a robot
/// up on a window goes along with it, or falls when its window is gone.
fn perch_check(st: &S) {
    let ledges = if st.borrow().cfg.climbs { cover::ledges() } else { Vec::new() };
    let fell = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut() else { return false };
        let Some(p) = d.perch else { return false };
        // the same window, and a part of its top it can stand on (when the
        // window moved, the robot moves with it: it keeps its place on the window)
        let flying = matches!(d.gait, Gait::Fly { .. });
        let x = if let Gait::Fly { x1, .. } = d.gait { x1 } else { d.x };
        let along = |l: &cover::Ledge| {
            let same_size = (l.x1 - l.x0 - (p.x1 - p.x0)).abs() < 2.0;
            if same_size { x + (l.x0 - p.x0) } else { x }
        };
        let dx = |l: &cover::Ledge| {
            let x = along(l);
            if x < l.x0 { l.x0 - x } else if x > l.x1 { x - l.x1 } else { 0.0 }
        };
        let same = ledges.iter().filter(|l| l.win == p.win).min_by(|a, b| dx(a).total_cmp(&dx(b)));
        match same {
            Some(l) if dx(l) < 1.0 || (flying && dx(l) < 40.0) => {
                let nx = along(l).clamp(l.x0, l.x1);
                let shift = nx - x;
                d.perch = Some(*l);
                if let Gait::Fly { x0, from, at, secs, .. } = d.gait {
                    // it flies to where the window is now
                    d.gait = Gait::Fly { x0, x1: nx, from, to: l.y, at, secs };
                } else if matches!(d.gait, Gait::Rest | Gait::Walk) {
                    d.x = nx;
                    d.target = (d.target + shift).clamp(l.x0, l.x1);
                    d.feet = l.y;
                    d.place();
                }
                false
            }
            _ => {
                // its window closed, went away or something covers it: it falls
                d.perch = None;
                if matches!(d.gait, Gait::Rest | Gait::Walk | Gait::Fly { .. }) {
                    d.set_idle(Idle::Stand);
                    d.gait = Gait::Fall { vy: 0.0, from: d.feet };
                    return true;
                }
                false
            }
        }
    });
    if fell {
        if let Some((_, win)) = APP.with(|a| a.borrow().clone()) {
            st.borrow_mut().robot.play_for(Act::Surprised, 1.5);
            kick(st, &win);
        }
        if st.borrow().cfg.robot_talks {
            say(crate::i18n::t("Whoa!"), 1.6);
        }
        walk_kick(st);
    }
}

/// `--robot climb`: it flies up onto the nearest window now.
fn climb_now(st: &S) -> bool {
    let ledges = cover::ledges();
    let went = DOCK.with(|d| {
        let mut b = d.borrow_mut();
        let Some(d) = b.as_mut().filter(|d| d.shown && d.trip == Trip::Home && matches!(d.gait, Gait::Rest | Gait::Walk)) else { return false };
        let near = |l: &cover::Ledge| (d.x.clamp(l.x0, l.x1) - d.x).abs() + (l.y - d.feet).abs() * 0.3;
        let Some(l) = ledges.iter().filter(|l| Some(l.win) != d.perch.map(|p| p.win)).min_by(|a, b| near(a).total_cmp(&near(b))).copied() else { return false };
        let x1 = landing(&l, d.x);
        let secs = (((x1 - d.x).powi(2) + (l.y - d.feet).powi(2)).sqrt() / 240.0).clamp(1.0, 2.8);
        d.dir = if x1 < d.x { -1.0 } else { 1.0 };
        d.perch = Some(l);
        d.set_idle(Idle::Stand);
        d.gait = Gait::Fly { x0: d.x, x1, from: d.feet, to: l.y, at: Instant::now(), secs };
        true
    });
    if went {
        walk_kick(st);
    }
    went
}

/// Where on a window's top it lands: near where it is, but clear of the
/// window buttons on the left.
fn landing(l: &cover::Ledge, x: f64) -> f64 {
    let (a, b) = (l.x0 + 70.0, l.x1 - 30.0);
    if a < b { x.clamp(a, b) } else { (l.x0 + l.x1) / 2.0 }
}

// ------------------------------------------------------------------ Shell Bot on its own
/// Its right-click menu: focus, its shelf, settings, and quit (on its own) or
/// hide (in the island).
fn bot_menu(st: &S, win: &gtk::Window) -> gtk::Menu {
    let menu = gtk::Menu::new();
    let (focusing, minutes, name) = {
        let s = st.borrow();
        (s.clock.focus && s.clock.running(), s.cfg.focus_minutes, s.cfg.bot_name.clone())
    };
    let focus = gtk::MenuItem::with_label(&if focusing {
        let left = (st.borrow().clock.remaining() / 60.0).ceil() as u32;
        crate::i18n::f("End focus ({left} min left)", &[("left", &left.to_string())])
    } else {
        crate::i18n::f("Focus for {minutes} minutes", &[("minutes", &minutes.to_string())])
    });
    {
        let (st2, w2) = (st.clone(), win.clone());
        focus.connect_activate(move |_| crate::toggle_focus(&st2, &w2));
    }
    menu.append(&focus);
    let shelf = gtk::MenuItem::with_label(&crate::i18n::f("{name}'s shelf", &[("name", &name)]));
    {
        let st2 = st.clone();
        shelf.connect_activate(move |_| shelf_window(&st2));
    }
    menu.append(&shelf);
    menu.append(&gtk::SeparatorMenuItem::new());
    let settings = gtk::MenuItem::with_label(crate::i18n::t("Settings"));
    settings.connect_activate(|_| {
        if let Ok(me) = std::env::current_exe() {
            let _ = std::process::Command::new(me).arg("--settings").spawn();
        }
    });
    menu.append(&settings);
    if crate::buddy_mode() {
        let quit = gtk::MenuItem::with_label(&crate::i18n::f("Quit {name}", &[("name", &name)]));
        quit.connect_activate(|_| gtk::main_quit());
        menu.append(&quit);
    } else {
        let hide = gtk::MenuItem::with_label(&crate::i18n::f("Hide {name}", &[("name", &name)]));
        hide.connect_activate(|_| set_conf("dock_robot", serde_json::Value::Bool(false)));
        menu.append(&hide);
    }
    menu
}

/// Its shelf in a small window of its own: what it found, and your time together.
fn shelf_window(st: &S) {
    let w = gtk::Window::new(gtk::WindowType::Toplevel);
    w.set_title(&crate::i18n::f("{name}'s shelf", &[("name", &st.borrow().cfg.bot_name)]));
    w.set_resizable(false);
    let (cw, ch) = (236.0, 292.0);
    let area = gtk::DrawingArea::new();
    area.set_size_request(cw as i32, ch as i32);
    {
        let st2 = st.clone();
        area.connect_draw(move |_, cr| {
            cr.set_source_rgb(0.11, 0.11, 0.12);
            let _ = cr.paint();
            let mut s = st2.borrow_mut();
            crate::care::shelf_view(&mut s, cr, 0.0, 0.0, cw, ch, 1.0, false);
            s.hits.retain(|h| h.0 != "robot:shelf");
            Propagation::Stop
        });
    }
    w.add(&area);
    w.show_all();
    // keep it current while it is open (a find, a pet, a glass of water)
    let weak = area.downgrade();
    glib::timeout_add_local(Duration::from_secs(2), move || match weak.upgrade() {
        Some(a) => {
            a.queue_draw();
            glib::ControlFlow::Continue
        }
        None => glib::ControlFlow::Break,
    });
}

/// The first time Shell Bot runs on its own: it says hello and shows, one
/// bubble at a time, what it can do (only once; remembered in its notes).
pub fn first_tour(st: &S) {
    if !crate::buddy_mode() || !buddy::text("tour").is_empty() {
        return;
    }
    let name = st.borrow().cfg.bot_name.clone();
    let lines = [
        (3, crate::i18n::f("Hi! I'm {name}", &[("name", &name)])),
        (9, crate::i18n::t("Rub the pointer over my head to pet me").to_string()),
        (16, crate::i18n::t("Right-click me: focus, my shelf, settings").to_string()),
        (23, crate::i18n::t("I can climb onto your windows too").to_string()),
    ];
    for (at, line) in lines {
        let st2 = st.clone();
        glib::timeout_add_local_once(Duration::from_secs(at), move || {
            if at == 3 {
                // it waves hello
                DOCK.with(|d| {
                    if let Some(d) = d.borrow_mut().as_mut() {
                        d.wave_at = Some(Instant::now());
                        d.last_wave = Instant::now();
                    }
                });
                walk_kick(&st2);
            }
            say(&line, 5.0);
        });
    }
    buddy::set_text("tour", "1");
}

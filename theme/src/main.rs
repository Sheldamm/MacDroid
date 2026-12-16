//! Draws the parts of the MacDroid theme that are pictures:
//!
//! - the xfwm4 window frames and buttons, light and dark, at 1x and 2x
//!   (the 2x set goes to `MacDroid-*-xhdpi`, which xfwm4 picks on HiDPI screens);
//! - the two MacDroid wallpapers, Night and Dawn.
//!
//! The window buttons are rounded squares, like Shell Bot's eyes: grey when the
//! window is in the background, coral / amber / teal when it is in front, with
//! a symbol once the pointer is on them.
//!
//! Usage: `macdroid-theme OUT_DIR` (writes OUT_DIR/MacDroid-*/xfwm4 and
//! OUT_DIR/wallpapers/*.png).

use cairo::{Context, Format, ImageSurface, LinearGradient, RadialGradient};
use std::f64::consts::PI;
use std::fs;
use std::path::Path;

type Rgba = (f64, f64, f64, f64);

fn hex(h: &str, a: f64) -> Rgba {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0);
    (((v >> 16) & 255) as f64 / 255.0, ((v >> 8) & 255) as f64 / 255.0, (v & 255) as f64 / 255.0, a)
}

fn set(cr: &Context, c: Rgba) {
    cr.set_source_rgba(c.0, c.1, c.2, c.3);
}

/// The colours of one variant of the window frame.
struct Frame {
    title: Rgba,      // title bar
    line: Rgba,       // the line under the title bar
    edge: Rgba,       // the 1 px outline around the window
    idle: Rgba,       // buttons of a window in the background
    glyph: Rgba,      // the symbol on a button under the pointer
    text: &'static str,
    text_idle: &'static str,
}

const CLOSE: &str = "#FF6B6B";
const HIDE: &str = "#F5B83D";
const MAX: &str = "#12B886";

fn light() -> Frame {
    Frame {
        title: hex("#ECEEF1", 1.0),
        line: hex("#D9DCE1", 1.0),
        edge: hex("#C4C9D0", 1.0),
        idle: hex("#CDD1D7", 1.0),
        glyph: (0.0, 0.0, 0.0, 0.55),
        text: "#2E3238",
        text_idle: "#9BA1A9",
    }
}

fn dark() -> Frame {
    Frame {
        title: hex("#2A2D33", 1.0),
        line: hex("#1E2025", 1.0),
        edge: hex("#16181C", 1.0),
        idle: hex("#4A4F58", 1.0),
        glyph: (0.0, 0.0, 0.0, 0.6),
        text: "#E8EAED",
        text_idle: "#7D838C",
    }
}

fn png(dir: &Path, name: &str, w: i32, h: i32, draw: impl Fn(&Context)) {
    let surf = ImageSurface::create(Format::ARgb32, w, h).expect("surface");
    {
        let cr = Context::new(&surf).expect("context");
        draw(&cr);
    }
    let mut f = fs::File::create(dir.join(name)).expect("create png");
    surf.write_to_png(&mut f).expect("write png");
}

/// A rounded rectangle path.
fn rrect(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 1.5 * PI);
    cr.close_path();
}

fn darker(c: Rgba, k: f64) -> Rgba {
    (c.0 * k, c.1 * k, c.2 * k, c.3)
}

#[derive(Clone, Copy, PartialEq)]
enum Glyph {
    Close,
    Hide,
    Max,
    Restore,
    Dot,
}

fn glyph(cr: &Context, g: Glyph, cx: f64, cy: f64, s: f64, col: Rgba) {
    set(cr, col);
    cr.set_line_width(1.4 * s);
    cr.set_line_cap(cairo::LineCap::Round);
    let d = 2.6 * s;
    match g {
        Glyph::Close => {
            cr.move_to(cx - d, cy - d);
            cr.line_to(cx + d, cy + d);
            cr.move_to(cx + d, cy - d);
            cr.line_to(cx - d, cy + d);
            let _ = cr.stroke();
        }
        Glyph::Hide => {
            cr.move_to(cx - d - 0.4 * s, cy);
            cr.line_to(cx + d + 0.4 * s, cy);
            let _ = cr.stroke();
        }
        Glyph::Max => {
            cr.set_line_width(1.2 * s);
            rrect(cr, cx - d, cy - d, 2.0 * d, 2.0 * d, 1.0 * s);
            let _ = cr.stroke();
        }
        Glyph::Restore => {
            cr.set_line_width(1.1 * s);
            rrect(cr, cx - d + 1.2 * s, cy - d - 0.2 * s, 2.0 * d - 1.4 * s, 2.0 * d - 1.4 * s, 0.8 * s);
            let _ = cr.stroke();
            rrect(cr, cx - d - 0.2 * s, cy - d + 1.2 * s, 2.0 * d - 1.4 * s, 2.0 * d - 1.4 * s, 0.8 * s);
            let _ = cr.stroke();
        }
        Glyph::Dot => {
            cr.arc(cx, cy, 1.2 * s, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
    }
}

/// One xfwm4 frame set (light or dark) at scale `s`.
fn xfwm4(dir: &Path, f: &Frame, s: i32) {
    fs::create_dir_all(dir).expect("mkdir xfwm4");
    let sf = s as f64;
    let (th, corner, piece, r) = (30 * s, 12 * s, 4 * s, 10.0 * sf);
    let edge = s; // 1 px at 1x

    // The title bar background with the line under it; `rounded`: -1 left, 1 right, 0 none.
    let title = |cr: &Context, w: f64, rounded: i32| {
        let h = th as f64;
        cr.new_path();
        match rounded {
            -1 => {
                cr.move_to(0.0, h);
                cr.line_to(0.0, r);
                cr.arc(r, r, r, PI, 1.5 * PI);
                cr.line_to(w, 0.0);
                cr.line_to(w, h);
            }
            1 => {
                cr.move_to(0.0, h);
                cr.line_to(0.0, 0.0);
                cr.line_to(w - r, 0.0);
                cr.arc(w - r, r, r, 1.5 * PI, 2.0 * PI);
                cr.line_to(w, h);
            }
            _ => cr.rectangle(0.0, 0.0, w, h),
        }
        cr.close_path();
        set(cr, f.title);
        let _ = cr.fill_preserve();
        // a faint light along the top edge, then the outline
        cr.save().ok();
        cr.clip();
        let shine = LinearGradient::new(0.0, 0.0, 0.0, 6.0 * sf);
        shine.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, if f.title.0 > 0.5 { 0.6 } else { 0.06 });
        shine.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        let _ = cr.set_source(&shine);
        let _ = cr.paint();
        cr.restore().ok();
        // outline along the outer edges
        set(cr, f.edge);
        cr.set_line_width(sf);
        cr.new_path();
        let o = sf / 2.0;
        match rounded {
            -1 => {
                cr.move_to(o, h);
                cr.line_to(o, r);
                cr.arc(r, r, r - o, PI, 1.5 * PI);
                cr.line_to(w, o);
            }
            1 => {
                cr.move_to(0.0, o);
                cr.line_to(w - r, o);
                cr.arc(w - r, r, r - o, 1.5 * PI, 2.0 * PI);
                cr.line_to(w - o, h);
            }
            _ => {
                cr.move_to(0.0, o);
                cr.line_to(w, o);
            }
        }
        let _ = cr.stroke();
        // the line under the title bar
        set(cr, f.line);
        cr.rectangle(0.0, h - sf, w, sf);
        let _ = cr.fill();
    };

    for state in ["active", "inactive"] {
        png(dir, &format!("top-left-{state}.png"), corner, th, |cr| title(cr, corner as f64, -1));
        png(dir, &format!("top-right-{state}.png"), corner, th, |cr| title(cr, corner as f64, 1));
        for i in 1..=5 {
            png(dir, &format!("title-{i}-{state}.png"), piece, th, |cr| title(cr, piece as f64, 0));
        }
        let solid = |cr: &Context| {
            set(cr, f.edge);
            let _ = cr.paint();
        };
        png(dir, &format!("left-{state}.png"), edge, 16 * s, solid);
        png(dir, &format!("right-{state}.png"), edge, 16 * s, solid);
        png(dir, &format!("bottom-{state}.png"), 16 * s, edge, solid);
        png(dir, &format!("bottom-left-{state}.png"), 8 * s, 8 * s, |cr| {
            set(cr, f.edge);
            cr.rectangle(0.0, 0.0, sf, 8.0 * sf);
            cr.rectangle(0.0, 7.0 * sf, 8.0 * sf, sf);
            let _ = cr.fill();
        });
        png(dir, &format!("bottom-right-{state}.png"), 8 * s, 8 * s, |cr| {
            set(cr, f.edge);
            cr.rectangle(7.0 * sf, 0.0, sf, 8.0 * sf);
            cr.rectangle(0.0, 7.0 * sf, 8.0 * sf, sf);
            let _ = cr.fill();
        });
    }

    // buttons: (file stem, colour, symbol)
    let buttons: [(&str, Option<&str>, Glyph); 9] = [
        ("close", Some(CLOSE), Glyph::Close),
        ("hide", Some(HIDE), Glyph::Hide),
        ("maximize", Some(MAX), Glyph::Max),
        ("maximize-toggled", Some(MAX), Glyph::Restore),
        ("menu", None, Glyph::Dot),
        ("shade", None, Glyph::Dot),
        ("shade-toggled", None, Glyph::Dot),
        ("stick", None, Glyph::Dot),
        ("stick-toggled", None, Glyph::Dot),
    ];
    let (bw, sq, rad) = (26 * s, 13.0 * sf, 4.0 * sf);
    for (stem, colour, g) in buttons {
        for state in ["active", "inactive", "prelight", "pressed"] {
            png(dir, &format!("{stem}-{state}.png"), bw, th, |cr| {
                title(cr, bw as f64, 0);
                let (cx, cy) = (bw as f64 / 2.0, th as f64 / 2.0);
                let fill = match (state, colour) {
                    ("inactive", _) => f.idle,
                    (_, None) => darker(f.idle, if state == "pressed" { 0.85 } else { 1.0 }),
                    ("pressed", Some(c)) => darker(hex(c, 1.0), 0.82),
                    (_, Some(c)) => hex(c, 1.0),
                };
                rrect(cr, cx - sq / 2.0, cy - sq / 2.0, sq, sq, rad);
                set(cr, fill);
                let _ = cr.fill_preserve();
                set(cr, (0.0, 0.0, 0.0, 0.12));
                cr.set_line_width(sf * 0.8);
                let _ = cr.stroke();
                if state == "prelight" || state == "pressed" || colour.is_none() {
                    glyph(cr, g, cx, cy, sf, f.glyph);
                }
            });
        }
    }

    let themerc = format!(
        "# MacDroid window frame (drawn by theme/src/main.rs)\n\
         button_offset={}\nbutton_spacing={}\n\
         show_app_icon=false\nfull_width_title=true\ntitle_alignment=center\n\
         title_shadow_active=false\ntitle_shadow_inactive=false\n\
         title_horizontal_offset={}\n\
         active_text_color={}\ninactive_text_color={}\n\
         active_text_shadow_color={}\ninactive_text_shadow_color={}\n\
         shadow_delta_height=2\nshadow_delta_width=0\nshadow_delta_x=0\nshadow_delta_y=-5\nshadow_opacity=35\n",
        6 * s,
        0,
        4 * s,
        f.text,
        f.text_idle,
        f.text,
        f.text_idle
    );
    fs::write(dir.join("themerc"), themerc).expect("themerc");
}

/// A colour band rising from the bottom of the wallpaper.
struct Band {
    base: f64,                 // height of its middle, 0 (top) .. 1 (bottom)
    amp: f64,                  // how far it swings up and down
    phase: f64,                // where the swing starts
    waves: f64,                // how many swings across the width
    from: Rgba,                // colour at the left
    to: Rgba,                  // colour at the right
    depth: f64,                // how far down it fades (0..1 of the height)
    floor: f64,                // how much is left at the bottom of the fade
}

struct Wall {
    top: Rgba,
    bottom: Rgba,
    glows: Vec<(f64, f64, f64, Rgba)>, // x, y, radius (all 0..1 of the width), colour
    bands: Vec<Band>,
    rim: f64,                          // brightness of the light along each band's crest
}

fn night() -> Wall {
    Wall {
        top: hex("#070B18", 1.0),
        bottom: hex("#0B1F2E", 1.0),
        glows: vec![
            (0.78, 0.20, 0.60, hex("#0FB5A3", 0.30)),
            (0.10, 0.55, 0.55, hex("#6D3BEB", 0.28)),
            (0.45, 0.95, 0.35, hex("#F0607E", 0.14)),
        ],
        bands: vec![
            Band { base: 0.46, amp: 0.11, phase: 0.4, waves: 0.85, from: hex("#5B3BD6", 0.75), to: hex("#0FB5A3", 0.70), depth: 0.30, floor: 0.0 },
            Band { base: 0.60, amp: 0.09, phase: 2.2, waves: 1.10, from: hex("#12B886", 0.70), to: hex("#38BDF8", 0.60), depth: 0.28, floor: 0.0 },
            Band { base: 0.74, amp: 0.07, phase: 4.0, waves: 0.95, from: hex("#F0607E", 0.60), to: hex("#8B5CF6", 0.70), depth: 0.26, floor: 0.10 },
            Band { base: 0.88, amp: 0.04, phase: 1.3, waves: 1.30, from: hex("#0B1F2E", 0.90), to: hex("#0B1F2E", 0.90), depth: 0.20, floor: 0.95 },
        ],
        rim: 0.28,
    }
}

fn dawn() -> Wall {
    Wall {
        top: hex("#FFF4EC", 1.0),
        bottom: hex("#EAF6F5", 1.0),
        glows: vec![
            (0.80, 0.18, 0.60, hex("#FFB59E", 0.50)),
            (0.10, 0.60, 0.55, hex("#BBA7FF", 0.40)),
            (0.50, 0.98, 0.40, hex("#6EE7D2", 0.30)),
        ],
        bands: vec![
            Band { base: 0.46, amp: 0.11, phase: 0.4, waves: 0.85, from: hex("#B9A6FF", 0.70), to: hex("#6EE7D2", 0.65), depth: 0.30, floor: 0.0 },
            Band { base: 0.60, amp: 0.09, phase: 2.2, waves: 1.10, from: hex("#2CC9A0", 0.60), to: hex("#7CC8FF", 0.60), depth: 0.28, floor: 0.0 },
            Band { base: 0.74, amp: 0.07, phase: 4.0, waves: 0.95, from: hex("#FF8FA3", 0.60), to: hex("#A78BFA", 0.60), depth: 0.26, floor: 0.10 },
            Band { base: 0.88, amp: 0.04, phase: 1.3, waves: 1.30, from: hex("#F3EEF8", 0.90), to: hex("#EAF6F5", 0.90), depth: 0.20, floor: 0.95 },
        ],
        rim: 0.70,
    }
}

fn wallpaper(path: &Path, wall: &Wall, w: i32, h: i32) {
    let mut surf = ImageSurface::create(Format::ARgb32, w, h).expect("surface");
    let (fw, fh) = (w as f64, h as f64);
    {
        let cr = Context::new(&surf).expect("context");
        let bg = LinearGradient::new(0.0, 0.0, fw * 0.35, fh);
        bg.add_color_stop_rgba(0.0, wall.top.0, wall.top.1, wall.top.2, 1.0);
        bg.add_color_stop_rgba(1.0, wall.bottom.0, wall.bottom.1, wall.bottom.2, 1.0);
        let _ = cr.set_source(&bg);
        let _ = cr.paint();
        for &(x, y, r, c) in &wall.glows {
            let g = RadialGradient::new(x * fw, y * fh, 0.0, x * fw, y * fh, r * fw);
            g.add_color_stop_rgba(0.0, c.0, c.1, c.2, c.3);
            g.add_color_stop_rgba(1.0, c.0, c.1, c.2, 0.0);
            let _ = cr.set_source(&g);
            let _ = cr.paint();
        }
        for b in &wall.bands {
            let crest = |x: f64| {
                let t = x / fw;
                let y = b.base + b.amp * (2.0 * PI * (b.waves * t) + b.phase).sin()
                    + b.amp * 0.35 * (2.0 * PI * (b.waves * 2.3 * t) + b.phase * 1.7).sin();
                y * fh
            };
            cr.new_path();
            let steps = 64;
            cr.move_to(0.0, crest(0.0));
            for i in 1..=steps {
                let x = fw * i as f64 / steps as f64;
                cr.line_to(x, crest(x));
            }
            let edge = cr.copy_path().expect("path");
            cr.line_to(fw, fh);
            cr.line_to(0.0, fh);
            cr.close_path();
            // colour across, fading out downwards: a ribbon of light, not a slab
            let top = (b.base - b.amp * 1.35) * fh;
            let g = LinearGradient::new(0.0, 0.0, fw, 0.0);
            g.add_color_stop_rgba(0.0, b.from.0, b.from.1, b.from.2, b.from.3);
            g.add_color_stop_rgba(1.0, b.to.0, b.to.1, b.to.2, b.to.3);
            let fade = LinearGradient::new(0.0, top, 0.0, top + b.depth * fh);
            fade.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 1.0);
            fade.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, b.floor);
            cr.save().ok();
            cr.clip();
            let _ = cr.set_source(&g);
            let _ = cr.mask(&fade);
            cr.restore().ok();
            // a soft light along the crest
            cr.new_path();
            cr.append_path(&edge);
            cr.set_source_rgba(1.0, 1.0, 1.0, wall.rim);
            cr.set_line_width(fh / 700.0);
            let _ = cr.stroke();
        }
    }
    // a little grain, so the gradients do not band
    {
        let stride = surf.stride() as usize;
        let mut data = surf.data().expect("pixels");
        let mut seed: u32 = 0x9E37_79B9;
        for y in 0..h as usize {
            for x in 0..w as usize {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let n = (seed % 7) as i32 - 3;
                let p = y * stride + x * 4;
                for c in 0..3 {
                    data[p + c] = (data[p + c] as i32 + n).clamp(0, 255) as u8;
                }
            }
        }
    }
    let mut f = fs::File::create(path).expect("create wallpaper");
    surf.write_to_png(&mut f).expect("write wallpaper");
}

/// The text parts of a theme: index.theme, the GTK 3 stylesheets and the Plank dock style.
fn text_files(dir: &Path, name: &str, dark: bool) {
    let gtk = dir.join("gtk-3.0");
    fs::create_dir_all(&gtk).expect("mkdir gtk-3.0");
    fs::write(gtk.join("gtk.css"), if dark { include_str!("../gtk/dark.css") } else { include_str!("../gtk/light.css") }).expect("gtk.css");
    fs::write(gtk.join("macdroid.css"), include_str!("../gtk/macdroid.css")).expect("macdroid.css");
    // Adwaita (light or dark) is underneath; its blues become the MacDroid teal
    let base = if dark { "#15539e" } else { "#3584e4" };
    fs::write(gtk.join("macdroid-accent.css"), teal_overrides(&adwaita(dark), base, "#0B8F65")).expect("macdroid-accent.css");
    fs::write(
        dir.join("index.theme"),
        format!(
            "[Desktop Entry]\nType=X-GNOME-Metatheme\nName={name}\nComment=MacDroid {} theme\nEncoding=UTF-8\n\n[X-GNOME-Metatheme]\nGtkTheme={name}\nMetacityTheme={name}\nIconTheme=WhiteSur{}\nCursorTheme=WhiteSur-cursors\nButtonLayout=close,minimize,maximize:\n",
            if dark { "dark" } else { "light" },
            if dark { "-dark" } else { "-light" }
        ),
    )
    .expect("index.theme");
    let plank = dir.join("plank");
    fs::create_dir_all(&plank).expect("mkdir plank");
    // a frosted shelf with a thin light edge
    let (fill_a, fill_b, outer, inner) = if dark {
        ("26;;28;;34;;150", "20;;22;;27;;170", "0;;0;;0;;80", "255;;255;;255;;30")
    } else {
        ("255;;255;;255;;92", "236;;240;;245;;112", "0;;0;;0;;30", "255;;255;;255;;110")
    };
    fs::write(
        plank.join("dock.theme"),
        format!(
            "# MacDroid dock (Plank)\n[PlankTheme]\nTopRoundness=18\nBottomRoundness=18\nLineWidth=1\nOuterStrokeColor={outer}\nFillStartColor={fill_a}\nFillEndColor={fill_b}\nInnerStrokeColor={inner}\n\n[PlankDockTheme]\nHorizPadding=4\nTopPadding=3\nBottomPadding=3\nItemPadding=4\nIndicatorSize=4\nIconShadowSize=2\nUrgentBounceHeight=1.6\nLaunchBounceHeight=0.6\nFadeOpacity=1\nClickTime=300\nUrgentBounceTime=600\nLaunchBounceTime=600\nActiveTime=300\nSlideTime=120\nFadeTime=250\nHideTime=200\nGlowSize=0\nGlowTime=0\nGlowPulseTime=0\nUrgentHueShift=150\nItemMoveTime=200\nCascadeHide=true\nBadgeColor=14;;161;;114;;255\n"
        ),
    )
    .expect("dock.theme");
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "themes".into());
    let out = Path::new(&out);
    for (name, frame) in [("MacDroid-Light", light()), ("MacDroid-Dark", dark())] {
        text_files(&out.join(name), name, name.ends_with("Dark"));
        xfwm4(&out.join(name).join("xfwm4"), &frame, 1);
        xfwm4(&out.join(format!("{name}-xhdpi")).join("xfwm4"), &frame, 2);
    }
    let walls = out.join("wallpapers");
    fs::create_dir_all(&walls).expect("mkdir wallpapers");
    wallpaper(&walls.join("macdroid-night.png"), &night(), 2560, 1600);
    wallpaper(&walls.join("macdroid-dawn.png"), &dawn(), 2560, 1600);
    println!("wrote {}", out.display());
}

// ---------------------------------------------------------------- Adwaita's blue, in teal

/// Adwaita's stylesheet, as built into the GTK 3 library on this machine.
fn adwaita(dark: bool) -> String {
    let lib = ["/usr/lib/aarch64-linux-gnu", "/usr/lib/x86_64-linux-gnu", "/usr/lib64", "/usr/lib"]
        .iter()
        .map(|d| format!("{d}/libgtk-3.so.0"))
        .find(|p| Path::new(p).exists())
        .expect("libgtk-3.so.0 not found");
    let res = format!("/org/gtk/libgtk/theme/Adwaita/gtk-contained{}.css", if dark { "-dark" } else { "" });
    let out = std::process::Command::new("gresource").args(["extract", &lib, &res]).output().expect("run gresource");
    assert!(out.status.success(), "gresource extract {res} failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn rgb_to_hls(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    if mx == mn {
        return (0.0, l, 0.0);
    }
    let d = mx - mn;
    let s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
    let h = if mx == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, l, s)
}

fn hls_to_rgb(h: f64, l: f64, s: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f64| {
        if t < 0.0 {
            t += 1.0
        }
        if t > 1.0 {
            t -= 1.0
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

/// Moves a colour from Adwaita's blue to the MacDroid teal: `base` (Adwaita's
/// main blue) becomes `target`, darker and lighter blues stay as much darker
/// and lighter. Anything that is not blue is left alone (None).
fn teal(rgb: (f64, f64, f64), base: (f64, f64, f64), target: (f64, f64, f64)) -> Option<(f64, f64, f64)> {
    let (h, l, s) = rgb_to_hls(rgb.0, rgb.1, rgb.2);
    if !(0.55..=0.62).contains(&h) || s < 0.35 {
        return None;
    }
    let (_, bl, _) = rgb_to_hls(base.0, base.1, base.2);
    let (th, tl, ts) = rgb_to_hls(target.0, target.1, target.2);
    let nl = if l <= bl { l * tl / bl } else { tl + (l - bl) * (1.0 - tl) / (1.0 - bl) };
    Some(hls_to_rgb(th, nl.clamp(0.0, 1.0), ts.min(s * 1.1)))
}

/// Replaces every blue in one CSS value; None when there was no blue.
fn teal_value(v: &str, base: (f64, f64, f64), target: (f64, f64, f64)) -> Option<String> {
    let mut out = String::new();
    let mut changed = false;
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'#' && i + 7 <= b.len() && b[i + 1..i + 7].iter().all(|c| c.is_ascii_hexdigit()) {
            let n = u32::from_str_radix(&v[i + 1..i + 7], 16).unwrap_or(0);
            let c = (((n >> 16) & 255) as f64 / 255.0, ((n >> 8) & 255) as f64 / 255.0, (n & 255) as f64 / 255.0);
            if let Some(t) = teal(c, base, target) {
                out.push_str(&format!("#{:02x}{:02x}{:02x}", (t.0 * 255.0).round() as u8, (t.1 * 255.0).round() as u8, (t.2 * 255.0).round() as u8));
                changed = true;
                i += 7;
                continue;
            }
        }
        if v[i..].starts_with("rgba(") || v[i..].starts_with("rgb(") {
            if let Some(end) = v[i..].find(')') {
                let inner = &v[i + v[i..].find('(').unwrap() + 1..i + end];
                let nums: Vec<f64> = inner.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if nums.len() >= 3 {
                    if let Some(t) = teal((nums[0] / 255.0, nums[1] / 255.0, nums[2] / 255.0), base, target) {
                        let a = nums.get(3).copied().unwrap_or(1.0);
                        out.push_str(&format!("rgba({}, {}, {}, {})", (t.0 * 255.0).round(), (t.1 * 255.0).round(), (t.2 * 255.0).round(), a));
                        changed = true;
                        i += end + 1;
                        continue;
                    }
                }
            }
        }
        let ch = v[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    changed.then_some(out)
}

/// The rules of Adwaita that use its blue, with only those colours, in teal.
fn teal_overrides(css: &str, base: &str, target: &str) -> String {
    let c = |h: &str| {
        let t = hex(h, 1.0);
        (t.0, t.1, t.2)
    };
    let (base, target) = (c(base), c(target));
    // drop comments
    let mut text = String::new();
    let mut rest = css;
    while let Some(a) = rest.find("/*") {
        text.push_str(&rest[..a]);
        rest = rest[a..].find("*/").map_or("", |e| &rest[a + e + 2..]);
    }
    text.push_str(rest);

    let mut out = String::from("/* Adwaita's blue, in MacDroid teal: drawn by theme/src/main.rs from the stylesheet built into GTK. */\n");
    let mut rest = text.as_str();
    while let Some(open) = rest.find('{') {
        let sel = rest[..open].trim();
        // the block: up to the matching brace
        let mut depth = 0;
        let mut close = open;
        for (k, ch) in rest[open..].char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        close = open + k;
                        break;
                    }
                }
                _ => {}
            }
        }
        let body = &rest[open + 1..close];
        rest = &rest[close + 1..];
        if sel.starts_with('@') || body.contains('{') {
            continue; // @keyframes and friends
        }
        let decls: Vec<String> = body
            .split(';')
            .filter_map(|d| {
                let (p, v) = d.split_once(':')?;
                let v = teal_value(v.trim(), base, target)?;
                Some(format!("{}: {};", p.trim(), v))
            })
            .collect();
        if !decls.is_empty() {
            out.push_str(&format!("{sel} {{ {} }}\n", decls.join(" ")));
        }
    }
    out
}

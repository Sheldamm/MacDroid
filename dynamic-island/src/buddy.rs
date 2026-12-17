//! Shell Bot's keepsakes: what it brought back from its trips, and a few
//! counts of your time together (shown in the dashboard's Health tab).
//!
//! Kept in ~/.local/share/macbar/shellbot.json:
//! { "since": "2026-12-17", "counts": { "pets": 3, ... }, "found": { "🐚": 2, ... } }

use super::*;

/// What it may find: (emoji, name, how common). Rarer things have a small weight.
pub const TREASURES: [(&str, &str, u32); 24] = [
    ("🔩", "a shiny bolt", 10),
    ("📎", "a paperclip", 10),
    ("🪨", "a smooth pebble", 9),
    ("🍂", "a crunchy leaf", 9),
    ("🧦", "one sock", 8),
    ("🪶", "a feather", 8),
    ("🌰", "an acorn", 8),
    ("🔋", "a tiny battery", 7),
    ("🍪", "a cookie", 7),
    ("🌸", "a flower", 7),
    ("🎈", "a balloon", 6),
    ("🧩", "a puzzle piece", 6),
    ("🔑", "a mystery key", 5),
    ("🎲", "a die", 5),
    ("🪙", "a lucky coin", 5),
    ("💾", "an old floppy disk", 4),
    ("📼", "a cassette tape", 4),
    ("🐚", "a seashell", 4),
    ("🍀", "a four-leaf clover", 3),
    ("🦆", "a rubber duck", 3),
    ("⭐", "a fallen star", 2),
    ("💎", "a little gem", 2),
    ("🛸", "a toy UFO", 1),
    ("🥚", "a golden egg", 1),
];

thread_local! {
    static DATA: RefCell<Option<serde_json::Value>> = const { RefCell::new(None) };
    static SAVED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

fn path() -> String {
    format!("{}/.local/share/macbar/shellbot.json", home())
}

fn with<R>(f: impl FnOnce(&mut serde_json::Value) -> R) -> R {
    DATA.with(|d| {
        let mut d = d.borrow_mut();
        let v = d.get_or_insert_with(|| {
            let mut v: serde_json::Value = std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(|v: &serde_json::Value| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
            if v.get("since").and_then(|s| s.as_str()).is_none() {
                let today = glib::DateTime::now_local().ok().and_then(|d| d.format("%F").ok()).map(|g| g.to_string()).unwrap_or_default();
                v["since"] = today.into();
            }
            for k in ["counts", "found"] {
                if !v[k].is_object() {
                    v[k] = serde_json::json!({});
                }
            }
            v
        });
        f(v)
    })
}

fn save() {
    let body = with(|v| v.to_string());
    let p = path();
    let _ = std::fs::create_dir_all(format!("{}/.local/share/macbar", home()));
    let tmp = format!("{p}.tmp");
    if std::fs::write(&tmp, body).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
    SAVED.with(|t| t.set(Some(Instant::now())));
}

/// Add to a count: pets, focus, trips, water, eyes, stand.
pub fn count(key: &str, n: u64) {
    with(|v| {
        let now = v["counts"][key].as_u64().unwrap_or(0);
        v["counts"][key] = (now + n).into();
    });
    save();
}

/// Add time together (every half minute): kept in memory, written every five minutes.
pub fn tick(secs: u64) {
    with(|v| {
        let now = v["counts"]["seconds"].as_u64().unwrap_or(0);
        v["counts"]["seconds"] = (now + secs).into();
    });
    let due = SAVED.with(|t| t.get().map_or(true, |t| t.elapsed() >= std::time::Duration::from_secs(300)));
    if due {
        save();
    }
}

pub fn get(key: &str) -> u64 {
    with(|v| v["counts"][key].as_u64().unwrap_or(0))
}

/// A small remembered note (like the last birthday it threw a party for).
pub fn text(key: &str) -> String {
    with(|v| v["notes"][key].as_str().unwrap_or("").to_string())
}

pub fn set_text(key: &str, val: &str) {
    with(|v| {
        if !v["notes"].is_object() {
            v["notes"] = serde_json::json!({});
        }
        v["notes"][key] = val.into();
    });
    save();
}

/// The day you met (YYYY-MM-DD).
pub fn since() -> String {
    with(|v| v["since"].as_str().unwrap_or("").to_string())
}

/// Something to bring back; `r` is a random number in 0..1.
pub fn pick(r: f64) -> (&'static str, &'static str) {
    let total: u32 = TREASURES.iter().map(|t| t.2).sum();
    let mut left = (r.clamp(0.0, 0.9999) * total as f64) as u32;
    for (e, n, w) in TREASURES {
        if left < w {
            return (e, n);
        }
        left -= w;
    }
    (TREASURES[0].0, TREASURES[0].1)
}

/// Something ordinary (found on a walk): the rare things come from focus sessions.
pub fn pick_common(r: f64) -> (&'static str, &'static str) {
    let common = || TREASURES.iter().filter(|t| t.2 >= 5);
    let total: u32 = common().map(|t| t.2).sum();
    let mut left = (r.clamp(0.0, 0.9999) * total as f64) as u32;
    for (e, n, w) in common() {
        if left < *w {
            return (e, n);
        }
        left -= w;
    }
    (TREASURES[0].0, TREASURES[0].1)
}

pub fn keep(emoji: &str) {
    with(|v| {
        let now = v["found"][emoji].as_u64().unwrap_or(0);
        v["found"][emoji] = (now + 1).into();
    });
    save();
}

/// Everything found so far, in the order of the list (rarest last), with how many.
pub fn found() -> Vec<(&'static str, &'static str, u64)> {
    with(|v| TREASURES.iter().filter_map(|(e, n, _)| v["found"][*e].as_u64().filter(|c| *c > 0).map(|c| (*e, *n, c))).collect())
}

/// "3 h 20 min" for the time spent together.
pub fn together() -> String {
    let m = get("seconds") / 60;
    if m >= 60 {
        crate::i18n::f("{h} h {m} min", &[("h", &(m / 60).to_string()), ("m", &(m % 60).to_string())])
    } else {
        crate::i18n::f("{m} min", &[("m", &m.to_string())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_cover_the_list() {
        assert_eq!(pick(0.0).0, "🔩");
        assert_eq!(pick(0.99999).0, "🥚");
        let total: u32 = TREASURES.iter().map(|t| t.2).sum();
        assert!(total > 100);
    }

    #[test]
    fn walks_find_only_common_things() {
        for i in 0..100 {
            let e = pick_common(i as f64 / 100.0).0;
            let w = TREASURES.iter().find(|t| t.0 == e).unwrap().2;
            assert!(w >= 5, "{e} is rare");
        }
        assert_eq!(pick_common(0.0).0, "🔩");
    }
}

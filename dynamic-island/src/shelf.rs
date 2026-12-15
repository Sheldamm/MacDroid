//! The Shelf: files copied anywhere or dropped on the island, newest first.
//! Stored as a JSON list of paths in ~/.cache/macbar/shelf.json (the files
//! themselves stay where they are).

use super::*;

const MAX: usize = 24;

fn store() -> String {
    format!("{}/.cache/macbar/shelf.json", home())
}

pub fn load() -> Vec<String> {
    let s = std::fs::read_to_string(store()).unwrap_or_default();
    serde_json::from_str::<Vec<String>>(&s).unwrap_or_default().into_iter().filter(|p| std::path::Path::new(p).exists()).collect()
}

fn save(v: &[String]) {
    let p = store();
    if let Some(dir) = std::path::Path::new(&p).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = format!("{p}.tmp");
    if std::fs::write(&tmp, serde_json::to_string(v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(tmp, p);
    }
}

/// Put files at the front of the shelf.
pub fn add(paths: &[String]) -> Vec<String> {
    let mut v: Vec<String> = paths.to_vec();
    v.extend(load().into_iter().filter(|p| !paths.contains(p)));
    v.truncate(MAX);
    save(&v);
    v
}

pub fn clear() {
    save(&[]);
}

pub fn uri(path: &str) -> String {
    gio::File::for_path(path).uri().to_string()
}

pub fn name(path: &str) -> String {
    std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

pub fn is_image(path: &str) -> bool {
    let l = path.to_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".svg"].iter().any(|e| l.ends_with(e))
}

/// Local paths from a list of URIs (file:// only).
pub fn paths_from_uris<S: AsRef<str>>(uris: &[S]) -> Vec<String> {
    uris.iter()
        .map(|u| u.as_ref().trim())
        .filter(|u| u.starts_with("file://"))
        .filter_map(|u| gio::File::for_uri(u).path())
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}

/// The file type's icon (images get a thumbnail from the dashboard instead).
pub fn icon_for(path: &str, size: i32) -> Option<Pixbuf> {
    let icon = gio::File::for_path(path)
        .query_info("standard::icon", gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE)
        .ok()
        .and_then(|i| i.icon())?;
    gtk::IconTheme::default()?.lookup_by_gicon(&icon, size, gtk::IconLookupFlags::FORCE_SIZE)?.load_icon().ok()
}

/// Copy files to the clipboard the way file managers do, so "Paste" in a
/// file manager copies them, and text fields get their paths.
pub fn copy_files(paths: &[String]) {
    let uris: Vec<String> = paths.iter().map(|p| uri(p)).collect();
    let text = paths.join("\n");
    let targets = [
        gtk::TargetEntry::new("x-special/gnome-copied-files", gtk::TargetFlags::empty(), 0),
        gtk::TargetEntry::new("text/uri-list", gtk::TargetFlags::empty(), 1),
        gtk::TargetEntry::new("UTF8_STRING", gtk::TargetFlags::empty(), 2),
        gtk::TargetEntry::new("text/plain", gtk::TargetFlags::empty(), 2),
    ];
    gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_with_data(&targets, move |_, sel, info| {
        match info {
            0 => {
                let body = format!("copy\n{}", uris.join("\n"));
                sel.set(&sel.target(), 8, body.as_bytes());
            }
            1 => {
                let refs: Vec<&str> = uris.iter().map(String::as_str).collect();
                sel.set_uris(&refs);
            }
            _ => {
                sel.set_text(&text);
            }
        }
    });
}

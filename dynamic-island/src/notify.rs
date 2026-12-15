//! Notifications: the island is the desktop's notification server
//! (org.freedesktop.Notifications, in place of xfce4-notifyd). A new
//! notification shows in the pill; all of them stay in the dashboard's
//! Alerts tab. Focus (Do Not Disturb) keeps the banners away, except
//! critical ones.

use super::*;

const XML: &str = r#"<node><interface name="org.freedesktop.Notifications">
 <method name="GetCapabilities"><arg type="as" direction="out"/></method>
 <method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/>
  <arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/>
  <arg type="i" direction="in"/><arg type="u" direction="out"/></method>
 <method name="CloseNotification"><arg type="u" direction="in"/></method>
 <method name="GetServerInformation"><arg type="s" direction="out"/><arg type="s" direction="out"/>
  <arg type="s" direction="out"/><arg type="s" direction="out"/></method>
 <signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
 <signal name="ActionInvoked"><arg type="u"/><arg type="s"/></signal>
</interface></node>"#;
const PATH: &str = "/org/freedesktop/Notifications";
const NAME: &str = "org.freedesktop.Notifications";
const MAX: usize = 50;

pub struct Note {
    pub id: u32,
    pub app: String,
    pub summary: String,
    pub body: String,
    pub icon: Option<Pixbuf>, // app icon or the notification's picture
    pub actions: Vec<String>, // action keys
    pub time: String,
    pub critical: bool,
}

#[derive(Default)]
pub struct Inbox {
    pub list: Vec<Note>, // newest first
    next: u32,
    pub unread: usize,
}

/// Register the server on the session bus and take the name.
pub fn serve(bus: &gio::DBusConnection) -> Option<gio::OwnerId> {
    let info = gio::DBusNodeInfo::for_xml(XML).ok()?;
    let iface = info.lookup_interface(NAME)?;
    bus.register_object(
        PATH,
        &iface,
        // runs on the main thread: the state is reached through with_app()
        |conn, _sender, _path, _iface, method, params, inv| match method {
            "GetCapabilities" => inv.return_value(Some(&(vec!["body", "actions", "icon-static", "persistence"],).to_variant())),
            "GetServerInformation" => inv.return_value(Some(&("Dynamic Island", "MacDroid", env!("CARGO_PKG_VERSION"), "1.2").to_variant())),
            "CloseNotification" => {
                let id = params.child_value(0).get::<u32>().unwrap_or(0);
                with_app(|st, win| remove(st, win, id));
                closed(&conn, id, 3);
                inv.return_value(None);
            }
            "Notify" => {
                let id = with_app(|st, win| received(st, win, &params)).unwrap_or(0);
                inv.return_value(Some(&(id,).to_variant()));
            }
            _ => inv.return_error(gio::IOErrorEnum::NotSupported, "unknown method"),
        },
        |_, _, _, _, _| ().to_variant(),
        |_, _, _, _, _, _| false,
    )
    .ok()?;
    // REPLACE: take over from another server that allows it; queue otherwise
    Some(gio::bus_own_name_on_connection(bus, NAME, gio::BusNameOwnerFlags::REPLACE, |_, _| debug("own org.freedesktop.Notifications"), |_, _| debug("waiting for org.freedesktop.Notifications")))
}

fn emit(conn: &gio::DBusConnection, signal: &str, args: Variant) {
    let _ = conn.emit_signal(None, PATH, NAME, signal, Some(&args));
}

fn closed(conn: &gio::DBusConnection, id: u32, reason: u32) {
    emit(conn, "NotificationClosed", (id, reason).to_variant());
}

/// Body text without markup (some apps send it anyway).
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'")
}

/// A raw picture sent in the hints: (width, height, rowstride, alpha, bits, channels, data).
fn image_data(hints: &VariantDict) -> Option<Pixbuf> {
    let v = ["image-data", "image_data", "icon_data"].iter().find_map(|k| hints.lookup_value(k, None))?;
    if v.n_children() < 7 {
        return None;
    }
    let (w, h, stride) = (v.child_value(0).get::<i32>()?, v.child_value(1).get::<i32>()?, v.child_value(2).get::<i32>()?);
    let alpha = v.child_value(3).get::<bool>()?;
    let bytes = glib::Bytes::from(v.child_value(6).fixed_array::<u8>().ok()?);
    if w <= 0 || h <= 0 || (bytes.len() as i64) < stride as i64 * (h as i64 - 1) + w as i64 * if alpha { 4 } else { 3 } {
        return None;
    }
    Pixbuf::from_bytes(&bytes, gtk::gdk_pixbuf::Colorspace::Rgb, alpha, 8, w, h, stride).scale_simple(64, 64, InterpType::Bilinear)
}

fn received(st: &S, win: &gtk::Window, p: &Variant) -> u32 {
    let text = |i: usize| p.child_value(i).str().unwrap_or("").to_string();
    let (app, icon_arg, summary, body) = (text(0), text(2), text(3), plain(&text(4)));
    let replaces = p.child_value(1).get::<u32>().unwrap_or(0);
    let raw_actions = p.child_value(5).get::<Vec<String>>().unwrap_or_default();
    let actions: Vec<String> = raw_actions.chunks(2).map(|c| c[0].clone()).collect();
    let hints = VariantDict::new(Some(&p.child_value(6)));
    let timeout = p.child_value(7).get::<i32>().unwrap_or(-1);
    let critical = hints.lookup_value("urgency", None).and_then(|v| v.get::<u8>()).unwrap_or(1) >= 2;
    let path_hint = ["image-path", "image_path"].iter().find_map(|k| hints.lookup_value(k, None)).and_then(|v| v.str().map(String::from));
    // a file to show: decoded in a thread (it can be a big picture)
    let file = [path_hint.clone().unwrap_or_default(), icon_arg.clone()]
        .into_iter()
        .map(|f| if f.starts_with("file://") { gio::File::for_uri(&f).path().map(|p| p.to_string_lossy().to_string()).unwrap_or_default() } else { f })
        .find(|f| f.starts_with('/'));
    let named = [path_hint.unwrap_or_default(), icon_arg.clone(), app.to_lowercase()].into_iter().find(|n| !n.is_empty() && !n.starts_with('/') && !n.starts_with("file:"));
    let icon = image_data(&hints).or_else(|| named.as_deref().and_then(|n| app_icon(n, 64)));

    let (id, show, same_shot) = {
        let mut s = st.borrow_mut();
        let id = if replaces > 0 {
            replaces
        } else {
            s.inbox.next = s.inbox.next.wrapping_add(1).max(1);
            s.inbox.next
        };
        s.inbox.list.retain(|n| n.id != id);
        let time = glib::DateTime::now_local().ok().and_then(|d| d.format("%H.%M").ok()).map(|g| g.to_string()).unwrap_or_default();
        s.inbox.list.insert(0, Note { id, app: app.clone(), summary: summary.clone(), body: body.clone(), icon: icon.clone(), actions, time, critical });
        s.inbox.list.truncate(MAX);
        if !(s.dash.open && s.dash.tab == dashboard::TAB_ALERTS) {
            s.inbox.unread += 1;
        }
        // our screenshot script also sends a notification: the island already showed it
        let same_shot = s.event.as_ref().map_or(false, |e| e.kind == Mode::Shot && file.as_deref() == Some(e.path.as_str()));
        // a focus session keeps banners back; they wait in Alerts
        let focus = s.clock.focus && s.clock.running();
        if focus && !critical {
            s.focus_held += 1;
        }
        (id, s.cfg.on("notifications") && (critical || (!s.dash.dnd && !focus)), same_shot)
    };
    if let Some(f) = file.clone() {
        std::thread::spawn(move || {
            let img = RawImage::load(&f, 64, 64);
            on_main(move |st, win| {
                let Some(pb) = img.map(|i| i.pixbuf()) else { return };
                let mut s = st.borrow_mut();
                if let Some(n) = s.inbox.list.iter_mut().find(|n| n.id == id) {
                    n.icon = Some(pb.clone());
                }
                if let Some(e) = s.event.as_mut().filter(|e| e.note == id) {
                    e.thumb = Some(pb);
                }
                drop(s);
                redraw(win);
            });
        });
    }
    if show && !same_shot {
        let mut e = Event::banner("preferences-system-notifications-symbolic", &summary, &body);
        e.kind = Mode::Notify;
        e.note = id;
        e.thumb = icon;
        e.sub2 = app;
        let secs = match timeout {
            t if t > 0 => (t as f64 / 1000.0).clamp(2.0, 10.0),
            0 => 8.0,
            _ => 5.0,
        };
        show_event(st, win, e, if critical { secs.max(10.0) } else { secs });
    } else {
        redraw(win);
    }
    // the banner has gone: tell the app (it stays in Alerts)
    glib::timeout_add_local_once(Duration::from_secs(12), move || {
        if let Some(bus) = with_app(|st, _| st.borrow().bus.clone()).flatten() {
            if with_app(|st, _| st.borrow().inbox.list.iter().any(|n| n.id == id)).unwrap_or(false) {
                closed(&bus, id, 1);
            }
        }
    });
    id
}

fn remove(st: &S, win: &gtk::Window, id: u32) {
    let mut s = st.borrow_mut();
    s.inbox.list.retain(|n| n.id != id);
    let gone = s.event.as_ref().map_or(false, |e| e.note == id);
    if gone {
        s.event = None;
    }
    drop(s);
    if gone {
        set_target(st, win);
    } else {
        redraw(win);
    }
}

/// Clicked (banner or Alerts row): run the app's default action if it has
/// one, else open the Alerts tab.
pub fn activate(st: &S, win: &gtk::Window, id: u32) -> bool {
    let (bus, has_default) = {
        let s = st.borrow();
        (s.bus.clone(), s.inbox.list.iter().find(|n| n.id == id).map_or(false, |n| n.actions.iter().any(|a| a == "default")))
    };
    if !has_default {
        return false;
    }
    if let Some(bus) = bus {
        emit(&bus, "ActionInvoked", (id, "default").to_variant());
        closed(&bus, id, 2);
    }
    remove(st, win, id);
    true
}

pub fn clear(st: &S, win: &gtk::Window) {
    let (bus, ids) = {
        let mut s = st.borrow_mut();
        let ids: Vec<u32> = s.inbox.list.drain(..).map(|n| n.id).collect();
        s.inbox.unread = 0;
        (s.bus.clone(), ids)
    };
    if let Some(bus) = bus {
        for id in ids {
            closed(&bus, id, 2);
        }
    }
    redraw(win);
}

/// Focus (Do Not Disturb) lives in xfconf; follow it when it changes anywhere.
pub fn watch_focus(bus: &gio::DBusConnection) {
    std::thread::spawn(|| {
        let on = Command::new("xfconf-query").args(["-c", "xfce4-notifyd", "-p", "/do-not-disturb"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "true").unwrap_or(false);
        on_main(move |st, _| st.borrow_mut().dash.dnd = on);
    });
    #[allow(deprecated)]
    bus.signal_subscribe(None, Some("org.xfce.Xfconf"), Some("PropertyChanged"), Some("/org/xfce/Xfconf"), None, gio::DBusSignalFlags::NONE, |_, _, _, _, _, p| {
        if p.n_children() >= 3 && p.child_value(0).str() == Some("xfce4-notifyd") && p.child_value(1).str() == Some("/do-not-disturb") {
            let on = p.child_value(2).as_variant().and_then(|v| v.get::<bool>()).unwrap_or(false);
            with_app(|st, win| {
                st.borrow_mut().dash.dnd = on;
                redraw(win);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn markup_is_removed() {
        assert_eq!(super::plain("<b>Hi</b> &amp; bye"), "Hi & bye");
    }
}

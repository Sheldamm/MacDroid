//! Is a window under the island? Then the island becomes a notch.
//!
//! A maximized window, or one tiled to the left or right half, reaches up to
//! the menu bar, and the floating island would cover its tabs or title. Then
//! the island moves up into the menu bar and hangs from the top edge like a
//! notch; when no window is there any more it floats again.
//!
//! No polling: the island listens to the X server through GDK's own
//! connection (an event filter). It hears when the window list or the
//! workspace changes (root properties) and when a window moves, resizes,
//! shows or hides (structure events); a short quiet time later it looks at
//! the windows once. It does not listen to window properties: those bring
//! every title change.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::os::raw::{c_char, c_int, c_long, c_uchar, c_ulong, c_void};
use std::time::Duration;

use gtk::glib;
use gtk::glib::translate::ToGlibPtr;

type Display = c_void;
type Window = c_ulong;
type Atom = c_ulong;

#[repr(C)]
struct XWindowAttributes {
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    border_width: c_int,
    depth: c_int,
    visual: *mut c_void,
    root: Window,
    class: c_int,
    bit_gravity: c_int,
    win_gravity: c_int,
    backing_store: c_int,
    backing_planes: c_ulong,
    backing_pixel: c_ulong,
    save_under: c_int,
    colormap: c_ulong,
    map_installed: c_int,
    map_state: c_int,
    all_event_masks: c_long,
    your_event_mask: c_long,
    do_not_propagate_mask: c_long,
    override_redirect: c_int,
    screen: *mut c_void,
}

#[link(name = "X11")]
extern "C" {
    fn XInternAtom(d: *mut Display, name: *const c_char, only_if_exists: c_int) -> Atom;
    #[allow(clippy::too_many_arguments)]
    fn XGetWindowProperty(
        d: *mut Display,
        w: Window,
        prop: Atom,
        offset: c_long,
        length: c_long,
        delete: c_int,
        req_type: Atom,
        actual_type: *mut Atom,
        actual_format: *mut c_int,
        nitems: *mut c_ulong,
        bytes_after: *mut c_ulong,
        data: *mut *mut c_uchar,
    ) -> c_int;
    fn XFree(data: *mut c_void) -> c_int;
    fn XSelectInput(d: *mut Display, w: Window, mask: c_long) -> c_int;
    fn XGetWindowAttributes(d: *mut Display, w: Window, a: *mut XWindowAttributes) -> c_int;
    fn XTranslateCoordinates(d: *mut Display, src: Window, dst: Window, x: c_int, y: c_int, dx: *mut c_int, dy: *mut c_int, child: *mut Window) -> c_int;
}

// these come with GTK (libgdk-3)
extern "C" {
    fn gdk_x11_display_get_xdisplay(d: *mut gtk::gdk::ffi::GdkDisplay) -> *mut Display;
    fn gdk_x11_get_default_root_xwindow() -> Window;
    fn gdk_x11_display_error_trap_push(d: *mut gtk::gdk::ffi::GdkDisplay);
    fn gdk_x11_display_error_trap_pop_ignored(d: *mut gtk::gdk::ffi::GdkDisplay);
}

const PROPERTY_CHANGE: c_long = 1 << 22;
const STRUCTURE_NOTIFY: c_long = 1 << 17;
const DESTROY_NOTIFY: c_int = 17;
const UNMAP_NOTIFY: c_int = 18;
const MAP_NOTIFY: c_int = 19;
const CONFIGURE_NOTIFY: c_int = 22;
const PROPERTY_NOTIFY: c_int = 28;
const XA_ATOM: Atom = 4;
const XA_CARDINAL: Atom = 6;
const XA_WINDOW: Atom = 33;

struct Atoms {
    stacking: Atom,
    desktop: Atom,
    current: Atom,
    state: Atom,
    hidden: Atom,
    wtype: Atom,
    normal: Atom,
    dialog: Atom,
    frame: Atom,
    workarea: Atom,
    pid: Atom,
    gtk_frame: Atom,
}

struct Watch {
    gdk: *mut gtk::gdk::ffi::GdkDisplay,
    x: *mut Display,
    root: Window,
    atoms: Atoms,
    clients: HashSet<Window>,
    /// The app windows we listen to (GDK also sends us events of our own
    /// windows: the walking robot moves all the time).
    watched: HashSet<Window>,
    /// The area the floating island takes, on the screen: (left, right, bottom).
    zone: (f64, f64, f64),
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
    static PENDING: Cell<bool> = const { Cell::new(false) };
    static ON_CHANGE: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
    /// (a window under the island, the top window fills the screen), as last seen
    static COVERED: Cell<Option<(bool, bool)>> = const { Cell::new(None) };
    /// The tops of windows that show, where the walking robot may stand
    static LEDGES: RefCell<Vec<Ledge>> = const { RefCell::new(Vec::new()) };
}

/// The visible part of a window's top edge (its title bar), in screen points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ledge {
    pub win: u64,
    pub y: f64,
    pub x0: f64,
    pub x1: f64,
}

/// Room the robot needs over a ledge, and the narrowest ledge it stands on.
const ROOM: f64 = 64.0;
const NARROW: f64 = 70.0;

/// The parts of each window's top edge that nothing covers, bottom window first.
/// `rects` are (window, left, top, right, bottom), bottom to top; `bar` is the
/// menu bar's bottom (a window right under it has no room over it).
pub fn ledges_of(rects: &[(u64, f64, f64, f64, f64)], bar: f64, width: f64) -> Vec<Ledge> {
    let mut out = Vec::new();
    for (i, &(w, x0, y0, x1, _)) in rects.iter().enumerate() {
        if y0 < bar + ROOM {
            continue; // maximized, or too high up
        }
        let mut segs = vec![(x0.max(0.0) + 14.0, x1.min(width) - 14.0)];
        // windows above it hide parts of its top (and the room over it)
        for &(_, a0, b0, a1, b1) in &rects[i + 1..] {
            if b0 < y0 + 6.0 && b1 > y0 - ROOM + 10.0 {
                let (c0, c1) = (a0 - 24.0, a1 + 24.0);
                segs = segs
                    .into_iter()
                    .flat_map(|(s0, s1)| {
                        let mut v = Vec::new();
                        if c0 > s0 {
                            v.push((s0, c0.min(s1)));
                        }
                        if c1 < s1 {
                            v.push((c1.max(s0), s1));
                        }
                        v
                    })
                    .collect();
            }
        }
        out.extend(segs.into_iter().filter(|(s0, s1)| s1 - s0 >= NARROW).map(|(s0, s1)| Ledge { win: w, y: y0, x0: s0, x1: s1 }));
    }
    out
}

/// Where the walking robot may stand now.
pub fn ledges() -> Vec<Ledge> {
    LEDGES.with(|l| l.borrow().clone())
}

impl Watch {
    fn atom(x: *mut Display, name: &str) -> Atom {
        let c = std::ffi::CString::new(name).unwrap();
        unsafe { XInternAtom(x, c.as_ptr(), 0) }
    }

    /// A property as a list of 32-bit values (longs in Xlib), or nothing.
    fn longs(&self, w: Window, prop: Atom, ty: Atom) -> Option<Vec<c_ulong>> {
        let (mut at, mut af, mut n, mut after) = (0, 0, 0, 0);
        let mut data: *mut c_uchar = std::ptr::null_mut();
        let ok = unsafe { XGetWindowProperty(self.x, w, prop, 0, 1024, 0, ty, &mut at, &mut af, &mut n, &mut after, &mut data) };
        if ok != 0 || data.is_null() {
            return None;
        }
        let v = if af == 32 && at == ty { unsafe { std::slice::from_raw_parts(data as *const c_ulong, n as usize).to_vec() } } else { Vec::new() };
        unsafe { XFree(data as *mut c_void) };
        (af == 32 && at == ty).then_some(v)
    }

    /// Add our wishes to a window's event mask (GDK's own wishes stay).
    fn listen(&self, w: Window, mask: c_long) {
        let mut a: XWindowAttributes = unsafe { std::mem::zeroed() };
        if unsafe { XGetWindowAttributes(self.x, w, &mut a) } != 0 {
            unsafe { XSelectInput(self.x, w, a.your_event_mask | mask) };
        }
    }

    /// An ordinary window (or dialog) of another program.
    fn app_window(&self, w: Window) -> bool {
        if let Some(types) = self.longs(w, self.atoms.wtype, XA_ATOM) {
            if !types.is_empty() && !types.iter().any(|t| *t == self.atoms.normal || *t == self.atoms.dialog) {
                return false;
            }
        }
        let mine = std::process::id() as c_ulong;
        self.longs(w, self.atoms.pid, XA_CARDINAL).and_then(|v| v.first().copied()) != Some(mine)
    }

    /// What the windows on this workspace do: (one reaches under the island,
    /// the top one fills the whole screen).
    fn look_at_windows(&mut self) -> ((bool, bool), Vec<Ledge>) {
        let list = self.longs(self.root, self.atoms.stacking, XA_WINDOW).unwrap_or_default();
        let now: HashSet<Window> = list.iter().copied().collect();
        for w in now.difference(&self.clients).copied().collect::<Vec<_>>() {
            // only app windows: not docks, panels or the desktop, and not our own
            // (the walking robot moves all the time)
            if !self.app_window(w) {
                continue;
            }
            self.watched.insert(w);
            // moves, resizes (maximize, tiling, full screen), minimize and
            // workspace switches all come as structure events (configure, map,
            // unmap); property events would also bring every title change (a
            // terminal's spinner changes its title several times a second)
            self.listen(w, STRUCTURE_NOTIFY);
        }
        self.watched.retain(|w| now.contains(w));
        self.clients = now;
        let current = self.longs(self.root, self.atoms.current, XA_CARDINAL).and_then(|v| v.first().copied()).unwrap_or(0);
        // the menu bar's bottom: windows are kept below it
        // (X counts device pixels; GTK, and the island's zone, count points)
        let k = scale();
        let bar = self.longs(self.root, self.atoms.workarea, XA_CARDINAL).and_then(|v| v.get(1).copied()).unwrap_or(0) as f64 / k;
        let mut ra: XWindowAttributes = unsafe { std::mem::zeroed() };
        unsafe { XGetWindowAttributes(self.x, self.root, &mut ra) };
        let (sw, sh) = (ra.width as f64 / k, ra.height as f64 / k);
        let mut rects = Vec::new();
        let (left, right, bottom) = self.zone;
        let mut under = false;
        let mut full = false;
        // bottom to top: the last one seen is the top window
        for &w in &list {
            let Some((x0, y0, x1, y1)) = self.shown_rect(w, current).map(|r| (r.0 / k, r.1 / k, r.2 / k, r.3 / k)) else { continue };
            rects.push((w as u64, x0, y0, x1, y1));
            // its top is under the island, and it spans the island's place
            under |= y0 < bottom.max(bar + 1.0) && x0 < right && x1 > left;
            full = x0 <= 0.5 && y0 <= 0.5 && x1 >= sw - 0.5 && y1 >= sh - 0.5;
        }
        ((under, full), ledges_of(&rects, bar, sw))
    }

    /// Where an app window on this workspace shows on the screen (left, top,
    /// right, bottom), with the window manager's frame and without the
    /// shadow a GTK app draws itself; None when it does not show.
    fn shown_rect(&self, w: Window, current: c_ulong) -> Option<(f64, f64, f64, f64)> {
        if !self.app_window(w) {
            return None;
        }
        if self.longs(w, self.atoms.state, XA_ATOM).map_or(false, |s| s.contains(&self.atoms.hidden)) {
            return None; // minimized
        }
        if let Some(d) = self.longs(w, self.atoms.desktop, XA_CARDINAL).and_then(|v| v.first().copied()) {
            if d != current && d != 0xFFFF_FFFF {
                return None; // on another workspace
            }
        }
        let mut a: XWindowAttributes = unsafe { std::mem::zeroed() };
        if unsafe { XGetWindowAttributes(self.x, w, &mut a) } == 0 || a.map_state != 2 {
            return None; // gone, or not on screen
        }
        let (mut x, mut y, mut child) = (0, 0, 0);
        if unsafe { XTranslateCoordinates(self.x, w, self.root, 0, 0, &mut x, &mut y, &mut child) } == 0 {
            return None;
        }
        let side = |v: &[c_ulong], i: usize| v.get(i).copied().unwrap_or(0) as f64;
        // the window manager's frame (title bar, borders) is outside the window
        let f = self.longs(w, self.atoms.frame, XA_CARDINAL).unwrap_or_default();
        // a GTK app's own shadow is inside it, and invisible
        let g = self.longs(w, self.atoms.gtk_frame, XA_CARDINAL).unwrap_or_default();
        let (x, y, ww, wh) = (x as f64, y as f64, a.width as f64, a.height as f64);
        Some((
            x + side(&g, 0) - side(&f, 0),
            y + side(&g, 2) - side(&f, 2),
            x + ww - side(&g, 1) + side(&f, 1),
            y + wh - side(&g, 3) + side(&f, 3),
        ))
    }
}

/// Device pixels per point.
fn scale() -> f64 {
    use gtk::gdk::prelude::MonitorExt;
    gtk::gdk::Display::default().and_then(|d| d.monitor(0)).map_or(1, |m| m.scale_factor()).max(1) as f64
}

/// Start watching. `zone` is where the floating island sits on the screen
/// (left, right, bottom); `on_change` hears when covered() or fullscreen()
/// change.
pub fn setup(zone: (f64, f64, f64), on_change: impl Fn() + 'static) {
    let Some(display) = gtk::gdk::Display::default() else { return };
    let gdk: *mut gtk::gdk::ffi::GdkDisplay = display.to_glib_none().0;
    let x = unsafe { gdk_x11_display_get_xdisplay(gdk) };
    if x.is_null() {
        return; // not X11
    }
    let root = unsafe { gdk_x11_get_default_root_xwindow() };
    let atoms = Atoms {
        stacking: Watch::atom(x, "_NET_CLIENT_LIST_STACKING"),
        desktop: Watch::atom(x, "_NET_WM_DESKTOP"),
        current: Watch::atom(x, "_NET_CURRENT_DESKTOP"),
        state: Watch::atom(x, "_NET_WM_STATE"),
        hidden: Watch::atom(x, "_NET_WM_STATE_HIDDEN"),
        wtype: Watch::atom(x, "_NET_WM_WINDOW_TYPE"),
        normal: Watch::atom(x, "_NET_WM_WINDOW_TYPE_NORMAL"),
        dialog: Watch::atom(x, "_NET_WM_WINDOW_TYPE_DIALOG"),
        frame: Watch::atom(x, "_NET_FRAME_EXTENTS"),
        workarea: Watch::atom(x, "_NET_WORKAREA"),
        pid: Watch::atom(x, "_NET_WM_PID"),
        gtk_frame: Watch::atom(x, "_GTK_FRAME_EXTENTS"),
    };
    let w = Watch { gdk, x, root, atoms, clients: HashSet::new(), watched: HashSet::new(), zone };
    w.listen(root, PROPERTY_CHANGE);
    WATCH.with(|c| *c.borrow_mut() = Some(w));
    ON_CHANGE.with(|c| *c.borrow_mut() = Some(Box::new(on_change)));
    unsafe { gtk::gdk::ffi::gdk_window_add_filter(std::ptr::null_mut(), Some(filter), std::ptr::null_mut()) };
    look();
}

/// The island moved (the screen changed size): look again with its new place.
pub fn set_zone(zone: (f64, f64, f64)) {
    WATCH.with(|c| {
        if let Some(w) = c.borrow_mut().as_mut() {
            w.zone = zone;
        }
    });
    soon();
}

/// Is a window under the island now (as last seen)?
pub fn covered() -> bool {
    COVERED.with(|c| c.get()).map_or(false, |v| v.0)
}

/// Does the top window fill the whole screen (a video, a game, F11)?
pub fn fullscreen() -> bool {
    COVERED.with(|c| c.get()).map_or(false, |v| v.1)
}

unsafe extern "C" fn filter(xev: *mut gtk::gdk::ffi::GdkXEvent, _ev: *mut gtk::gdk::ffi::GdkEvent, _data: glib::ffi::gpointer) -> gtk::gdk::ffi::GdkFilterReturn {
    // every X event has its type first and the window it was sent to at the
    // same place (after serial, send_event and display)
    let ty = *(xev as *const c_int);
    crate::count(6);
    if ty == PROPERTY_NOTIFY {
        crate::count(7);
    } else if matches!(ty, CONFIGURE_NOTIFY | MAP_NOTIFY | UNMAP_NOTIFY | DESTROY_NOTIFY) {
        crate::count(8);
    }
    if matches!(ty, PROPERTY_NOTIFY | CONFIGURE_NOTIFY | MAP_NOTIFY | UNMAP_NOTIFY | DESTROY_NOTIFY) {
        let base = xev as *const u8;
        let win = *(base.add(32) as *const Window);
        let interesting = WATCH.with(|c| {
            let c = c.borrow();
            let Some(w) = c.as_ref() else { return false };
            if ty == PROPERTY_NOTIFY {
                let atom = *(base.add(40) as *const Atom);
                let a = &w.atoms;
                win == w.root && (atom == a.stacking || atom == a.current || atom == a.workarea)
            } else {
                w.watched.contains(&win)
            }
        });
        if interesting {
            soon();
        }
    }
    gtk::gdk::ffi::GDK_FILTER_CONTINUE
}

/// Look once things are quiet (a dragged window sends many moves).
fn soon() {
    if PENDING.with(|p| p.replace(true)) {
        return;
    }
    glib::timeout_add_local_once(Duration::from_millis(150), || {
        PENDING.with(|p| p.set(false));
        look();
    });
}

fn look() {
    crate::count(9);
    let now = WATCH.with(|c| {
        let mut c = c.borrow_mut();
        let w = c.as_mut()?;
        unsafe { gdk_x11_display_error_trap_push(w.gdk) };
        // a window may close while we look at it: its errors are ignored
        let v = w.look_at_windows();
        unsafe { gdk_x11_display_error_trap_pop_ignored(w.gdk) };
        Some(v)
    });
    let Some((now, ledges)) = now else { return };
    let moved = LEDGES.with(|l| std::mem::replace(&mut *l.borrow_mut(), ledges.clone()) != ledges);
    if COVERED.with(|c| c.replace(Some(now))) != Some(now) || moved {
        ON_CHANGE.with(|c| {
            if let Some(f) = c.borrow().as_ref() {
                f();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_on_top_cuts_the_ledge() {
        // a wide window at y 300, a smaller one over its middle
        let l = ledges_of(&[(1, 100.0, 300.0, 900.0, 700.0), (2, 400.0, 250.0, 600.0, 650.0)], 30.0, 1200.0);
        assert_eq!(l.len(), 3, "{l:?}"); // left part, right part, and the top window's own
        assert_eq!((l[0].x0, l[0].x1), (114.0, 376.0));
        assert_eq!((l[1].x0, l[1].x1), (624.0, 886.0));
        assert_eq!(l[2].win, 2);
    }

    #[test]
    fn no_ledge_under_the_menu_bar_or_far_below_a_window() {
        // maximized: no room over it
        assert!(ledges_of(&[(1, 0.0, 30.0, 1200.0, 800.0)], 30.0, 1200.0).is_empty());
        // a window far below the other one's top does not cut it
        let l = ledges_of(&[(1, 100.0, 200.0, 900.0, 700.0), (2, 300.0, 400.0, 600.0, 650.0)], 30.0, 1200.0);
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].x0, l[0].x1), (114.0, 886.0));
    }
}

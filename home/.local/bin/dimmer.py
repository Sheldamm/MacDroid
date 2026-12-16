#!/usr/bin/env python3
# Peredup layar buatan + Night Shift untuk desktop di Tiny Computer.
# Lapisan transparan di atas seluruh layar, tembus klik (tidak menghalangi mouse).
# Pengaturan dibaca dari ~/.config/macbar/display.conf:
#   brightness=40..100   nightshift=0|1|auto   appearance=light|dark|auto
# "auto" = malam 18.00-06.00 (dicek tiap menit).
# Berubah otomatis saat file itu diubah (lihat ~/.local/bin/brightness-menu).
import os, subprocess, time, gi
gi.require_version('Gtk', '3.0'); gi.require_version('Gdk', '3.0')
from gi.repository import Gtk, Gdk, Gio, GLib
import cairo

CONF = os.path.expanduser('~/.config/macbar/display.conf')


def is_night():
    h = time.localtime().tm_hour
    return h >= 18 or h < 6


def read_conf():
    c = {'brightness': '100', 'nightshift': '0', 'appearance': 'light'}
    try:
        for line in open(CONF):
            k, _, v = line.strip().partition('=')
            if k in c: c[k] = v.strip()
    except OSError:
        pass
    try: b = max(40, min(100, int(c['brightness'])))
    except ValueError: b = 100
    ns = c['nightshift']; n = 1 if ns == '1' or (ns == 'auto' and is_night()) else 0
    ap = c['appearance']; dark = ap == 'dark' or (ap == 'auto' and is_night())
    return b, n, dark


def apply_appearance(dark):
    q = lambda ch, prop: subprocess.run(['xfconf-query', '-c', ch, '-p', prop],
                                        capture_output=True, text=True).stdout.strip()
    cur = q('xsettings', '/Net/ThemeName')
    # MacDroid's own theme or WhiteSur, whichever is in use
    family = 'MacDroid' if cur.startswith('MacDroid') else 'WhiteSur'
    T = family + ('-Dark' if dark else '-Light')
    I = 'WhiteSur' if dark else 'WhiteSur-light'
    if cur == T: return
    # keep the 2x window frame on HiDPI screens
    W = T + ('-xhdpi' if q('xfwm4', '/general/theme').endswith('-xhdpi') else '')
    for ch, prop, val in [('xsettings', '/Net/ThemeName', T), ('xfwm4', '/general/theme', W),
                          ('xsettings', '/Net/IconThemeName', I)]:
        subprocess.run(['xfconf-query', '-c', ch, '-p', prop, '-s', val])
    subprocess.run(['gsettings', 'set', 'net.launchpad.plank.dock.settings:/net/launchpad/plank/docks/dock1/',
                    'theme', T])


class Dimmer(Gtk.Window):
    def __init__(self):
        super().__init__(type=Gtk.WindowType.POPUP)
        scr = self.get_screen(); vis = scr.get_rgba_visual()
        if vis: self.set_visual(vis)
        self.set_app_paintable(True); self.set_keep_above(True)
        self.set_accept_focus(False); self.set_skip_taskbar_hint(True)
        self.connect('draw', self.on_draw); self.connect('realize', self.on_realize)
        self.resize_full()
        scr.connect('size-changed', lambda *_: self.resize_full())
        self.mon = Gio.File.new_for_path(CONF).monitor_file(Gio.FileMonitorFlags.NONE, None)
        self.mon.connect('changed', lambda *_: GLib.timeout_add(80, self.apply))
        self.apply()
        GLib.timeout_add(1500, self.keep_top)
        GLib.timeout_add_seconds(60, lambda: (self.apply(), True)[1])  # jadwal otomatis

    def keep_top(self):
        w = self.get_window()
        if w and self.get_visible(): w.raise_()
        return True

    def resize_full(self):
        s = self.get_screen(); self.move(0, 0); self.resize(s.get_width(), s.get_height())

    def on_realize(self, *_):
        # tembus klik: area input kosong
        self.get_window().input_shape_combine_region(cairo.Region(), 0, 0)

    def apply(self):
        self.b, self.n, dark = read_conf()
        apply_appearance(dark)
        if self.b >= 100 and not self.n: self.hide()
        else:
            self.show_all(); self.get_window().input_shape_combine_region(cairo.Region(), 0, 0)
            self.queue_draw()
        return False

    def on_draw(self, _w, cr):
        cr.set_operator(cairo.OPERATOR_SOURCE); cr.set_source_rgba(0, 0, 0, 0); cr.paint()
        cr.set_operator(cairo.OPERATOR_OVER)
        if self.n:  # Night Shift: lapisan jingga hangat
            cr.set_source_rgba(1.0, 0.55, 0.12, 0.16); cr.paint()
        if self.b < 100:  # redup: lapisan hitam
            cr.set_source_rgba(0, 0, 0, (100 - self.b) / 100 * 0.85); cr.paint()
        return True


if __name__ == '__main__':
    os.makedirs(os.path.dirname(CONF), exist_ok=True)
    Dimmer(); Gtk.main()

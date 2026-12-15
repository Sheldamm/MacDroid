#!/usr/bin/env python3
"""Settings for the Dynamic Island (writes ~/.config/macbar/island.json; the
island reloads it live)."""
import copy, fcntl, json, os, signal, subprocess, sys
import gi
gi.require_version('Gtk', '3.0')
from gi.repository import Gtk, GLib

HOME = os.path.expanduser('~')
RUN = os.environ.get('XDG_RUNTIME_DIR') or '/tmp'
CONF = os.path.join(HOME, '.config', 'macbar', 'island.json')
ISLAND = os.path.join(HOME, '.local', 'bin', 'dynamic-island')
AUTOSTART = os.path.join(HOME, '.config', 'autostart', 'dynamic-island.desktop')
DEFAULTS = {'hide_when_idle': False, 'show_clock': False, 'expand_on_hover': True,
            'events': {'media': True, 'copy': True, 'screenshot': True, 'wifi': True, 'display': True, 'volume': True, 'notifications': True, 'timer': True}}


def load():
    c = copy.deepcopy(DEFAULTS)
    try:
        d = json.load(open(CONF)); c.update({k: v for k, v in d.items() if k != 'events'}); c['events'].update(d.get('events', {}))
    except (OSError, ValueError, AttributeError):
        pass
    return c


def save(c):
    os.makedirs(os.path.dirname(CONF), exist_ok=True)
    tmp = CONF + '.tmp'; json.dump(c, open(tmp, 'w'), indent=2); os.replace(tmp, CONF)


def running_pid():
    try:
        lock = open(os.path.join(RUN, 'dynamic-island.lock'), 'a')
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB); fcntl.flock(lock, fcntl.LOCK_UN)
        return None                       # lock is free -> not running
    except OSError:
        try: return int(open(os.path.join(RUN, 'dynamic-island.pid')).read())
        except (OSError, ValueError): return -1


def start():
    subprocess.Popen([ISLAND], start_new_session=True,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def stop():
    pid = running_pid()
    if pid and pid > 0:
        try: os.kill(pid, signal.SIGTERM)
        except OSError: pass


def autostart_on():
    try: return 'Hidden=true' not in open(AUTOSTART).read()
    except OSError: return False


def set_autostart(on):
    os.makedirs(os.path.dirname(AUTOSTART), exist_ok=True)
    with open(AUTOSTART, 'w') as f:
        f.write('[Desktop Entry]\nType=Application\nName=Dynamic Island\n'
                f'Exec={ISLAND}\nNoDisplay=true\n' + ('' if on else 'Hidden=true\n'))


class Settings(Gtk.Window):
    def __init__(self):
        super().__init__(title='Dynamic Island')
        self.set_default_size(460, 600); self.set_position(Gtk.WindowPosition.CENTER)
        self.set_icon_from_file(os.path.join(HOME, '.local/share/icons/macbar/dynamic-island.svg'))
        hb = Gtk.HeaderBar(title='Dynamic Island', show_close_button=True); self.set_titlebar(hb)
        self.c = load()

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6, margin=20)
        sc = Gtk.ScrolledWindow(); sc.add(box); self.add(sc)

        self.section(box, 'Island')
        self.run_sw = self.row(box, 'Show the island', 'Turn the Dynamic Island on or off now',
                               running_pid() is not None, self.on_run)
        self.row(box, 'Open at login', 'Start automatically when the desktop starts', autostart_on(),
                 lambda on: set_autostart(on))

        self.section(box, 'Appearance')
        self.row(box, 'Show the time when idle', 'The small pill shows the clock, like dynisland',
                 self.c['show_clock'], lambda on: self.set('show_clock', on))
        self.row(box, 'Hide when idle', 'Only appear when something happens', self.c['hide_when_idle'],
                 lambda on: self.set('hide_when_idle', on))
        self.row(box, 'Expand media on hover', 'Otherwise click the pill to expand', self.c['expand_on_hover'],
                 lambda on: self.set('expand_on_hover', on))

        self.section(box, 'Activities')
        for key, title, sub in (('media', 'Now Playing', 'Music and videos from Firefox, Brave and other players'),
                                ('copy', 'Copied text', 'Show what you copied'),
                                ('screenshot', 'Screenshots', 'Thumbnail after Ctrl+Shift+3 / 4'),
                                ('wifi', 'Wi-Fi', 'Internet connected or lost'),
                                ('display', 'Display', 'Dark Mode, Night Shift and brightness changes'),
                                ('volume', 'Volume', 'Volume changes (if the sound device allows it)'),
                                ('notifications', 'Notifications', 'Messages from apps, in place of the corner pop-ups'),
                                ('timer', 'Timer', 'Timer and stopwatch in the pill (Ctrl+Alt+I opens the dashboard)')):
            self.row(box, title, sub, self.c['events'].get(key, True), lambda on, k=key: self.set_event(k, on))

        btn = Gtk.Button(label='Restart Island'); btn.set_halign(Gtk.Align.END); btn.set_margin_top(14)
        btn.connect('clicked', lambda *_: self.restart()); box.pack_start(btn, False, False, 0)
        self.connect('destroy', Gtk.main_quit)
        self.show_all()

    def section(self, box, title):
        l = Gtk.Label(xalign=0); l.set_markup(f'<b>{title}</b>'); l.set_margin_top(10); box.pack_start(l, False, False, 0)

    def row(self, box, title, sub, active, cb):
        frame = Gtk.Frame(); r = Gtk.Box(spacing=12, margin=12); frame.add(r)
        t = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        a = Gtk.Label(label=title, xalign=0); b = Gtk.Label(xalign=0); b.set_markup(f'<small>{GLib.markup_escape_text(sub)}</small>')
        b.get_style_context().add_class('dim-label'); b.set_line_wrap(True)
        t.pack_start(a, False, False, 0); t.pack_start(b, False, False, 0)
        sw = Gtk.Switch(active=active, valign=Gtk.Align.CENTER)
        sw.connect('notify::active', lambda s, _p: cb(s.get_active()))
        r.pack_start(t, True, True, 0); r.pack_end(sw, False, False, 0)
        box.pack_start(frame, False, False, 0)
        return sw

    def set(self, k, v):
        self.c[k] = v; save(self.c)

    def set_event(self, k, v):
        self.c['events'][k] = v; save(self.c)

    def on_run(self, on):
        if on and running_pid() is None: start()
        elif not on: stop()

    def restart(self):
        stop()
        GLib.timeout_add(700, lambda: (start(), self.run_sw.set_active(True), False)[2])


if __name__ == '__main__':
    Settings(); Gtk.main()

#!/usr/bin/env python3
# Quick Look ala macOS: pratinjau cepat file (gambar, PDF halaman 1, teks, info lain).
# Tutup dengan Spasi / Esc / klik. Dipanggil dari Finder (Ctrl+Y).
import os, sys, time, subprocess, tempfile, gi
gi.require_version('Gtk', '3.0'); gi.require_version('GdkPixbuf', '2.0')
from gi.repository import Gtk, Gdk, GdkPixbuf, Gio, Pango

path = sys.argv[1] if len(sys.argv) > 1 else ''
if path.startswith('file://'): path = Gio.File.new_for_uri(path).get_path()
if not path or not os.path.exists(path): sys.exit(0)
MAXW, MAXH = 860, 600


def human(n):
    for u in ['B', 'KB', 'MB', 'GB']:
        if n < 1024: return f'{n:.0f} {u}' if u == 'B' else f'{n:.1f} {u}'
        n /= 1024
    return f'{n:.1f} TB'


def scaled(pb):
    w, h = pb.get_width(), pb.get_height(); r = min(MAXW / w, MAXH / h, 1)
    return pb.scale_simple(max(1, int(w * r)), max(1, int(h * r)), GdkPixbuf.InterpType.BILINEAR)


info = Gio.File.new_for_path(path).query_info('standard::*', 0, None)
ctype = info.get_content_type() or ''
desc = Gio.content_type_get_description(ctype)
st = os.stat(path)
body = None
try:
    if ctype.startswith('image/'):
        body = Gtk.Image.new_from_pixbuf(scaled(GdkPixbuf.Pixbuf.new_from_file(path)))
    elif ctype == 'application/pdf':
        out = tempfile.mkdtemp(prefix='ql-')
        subprocess.run(['pdftoppm', '-png', '-r', '80', '-f', '1', '-l', '1', path, out + '/p'], timeout=15)
        pngs = [f for f in os.listdir(out) if f.endswith('.png')]
        if pngs: body = Gtk.Image.new_from_pixbuf(scaled(GdkPixbuf.Pixbuf.new_from_file(os.path.join(out, pngs[0]))))
    elif ctype.startswith('text/') or Gio.content_type_is_a(ctype, 'text/plain'):
        txt = open(path, errors='replace').read(20000)
        tv = Gtk.TextView(editable=False, cursor_visible=False, monospace=True, left_margin=14, top_margin=10)
        tv.get_buffer().set_text(txt)
        body = Gtk.ScrolledWindow(); body.set_size_request(MAXW, MAXH - 60); body.add(tv)
except Exception:
    body = None
if body is None:  # tipe lain: ikon besar + info, seperti Quick Look macOS
    body = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin=40)
    body.pack_start(Gtk.Image.new_from_gicon(info.get_icon(), Gtk.IconSize.DIALOG), False, False, 0)
    img = body.get_children()[0]; img.set_pixel_size(128)
    for t in [info.get_display_name(), desc, human(st.st_size) if not os.path.isdir(path) else 'Folder',
              'Modified ' + time.strftime('%d %b %Y %H.%M', time.localtime(st.st_mtime))]:
        l = Gtk.Label(label=t); l.set_ellipsize(Pango.EllipsizeMode.MIDDLE); body.pack_start(l, False, False, 0)

win = Gtk.Window(title=info.get_display_name())
win.set_position(Gtk.WindowPosition.CENTER); win.set_keep_above(True); win.set_type_hint(Gdk.WindowTypeHint.DIALOG)
hb = Gtk.HeaderBar(title=info.get_display_name(), subtitle=f'{desc} · {human(st.st_size)}', show_close_button=True)
open_btn = Gtk.Button(label='Open'); open_btn.connect('clicked', lambda *_: (Gio.AppInfo.launch_default_for_uri(
    Gio.File.new_for_path(path).get_uri(), None), Gtk.main_quit()))
hb.pack_end(open_btn); win.set_titlebar(hb); win.add(body)
win.connect('destroy', Gtk.main_quit)
win.connect('key-press-event', lambda w, e: Gtk.main_quit() if e.keyval in (Gdk.KEY_space, Gdk.KEY_Escape) else None)
win.show_all(); Gtk.main()

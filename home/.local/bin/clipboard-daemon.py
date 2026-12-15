#!/usr/bin/env python3
# Riwayat clipboard: mencatat teks yang di-copy (maks 50) ke
# ~/.cache/macbar/clipboard.json. Dibaca oleh tombol "Clipboard" di Spotlight.
import os, json, gi
gi.require_version('Gtk', '3.0'); gi.require_version('Gdk', '3.0')
from gi.repository import Gtk, Gdk
F = os.path.expanduser('~/.cache/macbar/clipboard.json'); MAX = 50


def load():
    try: return json.load(open(F))
    except (OSError, ValueError): return []


def on_change(cb, _ev):
    cb.request_text(on_text)


def on_text(_cb, text):
    if not text or not text.strip() or len(text) > 20000: return
    h = [t for t in load() if t != text]
    h.insert(0, text)
    os.makedirs(os.path.dirname(F), exist_ok=True)
    tmp = F + '.tmp'; json.dump(h[:MAX], open(tmp, 'w')); os.chmod(tmp, 0o600); os.replace(tmp, F)


cb = Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD)
cb.connect('owner-change', on_change)
Gtk.main()

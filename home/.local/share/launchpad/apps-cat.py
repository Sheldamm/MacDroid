# Mode rofi untuk tombol kategori di "Apps" (gaya macOS Tahoe).
# Pemakaian: apps-cat.py <All|Productivity|Social|Creativity|Utilities|Entertainment|Other>
import os, sys, subprocess, configparser

GROUPS = [  # urutan = prioritas
    ("Social",        {"Network", "WebBrowser", "Email", "Chat", "InstantMessaging"}),
    ("Productivity",  {"Office", "Development", "Education", "TextEditor", "IDE", "Science"}),
    ("Creativity",    {"Graphics", "Photography", "2DGraphics", "3DGraphics", "AudioVideoEditing"}),
    ("Entertainment", {"Game", "AudioVideo", "Audio", "Video", "Player"}),
    ("Utilities",     {"Utility", "System", "Settings", "Accessories", "FileManager",
                       "TerminalEmulator", "Archiving", "Monitor", "DesktopSettings"}),
]
DIRS = [os.path.expanduser("~/.local/share/applications"), "/usr/local/share/applications",
        "/usr/share/applications"]


# Disembunyikan dari Apps (di Mac tidak ada): panel pengaturan XFCE & item sistem
HIDE_CATS = {"Settings", "DesktopSettings", "HardwareSettings", "X-XFCE-SettingsDialog",
             "X-XFCE-PersonalSettings", "X-XFCE-HardwareSettings", "X-XFCE-SystemSettings"}
HIDE_FILES = {"launchpad.desktop", "spotlight.desktop", "xfce4-about.desktop",
              "xfce4-session-logout.desktop", "rofi.desktop", "rofi-theme-selector.desktop",
              "xfce4-file-manager.desktop", "xfce4-web-browser.desktop", "xfce4-mail-reader.desktop",
              "xfce4-terminal-emulator.desktop", "thunar-bulk-rename.desktop",
              "thunar-settings.desktop", "debian-xterm.desktop", "debian-uxterm.desktop",
              "gdebi.desktop", "libreoffice-startcenter.desktop", "xfce4-appfinder.desktop",
              "org.xfce.mousepad-settings.desktop", "vim.desktop", "nvim.desktop",
              "display-im6.q16.desktop", "htop.desktop", "kitty.desktop",
              "plank.desktop", "xfce4-run.desktop", "xfce4-terminal.desktop"}
RENAME = {"xfce-settings-manager.desktop": "System Settings", "thunar.desktop": "Finder",
          "com.gexperts.Tilix.desktop": "Terminal"}


def group_of(cats):
    for name, keys in GROUPS:
        if cats & keys:
            return name
    return "Other"


def apps():
    seen, out = set(), []
    for d in DIRS:
        if not os.path.isdir(d):
            continue
        for f in sorted(os.listdir(d)):
            if not f.endswith(".desktop") or f in seen:
                continue
            seen.add(f)
            cp = configparser.ConfigParser(interpolation=None, strict=False)
            try:
                cp.read(os.path.join(d, f), encoding="utf-8")
                e = cp["Desktop Entry"]
            except Exception:
                continue
            if e.get("Type") != "Application" or e.get("NoDisplay", "").lower() == "true" \
                    or e.get("Hidden", "").lower() == "true" or "Name" not in e:
                continue
            show_in = e.get("OnlyShowIn")
            if show_in and "XFCE" not in show_in.split(";"):
                continue
            cats = set(filter(None, e.get("Categories", "").split(";")))
            if f in RENAME:
                out.append((RENAME[f], e.get("Icon", "application-x-executable"),
                            os.path.join(d, f), "Utilities"))
                continue
            if f in HIDE_FILES or cats & HIDE_CATS:
                continue
            out.append((e["Name"], e.get("Icon", "application-x-executable"),
                        os.path.join(d, f), group_of(cats)))
    return sorted(out, key=lambda a: a[0].lower())


def line(name, icon, path):
    return f"{name}\0icon\x1f{icon}\x1finfo\x1f{path}\n"


# --cache DIR: write every category's list once, so rofi can open from files
if len(sys.argv) > 2 and sys.argv[1] == "--cache":
    d = sys.argv[2]; os.makedirs(d, exist_ok=True)
    all_apps = apps()
    for g in ["All", "Productivity", "Social", "Creativity", "Utilities", "Entertainment", "Other"]:
        with open(os.path.join(d, g + ".tmp"), "w") as f:
            f.writelines(line(n, i, p) for n, i, p, grp in all_apps if g == "All" or grp == g)
        os.replace(os.path.join(d, g + ".tmp"), os.path.join(d, g))
    sys.exit(0)

want = sys.argv[1] if len(sys.argv) > 1 else "Other"
retv = os.environ.get("ROFI_RETV", "0"); info = os.environ.get("ROFI_INFO", "")


def copy(text, msg):
    p = subprocess.Popen(["xclip", "-selection", "clipboard"], stdin=subprocess.PIPE,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    p.stdin.write(text.encode()); p.stdin.close()
    subprocess.Popen(["notify-send", "-i", "accessories-calculator", "Spotlight", msg])


# Kalkulator: ketik hitungan (harus ada angka) lalu Enter
if retv == "2" and len(sys.argv) > 2 and any(ch.isdigit() for ch in sys.argv[2]):
    expr = sys.argv[2]
    try:
        res = subprocess.run(["qalc", "-t", expr], capture_output=True, text=True, timeout=5).stdout.strip().splitlines()[-1]
    except Exception:
        res = ""
    if res and "error" not in res.lower():
        print("\0message\x1f" + expr + "  =")
        print(f"{res}\0icon\x1faccessories-calculator\x1finfo\x1fcalc:{res}")
        print(f"Copy result\0icon\x1fedit-copy\x1finfo\x1fcalc:{res}")
    sys.exit(0)
if retv == "1" and info.startswith("calc:"):
    copy(info[5:], "Copied: " + info[5:]); sys.exit(0)
if retv == "1" and info:
    # aplikasi dipilih: jalankan lalu tutup rofi (tanpa output)
    subprocess.Popen(["gio", "launch", os.environ["ROFI_INFO"]], start_new_session=True,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    sys.exit(0)

for name, icon, path, grp in apps():
    if want == "All" or grp == want:
        sys.stdout.write(line(name, icon, path))

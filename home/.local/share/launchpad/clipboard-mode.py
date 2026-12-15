# Mode rofi "Clipboard" untuk Spotlight: daftar teks yang pernah di-copy.
import os, json, subprocess
F = os.path.expanduser('~/.cache/macbar/clipboard.json')
try: h = json.load(open(F))
except (OSError, ValueError): h = []
if os.environ.get('ROFI_RETV', '0') == '1' and os.environ.get('ROFI_INFO', '').isdigit():
    t = h[int(os.environ['ROFI_INFO'])]
    p = subprocess.Popen(['xclip', '-selection', 'clipboard'], stdin=subprocess.PIPE,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    p.stdin.write(t.encode()); p.stdin.close()
    subprocess.Popen(['notify-send', '-i', 'edit-paste', 'Clipboard', 'Copied again — paste with Ctrl+V'])
    raise SystemExit
print('\0no-custom\x1ftrue')
print('\0message\x1f' + ('No history yet. Copy some text first.' if not h else 'Select an item to copy it again'))
for i, t in enumerate(h):
    one = ' '.join(t.split())
    print(f"{one[:90] + ('…' if len(one) > 90 else '')}\0icon\x1fedit-paste\x1finfo\x1f{i}")

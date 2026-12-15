# Mode rofi "Emoji" untuk Spotlight: pilih emoji -> disalin ke clipboard.
import os, sys, subprocess, unicodedata
RANGES = [(0x1F600, 0x1F64F), (0x1F44A, 0x1F4FF), (0x1F300, 0x1F449), (0x1F680, 0x1F6FF),
          (0x1F900, 0x1F9FF), (0x1FA70, 0x1FAFF), (0x2600, 0x26FF), (0x2700, 0x27BF)]
if os.environ.get('ROFI_RETV', '0') == '1' and os.environ.get('ROFI_INFO'):
    e = os.environ['ROFI_INFO']
    p = subprocess.Popen(['xclip', '-selection', 'clipboard'], stdin=subprocess.PIPE,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    p.stdin.write(e.encode()); p.stdin.close()
    subprocess.Popen(['notify-send', 'Emoji copied ' + e, 'Paste with Ctrl+V'])
    sys.exit(0)
print('\0no-custom\x1ftrue'); print('\0message\x1fSearch by name, e.g. "smile", "heart", "fire"')
for a, b in RANGES:
    for cp in range(a, b + 1):
        ch = chr(cp); n = unicodedata.name(ch, '')
        if n: print(f'{ch}   {n.lower()}\0info\x1f{ch}')

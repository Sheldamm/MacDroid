#!/bin/sh
# rofi mode for one Apps category. The first listing comes straight from the
# cache (rofi asks all 7 categories at startup); a click or typing goes to Python.
C="${XDG_CACHE_HOME:-$HOME/.cache}/launchpad"
if [ "${ROFI_RETV:-0}" = 0 ] && [ -f "$C/$1" ]; then exec cat "$C/$1"; fi
exec python3 -I "$HOME/.local/share/launchpad/apps-cat.py" "$@"

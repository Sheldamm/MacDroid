#!/bin/sh
# Old name of fix-uname.sh (it fixes Chrome/Brave crashes and libc6 upgrades
# in Tiny Container). Runs the real script.
set -eu
here=$(dirname "$0")
if [ -f "$here/fix-uname.sh" ]; then
  exec sh "$here/fix-uname.sh" "$@"
fi
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh -s -- "$@"

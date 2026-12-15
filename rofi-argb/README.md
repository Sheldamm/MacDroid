# rofi with a real ARGB visual

**Bug:** Xtigervnc (with GLX), the X server in Tiny Computer, lists two kinds of 32-bit TrueColor visuals:

- 0x4d and 0x218–0x220 are ARGB. Their RENDER format has alpha.
- 0x221–0x22a are xBGR. Their RENDER format has **no alpha**.

rofi takes the *last* 32-bit visual, so it gets one without alpha. That causes two problems:

- The compositor draws the window opaque, so rounded corners are black.
- `transparency: "screenshot"` backgrounds show red and blue swapped.

The bug is still present in upstream rofi 2.1.2 (`x11_create_visual_and_colormap` in `source/xcb.c`).

**Fix:** [argb-visual.patch](argb-visual.patch) makes rofi take the first 32-bit visual with ARGB masks, as GDK does.

## Build and install

```sh
./build.sh            # download Debian's rofi source, patch, build, install, apt-mark hold
./build.sh --no-build # only check that the patch still applies
```

`install.sh` runs this for you unless you pass `--no-rofi-patch`.

## Undo

```sh
sudo apt-mark unhold rofi
sudo apt install --reinstall rofi=<Debian version>   # see: apt-cache madison rofi
```

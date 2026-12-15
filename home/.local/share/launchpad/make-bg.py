# Membuat latar Launchpad: wallpaper diburamkan + sedikit digelapkan (gambar statis)
import sys, gi
gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf
src, dst, W, H = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
light = len(sys.argv) > 5 and sys.argv[5] == 'light'
I = GdkPixbuf.InterpType.BILINEAR
pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(src, W, H, False)
# blur: perkecil bertahap lalu perbesar bertahap (halus, tanpa kotak-kotak)
sizes = [(max(W // d, 2), max(H // d, 2)) for d in (2, 4, 8, 16, 32, 48)]
small = pb
for w, h in sizes: small = small.scale_simple(w, h, I)
for w, h in reversed(sizes[:-1]): small = small.scale_simple(w, h, I)
pb = small.scale_simple(W, H, I)
# gelapkan ~25%
over = GdkPixbuf.Pixbuf.new(GdkPixbuf.Colorspace.RGB, True, 8, W, H)
# light = kaca buram terang (Apps macOS Tahoe), selain itu digelapkan
over.fill(0xf0f0f3ff if light else 0x000000ff)
over.composite(pb, 0, 0, W, H, 0, 0, 1, 1, I, 205 if light else 64)
pb.savev(dst, 'png', [], [])
print('ok', dst)

# Draws assets/AppIcon.png, the Slimmark logo: a photo card with four arrows that shrink it in from the corners,
# over the faint outline of its original size. Needs Pillow and NumPy.
#   python3 scripts/make-icon.py assets/AppIcon.png
import math
import sys

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

K = 4
S = 1024 * K
STOPS = [(0, (76, 29, 149)), (0.45, (190, 24, 93)), (0.78, (234, 88, 12)), (1, (251, 146, 60))]


def grad(size, angle_x=0.5, angle_y=0.5):
    w, h = size
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    t = x / w * angle_x + y / h * angle_y
    out = np.zeros((h, w, 3), np.float32)
    for j in range(len(STOPS) - 1):
        t0, c0 = STOPS[j]
        t1, c1 = STOPS[j + 1]
        u = np.clip((t - t0) / (t1 - t0), 0, 1)[..., None]
        sel = ((t >= t0) & (t <= t1))[..., None]
        out = np.where(sel, np.array(c0) + (np.array(c1) - np.array(c0)) * u, out)
    return Image.fromarray(out.astype(np.uint8), "RGB")


def solid(mask, color):
    layer = Image.new("RGBA", (S, S), color + (255,))
    layer.putalpha(mask)
    return layer


def shadow(mask, blur, dy, strength, color=(40, 0, 30)):
    layer = Image.new("RGBA", (S, S), color + (0,))
    layer.putalpha(mask.point(lambda v: int(v * strength)))
    return ImageChops.offset(layer.filter(ImageFilter.GaussianBlur(blur)), 0, dy)


# The tile: a rounded square in a violet, pink and orange gradient with a soft light at the top.
m, R = 100 * K, 186 * K
tile = Image.new("L", (S, S), 0)
ImageDraw.Draw(tile).rounded_rectangle([m, m, S - m, S - m], radius=R, fill=255)
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
icon.alpha_composite(shadow(tile, 26 * K, 18 * K, 0.42))
icon.paste(grad((S, S), 0.45, 0.55), (0, 0), tile)
light = Image.new("L", (S, S), 0)
ImageDraw.Draw(light).ellipse([m - 260 * K, m - 620 * K, S - m + 260 * K, S // 2 - 20 * K], fill=46)
light = ImageChops.multiply(light.filter(ImageFilter.GaussianBlur(70 * K)), tile)
icon.alpha_composite(solid(light, (255, 255, 255)))

cx = cy = S // 2

# The original size: a faint dashed outline.
ow, oh, orad = 700 * K, 560 * K, 84 * K
outline = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(outline)
d.rounded_rectangle([cx - ow // 2, cy - oh // 2, cx + ow // 2, cy + oh // 2], radius=orad, outline=255, width=11 * K)
# Cut the outline into dashes by masking it with a ring of wedges.
cut = Image.new("L", (S, S), 0)
dc = ImageDraw.Draw(cut)
for a in np.arange(0, 360, 7.5):
    dc.pieslice([cx - S, cy - S, cx + S, cy + S], float(a), float(a) + 4.2, fill=255)
outline = ImageChops.multiply(outline, cut)
icon.alpha_composite(solid(outline.point(lambda v: int(v * 0.55)), (255, 255, 255)))

# The smaller photo card in front.
pw, ph, pr = 340 * K, 266 * K, 48 * K
card = Image.new("L", (S, S), 0)
ImageDraw.Draw(card).rounded_rectangle([cx - pw // 2, cy - ph // 2, cx + pw // 2, cy + ph // 2], radius=pr, fill=255)
icon.alpha_composite(shadow(card, 22 * K, 18 * K, 0.45))
icon.alpha_composite(solid(card, (255, 255, 255)))

# Inside the card: two hills and a sun, in the tile's gradient.
art = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(art)
x0, y0 = cx - pw // 2 + 44 * K, cy - ph // 2 + 42 * K
x1, y1 = cx + pw // 2 - 44 * K, cy + ph // 2 - 42 * K
d.polygon([(x0, y1), (x0 + 96 * K, y0 + 58 * K), (x0 + 184 * K, y1)], fill=255)
d.polygon([(x0 + 114 * K, y1), (x0 + 180 * K, y0 + 94 * K), (x1, y1)], fill=255)
d.ellipse([x1 - 58 * K, y0, x1, y0 + 58 * K], fill=255)
inside = grad((S, S), 0.6, 0.4).convert("RGBA")
inside.putalpha(art)
icon.alpha_composite(inside)

# Four arrows at the corners, pointing in at the card.
arrows = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(arrows)
stroke = 26 * K
head = 50 * K
for sx in (-1, 1):
    for sy in (-1, 1):
        # From near the outline's corner to just outside the card's corner.
        ox, oy = cx + sx * (ow // 2 - 58 * K), cy + sy * (oh // 2 - 50 * K)
        tx, ty = cx + sx * (pw // 2 + 40 * K), cy + sy * (ph // 2 + 34 * K)
        d.line([(ox, oy), (tx, ty)], fill=255, width=stroke)
        for px, py in ((ox, oy), (tx, ty)):
            d.ellipse([px - stroke // 2, py - stroke // 2, px + stroke // 2, py + stroke // 2], fill=255)
        # An L-shaped head at the inner end, opening towards the outside.
        hx, hy = tx + sx * head, ty + sy * head
        for ex, ey in ((hx, ty), (tx, hy)):
            d.line([(tx, ty), (ex, ey)], fill=255, width=stroke)
            d.ellipse([ex - stroke // 2, ey - stroke // 2, ex + stroke // 2, ey + stroke // 2], fill=255)
icon.alpha_composite(shadow(arrows, 10 * K, 6 * K, 0.25))
icon.alpha_composite(solid(arrows, (255, 255, 255)))

icon.resize((1024, 1024), Image.LANCZOS).save(sys.argv[1])

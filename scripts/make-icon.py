# Draws assets/AppIcon.png (Slimmark logo: a picture squeezed by two arrows). Needs Pillow and NumPy.
#   python3 scripts/make-icon.py assets/AppIcon.png
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops

K = 4
S = 1024 * K
STOPS = [(0, (91, 33, 182)), (0.5, (219, 39, 119)), (1, (249, 115, 22))]


def grad(size):
    w, h = size
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    t = x / w * 0.55 + y / h * 0.45
    out = np.zeros((h, w, 3), np.float32)
    for j in range(len(STOPS) - 1):
        t0, c0 = STOPS[j]
        t1, c1 = STOPS[j + 1]
        u = np.clip((t - t0) / (t1 - t0), 0, 1)[..., None]
        sel = ((t >= t0) & (t <= t1))[..., None]
        out = np.where(sel, np.array(c0) + (np.array(c1) - np.array(c0)) * u, out)
    return Image.fromarray(out.astype(np.uint8), "RGB")


m, R = 100 * K, 185 * K
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([m, m, S - m, S - m], radius=R, fill=255)
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(sh).rounded_rectangle([m, m + 16 * K, S - m, S - m + 16 * K], radius=R, fill=(40, 0, 40, 110))
icon.alpha_composite(sh.filter(ImageFilter.GaussianBlur(24 * K)))
icon.paste(grad((S, S)), (0, 0), mask)
hl = Image.new("L", (S, S), 0)
ImageDraw.Draw(hl).ellipse([m - 200 * K, m - 520 * K, S - m + 200 * K, S // 2 - 40 * K], fill=28)
hl = ImageChops.multiply(hl.filter(ImageFilter.GaussianBlur(60 * K)), mask)
icon.alpha_composite(Image.merge("RGBA", (Image.new("L", (S, S), 255),) * 3 + (hl,)))

# A white photo card in the middle.
cx = cy = S // 2
pw, ph, pr = 340 * K, 270 * K, 42 * K
card = Image.new("L", (S, S), 0)
ImageDraw.Draw(card).rounded_rectangle([cx - pw // 2, cy - ph // 2, cx + pw // 2, cy + ph // 2], radius=pr, fill=255)
shadow = Image.new("RGBA", (S, S), (60, 0, 40, 0))
shadow.putalpha(card.point(lambda v: int(v * 0.35)))
icon.alpha_composite(ImageChops.offset(shadow.filter(ImageFilter.GaussianBlur(18 * K)), 0, 14 * K))
white = Image.new("RGBA", (S, S), (255, 255, 255, 255))
white.putalpha(card)
icon.alpha_composite(white)

# Mountains and a sun inside the card, in the gradient.
art = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(art)
x0, y0, x1, y1 = cx - pw // 2 + 50 * K, cy - ph // 2 + 50 * K, cx + pw // 2 - 50 * K, cy + ph // 2 - 50 * K
d.polygon([(x0, y1), (x0 + 95 * K, y0 + 70 * K), (x0 + 175 * K, y1)], fill=255)
d.polygon([(x0 + 115 * K, y1), (x0 + 185 * K, y0 + 100 * K), (x1, y1)], fill=255)
d.ellipse([x1 - 60 * K, y0, x1, y0 + 60 * K], fill=255)
inside = grad((S, S)).convert("RGBA")
inside.putalpha(art)
icon.alpha_composite(inside)

# Two arrows pressing in from the left and the right.
arrows = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(arrows)
for side in (-1, 1):
    tip = cx + side * (pw // 2 + 26 * K)
    base = tip + side * 100 * K
    end = base + side * 66 * K
    d.polygon([(tip, cy), (base, cy - 64 * K), (base, cy + 64 * K)], fill=255)
    d.rounded_rectangle([min(base, end) - 2 * K, cy - 24 * K, max(base, end) + 2 * K, cy + 24 * K], radius=20 * K, fill=255)
white = Image.new("RGBA", (S, S), (255, 255, 255, 255))
white.putalpha(arrows)
icon.alpha_composite(white)

icon.resize((1024, 1024), Image.LANCZOS).save(sys.argv[1])

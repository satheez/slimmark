#!/usr/bin/env python3
"""Draws the sample pictures in docs/samples, used for the README screenshots.

They are made from shapes and noise, so they belong to this project and can be shared freely.
Run: python3 scripts/make-samples.py
"""
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = os.path.join(os.path.dirname(__file__), "..", "docs", "samples")
rng = np.random.default_rng(7)


def gradient(w, h, top, bottom):
    t = np.linspace(0, 1, h)[:, None, None]
    a = np.array(top, float)[None, None, :]
    b = np.array(bottom, float)[None, None, :]
    return np.repeat(a * (1 - t) + b * t, w, axis=1)


def ridge(w, base, amp, seed, octaves=5):
    r = np.random.default_rng(seed)
    x = np.linspace(0, 1, w)
    y = np.full(w, base, float)
    for o in range(octaves):
        f = 2 ** o * 1.5
        y += amp / (o + 1.4) * np.sin(2 * np.pi * (f * x + r.random())) * (0.6 + 0.4 * r.random())
    return y


def fill_below(img, ys, color, fade=None):
    h, w, _ = img.shape
    rows = np.arange(h)[:, None]
    mask = rows >= ys[None, :]
    col = np.array(color, float)
    if fade is not None:
        # Lighter towards the top of the ridge, like haze.
        depth = np.clip((rows - ys[None, :]) / fade, 0, 1)[..., None]
        layer = col * (0.75 + 0.25 * depth)
    else:
        layer = np.broadcast_to(col, img.shape)
    img[mask] = layer[mask] if fade is not None else col


def grain(img, amount):
    img += rng.normal(0, amount, img.shape)
    return img


def save_jpeg(arr, name, quality=96):
    im = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8))
    im.save(os.path.join(OUT, name), quality=quality, subsampling=0)


def sunrise(w=3600, h=2400):
    img = gradient(w, h, (255, 170, 120), (255, 226, 180))
    sky = gradient(w, int(h * 0.45), (92, 60, 160), (250, 150, 120))
    img[: sky.shape[0]] = sky
    # Sun with a soft glow
    yy, xx = np.mgrid[0:h, 0:w]
    cx, cy = w * 0.62, h * 0.44
    d = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2)
    glow = np.clip(1 - d / (h * 0.55), 0, 1) ** 2
    img += glow[..., None] * np.array([60, 40, 10])
    img[d < h * 0.07] = (255, 240, 205)
    layers = [
        (0.50, 0.06, (196, 112, 140), 11),
        (0.58, 0.07, (150, 80, 130), 12),
        (0.68, 0.06, (104, 56, 112), 13),
        (0.80, 0.05, (62, 36, 84), 14),
    ]
    for base, amp, color, seed in layers:
        fill_below(img, ridge(w, base * h, amp * h, seed), color, fade=h * 0.25)
    return grain(img, 5)


def lake(w=3200, h=2133):
    img = gradient(w, h, (24, 44, 96), (250, 120, 70))
    horizon = int(h * 0.58)
    fill_below(img, ridge(w, horizon - h * 0.12, h * 0.05, 21), (40, 40, 70), fade=h * 0.2)
    fill_below(img, ridge(w, horizon - h * 0.05, h * 0.03, 22), (24, 26, 48))
    # The water mirrors the sky, darker and rippled.
    top = img[:horizon][::-1][: h - horizon].copy()
    ripple = np.sin(np.linspace(0, 160, h - horizon))[:, None, None] * 6
    img[horizon:] = top * 0.72 + ripple + np.array([0, 6, 18])
    # A path of light on the water
    xx = np.arange(w)
    path = np.exp(-((xx - w * 0.5) ** 2) / (2 * (w * 0.04) ** 2))
    img[horizon:] += path[None, :, None] * np.array([80, 50, 20]) * rng.random((h - horizon, 1, 1))
    return grain(img, 6)


def city(w=3000, h=2000):
    img = gradient(w, h, (12, 14, 40), (40, 30, 80))
    im = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))
    d = ImageDraw.Draw(im)
    r = np.random.default_rng(31)
    x = 0
    while x < w:
        bw = int(r.integers(90, 240))
        bh = int(r.integers(int(h * 0.25), int(h * 0.75)))
        d.rectangle([x, h - bh, x + bw, h], fill=(18, 20, 44))
        for wy in range(h - bh + 20, h - 20, 34):
            for wx in range(x + 14, x + bw - 14, 26):
                if r.random() < 0.45:
                    c = (255, 214, 120) if r.random() < 0.8 else (170, 220, 255)
                    d.rectangle([wx, wy, wx + 12, wy + 18], fill=c)
        x += bw + int(r.integers(4, 20))
    # Out-of-focus lights in front
    bokeh = Image.new("RGB", (w, h))
    bd = ImageDraw.Draw(bokeh)
    for _ in range(70):
        cx, cy, rad = r.integers(0, w), r.integers(int(h * 0.55), h), r.integers(30, 110)
        c = [(255, 150, 80), (255, 90, 140), (120, 180, 255), (255, 220, 140)][int(r.integers(0, 4))]
        bd.ellipse([cx - rad, cy - rad, cx + rad, cy + rad], fill=c)
    bokeh = bokeh.filter(ImageFilter.GaussianBlur(18))
    arr = np.array(im, float) + np.array(bokeh, float) * 0.45
    return grain(arr, 7)


def screenshot(w=2400, h=1500):
    im = Image.new("RGB", (w, h), (246, 247, 251))
    d = ImageDraw.Draw(im)
    font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 44)
    small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 30)
    d.rectangle([0, 0, 340, h], fill=(36, 30, 70))
    for i, label in enumerate(["Overview", "Orders", "Customers", "Reports", "Settings"]):
        y = 160 + i * 90
        if i == 0:
            d.rounded_rectangle([20, y - 18, 320, y + 50], 16, fill=(219, 39, 119))
        d.text((60, y), label, fill=(255, 255, 255), font=small)
    d.text((400, 60), "This week", fill=(30, 30, 50), font=font)
    colors = [(91, 33, 182), (219, 39, 119), (249, 115, 22), (16, 150, 120)]
    for i, (label, value) in enumerate([("Orders", "1,284"), ("Revenue", "$48.2k"), ("Returns", "2.1%"), ("New customers", "312")]):
        x = 400 + i * 495
        d.rounded_rectangle([x, 160, x + 460, 380], 24, fill=(255, 255, 255), outline=(226, 228, 238), width=2)
        d.text((x + 36, 196), label, fill=(110, 110, 130), font=small)
        d.text((x + 36, 260), value, fill=colors[i], font=font)
    d.rounded_rectangle([400, 430, 2340, 1420], 24, fill=(255, 255, 255), outline=(226, 228, 238), width=2)
    pts = [(460 + i * 60, 1300 - int(300 + 250 * np.sin(i / 4) + 120 * np.sin(i / 1.7))) for i in range(31)]
    d.line(pts, fill=(219, 39, 119), width=8)
    for i in range(31):
        bh = int(80 + 160 * abs(np.sin(i / 3)))
        d.rectangle([462 + i * 60, 1360 - bh, 492 + i * 60, 1360], fill=(91, 33, 182, 120))
    im.save(os.path.join(OUT, "Dashboard screenshot.png"), optimize=False, compress_level=1)


def logo(w=1400, h=1400):
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse([100, 100, w - 100, h - 100], fill=(249, 115, 22, 255))
    d.ellipse([260, 260, w - 260, h - 260], fill=(255, 255, 255, 255))
    d.polygon([(w / 2, 360), (w - 380, h - 420), (380, h - 420)], fill=(91, 33, 182, 255))
    im.save(os.path.join(OUT, "Team logo.png"), compress_level=1)


def main():
    os.makedirs(OUT, exist_ok=True)
    save_jpeg(sunrise(), "Sunrise over the hills.jpg")
    save_jpeg(lake(), "Lake at dusk.jpg")
    save_jpeg(city(), "City at night.jpg")
    screenshot()
    logo()
    for name in sorted(os.listdir(OUT)):
        print(f"{name}: {os.path.getsize(os.path.join(OUT, name)) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()

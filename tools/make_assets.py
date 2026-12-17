#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark teal glass dashboard, turquoise winding walking
trail with 25/50/75/100% distance markers, big numbers, EN/PT/ES pills.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (45, 212, 191)
ACCENT2 = (13, 148, 136)
LIGHT = (153, 246, 228)


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def trail_points(t=0.0):
    pts = []
    for i in range(121):
        x = 90 + i * (700 / 120)
        y = 470 - 190 * (i / 120) + 85 * math.sin(i / 120 * math.pi * 2.2)
        pts.append((x, y))
    return pts


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (2, 26, 23))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(2 + int(6 * y / H), 26 + int(22 * y / H), 23 + int(20 * y / H)))
    d.ellipse([-180, -240, 430, 300], fill=ACCENT2 + (60,))
    d.ellipse([830, 430, 1370, 920], fill=ACCENT + (42,))
    # top pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 16), outline=LIGHT + (70,))
    d.text((72, 50), "ARA 1111 · Daily Movement Guide", font=font(26, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=ACCENT if i == 0 else (255, 255, 255, 18))
        d.text((x + 15, 52), lab, font=font(20, True), fill=(4, 32, 29) if i == 0 else (204, 251, 241))
    d.text((52, 116), "Your trail · distance markers", font=font(30, True), fill=(236, 253, 245))
    # hero trail panel
    d.rounded_rectangle([48, 172, 850, 700], 32, fill=(255, 255, 255, 14), outline=LIGHT + (60,), width=2)
    pts = trail_points()
    d.line(pts, fill=ACCENT2 + (140,), width=6)
    # dotted turquoise trail: dots along the path, walker advances with t
    for i, (x, y) in enumerate(pts):
        if i % 4 == 0:
            d.ellipse([x - 7, y - 7, x + 7, y + 7], fill=ACCENT)
    markers = [(0.0, "25%", "5 min"), (0.33, "50%", "10 min"), (0.66, "75%", "15 min"), (1.0, "100%", "20 min")]
    for frac, pct, lab in markers:
        x, y = pts[int(frac * (len(pts) - 1))]
        d.ellipse([x - 27, y - 27, x + 27, y + 27], fill=ACCENT2, outline=LIGHT, width=3)
        d.text((x - 20, y - 11), pct, font=font(17, True), fill=(4, 32, 29))
        d.text((x - 26, y + 36), lab, font=font(18, True), fill=LIGHT)
    # walker dot
    wx, wy = pts[int(t * (len(pts) - 1))]
    d.ellipse([wx - 13, wy - 13, wx + 13, wy + 13], fill=(255, 255, 255), outline=ACCENT, width=5)
    # weekly ramp bars inside hero
    for i, mins in enumerate([12, 15, 18, 20]):
        x = 100 + i * 180
        h = mins / 45 * 110
        d.rounded_rectangle([x, 660 - h, x + 120, 660], 10, fill=ACCENT + (215,))
        d.text((x, 622 - h), f"W{i+1} {mins} min", font=font(19, True), fill=(236, 253, 245))
    # side big-number cards
    cards = [("MIN / WALK", "20"), ("DAYS / WEEK", "5"), ("WEEK 4 TOTAL", "100 min")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i * 150
        d.rounded_rectangle([882, y, 1152, y + 128], 28, fill=(255, 255, 255, 16), outline=LIGHT + (55,))
        d.text((910, y + 18), lab, font=font(18, True), fill=ACCENT)
        d.text((910, y + 50), val, font=font(44, True), fill=(255, 255, 255))
    d.rounded_rectangle([882, 622, 1152, 700], 28, fill=ACCENT + (230,))
    d.text((922, 646), "Start slow · hydrate", font=font(20, True), fill=(4, 32, 29))
    return img


LOGO = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240" role="img" aria-label="ARA 1111 logo">
<rect width="240" height="240" rx="52" fill="#03211d"/>
<path d="M34 186 C 80 120, 110 200, 148 140 S 196 84, 208 92" fill="none" stroke="#14b8a6" stroke-width="7" opacity="0.55" stroke-linecap="round"/>
<path d="M34 186 C 80 120, 110 200, 148 140 S 196 84, 208 92" fill="none" stroke="#2dd4bf" stroke-width="17" stroke-dasharray="2 30" stroke-linecap="round"/>
<circle cx="34" cy="186" r="17" fill="#0d9488" stroke="#99f6e4" stroke-width="4"/>
<circle cx="122" cy="168" r="17" fill="#0d9488" stroke="#99f6e4" stroke-width="4"/>
<circle cx="208" cy="92" r="19" fill="#2dd4bf" stroke="#ecfdf5" stroke-width="4"/>
<text x="120" y="52" text-anchor="middle" font-family="monospace" font-size="30" font-weight="700" fill="#ecfdf5">1111</text>
</svg>
"""


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    with open(os.path.join(ROOT, "assets", "logo.svg"), "w") as f:
        f.write(LOGO)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()

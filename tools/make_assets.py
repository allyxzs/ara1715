#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic): station loop."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#34d399"; TITLE = "Cross Training Circuit Builder"
SUB = "Balanced stations, honest timers, one loop at a time."; N = "1715"
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACCENT); BG = (7, 17, 13); CARD = (10, 32, 24); TXT = (236, 253, 245); MUT = (159, 199, 180)
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
def frame(t=1.0):
    W, H = 1200, 750; im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA")
    for i in range(28):
        d.ellipse([W-420+i*6, -260+i*4, W+80-i*2, 240-i*2], fill=A+(7,))
    d.rounded_rectangle([48, 44, W-48, H-44], 32, fill=CARD+(235,), outline=A+(120,), width=2)
    d.text((88, 80), f"ARA {N}", font=font(26, True), fill=A)
    d.text((88, 118), TITLE, font=font(46, True), fill=TXT)
    d.text((88, 182), SUB, font=font(25), fill=MUT)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = W-330+i*78; d.rounded_rectangle([x, 78, x+62, 118], 20, fill=A+(255,) if i == 0 else (16, 44, 34, 255))
        d.text((x+16, 87), lab, font=font(20, True), fill=(5, 46, 31) if i == 0 else TXT)
    cx, cy, R = W//2, 415, 128
    d.ellipse([cx-R, cy-R, cx+R, cy+R], outline=A+(110,), width=3)
    pats = ["legs", "push", "pull", "core", "cardio", "legs", "push", "pull"]
    shown = max(1, int(round(8*t)))
    for i in range(shown):
        a = -math.pi/2 + i*2*math.pi/8
        x, y = cx+R*math.cos(a), cy+R*math.sin(a)
        d.ellipse([x-38, y-38, x+38, y+38], fill=A+(110+int(i*18),), outline=A+(255,), width=2)
        d.text((x-7, y-24), str(i+1), font=font(26, True), fill=TXT)
        d.text((x-24, y+6), pats[i], font=font(16, True), fill=TXT)
    d.text((cx-58, cy-30), "25:00", font=font(52, True), fill=A)
    d.text((cx-52, cy+32), "3 rounds x 8", font=font(20), fill=MUT)
    for i, (lab, val) in enumerate([("Work : rest", "2.0:1"), ("Density", "64%"), ("Est. kcal", "157")]):
        x = 88+i*348; d.rounded_rectangle([x, 612, x+316, 690], 20, fill=(6, 22, 16), outline=(31, 77, 58))
        d.text((x+22, 626), lab, font=font(19), fill=MUT); d.text((x+22, 650), val, font=font(32, True), fill=TXT)
    return im
if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(0.15+0.85*i/11) for i in range(12)] + [frame(1.0)]*4
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")

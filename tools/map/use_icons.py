"""Cuts the town-use icon sheet into minimap tokens and world-map ink icons.

python tools/map/use_icons.py <sheet.png>  (sheet: 4x2 engraved symbols, prompt in
game/ui/img/map/use/README.md). Writes game/ui/img/map/use/<name>.webp (a
parchment token in a brass rim, for the minimap) and <name>_ink.webp (ink only).
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

NAMES = [["inn", "smithy", "bakery", "temple"], ["hall", "market", "stable", "workshop"]]
OUT = Path(__file__).resolve().parents[2] / "game/ui/img/map/use"
S = 256


def gradient_disc(size, cx, cy, r, inner, outer, shift):
    y, x = np.mgrid[0:size, 0:size]
    k = np.clip(np.hypot(x - cx + r * shift, y - cy + r * shift) / (r * 2), 0, 1)[..., None]
    px = np.zeros((size, size, 4), np.uint8)
    px[..., :3] = (np.array(inner) * (1 - k) + np.array(outer) * k).astype(np.uint8)
    px[..., 3] = 255
    return Image.fromarray(px, "RGBA")


def token(glyph):
    t = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    shadow = Image.new("L", (S, S), 0)
    ImageDraw.Draw(shadow).ellipse((22, 30, S - 18, S - 10), fill=150)
    t.paste((0, 0, 0, 255), (0, 0), shadow.filter(ImageFilter.GaussianBlur(9)))
    R, cx, cy = S // 2 - 16, S // 2 - 4, S // 2 - 4
    yy = np.linspace(0, 1, S)[:, None, None]
    brass = np.zeros((S, S, 4), np.uint8)
    brass[..., :3] = np.broadcast_to(np.array([232, 196, 112]) * (1 - yy) + np.array([118, 82, 30]) * yy, (S, S, 3))
    brass[..., 3] = 255
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).ellipse((cx - R, cy - R, cx + R, cy + R), fill=255)
    t.paste(Image.fromarray(brass, "RGBA"), (0, 0), m)
    d = ImageDraw.Draw(t)
    d.ellipse((cx - R, cy - R, cx + R, cy + R), outline=(50, 32, 14, 255), width=4)
    r2 = R - 9
    m2 = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m2).ellipse((cx - r2, cy - r2, cx + r2, cy + r2), fill=255)
    t.paste(gradient_disc(S, cx, cy, r2, [246, 236, 208], [214, 192, 148], 0.3), (0, 0), m2)
    d.ellipse((cx - r2, cy - r2, cx + r2, cy + r2), outline=(90, 62, 26, 255), width=3)
    gs = int(r2 * 1.62)
    g = Image.eval(glyph.resize((gs, gs), Image.LANCZOS), lambda v: min(255, int(v * 1.3)))
    t.paste((52, 32, 16, 255), (cx - gs // 2, cy - gs // 2), g)
    return t.resize((96, 96), Image.LANCZOS)


def main(sheet):
    im = np.asarray(Image.open(sheet).convert("RGB")).astype(np.float32)
    h, w, _ = im.shape
    cw, ch = w // 4, h // 2
    for r, row in enumerate(NAMES):
        for c, name in enumerate(row):
            cell = im[r * ch:(r + 1) * ch, c * cw:(c + 1) * cw]
            dark = np.clip((242 - cell.mean(axis=2)) / 120, 0, 1) ** 0.85
            ys, xs = np.where(dark > 0.08)
            a = Image.fromarray((dark[ys.min():ys.max() + 1, xs.min():xs.max() + 1] * 255).astype(np.uint8), "L")
            s = max(a.size)
            sq = Image.new("L", (s, s), 0)
            sq.paste(a, ((s - a.size[0]) // 2, (s - a.size[1]) // 2))
            ink = Image.new("RGBA", (s, s), (58, 38, 22, 0))
            ink.putalpha(sq)
            ink.resize((128, 128), Image.LANCZOS).save(OUT / f"{name}_ink.webp", lossless=True)
            token(sq).save(OUT / f"{name}.webp", lossless=True)


if __name__ == "__main__":
    main(sys.argv[1])

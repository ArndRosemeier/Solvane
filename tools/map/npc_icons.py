"""Cuts the town-people icon sheet into minimap pins and world-map ink icons.

python tools/map/npc_icons.py <sheet.png>  (sheet: 3x2 engraved symbols, prompt in
game/ui/img/map/npc/README.md). Writes game/ui/img/map/npc/<name>.webp (a pale
glyph on a dark enamel disc in a brass rim: a person, where the town-use tokens
are dark ink on parchment: a place) and <name>_ink.webp (ink only).
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parent))
from use_icons import gradient_disc  # noqa: E402

NAMES = [["merchant", "trainer", "banker"], ["innkeeper", "grave_keeper", "guard"]]
OUT = Path(__file__).resolve().parents[2] / "game/ui/img/map/npc"
S = 256


def pin(glyph):
    t = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    shadow = Image.new("L", (S, S), 0)
    ImageDraw.Draw(shadow).ellipse((26, 32, S - 20, S - 12), fill=170)
    t.paste((0, 0, 0, 255), (0, 0), shadow.filter(ImageFilter.GaussianBlur(9)))
    R, cx, cy = S // 2 - 18, S // 2 - 4, S // 2 - 4
    yy = np.linspace(0, 1, S)[:, None, None]
    brass = np.zeros((S, S, 4), np.uint8)
    brass[..., :3] = np.broadcast_to(np.array([240, 206, 122]) * (1 - yy) + np.array([128, 88, 32]) * yy, (S, S, 3))
    brass[..., 3] = 255
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).ellipse((cx - R, cy - R, cx + R, cy + R), fill=255)
    t.paste(Image.fromarray(brass, "RGBA"), (0, 0), m)
    d = ImageDraw.Draw(t)
    d.ellipse((cx - R, cy - R, cx + R, cy + R), outline=(36, 22, 10, 255), width=5)
    r2 = R - 12
    m2 = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m2).ellipse((cx - r2, cy - r2, cx + r2, cy + r2), fill=255)
    t.paste(gradient_disc(S, cx, cy, r2, [54, 86, 92], [16, 30, 36], 0.3), (0, 0), m2)
    d.ellipse((cx - r2, cy - r2, cx + r2, cy + r2), outline=(20, 14, 8, 255), width=3)
    gs = int(r2 * 1.55)
    g = Image.eval(glyph.resize((gs, gs), Image.LANCZOS), lambda v: min(255, int(v * 1.5)))
    t.paste((246, 232, 196, 255), (cx - gs // 2, cy - gs // 2), g)
    return t.resize((96, 96), Image.LANCZOS)


def main(sheet):
    OUT.mkdir(parents=True, exist_ok=True)
    im = np.asarray(Image.open(sheet).convert("RGB")).astype(np.float32)
    h, w, _ = im.shape
    rows, cols = len(NAMES), len(NAMES[0])
    cw, ch = w // cols, h // rows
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
            pin(sq).save(OUT / f"{name}.webp", lossless=True)


if __name__ == "__main__":
    main(sys.argv[1])

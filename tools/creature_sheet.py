#!/usr/bin/env python3
"""Turn a generated creature concept picture into a measurable sheet.

    python tools/creature_sheet.py <picture> <sheet id> <out.jpg>
    e.g. python tools/creature_sheet.py world_bible/art/creatures/raw/c01_gnoll_scout_turnaround.webp \
             c01_gnoll_scout_turnaround world_bible/art/creatures/c01_gnoll_scout_turnaround.jpg

The raw pictures (no grid or caption; the ones to hand to AssetGenerator's fal3d.py) are kept in
world_bible/art/creatures/raw/.

The picture must show a solid black 1.80 m human silhouette at the left (the prompts in
world_bible/art/creatures/sheets.json ask for one). This script finds it, takes its height as
1.80 m, and draws a metre grid behind the figures (only on background pixels), a metre ruler,
and a caption band with the title, the canonical heights, where the bible defines the creature,
and the main colours as hex swatches (k-means over the creature pixels).

Needs Pillow and numpy.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HUMAN_M = 1.80
ROOT = Path(__file__).resolve().parents[1]
SPECS = ROOT / "world_bible" / "art" / "creatures" / "sheets.json"
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONT_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def font(size, bold=False):
    try:
        return ImageFont.truetype(FONT_B if bold else FONT, size)
    except OSError:
        return ImageFont.load_default()


def find_silhouette(a):
    """Bounding box (x0, y0, x1, y1) of the black scale figure in the left quarter."""
    h, w, _ = a.shape
    left = a[:, : w // 4].astype(int)
    dark = (left.max(axis=2) < 40)
    cols = dark.sum(axis=0)
    if cols.max() < 200:
        raise SystemExit("no black scale silhouette found in the left quarter")
    # The silhouette's torso is the densest dark column. Grow from there while columns stay
    # dense: a tail or a ground line touching the figure adds only a few pixels per column.
    peak = int(cols.argmax())
    keep = max(20, 0.1 * cols[peak])
    x0 = x1 = peak
    while x0 > 0 and cols[x0 - 1] > keep:
        x0 -= 1
    while x1 + 1 < len(cols) and cols[x1 + 1] > keep:
        x1 += 1
    ys = np.nonzero(dark[:, x0 : x1 + 1].sum(axis=1) > 2)[0]
    return x0, int(ys.min()), x1, int(ys.max())


def background_mask(a):
    """True where the pixel is plain background (close to the median border colour)."""
    border = np.concatenate([a[:8].reshape(-1, 3), a[:, -8:].reshape(-1, 3)])
    bg = np.median(border, axis=0)
    d = np.abs(a.astype(int) - bg).sum(axis=2)
    return d < 18, bg


def swatches(a, mask, k=6, seed=7):
    px = a[mask].reshape(-1, 3).astype(float)
    if len(px) > 40000:
        px = px[np.random.default_rng(seed).choice(len(px), 40000, replace=False)]
    rng = np.random.default_rng(seed)
    c = px[rng.choice(len(px), k, replace=False)]
    for _ in range(25):
        lab = ((px[:, None] - c[None]) ** 2).sum(-1).argmin(1)
        c = np.array([px[lab == i].mean(0) if (lab == i).any() else c[i] for i in range(k)])
    counts = np.bincount(lab, minlength=k)
    order = np.argsort(-counts)
    return [(tuple(int(v) for v in c[i]), counts[i] / counts.sum()) for i in order]


def wrap(d, text, f, width):
    words, lines, cur = text.split(" "), [], ""
    for word in words:
        t = (cur + " " + word).strip()
        if d.textlength(t, font=f) <= width or not cur:
            cur = t
        else:
            lines.append(cur)
            cur = word
    return lines + [cur]


def build(src, sheet_id, out):
    spec = {s["id"]: s for s in json.loads(SPECS.read_text(encoding="utf-8"))["sheets"]}[sheet_id]
    im = Image.open(src).convert("RGB")
    a = np.asarray(im)
    h, w, _ = a.shape
    x0, top, x1, ground = find_silhouette(a)
    ppm = (ground - top) / HUMAN_M
    bgmask, bg = background_mask(a)

    # Grid behind the figures: draw on a copy, keep it only where the picture is background.
    grid = im.copy()
    g = ImageDraw.Draw(grid)
    line_minor = tuple(int(v * 0.86) for v in bg)
    line_major = tuple(int(v * 0.72) for v in bg)
    m = 0.0
    while ground - m * ppm > 0:
        y = round(ground - m * ppm)
        major = abs(m - round(m)) < 1e-6
        g.line([(0, y), (w, y)], fill=line_major if major else line_minor, width=3 if major else 1)
        m += 0.5
    step = 0.5 * ppm
    x = x1 + step
    while x < w:
        g.line([(round(x), 0), (round(x), ground)], fill=line_minor, width=1)
        x += step
    a2 = np.where(bgmask[..., None], np.asarray(grid), a)
    im = Image.fromarray(a2.astype(np.uint8))
    d = ImageDraw.Draw(im)
    f = font(26, True)
    m = 0
    while ground - m * ppm > 20:
        y = round(ground - m * ppm)
        d.text((10, y - 30), f"{m} m", fill=(40, 40, 40), font=f)
        m += 1

    # Colours of the creatures: everything that is neither background nor the scale figure.
    crea = ~bgmask
    crea[:, : x1 + 10] = False
    sw = swatches(a, crea)

    # Caption band.
    band_h = 300
    sheet = Image.new("RGB", (w, h + band_h), (28, 30, 34))
    sheet.paste(im, (0, 0))
    d = ImageDraw.Draw(sheet)
    y = h + 18
    text_w = w - 28 - 6 * 118 - 60
    title_f = font(40, True)
    while d.textlength(spec["title"], font=title_f) > text_w and title_f.size > 26:
        title_f = font(title_f.size - 2, True)
    d.text((28, y), spec["title"], fill=(240, 236, 226), font=title_f)
    yy = y + 56
    for line in wrap(d, spec["figures"], font(25), text_w):
        d.text((28, yy), line, fill=(214, 208, 196), font=font(25))
        yy += 32
    for line in wrap(d, "Where: " + spec["level"], font(21), text_w) + wrap(d, "Bible: " + spec["bible"], font(21), text_w):
        d.text((28, yy + 4), line, fill=(170, 168, 160), font=font(21))
        yy += 28
    d.text((28, h + band_h - 34), "Solvane concept sheet · grid 0.5 m, measured from the 1.80 m silhouette · sizes as drawn · "
           "generated (Meta Muse), not canonical until the owning chapter links it",
           fill=(120, 120, 116), font=font(18))
    sx = w - 28 - 6 * 118
    for i, (col, _) in enumerate(sw[:6]):
        bx = sx + i * 118
        d.rectangle([bx, y + 4, bx + 104, y + 94], fill=col, outline=(90, 90, 90))
        d.text((bx + 4, y + 102), "#%02X%02X%02X" % col, fill=(214, 208, 196), font=font(19))
    out = Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out, quality=88, optimize=True)
    return {"id": sheet_id, "px_per_m": round(ppm, 1), "silhouette_px": [x0, top, x1, ground],
            "swatches": ["#%02X%02X%02X" % c for c, _ in sw]}


if __name__ == "__main__":
    print(json.dumps(build(sys.argv[1], sys.argv[2], sys.argv[3])))

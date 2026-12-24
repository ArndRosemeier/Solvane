#!/usr/bin/env python3
"""Look for hard cuts in tiling texture sets. Optional: nothing runs it by itself.

    python3 tools/texture_seams.py [<set> ...] [--sheet seams.jpg] [--over 2.5]

Without names it takes every set of `calibration/assets/textures`. For each it compares the step
between two neighbouring rows (and columns) at the places where a tool may have cut the picture
with the usual step in that set:

    edge    where the picture meets its own repeat
    middle  halfway along a side, near the edge (the border of a shifted copy)

A high number at the edge can be a real joint that lies there: masonry often has one. So look at
the sheet: it shows each set found moved by a quarter and a half, the middle cut at two thirds of
the height and the edges as a cross.
"""
import argparse
import os

import numpy as np
from PIL import Image, ImageDraw

HOME = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "calibration", "assets", "textures")


def steps(name):
    """The worst step at the edges and at the middle of the sides, against the usual one."""
    a = np.asarray(Image.open(os.path.join(HOME, name, "albedo.png")).convert("RGB"), dtype=np.float32)
    edge = middle = 0.0
    for b in (a, a.swapaxes(0, 1)):
        n, w = b.shape[0], max(b.shape[1] // 24, 8)
        d = np.abs(b - np.roll(b, 1, 0)).sum(2)
        usual = lambda part: float(np.median(part.mean(1))) + 1e-3
        edge = max(edge, float(d[0].mean()) / usual(d))
        for side in (d[:, :w], d[:, -w:]):
            middle = max(middle, float(side[n // 2].mean()) / usual(side))
    return edge, middle


def moved(name, size):
    a = np.asarray(Image.open(os.path.join(HOME, name, "albedo.png")).convert("RGB"))
    n, w = a.shape[:2]
    a = Image.fromarray(np.roll(a, (n // 4, w // 2), (0, 1)))
    return a.crop((w // 8, n // 4, w - w // 8, n)).resize((size, size), Image.LANCZOS)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("sets", nargs="*")
    ap.add_argument("--sheet", help="write a picture of what was found here")
    ap.add_argument("--over", type=float, default=2.5, help="report steps this many times the usual one")
    args = ap.parse_args()
    every = sorted(s for s in os.listdir(HOME) if os.path.exists(os.path.join(HOME, s, "albedo.png")))
    names = args.sets or every
    found = [(s, *steps(s)) for s in names]
    found = sorted((f for f in found if max(f[1:]) > args.over), key=lambda f: -max(f[1:]))
    for name, edge, middle in found:
        print(f"{name:26} edge {edge:4.1f}  middle {middle:4.1f}")
    print(f"{len(found)} of {len(names)} sets have a step over {args.over}")
    if args.sheet and found:
        size, across = 300, 6
        sheet = Image.new("RGB", (across * size, (len(found) + across - 1) // across * size))
        draw = ImageDraw.Draw(sheet)
        for i, (name, *_) in enumerate(found):
            x, y = i % across * size, i // across * size
            sheet.paste(moved(name, size - 4), (x, y))
            draw.rectangle((x, y, x + 8 * len(name), y + 14), fill=0)
            draw.text((x + 3, y + 1), name, fill=(255, 255, 0))
        sheet.save(args.sheet, quality=88)


if __name__ == "__main__":
    main()

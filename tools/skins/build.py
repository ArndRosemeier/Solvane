#!/usr/bin/env python3
"""Make assets/metahuman/skins/ from a MetaHuman data folder (Actors'
metahuman-data release, unpacked): every skin data/looks/skins.json names and
every people base's own, at the game's 512 texels.

  <id>.webp    the colour, brought to one common tone (a skin lays its marks
               over the people's own colour, never a tone of its own)
  <id>_n.webp  the relief: the normal's x on the left, its y on the right, in
               grey, because WebP keeps grey sharp and colour at half size

Usage: python3 tools/skins/build.py <data folder>
"""
import glob
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/metahuman/skins"
SIDE = 512
# Cheeks and brow, clear of the eyes, the lips and a beard.
PLAIN = (slice(int(0.44 * SIDE), int(0.50 * SIDE)), slice(int(0.30 * SIDE), int(0.70 * SIDE)))
TONE = np.array([157.0, 104.0, 79.0])


def small(path):
    return Image.open(path).convert("RGB").resize((SIDE, SIDE), Image.BOX)


def main():
    source = Path(sys.argv[1]) / "skins"
    skins = json.loads((ROOT / "data/looks/skins.json").read_text())
    ids = {i for body in "fm" for age in ("young", "old") for i in skins[body][age]}
    for look in glob.glob(str(ROOT / "assets/metahuman/peoples/*/look.json")):
        ids.add(json.loads(Path(look).read_text())["spec"]["skin"]["texture"])
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.webp"):
        if old.stem.removesuffix("_n") not in ids:
            old.unlink()
    for i in sorted(ids):
        colour = np.asarray(small(source / f"{i}.webp")).astype(np.float32)
        colour *= TONE / np.median(colour[PLAIN].reshape(-1, 3), axis=0)
        Image.fromarray(colour.clip(0, 255).round().astype(np.uint8)).save(
            OUT / f"{i}.webp", quality=90, method=6)
        normal = np.asarray(small(source / f"{i}_n.webp"))
        Image.fromarray(np.hstack([normal[..., 0], normal[..., 1]])).save(
            OUT / f"{i}_n.webp", quality=90, method=6)
    size = sum(p.stat().st_size for p in OUT.glob("*.webp"))
    print(f"{len(ids)} skins, {size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()

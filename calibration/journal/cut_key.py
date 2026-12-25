#!/usr/bin/env python3
"""Cut the etching of the Loom-Key into its four pieces and a faint trace of
the whole, all on one sheet size: game/ui/img/loom_key/*.webp.

    python3 -B calibration/journal/cut_key.py
"""
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
OUT = HERE.parents[1] / "game/ui/img/loom_key"
INK = (92, 38, 12)

paper = np.asarray(Image.open(HERE / "loom_key_etching.webp").convert("L")).astype(np.float32)
# The page blends in linear light, which thins fine lines: the power gives them back.
ink = np.clip((248 - paper) / 225, 0, 1) ** 0.38
ys, xs = np.where(ink > 0.5)
box = (xs.min() - 8, ys.min() - 8, xs.max() + 9, ys.max() + 9)

y, x = np.mgrid[0 : ink.shape[0], 0 : ink.shape[1]]
x, y = x - 512, y
# The collar's scrolls reach up beside the bow's ring; the tail hangs over the bit.
beside_ring = (y > 389) & ((x / 161) ** 2 + ((y - 313) / 135) ** 2 > 1) & (abs(x) > 34)
tail = (y > 1150) & (y < 1245) & (x < -34)
bow = (y < 444) & ~beside_ring
bit = (y >= 1216) & ~tail
shaft = ((y >= 721) & (y < 1216)) | tail
collar = ~bow & ~bit & ~shaft


def save(name, mask, strength):
    sheet = np.zeros((*ink.shape, 4), np.uint8)
    sheet[..., :3] = INK
    sheet[..., 3] = ink * mask * strength * 255
    im = Image.fromarray(sheet).crop(box)
    im.resize((im.width * 3 // 4, im.height * 3 // 4), Image.LANCZOS).save(OUT / f"{name}.webp", quality=90, method=6)


OUT.mkdir(parents=True, exist_ok=True)
save("seal_of_the_forge", bit, 1)
save("seal_of_the_fang", shaft, 1)
save("seal_of_the_conclave", collar, 1)
save("seal_of_the_crown", bow, 1)
save("trace", True, 0.5)

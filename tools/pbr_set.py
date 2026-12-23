#!/usr/bin/env python3
"""Pack the maps of an image-to-material model into a tiling texture set of the game.

    python tools/pbr_set.py <maps dir> <set dir> --mean 150,120,96 [--rough 0.85,0.08] [--relief 1.3] [--size 512]

<maps dir> holds basecolor.png, normal.png (+y up the image), height.png and roughness.png, already
tiling (fal.ai Patina gives them so). Use this instead of `texture_maps.py` when a surface has stones
or planks: that tool lays a photo over itself to make it tile and can cut stones in half at the splice.

Writes albedo.png, normal.png (height in alpha) and orm.png, the layout of `texture_maps.py`, and
source.jpg, the picture before it was evened out. `--mean` is the sRGB colour the set averages to.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image
from texture_maps import blur

LUMA = np.array([0.2126, 0.7152, 0.0722])


def main():
    pair = lambda s: [float(v) for v in s.split(",")]
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("maps", type=Path)
    ap.add_argument("out", type=Path)
    ap.add_argument("--mean", type=pair, required=True)
    ap.add_argument("--rough", type=pair, default=[0.85, 0.08], help="mean and spread; models guess the level badly")
    ap.add_argument("--relief", type=float, default=1.3, help="how steep the relief is, 1 as in the maps")
    ap.add_argument("--size", type=int, default=512)
    a = ap.parse_args()

    def read(name, mode):
        im = Image.open(a.maps / f"{name}.png").convert(mode).resize((a.size, a.size), Image.LANCZOS)
        return np.asarray(im, dtype=np.float64) / 255

    lin = read("basecolor", "RGB") ** 2.2
    lum = lin @ LUMA
    lin *= ((lum.mean() / np.maximum(blur(lum, a.size / 6), 1e-4)) ** 0.6)[..., None]
    want = (np.array(a.mean) / 255) ** 2.2
    for _ in range(4):  # clipping moves the mean a little
        lin = np.clip(lin * want / np.maximum(lin.mean((0, 1)), 1e-4), 0, 1)

    n = read("normal", "RGB") * 2 - 1
    n[..., :2] *= a.relief
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-4)
    height = read("height", "L")
    lo, hi = np.percentile(height, [1, 99])
    height = np.clip((height - lo) / max(hi - lo, 1e-3), 0, 1)
    # Joints see less of the sky than the stones round them.
    hollow = sum(np.maximum(blur(height, s) - height, 0) for s in (a.size / 128, a.size / 40))
    occlusion = np.clip(1 - 1.1 * hollow, 0.3, 1)
    rough = read("roughness", "L")
    rough = np.clip(a.rough[0] + (rough - rough.mean()) / max(rough.std(), 1e-3) * a.rough[1] / 2, 0.3, 1)

    a.out.mkdir(parents=True, exist_ok=True)
    q = lambda x: np.clip(np.round(x * 255), 0, 255).astype(np.uint8)
    Image.fromarray(q(lin ** (1 / 2.2))).save(a.out / "albedo.png")
    Image.fromarray(np.dstack([q(n * 0.5 + 0.5), q(height)]), "RGBA").save(a.out / "normal.png")
    Image.fromarray(np.dstack([q(occlusion), q(rough), np.zeros_like(q(height))])).save(a.out / "orm.png")
    Image.open(a.maps / "basecolor.png").convert("RGB").save(a.out / "source.jpg", quality=90)
    print(a.out, sum(f.stat().st_size for f in a.out.iterdir()) // 1024, "KB")


if __name__ == "__main__":
    main()

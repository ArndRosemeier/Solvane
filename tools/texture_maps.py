#!/usr/bin/env python3
"""Turn one generated texture photo into a tiling texture set Engine can use.

    python tools/texture_maps.py <photo> <out_dir> [--size 1024] [--relief-blur 40] [--bump 6]

Writes into <out_dir>:
    albedo.png   colour, made to tile, broad baked shading taken out
    normal.png   tangent-space normal (rgb, +y up the image, glTF) and height (a, 0 deepest)
    orm.png      occlusion (r) and roughness (g); metallic (b) 0

Height comes from brightness with the broad shading removed: in photos of
stone the faces are lighter than the joints and the shadowed gaps. The
layout matches engine::texgen::TextureLayer, so a game builds the set with
TextureLayer { albedo, normal, orm, .. } and applies it like a texgen layer.
"""
import argparse
import os

import numpy as np
from PIL import Image


def blur(a, sigma):
    """Gaussian blur that wraps around the edges (the texture tiles)."""
    h, w = a.shape[:2]
    fy = np.fft.fftfreq(h)[:, None]
    fx = np.fft.fftfreq(w)[None, :]
    g = np.exp(-2 * (np.pi * sigma) ** 2 * (fx ** 2 + fy ** 2))
    if a.ndim == 3:
        return np.stack([np.real(np.fft.ifft2(np.fft.fft2(a[..., c]) * g)) for c in range(a.shape[2])], -1)
    return np.real(np.fft.ifft2(np.fft.fft2(a) * g))


def seamless(a, band):
    """Hide the edges: near them use the image shifted by half (whose own
    edges come from the middle and so meet), in the middle the original."""
    h, w = a.shape[:2]
    rolled = np.roll(a, (h // 2, w // 2), (0, 1))
    ys = np.minimum(np.arange(h), h - 1 - np.arange(h)) / (band * h)
    xs = np.minimum(np.arange(w), w - 1 - np.arange(w)) / (band * w)
    m = np.clip(np.minimum(ys[:, None], xs[None, :]), 0, 1)
    m = m * m * (3 - 2 * m)
    return a * m[..., None] + rolled * (1 - m[..., None]) if a.ndim == 3 else a * m + rolled * (1 - m)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("photo")
    ap.add_argument("out")
    ap.add_argument("--size", type=int, default=1024)
    ap.add_argument("--relief-blur", type=float, default=40, help="pixels: features wider than this are not relief")
    ap.add_argument("--bump", type=float, default=6, help="normal strength")
    ap.add_argument("--band", type=float, default=0.1, help="share of the edge blended to tile")
    args = ap.parse_args()

    img = Image.open(args.photo).convert("RGB").resize((args.size, args.size), Image.LANCZOS)
    rgb = np.asarray(img, dtype=np.float64) / 255.0
    rgb = seamless(rgb, args.band)

    lin = rgb ** 2.2
    lum = lin @ np.array([0.2126, 0.7152, 0.0722])
    # Broad shading (a lighter corner, a dark band) is lighting, not colour.
    broad = blur(lum, args.size / 6)
    flat = lin * (np.mean(lum) / np.maximum(broad, 1e-4))[..., None] ** 0.6
    albedo = np.clip(flat, 0, 1) ** (1 / 2.2)

    # Height: brightness relative to its surroundings.
    local = lum - blur(lum, args.relief_blur)
    lo, hi = np.percentile(local, [2, 98])
    height = np.clip((local - lo) / max(hi - lo, 1e-6), 0, 1)
    height = blur(height, 1.0)

    # Normal from the height's slope (wrapping); rows run down the image.
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * 0.5
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * 0.5
    n = np.stack([-dx * args.bump, dy * args.bump, np.ones_like(height)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)

    occlusion = 0.55 + 0.45 * np.clip(blur(height, 3) * 1.4, 0, 1)
    roughness = 0.8 + 0.15 * (1 - height)

    os.makedirs(args.out, exist_ok=True)
    q = lambda a: np.clip(np.round(a * 255), 0, 255).astype(np.uint8)
    Image.fromarray(q(albedo)).save(os.path.join(args.out, "albedo.png"))
    Image.fromarray(np.dstack([q(n * 0.5 + 0.5), q(height)]), "RGBA").save(os.path.join(args.out, "normal.png"))
    Image.fromarray(np.dstack([q(occlusion), q(roughness), np.zeros_like(q(height))])).save(os.path.join(args.out, "orm.png"))
    print(args.out)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Turn one generated texture photo into a tiling texture set Engine can use.

    python tools/texture_maps.py <photo> <out_dir> [--size 1024] [--relief-blur 40] [--bump 6]

Writes into <out_dir>:
    albedo.png   colour, made to tile, broad baked shading taken out
    normal.png   tangent-space normal (rgb, +y up the image, glTF) and height (a, 0 deepest)
    orm.png      occlusion (r) and roughness (g); metallic (b) 0

Height comes from brightness with the broad shading removed: in photos of
stone the faces are lighter than the joints and the shadowed gaps. The
layout matches engine::texgen::TextureLayer: a game loads the folder with
TextureLayer::load(out_dir, tile_metres) and applies it like a texgen layer.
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


def _cut(cost):
    """Cheapest top-to-bottom path through `cost` (rows x cols), one column
    per row, moving at most one column a row. Returns the column per row."""
    h, w = cost.shape
    acc = cost.copy()
    for y in range(1, h):
        prev = acc[y - 1]
        left = np.concatenate([[np.inf], prev[:-1]])
        right = np.concatenate([prev[1:], [np.inf]])
        acc[y] += np.minimum(np.minimum(left, prev), right)
    path = np.empty(h, dtype=int)
    path[-1] = int(np.argmin(acc[-1]))
    for y in range(h - 2, -1, -1):
        x = path[y + 1]
        lo, hi = max(x - 1, 0), min(x + 2, w)
        path[y] = lo + int(np.argmin(acc[y, lo:hi]))
    return path


def seamless(a, band):
    """Make the image tile: left to right first, then top to bottom. One way at a time,
    because the shifted copy laid over an edge has an edge of its own in its middle.
    Shifted both ways at once, that one cut across the sides of nearly every set."""
    for _ in range(2):
        a = _joined(a, band).swapaxes(0, 1)
    return a


def _joined(a, band):
    """`a` with its left edge meeting its right one. Near them stands the image shifted
    by half its width (whose edges come from the middle and so meet), elsewhere the
    original. Detail switches along the path where the two differ least (through mortar
    joints and cracks, as in image quilting), tone over the whole band."""
    h, w = a.shape[:2]
    rolled = np.roll(a, w // 2, 1)
    b = max(int(band * w), 4)
    # The path runs through three copies above each other: the middle one meets itself.
    cost = np.concatenate([((a - rolled) ** 2).sum(-1)] * 3)
    left = _cut(cost[:, b // 2: b * 2])[h: 2 * h] + b // 2
    right = _cut(cost[:, w - b * 2: w - b // 2])[h: 2 * h] + w - b * 2
    xs = np.arange(w)[None, :]
    inside = (xs > left[:, None]) & (xs < right[:, None])
    sharp = np.clip(blur(inside.astype(np.float64), 1.5), 0, 1)[..., None]
    t = np.clip((np.minimum(xs[0], w - 1 - xs[0]) - b * 0.25) / (b * 2), 0, 1)
    wide = (t * t * (3 - 2 * t))[None, :, None]
    tone, tone_rolled = _tone(a, b / 2), np.roll(_tone(a, b / 2), w // 2, 1)
    detail = (a - tone) * sharp + (rolled - tone_rolled) * (1 - sharp)
    return detail + tone * wide + tone_rolled * (1 - wide)


def _tone(a, sigma):
    """`a` blurred, with nothing of the far edge in it (mirrored there, not wrapped)."""
    h, w = a.shape[:2]
    m = np.concatenate([a, a[::-1]], 0)
    return blur(np.concatenate([m, m[:, ::-1]], 1), sigma)[:h, :w]


def meet(a, band):
    """Make a photo tile whose lines meet across its edges already (courses, planks,
    straps): only the tone is evened out, over `band` of the picture at each edge.
    `seamless` lays a shifted copy over the edges and cuts such lines apart."""
    for _ in range(2):
        w = a.shape[1]
        step = a[:, :3].mean(1) - a[:, -3:].mean(1)
        # The step's fine part belongs to what crosses the edge, not to the light.
        step = blur(step[:, None], 4.0)[:, 0]
        t = np.linspace(1, 0, max(int(w * band), 4))
        ease = t * t * (3 - 2 * t) * 0.5
        ramp = np.zeros(w)
        ramp[: len(t)] = -ease
        ramp[-len(t):] = ease[::-1]
        a = (a + step[:, None] * ramp[None, :, None]).swapaxes(0, 1)
    return a


def overlapped(a, band):
    """Make the image tile and keep its own layout: the last rows are laid over
    the first ones (then the columns) and cut along the path where they differ
    least. For a wall with beds, courses or a painted band, which `seamless`
    would move by half a tile against itself. The image comes out smaller."""
    for _ in range(2):
        b = max(int(band * a.shape[0]), 8)
        n = a.shape[0] - b
        head, tail = a[:b], a[n:]
        path = _cut(((head - tail) ** 2).sum(-1).T)
        soft = max(b / 10, 2)
        k = np.clip((np.arange(b)[:, None] - path[None, :]) / soft + 0.5, 0, 1)[..., None]
        a = np.concatenate([tail * (1 - k) + head * k, a[b:n]]).transpose(1, 0, 2)
    return a


def calm(lin, size, k):
    """Even out patches a few tens of pixels wide and pull the outliers (a white curl of
    bark, a black char) towards the rest: what the eye finds again in every repeat."""
    lum = lin @ np.array([0.2126, 0.7152, 0.0722])
    mid = blur(lum, size / 24)
    out = lin * (np.mean(lum) / np.maximum(mid, 1e-4))[..., None] ** (0.7 * k)
    lum2 = out @ np.array([0.2126, 0.7152, 0.0722])
    # Soft limit in log brightness: within about two deviations nothing changes.
    lg = np.log(np.maximum(lum2, 1e-4))
    m, sd = np.mean(lg), np.std(lg)
    lim = sd * (2.6 - 1.2 * k)
    soft = m + lim * np.tanh((lg - m) / lim)
    return out * np.exp(soft - lg)[..., None]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("photo")
    ap.add_argument("out")
    ap.add_argument("--size", type=int, default=1024)
    ap.add_argument("--relief-blur", type=float, default=40, help="pixels: features wider than this are not relief")
    ap.add_argument("--bump", type=float, default=6, help="normal strength")
    ap.add_argument("--band", type=float, default=0.1, help="share of the edge blended to tile (0: the photo tiles already)")
    ap.add_argument(
        "--meet",
        action="store_true",
        help="the photo's lines meet across its edges (look at it moved by half first): only even out "
        "the tone there. For masonry, planks and anything with long lines",
    )
    ap.add_argument(
        "--overlap",
        action="store_true",
        help="tile by laying the edges over each other, for walls with beds or courses that must stay level (use --band 0.16)",
    )
    ap.add_argument(
        "--calm",
        type=float,
        default=0.0,
        help="0..1: also even out light and dark patches a few tens of pixels wide and tame the "
        "brightest and darkest specks, so a busy set does not show where it repeats",
    )
    ap.add_argument("--grey", type=float, default=0.0, help="0..1: take this share of the colour out, for a set the game tints")
    args = ap.parse_args()

    img = Image.open(args.photo).convert("RGB")
    if args.overlap:
        whole = overlapped(np.asarray(img, dtype=np.float32), args.band)
        img = Image.fromarray(np.clip(whole, 0, 255).astype(np.uint8))
    img = img.resize((args.size, args.size), Image.LANCZOS)
    rgb = np.asarray(img, dtype=np.float64) / 255.0
    if args.meet:
        rgb = np.clip(meet(rgb, args.band), 0, 1)
    elif args.band > 0 and not args.overlap:
        rgb = np.clip(seamless(rgb, args.band), 0, 1)

    lin = rgb ** 2.2
    lum = lin @ np.array([0.2126, 0.7152, 0.0722])
    # Broad shading (a lighter corner, a dark band) is lighting, not colour.
    broad = blur(lum, args.size / 6)
    flat = lin * (np.mean(lum) / np.maximum(broad, 1e-4))[..., None] ** 0.6
    if args.calm > 0:
        flat = calm(flat, args.size, args.calm)
    if args.grey > 0:
        flat += ((flat @ np.array([0.2126, 0.7152, 0.0722]))[..., None] - flat) * args.grey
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

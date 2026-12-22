#!/usr/bin/env python3
"""Paint the strand maps every head of hair shares: assets/hair/*.png.

The hair files carry the older, smoother atlas of atlas.py with the same
layout (U across a lock, V along it, four locks side by side and the last
eighth for flyaways), so the game lays these over it while dressing
(game/src/portrait/strands.rs) and no hair file has to be baked anew.

Here a lock is made of single strands: each has its own path, width, shade,
length and depth, the lower ones darker, with gaps between them. Neutral
grey, so a dye keeps its hue.

  lock.png    colour and coverage of the cards
  core.png    the closed layer under them; its coverage says which strand is
              the last to go where the layer thins out (the hairline)
  relief.png  normal map of the strands
  orm.png     occlusion, roughness, metal

Usage: python3 tools/hair/strands.py
"""
from pathlib import Path

import numpy as np
from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "assets/hair"
SIDE = 512
FINE = 2  # painted at twice the size
N = SIDE * FINE


class Sheet:
    def __init__(self):
        self.height = np.full((N, N), -1.0, np.float32)
        self.shade = np.zeros((N, N), np.float32)
        self.rank = np.zeros((N, N), np.float32)
        self.cover = np.zeros((N, N), bool)

    def strand(self, x, width, depth, shade, rank, first, last, wrap):
        """`x`: the strand's middle on every row."""
        rows = np.arange(max(first, 0), min(last, N))
        # A strand thins towards both ends.
        ends = np.minimum(rows - first, last - rows) / (0.10 * N)
        half = width * 0.5 * np.clip(0.35 + 0.65 * ends, 0.35, 1.0)
        for off in range(-int(width) - 1, int(width) + 2):
            col = np.floor(x[rows]).astype(int) + off
            across = (col + 0.5 - x[rows]) / half
            ok = np.abs(across) < 1
            if not wrap:
                ok &= (col >= 0) & (col < N)
            r, c, a = rows[ok], col[ok] % N, across[ok]
            z = depth + 0.35 * np.sqrt(1 - a * a)
            top = z > self.height[r, c]
            r, c, z = r[top], c[top], z[top]
            self.height[r, c] = z
            self.shade[r, c] = shade
            self.rank[r, c] = rank
            self.cover[r, c] = True


def paint(rng, sheet, left, wide, count, reach, closed):
    """One lock: `wide` texels from `left`, its strands ending up to `reach` short."""
    y = np.arange(N) / N * 2 * np.pi
    sway = 0.045 * np.sin(y + rng.uniform(0, 6.3)) + 0.02 * np.sin(2 * y + rng.uniform(0, 6.3))
    tufts = rng.uniform(0.05, 0.95, 9)
    for k in range(count):
        depth = rng.random()
        at = rng.random()
        # Strands lean together into tufts, more so the higher they lie.
        tuft = tufts[np.argmin(abs(tufts - at))]
        pull = 0.35 * depth * (0.5 + 0.5 * np.cos(y + tuft * 9))
        own = 0.012 * np.sin(y * rng.integers(1, 4) + rng.uniform(0, 6.3))
        path = at + (tuft - at) * pull + sway * (0 if closed else 1) + own
        edge = 1.0 if closed else min(at, 1 - at) * 2
        short = reach * (0.25 + 0.75 * rng.random()) * (1.35 - 0.6 * edge)
        first, last = (-N, 2 * N) if closed else (int(short * N), int((1 - short * rng.uniform(.6, 1.3)) * N))
        width = rng.uniform(2.6, 5.6) * (1.25 - 0.5 * depth)
        shade = (0.34 + 0.56 * depth) * rng.uniform(0.78, 1.2)
        sheet.strand(left + path * wide, width, depth, shade, rng.random(), first, last, closed)


def small(a):
    return a.reshape(SIDE, FINE, SIDE, FINE).mean((1, 3))


def relief(height):
    # Light rolls over a tuft as well as over a strand, so soften a little.
    h = height
    for axis in (0, 1):
        h = (np.roll(h, 1, axis) + 2 * h + np.roll(h, -1, axis)) / 4
    dx = np.roll(h, -1, 1) - np.roll(h, 1, 1)
    dy = np.roll(h, -1, 0) - np.roll(h, 1, 0)
    n = np.stack([-0.9 * dx, -0.9 * dy, np.ones_like(h)], -1)
    n = np.stack([small(n[..., i]) for i in range(3)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def save(name, channels):
    data = np.stack(np.broadcast_arrays(*channels), -1)
    Image.fromarray(np.clip(np.rint(data), 0, 255).astype(np.uint8)).save(OUT / name)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(20261222)
    core = Sheet()
    for i in range(4):
        paint(rng, core, i * N / 4, N / 4, 420, 0, True)
    core.height = np.maximum(core.height, 0)
    core.shade = np.where(core.cover, core.shade, 0.4)
    locks = Sheet()
    for i in range(3):
        paint(rng, locks, (i + 0.03) * N / 4, N / 4 * 0.94, 260, 0.11, False)
    paint(rng, locks, 3.03 * N / 4, N / 8 * 0.94, 130, 0.11, False)
    paint(rng, locks, 3.55 * N / 4, N / 8 * 0.86, 26, 0.24, False)

    cover = small(locks.cover.astype(np.float32))
    # Behind an open texel lies what a smaller picture of it should blend to.
    shade = np.where(locks.cover, locks.shade, core.shade)
    light = small(shade)
    grey = lambda s: 255 * np.clip(s, 0, 1) ** (1 / 1.25)
    save("lock.png", (*[grey(light)] * 3, 255 * np.clip(cover * 1.5, 0, 1)))
    last = small(core.rank)
    save("core.png", (*[grey(small(core.shade) * 0.86)] * 3, 255 * (0.34 + 0.66 * last)))
    height = np.where(locks.cover, locks.height, core.height)
    save("relief.png", [127.5 + 127.5 * c for c in np.moveaxis(relief(height), -1, 0)])
    deep = small(np.clip(height, 0, 1.35) / 1.35)
    save("orm.png", (150 + 105 * deep, 178 - 40 * deep, 0 * deep))
    print({p.name: p.stat().st_size for p in sorted(OUT.glob("*.png"))})
    print("mean light", grey(light)[:, :448].mean(), "covered", (cover > .4)[:, :448].mean())


if __name__ == "__main__":
    main()

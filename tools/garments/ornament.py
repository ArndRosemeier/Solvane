"""Ornament for the higher tiers: gilded borders and emblems on a finished garment.

    ornament.py shoot <id>... --work <folder>   three views of the piece, to paint on
    ornament.py keep <id>... --work <folder>    the painted green of <id>.painted.*, kept as ornament/<id>.png

Between the two the image model paints the ornament in pure green on that same
picture (the prompts are in ornament/README.md), so it follows the real shape.
`tailor.py` lays the kept picture back on the piece as the third channel of its
dye mask. The game shows it in the trim's colour on tiers that say `ornate`.
"""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter

from tailor import HERE, OUT, Rays, load_raw, sample, texel_map, unit, vertex_normals, weld_normals

KEPT = HERE / "ornament"
SIDE, HIGH = 640, 1280  # one view in the picture
# The way each view looks, and which way is right in it.
VIEWS = [((0, 0, -1), (1, 0, 0)), ((-1, 0, 0), (0, 0, -1)), ((0, 0, 1), (-1, 0, 0))]


class Piece:
    def __init__(self, name):
        made = load_raw(OUT / f"{name}.glb")
        self.__dict__ |= made
        welded, tris = weld_normals(self.points, self.tris)
        self.normals = np.zeros_like(self.points)
        self.normals[self.tris] = vertex_normals(welded, tris)[tris]
        self.rays = Rays(self.points, self.tris)
        low, high = self.points.min(0), self.points.max(0)
        self.middle = (low + high) / 2
        size = high - low
        self.metre = min(SIDE * 0.92 / max(size[0], size[2]), HIGH * 0.92 / size[1])

    def in_view(self, p, k):
        """Pixels of points in view `k` of the whole picture."""
        right = np.array(VIEWS[k][1], float)
        q = p - self.middle
        return np.stack([SIDE * (k + 0.5) + q @ right * self.metre, HIGH / 2 - q[:, 1] * self.metre], 1)

    def shoot(self):
        out = np.full((HIGH, SIDE * len(VIEWS), 3), 96, np.uint8)
        y, x = np.mgrid[0:HIGH, 0:SIDE]
        a = ((x.ravel() + 0.5 - SIDE / 2) / self.metre)[:, None]
        b = ((HIGH / 2 - y.ravel() - 0.5) / self.metre)[:, None]
        for k, (way, right) in enumerate(VIEWS):
            way, right = np.array(way, float), np.array(right, float)
            start = self.middle + a * right + b * np.array([0, 1.0, 0]) - way * 3
            hit, u, v, _ = self.rays.hit(start, np.tile(way, (len(start), 1)), 9)
            on = hit >= 0
            t, w = self.tris[hit[on]], np.stack([1 - u - v, u, v], 1)[on][..., None]
            n = unit((self.normals[t] * w).sum(1))
            light = 0.45 + 0.75 * np.abs(n @ unit(-way + right * -0.5 + np.array([0, 0.7, 0])))
            view = out[:, SIDE * k : SIDE * (k + 1)].reshape(-1, 3).copy()
            view[on] = np.clip(sample(self.albedo, (self.uv[t] * w).sum(1)) * light[:, None] * 1.25, 0, 255)
            out[:, SIDE * k : SIDE * (k + 1)] = view.reshape(HIGH, SIDE, 3)
        return out


def lay(name, size):
    """The kept ornament on the piece's own texture, 0 to 1 (none kept: None)."""
    file = KEPT / f"{name}.png"
    if not file.exists():
        return None
    piece = Piece(name)
    drawn = np.asarray(Image.open(file).convert("L"))[..., None].astype(np.float32) / 255
    face, share = texel_map(piece.uv, piece.tris, size)
    on = face >= 0
    t, w = piece.tris[face[on]], share[on][..., None]
    p, n = (piece.points[t] * w).sum(1), unit((piece.normals[t] * w).sum(1))
    value, weight = np.zeros(len(p)), np.full(len(p), 1e-6)
    for k, (way, _) in enumerate(VIEWS):
        back = -np.array(way, float)
        facing = np.clip(n @ back, 0, 1)
        blocked = piece.rays.hit(p + back * 0.003, np.tile(back, (len(p), 1)), 2)[0] >= 0
        weigh = np.where(blocked | (facing < 0.2), 0, facing**3)
        q = piece.in_view(p, k) / [SIDE * len(VIEWS), HIGH]
        value += sample(drawn, q)[:, 0] * weigh
        weight += weigh
    out = np.zeros((size, size), np.float32)
    out[on] = value / weight
    near = distance_transform_edt(~on, return_distances=False, return_indices=True)
    return out[near[0], near[1]]


def green(painted):
    """How surely each pixel is the green the ornament was painted in."""
    c = painted.astype(np.float32)
    more = c[..., 1] - np.maximum(c[..., 0], c[..., 2])
    return np.clip((more - 25) / 60, 0, 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", choices=["shoot", "keep"])
    parser.add_argument("ids", nargs="+")
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    for name in args.ids:
        if args.what == "shoot":
            Image.fromarray(Piece(name).shoot()).save(args.work / f"{name}.png")
            continue
        file = next(f for f in sorted(args.work.glob(f"{name}.painted.*")))
        painted = Image.open(file).convert("RGB")
        full = painted.resize((SIDE * len(VIEWS), HIGH), Image.LANCZOS)
        mask = gaussian_filter(green(np.asarray(full)), 0.7)
        KEPT.mkdir(exist_ok=True)
        small = Image.fromarray((mask * 255).astype(np.uint8)).resize((SIDE * len(VIEWS) // 2, HIGH // 2), Image.BOX)
        small.quantize(16).save(KEPT / f"{name}.png", optimize=True)
        print(f"{name}: {file.name} {painted.size}, ornament on {mask.mean():.1%} of the picture")


if __name__ == "__main__":
    main()

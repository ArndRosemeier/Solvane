"""Makes the beds of Saint Veyn's wards: a straw pallet on the floor, and somebody under the sheet.

    python3 tools/creatures/sickbed.py

It lies along z with its feet at +z, as nests with `gets_up` want it (docs/dungeons/nests.md).
Writes the props prop_sickbed.glb (with somebody in it) and prop_pallet.glb (empty, the sheet turned
back) to game/assets/props/veyn/, and game/assets/creatures/creature_sickbed.glb with a body
(thing_body.py). Needs numpy and Pillow, no Blender.
"""
import numpy as np
from PIL import Image

import shrouded
import thing_body

ROWS, COLS = 118, 64
HALF, LONG, PALLET = 0.5, 1.03, 0.17
TEXTURE = (512, 1024)


def soft(h, rounds):
    for _ in range(rounds):
        h = np.pad(h, 1, mode="edge")
        h = (h[:-2, 1:-1] + h[2:, 1:-1] + h[1:-1, :-2] + h[1:-1, 2:] + 4 * h[1:-1, 1:-1]) / 8
    return h


def under_sheet(x, z):
    """How high somebody on his back lifts a sheet above the pallet (m)."""
    at, wide, high = np.array(shrouded.FORM).T
    u = (z / 1.82) + 0.5
    w, h = np.interp(u, at, wide) * 1.12, np.interp(u, at, high) * 0.95
    inside = (u > 0) & (u < 1)
    lift = np.where(inside, h * np.sqrt(np.clip(1 - (x / w) ** 2, 0, 1)), 0)
    # One arm lies outside the body, under the cloth; the nose holds it up.
    arm = 0.075 * np.exp(-((x - 0.31 - 0.04 * z) / 0.05) ** 2) * ((z > -0.55) & (z < 0.2))
    lift = np.maximum(soft(lift, 5), soft(arm, 4))
    return lift + 0.035 * np.exp(-((u - .075) / .014) ** 2 - (x / .022) ** 2)


def shape(somebody):
    rng = np.random.default_rng(571 if somebody else 572)
    # Three rows and columns on each side go down over the edge.
    down = np.array([0, 0.45, 0.85])
    def axis(half, count):
        inner = np.linspace(-half, half, count - 6)
        return np.concatenate([np.full(3, -half), inner, np.full(3, half)]), np.concatenate([down, np.ones(count - 6), down[::-1]])
    (zs, dz), (xs, dx) = axis(LONG, ROWS), axis(HALF, COLS)
    zz, xx = np.meshgrid(zs, xs, indexing="ij")
    fall = np.minimum(dz[:, None], dx[None, :])
    lump = shrouded.noise(rng, zz.shape, (9, 5)) * 0.035 + shrouded.noise(rng, zz.shape, (22, 12)) * 0.016
    top = PALLET + lump
    if somebody:
        lift = under_sheet(xx, zz)
        near = np.clip(lift / 0.05, 0, 1)
        # The cloth hangs in folds from him to the edge.
        crease = np.sin(zz * 21 + 2 * np.sin(xx * 5) + 5 * np.abs(xx)) * 0.009 + np.sin(zz * 47 + xx * 9) * 0.004
        top = top * (1 - near) + (PALLET + 0.01) * near + lift + crease * np.clip(np.abs(xx) * 4, 0.15, 1)
    else:
        # A bolster, a hollow where he lay, the sheet turned back over the foot end.
        top = top + 0.09 * np.sqrt(np.clip(1 - ((zz + 0.82) / 0.17) ** 2, 0, 1)) * (np.abs(xx) < 0.42)
        top = top - 0.035 * np.exp(-(xx / 0.2) ** 2 - (zz / 0.7) ** 2)
        roll = np.clip(1 - ((zz - 0.5 - 0.12 * np.sin(xx * 5)) / 0.16) ** 2, 0, 1)
        heap = (zz > 0.42) * 0.03 + 0.045 * np.sqrt(roll)
        top = top + heap * (1 + 0.3 * np.sin(xx * 17 + zz * 6)) + (zz > 0.4) * 0.012 * np.sin(xx * 31 + zz * 13)
    top = soft(top, 1)
    y = np.maximum(top * fall, 0)
    out = (1 - fall) * (0.035 + 0.025 * np.sin(zz * 15) * np.cos(xx * 11))
    x = xx + out * np.sign(xx) * (dx[None, :] < 1)
    z = zz + out * np.sign(zz) * (dz[:, None] < 1)
    # The corners are rounded.
    r = 0.12
    cx, cz = np.clip(np.abs(x) - HALF + r, 0, None), np.clip(np.abs(z) - LONG + r, 0, None)
    far = np.hypot(cx, cz)
    pull = np.where((cx > 0) & (cz > 0) & (far > r), r / np.maximum(far, 1e-6), 1)
    x, z = np.sign(x) * (np.abs(x) - cx * (1 - pull)), np.sign(z) * (np.abs(z) - cz * (1 - pull))
    u = np.repeat(np.linspace(0, 1, ROWS)[:, None], COLS, 1)
    v = np.repeat(np.linspace(0, 1, COLS)[None, :], ROWS, 0)
    return np.stack([x, y, z], -1), u, v


def pictures(somebody):
    rng = np.random.default_rng(57 + somebody)
    w, h = TEXTURE
    v, u = np.meshgrid(np.linspace(0, 1, w), np.linspace(0, 1, h))
    noise = lambda a, b: shrouded.noise(rng, (h, w), (a, b))
    weave = np.sin(np.arange(w) * np.pi / 1.5)[None, :] * 0.5 + np.sin(np.arange(h) * np.pi / 1.5)[:, None] * 0.5
    blot = noise(14, 7) + 0.5 * noise(40, 20) + 0.25 * noise(150, 75)
    thread = noise(h // 2, 40) + noise(90, w // 2)
    linen = np.array([206, 200, 186.0])
    shade = 1 + 0.05 * weave + 0.12 * thread + 0.12 * blot
    base = np.broadcast_to(linen, (h, w, 3)).copy()
    # Ash settles low; the blight comes through as violet-grey rings.
    edge = np.clip(np.maximum(np.abs(v - 0.5) * 2, np.abs(u - 0.5) * 2) * 3.2 - 2.3 + blot * 0.8, 0, 1)
    base = base * (1 - 0.6 * edge[..., None]) + np.array([120, 112, 100.0]) * 0.6 * edge[..., None]
    for _ in range(9 if somebody else 5):
        cu, cv, r = rng.uniform(.12, .8), rng.uniform(.25, .75), rng.uniform(.03, .085)
        d = np.hypot((u - cu) * 2.06, v - cv) / r + blot * 0.9
        ring = np.exp(-((d - 1) / 0.16) ** 2) * 0.75 + np.clip(1 - d, 0, 1) ** 0.5 * 0.5
        base = base * (1 - ring[..., None]) + np.array([104, 88, 100.0]) * ring[..., None]
    if somebody:
        # The abbey's mark: a lavender band woven across the sheet at the chest.
        band = np.exp(-((u - 0.24) / 0.011) ** 4) + np.exp(-((u - 0.275) / 0.005) ** 4)
        base = base * (1 - 0.75 * band[..., None]) + np.array([126, 104, 158.0]) * 0.75 * band[..., None]
    else:
        # The ticking of the straw sack shows above the turned sheet.
        sack = u < 0.7
        stripe = (np.sin(v * np.pi * 34) > 0.55) & sack
        base = np.where(sack[..., None], base * np.array([0.86, 0.79, 0.62]), base)
        base = np.where(stripe[..., None], base * np.array([0.72, 0.7, 0.8]), base)
    albedo = Image.fromarray(np.clip(base * shade[..., None], 0, 255).astype("uint8"))
    high = soft(0.25 * weave + 0.8 * thread + 1.4 * blot, 1)
    dx, dy = np.gradient(high, axis=1) * 1.6, np.gradient(high, axis=0) * 1.6
    n = np.stack([-dx, -dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return albedo, Image.fromarray(((n * 0.5 + 0.5) * 255).astype("uint8"))


def normals(p):
    n = np.cross(np.gradient(p, axis=0), np.gradient(p, axis=1))
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    return n if n[p.shape[0] // 2, p.shape[1] // 2, 1] > 0 else -n


def main():
    for name, somebody in (("prop_sickbed", True), ("prop_pallet", False)):
        p, u, v = shape(somebody)
        thing_body.sheet(f"veyn/{name}", "sheet", p, normals(p), np.stack([v, u], -1), pictures(somebody), 0.94, __file__)
    thing_body.main("veyn/prop_sickbed", "creature_sickbed")


if __name__ == "__main__":
    main()

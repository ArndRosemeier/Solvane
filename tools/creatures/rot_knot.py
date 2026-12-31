"""Makes the knot of rotten roots out of which rot creeps over the floor: black roots that come up out
of the ground, wind round each other and go down again, with a wet split in the middle.

    python3 tools/creatures/rot_knot.py

It is the thing `rot_knot` of nests with `creeps` (docs/dungeons/creeping_rot.md). Writes the prop
game/assets/props/barrow/prop_rot_knot.glb and game/assets/creatures/creature_rot_knot.glb.
Needs numpy and Pillow, no Blender.
"""
import numpy as np
from PIL import Image

import shrouded
import thing_body

ROUND = 14
SIZE = 768
UP = np.array([0, 1.0, 0])


def smooth(points, n):
    """A Catmull-Rom line through `points`, `n` places on it."""
    p = np.concatenate([[2 * points[0] - points[1]], points, [2 * points[-1] - points[-2]]])
    out = []
    for s in np.linspace(0, len(points) - 1 - 1e-6, n):
        i, t = int(s), s % 1
        a, b, c, d = p[i:i + 4]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(out)


def root(rng, points, thick, n=34):
    """Rings along one root with lumps and grooves, closed at both ends: points and normals."""
    line = smooth(np.array(points, float), n)
    along = np.gradient(line, axis=0)
    along /= np.linalg.norm(along, axis=1, keepdims=True)
    side = np.cross(along, UP + .01)
    side /= np.maximum(np.linalg.norm(side, axis=1, keepdims=True), 1e-6)
    for i in range(1, n):  # it never turns over
        side[i] = side[i - 1] - along[i] * (side[i - 1] @ along[i])
        side[i] /= np.linalg.norm(side[i])
    top = np.cross(along, side)
    s = np.linspace(0, 1, n)[:, None]
    a = np.linspace(0, 2 * np.pi, ROUND + 1)[None]
    lump = 1 + .16 * np.sin(s * rng.uniform(16, 26) + rng.uniform(0, 6)) + .13 * np.cos(3 * a + s * 9 + rng.uniform(0, 6)) + .07 * np.cos(5 * a - s * 14)
    taper = np.interp(s, [0, .5, 1], [thick[0], thick[1], thick[2]])
    ends = np.clip(np.minimum(s, 1 - s) * 18, 0, 1) ** .5
    r = taper * lump * ends
    out = side[:, None] * np.cos(a)[..., None] + top[:, None] * np.sin(a)[..., None]
    p = line[:, None] + out * r[..., None]
    p[:, -1] = p[:, 0]
    return p, out


def form():
    rng = np.random.default_rng(594)
    parts = []
    # The knot itself: roots that wind once round it, each a little higher than the one before.
    for i in range(7):
        a0, wide, high = i * 2 * np.pi / 7 + rng.uniform(-.2, .2), rng.uniform(.3, .5), rng.uniform(.42, .86)
        turn = rng.choice([-1, 1]) * rng.uniform(1.9, 3.0)
        way = [(1.5, -.16, 0), (1.02, .05, .16), (.66, high * .6, .4), (wide, high, .66), (wide * .75, high * .82, .85), (.3, .1, 1.), (.2, -.2, 1.1)]
        pts = [(r * np.cos(a0 + turn * t), y, r * np.sin(a0 + turn * t)) for r, y, t in way]
        parts.append(root(rng, pts, (.05, rng.uniform(.13, .19), .1)))
    # Thin ones that run out over the floor and go under it.
    for i in range(9):
        a0, far = i * 2 * np.pi / 9 + rng.uniform(-.25, .25), rng.uniform(1.5, 2.1)
        bend = rng.uniform(-.5, .5)
        way = [(.35, .12, 0), (.8, .11, .3), (far * .72, .05, .7), (far, -.12, 1)]
        pts = [(r * np.cos(a0 + bend * t), y, r * np.sin(a0 + bend * t)) for r, y, t in way]
        parts.append(root(rng, pts, (.09, .06, .02), 22))
    # What swells in the middle.
    t = np.linspace(0, 1, 26)[:, None]
    a = np.linspace(0, 2 * np.pi, ROUND + 1)[None]
    r = .47 * np.sin(np.pi * np.clip(t * .98 + .01, 0, 1)) ** .7 * (1 + .1 * np.cos(4 * a + 5 * t))
    r[0] = r[-1] = 0
    p = np.stack([r * np.cos(a), .62 - .8 * t + 0 * a, r * np.sin(a)], -1)
    n = np.stack([np.cos(a) + 0 * t, 1.1 - 2.2 * t + 0 * a, np.sin(a) + 0 * t], -1)
    p[:, -1] = p[:, 0]
    parts.append((p, n / np.linalg.norm(n, axis=-1, keepdims=True)))
    uv, v0 = [], 0.
    for p, _ in parts:
        s = np.linspace(0, .32 if len(p) > 24 else .2, len(p))[:, None] + v0
        v0 = (v0 + .37) % .66
        uv.append(np.stack([np.broadcast_to(np.linspace(0, .42, ROUND + 1)[None] + v0 * .5, (len(p), ROUND + 1)), np.broadcast_to(s, (len(p), ROUND + 1))], -1))
    # One skin: between two parts lies nothing, because each of them ends in a point.
    rows = lambda x: np.concatenate(x)
    p, n, uv = rows([p for p, _ in parts]), rows([n for _, n in parts]), rows(uv)
    at = 0
    for q, _ in parts:
        p[at], p[at + len(q) - 1] = p[at].mean(0), p[at + len(q) - 1].mean(0)
        at += len(q)
    return p, n, uv


def pictures():
    rng = np.random.default_rng(31)
    size = (SIZE, SIZE)
    # Bark runs along the root (v), torn open here and there down to something wet.
    grain = shrouded.noise(rng, size, (26, 190)) + .7 * shrouded.noise(rng, size, (70, 330))
    blot = shrouded.noise(rng, size, (10, 12)) + .5 * shrouded.noise(rng, size, (36, 36))
    fine = shrouded.noise(rng, size, (280, 280))
    torn = np.clip(shrouded.noise(rng, size, (14, 60)) * 5 - .9, 0, 1)[..., None]
    base = np.array([52, 45, 37.0]) + (grain * 62 + blot * 30 + fine * 22)[..., None] * np.array([1, .9, .74])
    mould = np.clip(blot * 3 - .5, 0, 1)[..., None]
    base = base * (1 - .55 * mould) + np.array([112, 122, 78.0]) * .55 * mould
    base = base * (1 - torn) + np.array([84, 92, 40.0]) * torn
    high = 2.6 * grain + 1.2 * blot + .8 * fine - 1.6 * torn[..., 0]
    dx, dy = np.gradient(high, axis=1) * 2.6, np.gradient(high, axis=0) * 2.6
    n = np.stack([-dx, -dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return Image.fromarray(np.clip(base, 0, 255).astype("uint8")), Image.fromarray(((n * .5 + .5) * 255).astype("uint8"))


def main():
    p, n, uv = form()
    prop = thing_body.sheet("barrow/prop_rot_knot", "rotten_root", p, n, uv, pictures(), .42, __file__)
    thing_body.main("barrow/prop_rot_knot", "creature_rot_knot")
    print(len(p) * ROUND * 2, "triangles", prop.stat().st_size // 1024, "KB", p.reshape(-1, 3).min(0), p.reshape(-1, 3).max(0))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""The mushrooms of Lanterncap Wood that stand still: giants with lit gills, rings of small ones,
dead stalks with shelves of fungus, the mother's fan of gills, a rotten log and the growers' pots.

    python3 tools/mushroom_props.py

Writes game/assets/props/mushroom/*.glb (feet at the origin, front +z). Grown with the caps of
tools/creatures/cap_folk.py. Run tools/prop_feet.py afterwards. Needs numpy and Pillow."""
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent / "creatures"))
from cap_folk import Flesh, Y, attach, paint, panel  # noqa: E402
import thing_body  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "game/assets/props/mushroom"
TEAL = ((30, 118, 138), (196, 240, 232), (120, 236, 224), (176, 190, 164))
DEEP = ((34, 84, 132), (170, 214, 236), (128, 206, 240), (168, 178, 170))
AMBER = ((178, 112, 46), (244, 216, 160), (244, 196, 120), (196, 170, 128))
PALE = ((206, 200, 172), (250, 244, 220), (232, 226, 186), (190, 176, 140))


def warts(f, rng, n, top, up, r, high):
    """Scraps of the veil on a flat crown. (Without them its middle is too low a box to stop anybody.)"""
    up = up / np.linalg.norm(up)
    x = np.cross(up, [0, 0, 1])
    x /= np.linalg.norm(x)
    z = np.cross(x, up)
    for i in range(n):
        a, t = i * 2.4 + rng.uniform(-0.2, 0.2), 0.62 * math.sqrt((i + 0.3) / n)
        y = np.interp(t, [0, 0.12, 0.3, 0.5, 0.7], [1, 0.99, 0.93, 0.8, 0.57])
        size = rng.uniform(0.13, 0.22)
        at = top + (x * math.cos(a) + z * math.sin(a)) * t * r + up * (y * high - 0.03)
        f.cap(rng, at, size, rng.uniform(0.17, 0.26), 0, up=up, around=7, sag=0.5)


def giant(rng, high, wide, lean, dome, scraps=0):
    """A tree of a mushroom: `high` to the crown, `wide` across, with `scraps` of its veil on top."""
    f = Flesh()
    r, top = wide / 2, np.array([lean, high * (1 - 0.5 * dome), lean * 0.4])
    f.stem((0, -0.35, 0), top + Y * high * dome * 0.15, high * 0.085, high * 0.05, 0, 28, (-lean * 0.7, 0, lean * 0.5), high * 0.07, 22)
    tilt = np.array([lean * 0.08, 1, 0.06])
    f.cap(rng, top, r, high * 0.5 * dome, 0, up=tilt, around=112, sag=0.3)
    warts(f, rng, scraps, top, tilt, r, high * 0.5 * dome)
    # The torn veil round the stalk, and young ones that share its foot.
    f.cap(rng, np.array([0, high * 0.52, 0]) + top * [0.45, 0, 0.45] + np.array([-lean * 0.6, 0, lean * 0.45]), high * 0.105, high * 0.035, 0, around=36, sag=1.3)
    for i in range(6):
        a = i * 1.13 + rng.uniform(-0.3, 0.3)
        d, h = high * rng.uniform(0.15, 0.24), high * rng.uniform(0.06, 0.17)
        at = np.array([math.cos(a) * d, 0, math.sin(a) * d])
        out = np.array([math.cos(a), 0, math.sin(a)]) * h * 0.2
        f.stem(at - Y * 0.15, at + Y * h + out, h * 0.14, h * 0.09, 0, 10, bulb=h * 0.06)
        f.cap(rng, at + Y * h * 0.94 + out, h * 0.42, h * 0.34, 0, up=out * 2 + Y, around=26, sag=0.4)
    return f


def ring(rng, n, reach, high):
    """Small ones, the tall in the middle."""
    f = Flesh()
    for i in range(n):
        a, t = i * 2.4 + rng.uniform(-0.3, 0.3), math.sqrt((i + 0.4) / n)
        at = np.array([math.cos(a), 0, math.sin(a)]) * reach * t
        h = high * (1.05 - 0.7 * t) * rng.uniform(0.75, 1.2)
        out = np.array([math.cos(a), 0, math.sin(a)]) * h * 0.22 * t
        f.stem(at - Y * 0.08, at + Y * h + out, h * 0.09, h * 0.06, 0, 8, bulb=h * 0.05)
        f.cap(rng, at + Y * h * 0.92 + out, h * rng.uniform(0.3, 0.46), h * 0.3, 0, up=out * 2 + Y, around=22, sag=0.45)
    return f


def stump(rng, n, wide, high):
    """A dead stalk, broken off, that shelves of fungus climb."""
    f = Flesh()
    f.stem((0, -0.3, 0), (0.12, high, 0.05), wide * 0.2, wide * 0.15, 0, 22, (0.1, 0, -0.08), wide * 0.13, 14)
    f.cap(rng, np.array([0.12, high - 0.06, 0.05]), wide * 0.165, wide * 0.05, 0, up=(0.25, 1, 0.1), around=30, sag=0.4, torn=0.6)
    for i in range(n):
        t, a = i / max(n - 1, 1), i * 2.1 + rng.uniform(-0.4, 0.4)
        r = wide * 0.31 * (1 - 0.45 * t) * rng.uniform(0.8, 1.1)
        out = np.array([math.cos(a), 0, math.sin(a)])
        at = out * wide * (0.2 - 0.03 * t) + Y * (0.35 + (high - 0.6) * t)
        f.cap(rng, at, r, r * 0.3, 0, up=out * 0.14 + Y, around=40, sag=0.35)
    return f


def fan(rng, wide, high):
    """The back of the mother's seat: three ruffs of pleated gills, one before the other."""
    f = Flesh()
    q, u = np.linspace(-1, 1, 181), np.linspace(0.06, 1, 15)
    for z, share, pleats in [(-0.5, 1.0, 34), (0.05, 0.7, 27), (0.5, 0.42, 19)]:
        p = rng.random(3) * 6
        turn = q * 1.42
        rim = 1 + 0.05 * np.sin(q * 9 + p[0]) + 0.035 * np.sin(q * 21 + p[1])
        pts, uv = [], []
        for s in u:
            fold = np.abs(((q * pleats / 2 + p[2]) % 1) - 0.5) * 4 - 1
            lean = 0.95 * share * s ** 2.4 - np.abs(q) ** 2 * 0.5 * s
            pts.append(np.stack([np.sin(turn) * wide / 2 * share * s * rim, np.cos(turn) * high * share * s * rim - 0.25 * (1 - s),
                                 z + lean + fold * 0.13 * s * share + 0.12 * np.sin(q * 12 + p[0]) * s], 1))
            uv.append(panel(1, s * np.cos(turn + 1.57), s * np.sin(turn + 1.57)))
        f.grid(np.stack(pts), np.stack(uv), 0)
    return f


def log(rng, long, thick):
    """A fallen stalk, gone to moss, with caps along its back."""
    f = Flesh()
    half = np.array([long / 2, 0, 0])
    f.stem(-half + Y * thick * 0.72, half + Y * thick * 0.6 + np.array([0, 0, long * 0.06]), thick, thick * 0.72, 0, 18, (0, 0, long * 0.04), rings=14)
    # Its broken ends, a little hollow.
    rings, sides = np.array(f.p).reshape(14, 19, 3), np.linspace(0, 1, 19)
    for end, inward, flip in [(rings[0], 1, True), (rings[-1], -1, False)]:
        mid = end[:-1].mean(0)
        pts = [mid + (end - mid) * k + np.array([inward * 0.1 * (1 - k * k), 0, 0]) for k in (0.0, 0.45, 0.8, 1.0)]
        f.grid(np.stack(pts), np.stack([panel(2, sides * 0.8 - 0.4, np.full(19, -0.2 - 0.6 * k)) for k in (0.0, 0.45, 0.8, 1.0)]), 0, flip)
    for i in range(9):
        x = (i / 8 - 0.5) * long * 0.86
        h, side = rng.uniform(0.12, 0.34), rng.uniform(-0.5, 0.5)
        # On the back of the stalk, which bends and grows thinner.
        t = x / long + 0.5
        wide = thick * (1 - 0.28 * t ** 0.7)
        back = thick * (0.72 - 0.12 * t) + wide * math.sqrt(1 - side * side)
        at = np.array([x, back - 0.03, long * (0.06 * t + 0.04 * math.sin(math.pi * t)) + side * wide])
        f.stem(at - Y * 0.12, at + Y * h, h * 0.13, h * 0.09, 0, 8)
        f.cap(rng, at + Y * h * 0.9, h * 0.5, h * 0.36, 0, up=(0, 1, side), around=20, sag=0.4)
    return f


def pot(rng, wide):
    """A growers' trough of baked clay, planted."""
    f = Flesh()
    a = np.linspace(0, 2 * math.pi, 25)
    prof = [(0.0, 0.0), (0.72, 0.0), (0.86, 0.3), (0.98, 0.52), (1.04, 0.54), (1.04, 0.62), (0.92, 0.62), (0.9, 0.52), (0.0, 0.56)]
    pts = np.stack([np.stack([np.cos(a) * r, np.full(25, y), np.sin(a) * r], 1) * wide / 2 for r, y in prof])
    f.grid(pts, np.stack([panel(2, np.cos(a) * 0.3, np.full(25, 0.1 - 0.05 * i)) for i in range(len(prof))]), 0, True)
    for i in range(7):
        b, d = i * 2.4, wide * 0.36 * math.sqrt(i / 7)
        at, h = np.array([math.cos(b) * d, wide * 0.27, math.sin(b) * d]), wide * rng.uniform(0.35, 0.75)
        f.stem(at, at + Y * h, h * 0.09, h * 0.06, 0, 8)
        f.cap(rng, at + Y * h * 0.92, h * 0.33, h * 0.3, 0, around=20, sag=0.4)
    return f


def write(name, seed, colours, glows, grow, size=512):
    f = grow(np.random.default_rng(seed))
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "bufferViews": [], "accessors": [],
           "meshes": [{"primitives": []}], "nodes": [{"mesh": 0, "name": name}]}
    blob = bytearray()
    n = attach(doc, blob, f, paint(seed, *colours, size=size), False, glows)
    thing_body.write(OUT / f"{name}.glb", doc, blob)
    print(f"{name}: {n} triangles, {len(blob) // 1024} KB")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write("lantern_cap_tall", 3, TEAL, 1.15, lambda r: giant(r, 9.4, 7.0, 0.7, 0.42), 1024)
    write("lantern_cap_broad", 8, DEEP, 1.15, lambda r: giant(r, 6.6, 7.6, -0.5, 0.36, 24), 1024)
    write("lantern_cap_bell", 14, TEAL, 1.15, lambda r: giant(r, 4.6, 2.9, 0.3, 0.8), 1024)
    write("cap_ring_blue", 21, DEEP, 1.4, lambda r: ring(r, 13, 0.75, 0.62))
    write("cap_ring_amber", 22, AMBER, 0.4, lambda r: ring(r, 15, 0.85, 0.5))
    write("cap_stump", 31, TEAL, 1.2, lambda r: stump(r, 7, 2.2, 2.9))
    write("cap_stump_amber", 32, AMBER, 0.3, lambda r: stump(r, 6, 2.0, 1.9))
    write("gill_fan", 41, PALE, 0.5, lambda r: fan(r, 7.5, 6.6), 1024)
    write("cap_log", 51, AMBER, 0.3, lambda r: log(r, 3.6, 0.34))
    write("growers_pot", 61, (*DEEP[:3], (190, 146, 112)), 1.4, lambda r: pot(r, 0.6))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""What stands in the halls of the Rustworks: hammers, wheels, boilers, a furnace, stalls for the
machines, and what the fitters left lying.

    python3 tools/works_props.py

Boxes, drums and gears cut from the same plates as the machines (tools/creatures/works_machines.py),
written to game/assets/props/works. Each stands on y = 0 and looks toward +Z. Afterwards run
tools/prop_feet.py. Needs numpy and Pillow, no Blender."""
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent / "creatures"))
from works_machines import BELT, BRASS, BRICK, GRATE, HERE, IRON, RUST, SLAG, WOOD, still  # noqa: E402

OUT = HERE.parent / "props/works"
X, Y, Z = np.eye(3)


def drop_hammer(m, _):
    """Five metres of frame, the block between its columns, a billet that has not cooled in sixty years."""
    m.box((0, 0.16, 0), (3.0, 0.32, 1.9), IRON, 0, edge=0.05)
    m.box((0, 0.62, 0.05), (1.25, 0.62, 1.1), RUST, 0, edge=0.06, taper=0.86)
    m.box((0, 1.0, 0.05), (1.4, 0.16, 1.2), IRON, 0, edge=0.03)
    m.box((0.05, 1.14, 0.1), (0.5, 0.13, 0.3), SLAG, 0, turn=(0, 16, 0))
    for s in (-1, 1):
        m.box((1.12 * s, 2.7, 0), (0.42, 4.8, 0.7), IRON, 0, edge=0.05, taper=0.86)
        m.box((0.84 * s, 2.75, 0), (0.12, 3.9, 0.3), BRASS, 0)
        m.box((1.12 * s, 0.5, 0.42), (0.5, 0.4, 0.3), RUST, 0, edge=0.04)
        m.rivets((1.12 * s, 0.9, 0.36), (0, 0.45, -0.004), 9, 0.035, 0)
        m.rod((1.12 * s, 5.1, 0), (0.5 * s, 5.55, 0), 0.07, BRASS, 0)
    m.box((0, 5.15, 0), (2.7, 0.5, 0.95), IRON, 0, edge=0.06)
    m.rivets((-1.1, 5.15, 0.48), (0.275, 0, 0), 9, 0.04, 0)
    m.turn((0, 5.3, 0), (0, 6.2, 0), [(0, 0.42), (0.1, 0.46), (0.85, 0.46), (1, 0.3)], RUST, 0, 20)
    m.turn((0, 5.75, 0), (0, 5.85, 0), [(0, 0.5), (1, 0.5)], BRASS, 0, 20)
    # The ram, held up.
    m.rod((0, 3.6, 0), (0, 5.0, 0), 0.13, BRASS, 0, 14)
    m.box((0, 3.1, 0), (1.45, 1.1, 0.75), IRON, 0, edge=0.06)
    m.box((0, 2.48, 0), (0.9, 0.24, 0.62), RUST, 0, edge=0.03)
    m.rivets((-0.5, 3.45, 0.38), (0.25, 0, 0), 5, 0.035, 0)
    m.gear((1.45, 3.9, 0), X, 0.62, 0.14, 18, BRASS, 0)
    m.rod((1.3, 3.9, 0), (1.56, 3.9, 0), 0.12, IRON, 0)
    m.rod((-1.5, 0.4, 0.5), (-1.5, 1.5, 0.75), 0.035, IRON, 0, 8)
    m.ball((-1.5, 1.52, 0.755), 0.07, BRASS, 0, 10)
    m.box((-1.5, 0.36, 0.5), (0.2, 0.2, 0.3), RUST, 0)


def wheel(m, at, r, wide, spokes=8):
    """A rim, its spokes and its nave, turning about X."""
    at = np.array(at, float)
    n = 32
    for a, b, plate, w in ((r * 0.88, r, IRON, wide), (r * 0.985, r * 1.01, BRASS, wide * 0.3)):
        for i in range(n):
            t0, t1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
            d0, d1 = (np.array([0, math.sin(t), math.cos(t)]) for t in (t0, t1))
            o, mid = X * w / 2, at + (d0 + d1) * (a + b) / 4
            m.face([at + d0 * b - o, at + d1 * b - o, at + d1 * b + o, at + d0 * b + o], plate, 0, mid)
            m.face([at + d0 * a - o, at + d1 * a - o, at + d1 * a + o, at + d0 * a + o], plate, 0, mid)
            for s in (-1, 1):
                m.face([at + d0 * a + o * s, at + d1 * a + o * s, at + d1 * b + o * s, at + d0 * b + o * s], plate, 0, mid)
    for i in range(spokes):
        t = 2 * math.pi * (i + 0.5) / spokes
        d = np.array([0, math.sin(t), math.cos(t)])
        m.rod(at + d * r * 0.12, at + d * r * 0.9, r * 0.045, RUST, 0, 8)
    m.turn(at - X * wide * 0.75, at + X * wide * 0.75, [(0, r * 0.13), (0.2, r * 0.2), (0.8, r * 0.2), (1, r * 0.13)], BRASS, 0, 18)


def frame(m, x, z, high, foot):
    """Two legs that lean together under an axle, and what ties them."""
    for s in (-1, 1):
        m.rod((x, 0.1, z + foot * s), (x, high, z), 0.09, IRON, 0, 10)
        m.box((x, 0.1, z + foot * s), (0.36, 0.2, 0.36), RUST, 0)
    m.rod((x, high * 0.4, z - foot * 0.6), (x, high * 0.4, z + foot * 0.6), 0.05, RUST, 0, 8)
    m.box((x, high, z), (0.24, 0.3, 0.34), BRASS, 0)


def belt_drive(m, _):
    """A great wheel, a small one on a pylon and the belt that joins them."""
    big, small = np.array([0, 2.3, -1.3]), np.array([0, 4.3, 2.5])
    rb, rs = 1.95, 0.75
    wheel(m, big, rb, 0.46)
    wheel(m, small, rs, 0.46, 5)
    for x in (-0.55, 0.55):
        frame(m, x, big[2], big[1], 1.1)
        frame(m, x, small[2], small[1], 0.8)
    for at in (big, small):
        m.rod(at - X * 0.85, at + X * 1.08, 0.09, BRASS, 0, 12)
    # The belt leaves both rims at the same angle.
    d = small - big
    long = np.linalg.norm(d)
    along = d / long
    up = np.cross(along, X)
    lean = math.asin((rb - rs) / long)
    for s in (-1, 1):
        n = up * s * math.cos(lean) - along * -math.sin(lean)
        a, b = big + n * (rb + 0.02), small + n * (rs + 0.02)
        for i in range(6):
            p, q = a + (b - a) * i / 6, a + (b - a) * (i + 1) / 6
            for side, inside in ((n * 0.02, big), (-n * 0.02, big + n * 9)):
                m.face([p - X * 0.17 + side, q - X * 0.17 + side, q + X * 0.17 + side, p + X * 0.17 + side], BELT, 0, inside)
    m.gear((0.98, 2.3, -1.3), X, 0.5, 0.12, 16, BRASS, 0)


def boiler(m, _):
    m.turn((0, 1.35, -2.0), (0, 1.35, 1.7), [(0, 0.5), (0.05, 0.95), (0.12, 1.08), (0.95, 1.08), (1, 1.02)], IRON, 0, 26)
    for z in (-1.4, -0.4, 0.6, 1.5):
        m.turn((0, 1.35, z - 0.05), (0, 1.35, z + 0.05), [(0, 1.12), (1, 1.12)], BRASS, 0, 26)
    for z in (-1.2, 1.0):
        m.box((0, 0.3, z), (1.9, 0.6, 0.45), RUST, 0, edge=0.05)
    m.box((0, 0.95, 1.72), (1.0, 0.75, 0.24), IRON, 0, front=GRATE, edge=0.02)
    m.box((0, 1.4, 1.76), (1.2, 0.1, 0.34), BRASS, 0)
    m.turn((-0.42, 1.95, 1.68), (-0.42, 1.95, 1.8), [(0, 0.2), (1, 0.2)], BRASS, 0, 18)
    m.turn((-0.42, 1.95, 1.8), (-0.42, 1.95, 1.81), [(0, 0.15), (1, 0.15)], WOOD, 0, 18)
    m.rod((0.45, 1.8, 1.7), (0.45, 1.8, 2.0), 0.05, BRASS, 0, 10)
    m.gear((0.45, 1.8, 2.02), Z, 0.17, 0.05, 8, RUST, 0)
    m.rod((0, 2.2, -1.2), (0, 4.6, -1.2), 0.3, RUST, 0, 16, BRASS)
    m.turn((0, 4.6, -1.2), (0, 5.0, -1.2), [(0, 0.42), (0.4, 0.42), (1, 0.12)], IRON, 0, 16)
    m.turn((0, 2.35, 0.4), (0, 2.85, 0.4), [(0, 0.3), (0.5, 0.28), (0.8, 0.18), (1, 0.05)], BRASS, 0, 18)
    m.rod((0.7, 2.1, 0.1), (1.25, 0.2, 0.1), 0.08, BRASS, 0, 10)


def stall(m, _):
    """Where a machine stands when nobody needs it: open in front, a lamp in the lintel."""
    m.box((0, 0.06, 0), (2.5, 0.12, 2.0), IRON, 0, edge=0.03)
    m.box((0, 1.5, -0.93), (2.4, 2.9, 0.12), RUST, 0, edge=0.02)
    for s in (-1, 1):
        m.box((1.19 * s, 1.5, 0.85), (0.16, 2.9, 0.2), IRON, 0, edge=0.03)
        m.box((1.2 * s, 1.5, -0.5), (0.1, 2.9, 0.75), IRON, 0, edge=0.02)
        m.rod((1.2 * s, 1.0, -0.1), (1.2 * s, 1.0, 0.8), 0.04, BRASS, 0, 8)
        m.rod((1.2 * s, 1.9, -0.1), (1.2 * s, 1.9, 0.8), 0.04, BRASS, 0, 8)
        m.rivets((1.19 * s, 0.4, 0.952), (0, 0.3, 0), 8, 0.022, 0)
    m.box((0, 3.02, -0.02), (2.6, 0.22, 2.0), IRON, 0, edge=0.04)
    m.box((0, 2.98, 1.0), (0.7, 0.24, 0.1), BRASS, 0, edge=0.015)
    m.box((0, 2.86, 0.5), (0.5, 0.12, 0.2), GRATE, 0, edge=0.01)
    m.rod((0.5, 2.9, -0.6), (0.3, 2.35, -0.82), 0.05, BRASS, 0, 8)
    m.rod((-0.5, 2.9, -0.6), (-0.3, 2.35, -0.82), 0.05, BRASS, 0, 8)


def blast_furnace(m, _):
    m.turn((0, 0, 0), (0, 0.5, 0), [(0, 2.38), (1, 2.36)], BRICK, 0, 28, caps=False)
    n = 28
    steps = [(0.5, 2.35), (2.2, 2.45), (4.4, 2.0), (6.6, 1.35), (7.3, 1.3)]
    for (y0, r0), (y1, r1) in zip(steps, steps[1:]):
        rows = max(1, round((y1 - y0) / 0.7))
        for k in range(rows):
            a, b = k / rows, (k + 1) / rows
            m.turn((0, y0 + (y1 - y0) * a, 0), (0, y0 + (y1 - y0) * b, 0), [(0, r0 + (r1 - r0) * a), (1, r0 + (r1 - r0) * b)], BRICK, 0, n, caps=False)
    m.turn((0, 7.2, 0), (0, 7.9, 0), [(0, 1.5), (0.3, 1.55), (0.5, 1.0), (1, 0.9)], IRON, 0, n)
    for y, r in ((0.55, 2.42), (2.2, 2.5), (3.3, 2.29), (4.4, 2.06), (5.5, 1.74), (6.6, 1.4)):
        m.turn((0, y - 0.08, 0), (0, y + 0.08, 0), [(0, r - 0.09), (0.02, r), (0.98, r), (1, r - 0.09)], IRON, 0, n, caps=False)
    # The mouth, its iron door frame, and the runner in front of it.
    m.box((0, 1.35, 2.35), (1.9, 1.75, 0.5), IRON, 0, edge=0.05, front=GRATE)
    m.box((0, 2.32, 2.42), (2.2, 0.2, 0.6), BRASS, 0)
    m.box((0, 0.24, 2.9), (1.5, 0.3, 0.9), BRICK, 0, edge=0.03)
    m.box((0, 0.4, 2.95), (0.9, 0.06, 0.8), SLAG, 0, edge=0.01)
    for s in (-1, 1):
        m.rod((2.2 * s, 1.0, 0.8), (3.1 * s, 1.0, 1.0), 0.17, RUST, 0, 14, BRASS)
        m.rod((3.1 * s, 0.1, 1.0), (3.1 * s, 5.6, 0.2), 0.2, RUST, 0, 14, BRASS)
        m.rod((3.1 * s, 5.6, 0.2), (1.4 * s, 5.9, 0.0), 0.2, RUST, 0, 14)
        m.box((3.1 * s, 0.1, 1.0), (0.6, 0.2, 0.6), IRON, 0)
        m.box((1.35 * s, 0.9, 2.12), (0.12, 1.5, 0.4), BRASS, 0)


def ladle_crane(m, _):
    for s in (-1, 1):
        m.box((2.6 * s, 0.12, 0), (0.7, 0.24, 1.6), IRON, 0, edge=0.04)
        m.rod((2.6 * s, 0.2, 0.55), (2.6 * s, 4.9, 0.05), 0.1, IRON, 0, 10)
        m.rod((2.6 * s, 0.2, -0.55), (2.6 * s, 4.9, -0.05), 0.1, IRON, 0, 10)
        m.rod((2.6 * s, 2.0, -0.4), (2.6 * s, 2.0, 0.4), 0.05, RUST, 0, 8)
        m.rod((2.6 * s, 3.9, 0), (1.7 * s, 4.95, 0), 0.07, RUST, 0, 8)
    m.box((0, 5.05, 0), (5.8, 0.34, 0.34), RUST, 0, edge=0.03)
    m.rivets((-2.5, 5.05, 0.17), (0.5, 0, 0), 11, 0.035, 0)
    m.box((0.5, 4.8, 0), (0.6, 0.3, 0.5), IRON, 0)
    m.gear((0.5, 4.8, 0.3), Z, 0.22, 0.08, 10, BRASS, 0)
    for i in range(9):
        y = 4.6 - 0.2 * i
        m.box((0.5, y, 0), (0.05, 0.2, 0.12) if i % 2 else (0.12, 0.2, 0.05), IRON, 0, edge=0.012)
    m.rod((-0.12, 2.75, 0), (1.12, 2.75, 0), 0.05, IRON, 0, 8)
    m.rod((0.5, 2.7, 0), (0.5, 3.0, 0), 0.05, BRASS, 0, 8)
    for s in (-1, 1):
        m.rod((0.5 + 0.6 * s, 2.75, 0), (0.5 + 0.6 * s, 1.8, 0), 0.04, IRON, 0, 8)
    m.turn((0.5, 1.2, 0), (0.5, 2.15, 0), [(0, 0.35), (0.15, 0.46), (1, 0.58)], RUST, 0, 20)
    m.turn((0.5, 2.05, 0), (0.5, 2.17, 0), [(0, 0.62), (1, 0.62)], IRON, 0, 20)
    m.turn((0.5, 2.165, 0), (0.5, 2.18, 0), [(0, 0.52), (1, 0.52)], SLAG, 0, 20)


def pipe_wall(m, _):
    """Mains along a wall, with a valve one could turn if there were any reason to."""
    for y, r, plate in ((0.55, 0.2, RUST), (1.25, 0.26, IRON), (2.1, 0.16, BRASS)):
        m.rod((-2.1, y, -0.05), (2.1, y, -0.05), r, plate, 0, 14)
        for x in (-2.0, -0.7, 0.7, 2.0):
            m.turn((x - 0.05, y, -0.05), (x + 0.05, y, -0.05), [(0, r * 1.3), (1, r * 1.3)], BRASS if plate != BRASS else IRON, 0, 14)
    for x in (-1.4, 1.4):
        m.box((x, 1.3, -0.33), (0.18, 2.6, 0.14), IRON, 0)
        m.box((x, 0.08, -0.2), (0.4, 0.16, 0.5), RUST, 0)
    m.rod((0, 1.25, 0.1), (0, 1.25, 0.5), 0.06, BRASS, 0, 10)
    wheel_at = np.array([0, 1.25, 0.5])
    m.gear(wheel_at, Z, 0.26, 0.05, 10, RUST, 0)
    m.rod((0.7, 2.1, 0), (0.7, 2.75, 0), 0.05, BRASS, 0, 8)
    m.turn((0.7, 2.85, -0.06), (0.7, 2.85, 0.08), [(0, 0.2), (1, 0.2)], BRASS, 0, 18)
    m.turn((0.7, 2.85, 0.08), (0.7, 2.85, 0.09), [(0, 0.15), (1, 0.15)], WOOD, 0, 18)
    m.rod((-2.0, 0.55, -0.05), (-2.0, 2.1, -0.05), 0.1, RUST, 0, 10)


def work_lamp(m, _):
    m.turn((0, 0, 0), (0, 0.16, 0), [(0, 0.3), (0.7, 0.28), (1, 0.12)], IRON, 0, 14)
    m.rod((0, 0.1, 0), (0, 2.55, 0), 0.05, IRON, 0, 10, BRASS)
    m.rod((0, 2.5, 0), (0, 2.6, 0.42), 0.035, BRASS, 0, 8)
    m.turn((0, 2.6, 0.42), (0, 2.42, 0.42), [(0, 0.05), (0.4, 0.2), (1, 0.24)], RUST, 0, 14)
    m.turn((0, 2.42, 0.42), (0, 2.22, 0.42), [(0, 0.12), (0.6, 0.12), (1, 0.06)], GRATE, 0, 12)


def rails(m, _):
    """Four metres of the track that the machines keep to. One steps over it without noticing."""
    for i in range(6):
        m.box((0, 0.025, -1.7 + 0.68 * i), (1.7, 0.05, 0.26), WOOD, 0, turn=(0, (i * 37 % 5) - 2, 0), edge=0.01)
    for x in (-0.55, 0.55):
        m.box((x, 0.075, 0), (0.08, 0.06, 4.0), IRON, 0, edge=0.012)


def bench(m, _):
    m.box((0, 0.92, 0), (2.4, 0.1, 0.85), WOOD, 0, edge=0.015)
    for x in (-1.05, 1.05):
        for z in (-0.32, 0.32):
            m.box((x, 0.44, z), (0.12, 0.88, 0.12), IRON, 0)
    m.box((0, 0.3, 0), (2.1, 0.06, 0.65), WOOD, 0)
    m.box((-0.8, 1.07, 0.3), (0.24, 0.2, 0.3), IRON, 0)
    m.box((-0.8, 1.17, 0.5), (0.26, 0.16, 0.08), RUST, 0)
    m.rod((-0.8, 1.1, 0.5), (-0.8, 1.1, 0.72), 0.025, BRASS, 0, 8)
    m.gear((0.2, 1.0, 0.05), Y, 0.2, 0.06, 12, BRASS, 0)
    m.gear((0.45, 1.05, -0.15), (0.2, 0.97, 0.1), 0.13, 0.05, 9, IRON, 0)
    m.rod((0.75, 1.0, 0.25), (1.05, 1.0, 0.05), 0.02, WOOD, 0, 8)
    m.box((1.08, 1.0, 0.03), (0.09, 0.09, 0.2), IRON, 0, turn=(0, -34, 0))
    m.box((-0.2, 0.42, 0.0), (0.6, 0.2, 0.4), RUST, 0)
    m.gear((0.6, 0.4, 0.0), Y, 0.25, 0.07, 14, RUST, 0)


def scrap(m, _):
    """What could still be used one day."""
    rng = m.rng
    m.box((0, 0.13, 0), (1.5, 0.26, 1.2), RUST, 0, turn=(3, 20, 4), edge=0.03)
    m.gear((-0.55, 0.42, 0.35), (0.5, 0.75, 0.43), 0.42, 0.09, 16, IRON, 0)
    m.gear((0.5, 0.36, 0.5), (-0.2, 0.9, 0.38), 0.3, 0.08, 12, BRASS, 0)
    m.rod((-0.9, 0.16, -0.5), (0.8, 0.5, -0.1), 0.1, RUST, 0, 12, BRASS)
    m.rod((0.2, 0.2, -0.7), (0.9, 0.34, 0.4), 0.07, IRON, 0, 10)
    m.turn((-0.2, 0.3, -0.2), (0.05, 0.72, -0.15), [(0, 0.3), (0.8, 0.3), (1, 0.2)], IRON, 0, 16)
    for _ in range(9):
        x, z = rng.uniform(-1.0, 1.0), rng.uniform(-0.8, 0.8)
        m.box((x, 0.08 + 0.2 * (1 - abs(x)) * (1 - abs(z)), z), (rng.uniform(0.15, 0.4), 0.1, rng.uniform(0.12, 0.3)), (IRON, RUST, BRASS)[rng.integers(3)], 0,
              turn=(rng.uniform(-14, 14), rng.uniform(0, 180), rng.uniform(-14, 14)))


def slag_trough(m, _):
    m.box((0, 0.1, 0), (1.5, 0.2, 4.0), IRON, 0, edge=0.03)
    for s in (-1, 1):
        m.box((0.68 * s, 0.3, 0), (0.16, 0.4, 4.0), BRICK, 0, edge=0.02)
    m.box((0, 0.23, 0), (1.2, 0.14, 3.96), SLAG, 0, edge=0.01)


def quench_tank(m, _):
    m.box((0, 0.5, 0), (3.6, 1.0, 1.8), RUST, 0, edge=0.05)
    m.box((0, 1.0, 0), (3.8, 0.12, 2.0), IRON, 0, edge=0.03)
    m.box((0, 1.055, 0), (3.3, 0.03, 1.5), BELT, 0, edge=0.005)
    m.rivets((-1.6, 0.8, 0.9), (0.32, 0, 0), 11, 0.03, 0)
    m.rod((1.95, 0.1, -0.5), (1.95, 2.6, -0.5), 0.12, IRON, 0, 12, BRASS)
    m.rod((1.95, 2.6, -0.5), (1.1, 2.6, -0.2), 0.12, IRON, 0, 12)
    m.rod((1.1, 2.65, -0.2), (1.1, 2.1, -0.2), 0.1, BRASS, 0, 12)
    for x in (-1.1, -0.4):
        m.rod((x, 1.0, -0.4), (x + 0.15, 1.65, 0.35), 0.03, IRON, 0, 8)


def gauges(m, _):
    """The board from which one man watched it all."""
    m.box((0, 0.2, 0), (4.4, 0.4, 0.7), IRON, 0, edge=0.04)
    m.box((0, 1.9, -0.12), (4.2, 3.2, 0.3), RUST, 0, edge=0.05)
    m.box((0, 3.6, -0.05), (4.5, 0.22, 0.5), BRASS, 0, edge=0.03)
    for x, y, r in ((-1.3, 2.4, 0.62), (0.1, 2.55, 0.72), (1.45, 2.4, 0.55)):
        m.turn((x, y, 0.0), (x, y, 0.16), [(0, r), (1, r * 0.94)], BRASS, 0, 26)
        m.turn((x, y, 0.16), (x, y, 0.17), [(0, r * 0.82), (1, r * 0.82)], WOOD, 0, 26)
        a = x * 1.7 + 0.6
        m.rod((x, y, 0.2), (x + math.cos(a) * r * 0.68, y + math.sin(a) * r * 0.68, 0.2), 0.018, IRON, 0, 6)
        m.ball((x, y, 0.2), 0.05, BRASS, 0, 8)
        m.rod((x, 0.3, 0.12), (x, y - r, 0.08), 0.05, BRASS, 0, 10)
    for i in range(7):
        x = -1.5 + 0.5 * i
        m.rod((x, 0.4, 0.2), (x, 1.1, 0.34 - 0.1 * (i % 3)), 0.03, IRON, 0, 8)
        m.ball((x, 1.13, 0.34 - 0.1 * (i % 3)), 0.055, BRASS if i % 2 else RUST, 0, 8)
    for x in (-0.7, 0.85):
        m.box((x, 1.55, 0.05), (0.26, 0.16, 0.08), GRATE, 0, front=GRATE, edge=0.01)


def tube_desk(m, _):
    """The foreman's desk: a rack of cards, five speaking tubes."""
    m.box((0, 0.8, 0.1), (2.0, 0.08, 1.0), WOOD, 0, edge=0.015)
    for x in (-0.78, 0.78):
        m.box((x, 0.39, 0.1), (0.4, 0.78, 0.86), WOOD, 0, edge=0.02)
        for y in (0.2, 0.45, 0.68):
            m.box((x, y, 0.545), (0.3, 0.17, 0.03), WOOD, 0, edge=0.008)
            m.ball((x, y, 0.58), 0.022, BRASS, 0, 8)
    m.box((0, 1.5, -0.42), (2.0, 1.4, 0.1), WOOD, 0)
    for i in range(5):
        x = -0.72 + 0.36 * i
        m.rod((x, 0.86, -0.3), (x, 1.9, -0.3), 0.045, BRASS, 0, 10)
        m.turn((x, 1.86, -0.32), (x, 1.98, -0.04), [(0, 0.05), (0.6, 0.07), (1, 0.13)], BRASS, 0, 14)
    for i in range(8):
        for k in range(2):
            m.box((-0.8 + 0.23 * i, 1.2 + 0.26 * k, -0.35), (0.15, 0.2, 0.02), WOOD if (i + k) % 3 else BRASS, 0, edge=0.004)
    m.box((0.3, 0.86, 0.2), (0.5, 0.04, 0.36), BELT, 0, turn=(0, 12, 0), edge=0.01)
    m.turn((-0.6, 0.84, 0.3), (-0.6, 1.14, 0.3), [(0, 0.09), (0.3, 0.06), (0.5, 0.07), (1, 0.03)], BRASS, 0, 12)
    m.turn((-0.6, 0.93, 0.3), (-0.6, 1.06, 0.3), [(0, 0.074), (1, 0.074)], GRATE, 0, 10)


def bunk(m, _):
    for x in (-1.0, 1.0):
        for z in (-0.4, 0.4):
            m.rod((x, 0, z), (x, 1.95, z), 0.035, IRON, 0, 8)
            m.ball((x, 1.97, z), 0.055, BRASS, 0, 8)
        for y in (0.4, 1.4, 1.8):
            m.rod((x, y, -0.4), (x, y, 0.4), 0.025, IRON, 0, 8)
    for y in (0.42, 1.42):
        m.box((0, y, 0), (2.0, 0.08, 0.84), WOOD, 0)
        m.box((0.05, y + 0.1, 0), (1.8, 0.13, 0.74), BELT, 0, edge=0.04)
        m.box((-0.72, y + 0.2, 0), (0.36, 0.12, 0.56), BRICK, 0, edge=0.04)


def main():
    made = [(drop_hammer, 1.6), (belt_drive, 0), (boiler, 2.4), (stall, 1.6), (blast_furnace, 3.2), (ladle_crane, 2.6), (pipe_wall, 0), (work_lamp, 4.0), (rails, 0),
            (bench, 0), (scrap, 0), (slag_trough, 3.0), (quench_tank, 0), (gauges, 1.6), (tube_desk, 2.4), (bunk, 0)]
    OUT.mkdir(exist_ok=True)
    for i, (build, glows) in enumerate(made):
        still(build.__name__, build, 100 + i, glows, OUT, kinds=range(8))


if __name__ == "__main__":
    main()

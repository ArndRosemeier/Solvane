"""Makes the dead servants of the Hollow Sun's clock out of the risen skeleton (needs numpy).

    python3 tools/creatures/sun_servants.py

The drawer (creature_sun_drawer.glb) carries two brass pails on a yoke and strikes with the crank of
the water wheel. The clerk (creature_sun_clerk.glb) has the astronomers' tall cap, a robe, the
ephemeris in one hand and a pointer in the other. The acolyte (creature_sun_acolyte.glb) wears a halo
of brass rays and swings a censer. The shade bearer (creature_sun_shadebearer.glb) keeps the sword and
holds the black disc that they put before the sun. Solenne herself (creature_sun_solenne.glb) has the
eclipse behind her head: a black disc with the rays of the hidden sun. Bones and clips stay as they are.
"""
import math
import random
import sys

import numpy as np

import thing_body
from risen_miner import GLOWS, LOOKS, make

SKELETON = thing_body.GAME / "creatures/creature_risen_skeleton.glb"
# How a look is broken up: (how much darker its stains are, how strong the weave or the scratches).
WORN = {"apron": (0.36, 0.14), "felt": (0.25, 0.2), "robe": (0.28, 0.24), "linen": (0.27, 0.24), "dusk": (0.3, 0.24), "gold_cloth": (0.45, 0.26), "black": (0.5, 0.3),
        "steel": (0.55, 0.3), "gilt": (0.55, 0.22), "leather": (0.4, 0.15), "page": (0.35, 0.1), "haft": (0.4, 0.25)}
LOOKS.update({
    "gilt": ([0.5, 0.33, 0.11], 0.85, 0.38), "apron": ([0.085, 0.05, 0.03], 0, 0.8), "felt": ([0.105, 0.085, 0.07], 0, 0.95),
    "robe": ([0.13, 0.115, 0.1], 0, 0.95), "linen": ([0.34, 0.3, 0.235], 0, 0.95), "dusk": ([0.028, 0.028, 0.045], 0, 0.9),
    "black": ([0.012, 0.012, 0.015], 0.4, 0.42), "steel": ([0.075, 0.066, 0.06], 0.75, 0.5), "page": ([0.42, 0.34, 0.22], 0, 0.9),
    "ink": ([0.02, 0.015, 0.012], 0, 0.8), "blaze": ([1.0, 0.36, 0.08], 0, 0.6), "gold_cloth": ([0.3, 0.15, 0.04], 0.2, 0.7), "ember": ([0.7, 0.16, 0.02], 0, 0.7),
})
GLOWS.update({"blaze": [1.0, 0.3, 0.05], "ember": [1.0, 0.22, 0.02]})
V = lambda *v: np.array(v, float)


def unit(v):
    return v / np.linalg.norm(v)


def legs(at):
    """How a skirt follows: the hips at the top, then the leg on its side, the shin at the hem."""
    down = min(1.0, max(0.0, (0.98 - at[1]) / 0.45))
    left = min(1.0, max(0.0, 0.5 + at[0] / 0.16))
    low = min(1.0, max(0.0, (0.48 - at[1]) / 0.3)) * 0.55
    leg = down * 0.8
    return {"hips": 1 - leg + 1e-3, "thigh.L": leg * left * (1 - low), "thigh.R": leg * (1 - left) * (1 - low), **({"shin.L": leg * low} if left > 0.5 else {"shin.R": leg * low})}


def torso(at):
    up = min(1.0, max(0.0, (at[1] - 0.98) / 0.2))
    return {"chest": up, "hips": 1 - up} if at[1] > 0.98 else legs(at)


def cloth(p, look, rings, tie, start=0.0, end=math.tau, parts=26, torn=0.0, folds=0.0, seed=1, slant=0.0):
    """A sheet round the body from the topmost ring down, (height, half wide, half deep, forward) each;
    angle 0 looks ahead. `torn`: how far (m) the hem hangs in rags; `slant`: how much
    lower it hangs before the left breast."""
    rng = random.Random(seed)
    rags = [rng.uniform(-torn, torn * 0.25) for _ in range(parts + 1)]
    if end - start > 6.28:
        rags[-1] = rags[0]
    grid = []
    for i, (y, w, d, f) in enumerate(rings):
        far = i / (len(rings) - 1)
        row = []
        for k in range(parts + 1):
            t = start + (end - start) * k / parts
            r = 1 + folds * far * math.sin(t * 9 + 1.3 * math.sin(t * 2 + seed))
            row.append(V(math.sin(t) * w * r, y + (rags[k] if i == len(rings) - 1 else 0), f + math.cos(t) * d * r))
            row[-1][1] -= slant * far * max(0.0, math.cos(t - 0.5))
        grid.append(row)
    whole, faces = end - start > 6.28, {}
    for i in range(len(grid) - 1):
        for k in range(parts):
            n = np.cross(grid[i + 1][k] - grid[i][k], grid[i][k + 1] - grid[i][k])
            for c in ((i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)):
                c = (c[0], c[1] % parts) if whole else c
                faces[c] = faces.get(c, 0) + n
    smooth = lambda i, k: unit(faces[(i, k % parts) if whole else (i, k)])
    for i, (a, b) in enumerate(zip(grid, grid[1:])):
        for k in range(parts):
            q = [a[k], b[k], b[k + 1], a[k + 1]]
            n = [smooth(i, k), smooth(i + 1, k), smooth(i + 1, k + 1), smooth(i, k + 1)]
            bones = [tie(v) for v in q]
            for t in ((0, 1, 2), (0, 2, 3)):
                p.tri(look, [bones[j] for j in t], [q[j] for j in t], [n[j] for j in t])
                back = t[::-1]
                p.tri(look, [bones[j] for j in back], [q[j] - n[j] * 0.008 for j in back], [-n[j] for j in back])


def ring(p, look, bone, at, u, v, r, thick, sides=24, start=0.0, end=math.tau):
    points = [at + (u * math.cos(t) + v * math.sin(t)) * r for t in (start + (end - start) * k / sides for k in range(sides + 1))]
    for a, b in zip(points, points[1:]):
        p.rod(look, bone, a, b, thick, thick, 5)


def slab(p, look, bone, at, x, y, z, half):
    """A box with the half sizes `half` along the axes x, y, z."""
    c = [at + x * (sx * half[0]) + y * (sy * half[1]) + z * (sz * half[2]) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
    for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        p.flat(look, bone, c[q[0]], c[q[1]], c[q[2]])
        p.flat(look, bone, c[q[0]], c[q[2]], c[q[3]])


def belt(p, look="leather"):
    cloth(p, look, [(1.03, 0.18, 0.15, -0.036), (0.965, 0.186, 0.157, -0.036)], lambda _: {"hips": 1.0})
    sun(p, "hips", V(0, 1.0, 0.112), V(0, 0, 1), 0.045, 0.07, 10)


def sun(p, bone, at, out, r, far, rays, look="gilt"):
    """A small sun on a surface that looks along `out`."""
    u = unit(np.cross(out, V(0, 1, 0) if abs(out[1]) < 0.9 else V(1, 0, 0)))
    v = np.cross(out, u)
    p.rod(look, bone, at - out * 0.006, at + out * 0.014, r, r * 0.8, 14)
    for k in range(rays):
        t = math.tau * k / rays
        d = u * math.cos(t) + v * math.sin(t)
        p.rod(look, bone, at + d * r * 0.8 + out * 0.004, at + d * (far if k % 2 == 0 else far * 0.84) + out * 0.004, r * 0.16, r * 0.03, 4)


def drawer(p, b):
    hand, axis = b["hand"], b["axis"]
    end = hand + axis * 0.62
    side = unit(np.cross(axis, V(1, 0, 0)))
    p.rod("iron", "sword", hand - axis * 0.2, end, 0.016, 0.019)
    p.rod("haft", "sword", end - side * 0.15, end + side * 0.15, 0.024, 0.024, 9)
    for s in (-1, 1):
        p.rod("gilt", "sword", end + side * s * 0.13, end + side * s * 0.165, 0.03, 0.026, 9)
    p.rod("gilt", "sword", end - axis * 0.06, end - axis * 0.02, 0.029, 0.029, 9)
    # The yoke with its pails.
    y, z = 1.535, -0.115
    p.rod("haft", "chest", V(-0.62, y, z), V(0, y + 0.03, z), 0.022, 0.034, 8)
    p.rod("haft", "chest", V(0, y + 0.03, z), V(0.62, y, z), 0.034, 0.022, 8)
    for s in (-1, 1):
        tip = V(s * 0.6, y, z)
        p.rod("gilt", "chest", tip, tip + V(s * 0.05, 0, 0), 0.028, 0.024, 9)
        rim, foot = V(s * 0.6, 0.98, z + 0.01), V(s * 0.6, 0.74, z + 0.01)
        p.rod("gilt", "chest", foot, rim, 0.095, 0.125, 16, open_top=True)
        p.rod("ink", "chest", rim - V(0, 0.05, 0), rim - V(0, 0.045, 0), 0.115, 0.115, 16)
        for at, r in ((0.02, 0.101), (0.13, 0.115), (0.235, 0.129)):
            p.rod("brass", "chest", foot + V(0, at - 0.009, 0), foot + V(0, at + 0.009, 0), r, r, 16)
        top = V(s * 0.6, 1.2, z + 0.01)
        ring(p, "iron", "chest", rim, V(0, 0, 1), V(0, 1, 0), 0.127, 0.007, 12, 0, math.pi)
        for k in range(8):
            a, c = rim + V(0, 0.125, 0), tip
            m, n = a + (c - a) * k / 8, a + (c - a) * (k + 1) / 8
            p.rod("iron", "chest", m, n, 0.0085 if k % 2 else 0.013, 0.0085 if k % 2 else 0.013, 4)
        del top
    # A leather apron in rags, and the straps that hold it.
    cloth(p, "apron", [(1.36, 0.115, 0.115, 0.01), (1.2, 0.165, 0.13, 0.0), (1.02, 0.175, 0.14, -0.03), (0.86, 0.2, 0.155, -0.03), (0.68, 0.215, 0.17, -0.03), (0.46, 0.225, 0.18, -0.03)],
          torso, -1.25, 1.25, 16, 0.13, 0.05, 3)
    for x in (-0.085, 0.085):
        p.rod("leather", "chest", V(x, 1.36, 0.1), V(x * 0.9, 1.52, 0.0), 0.012, 0.012, 5)
    belt(p)


def clerk(p, b):
    hand, axis, crown = b["hand"], b["axis"], b["crown"]
    tip = hand + axis * 0.7
    p.rod("haft", "sword", hand - axis * 0.12, tip, 0.012, 0.008, 7)
    p.rod("gilt", "sword", hand - axis * 0.15, hand - axis * 0.1, 0.02, 0.016, 8)
    p.rod("gilt", "sword", tip, tip + axis * 0.13, 0.017, 0.002, 6)
    sun(p, "sword", tip, axis, 0.022, 0.06, 8)
    # The astronomers' cap: tall, dented, its cloth hanging down the neck.
    foot = crown - V(0, 0.085, 0.005)
    bend = [(0, 0.118, 0), (0.1, 0.092, -0.006), (0.22, 0.062, -0.02), (0.34, 0.034, -0.045), (0.45, 0.007, -0.085)]
    for (h0, r0, z0), (h1, r1, z1) in zip(bend, bend[1:]):
        p.rod("felt", "head", foot + V(0, h0, z0), foot + V(0, h1, z1), r0, r1, 14)
    p.rod("gilt", "head", foot - V(0, 0.012, 0), foot + V(0, 0.014, 0), 0.122, 0.12, 16)
    sun(p, "head", foot + V(0, 0.09, 0.098), unit(V(0, 0.25, 1)), 0.022, 0.05, 8)
    cloth(p, "felt", [(foot[1], 0.115, 0.115, foot[2]), (foot[1] - 0.12, 0.112, 0.12, foot[2] - 0.01), (foot[1] - 0.26, 0.15, 0.14, foot[2] - 0.02)],
          lambda _: {"head": 1.0}, 0.95, math.tau - 0.95, 16, 0.05, 0.05, 7)
    cloth(p, "robe", [(1.52, 0.07, 0.075, -0.045), (1.45, 0.18, 0.13, -0.035), (1.34, 0.2, 0.172, -0.028), (1.18, 0.195, 0.172, -0.028), (1.0, 0.175, 0.145, -0.035),
                      (0.82, 0.21, 0.175, -0.035), (0.6, 0.245, 0.205, -0.035), (0.4, 0.27, 0.225, -0.035), (0.2, 0.285, 0.24, -0.035)], torso, torn=0.12, folds=0.09, seed=5)
    cloth(p, "robe", [(1.57, 0.08, 0.085, -0.045), (1.52, 0.16, 0.13, -0.04), (1.44, 0.25, 0.17, -0.035), (1.33, 0.265, 0.19, -0.03)], lambda _: {"chest": 1.0}, torn=0.07, folds=0.06, seed=8)
    belt(p)
    sleeves(p, b, "robe")
    # The year's book lies open on the left hand.
    low = b["of"]("forearm.L")
    low = low[low[:, 1] < low[:, 1].min() + 0.05].mean(0)
    at = low + V(-0.015, -0.03, 0.12)
    for s in (-1, 1):
        x = unit(V(s * 1.0, 0.24, 0))
        up = unit(np.cross(V(0, 0, 1), x)) * s
        z = unit(V(0, 0.45, 1))
        up = unit(np.cross(z, x)) * s
        c = at + x * 0.085
        slab(p, "leather", "hand.L", c, x, up, z, (0.09, 0.008, 0.125))
        slab(p, "page", "hand.L", c + up * 0.018 - x * 0.004, x, up, z, (0.08, 0.012, 0.115))
        for k in range(6):
            slab(p, "ink", "hand.L", c + up * 0.0305 + z * (0.085 - 0.034 * k) - x * (0.008 if k % 3 else 0.0), x, up, z, (0.06 if k % 3 else 0.066, 0.0008, 0.004))


def sleeves(p, b, look):
    """Wide sleeves down to the elbow and a rag below it."""
    for side in "LR":
        arm = b["of"](f"upper_arm.{side}")
        top, low = arm[arm[:, 1] > arm[:, 1].max() - 0.06].mean(0), arm[arm[:, 1] < arm[:, 1].min() + 0.05].mean(0)
        down = unit(low - top)
        x = unit(np.cross(down, V(0, 0, 1)))
        z = np.cross(x, down)
        rings = [(0.0, 0.085), (0.4, 0.085), (0.8, 0.09), (1.12, 0.12)]
        rng = random.Random(ord(side))
        rows = [[top + (low - top) * f + down * (rng.uniform(0, 0.09) if f > 1 else 0) + (x * math.cos(t) + z * math.sin(t)) * r
                 for t in (math.tau * k / 14 for k in range(14))] for f, r in rings]
        for a, c in zip(rows, rows[1:]):
            for k in range(14):
                q = [a[k], a[(k + 1) % 14], c[(k + 1) % 14], c[k]]
                n = unit(np.cross(q[1] - q[0], q[3] - q[0]))
                if n @ (q[0] - (top + low) / 2 - down * ((q[0] - (top + low) / 2) @ down)) < 0:
                    q, n = [q[0], q[3], q[2], q[1]], -n
                for t in ((0, 1, 2), (0, 2, 3)):
                    p.tri(look, f"upper_arm.{side}", [q[j] for j in t], [n] * 3)
                    p.tri(look, f"upper_arm.{side}", [q[j] - n * 0.007 for j in t[::-1]], [-n] * 3)


def acolyte(p, b):
    hand, axis, crown = b["hand"], b["axis"], b["crown"]
    # The halo stands behind the skull.
    c = crown + V(0, -0.09, -0.12)
    u, v = V(1, 0, 0), V(0, 1, 0)
    ring(p, "gilt", "head", c, u, v, 0.19, 0.0085, 28)
    ring(p, "gilt", "head", c, u, v, 0.165, 0.004, 28)
    for k in range(32):
        t = math.tau * k / 32
        far = (0.4, 0.27, 0.33, 0.27)[k % 4]
        d = u * math.sin(t) + v * math.cos(t)
        if d[1] < -0.72:
            continue
        p.rod("gilt", "head", c + d * 0.185, c + d * far, 0.0095, 0.002, 4)
    p.rod("gilt", "head", c + V(0, -0.19, 0), crown + V(0, -0.2, -0.08), 0.01, 0.01, 5)
    # The censer on three chains, swung like a flail.
    p.rod("haft", "sword", hand - axis * 0.14, hand + axis * 0.2, 0.017, 0.017)
    p.rod("gilt", "sword", hand + axis * 0.2, hand + axis * 0.24, 0.024, 0.018, 8)
    start = hand + axis * 0.23
    d = unit(axis + V(0, -0.55, 0))
    x = unit(np.cross(d, V(0, 0, 1)))
    z = np.cross(d, x)
    lid = start + d * 0.24
    for k in range(3):
        t = math.tau * k / 3
        out = (x * math.cos(t) + z * math.sin(t))
        a, c2 = start, lid + out * 0.07 + d * 0.05
        for i in range(8):
            m, n = a + (c2 - a) * i / 8, a + (c2 - a) * (i + 1) / 8
            r = 0.009 if i % 2 else 0.0055
            p.rod("brass", "sword", m, n, r, r, 4)
    shape = [(0.0, 0.012), (0.03, 0.03), (0.07, 0.068), (0.105, 0.083), (0.12, 0.09), (0.15, 0.083), (0.2, 0.055), (0.235, 0.02), (0.27, 0.006)]
    for (h0, r0), (h1, r1) in zip(shape, shape[1:]):
        p.rod("gilt", "sword", lid + d * h0, lid + d * h1, r0, r1, 14)
    for k in range(8):
        t = math.tau * (k + 0.5) / 8
        out = x * math.cos(t) + z * math.sin(t)
        q = lid + d * 0.085 + out * 0.072
        p.rod("ember", "sword", q, q + out * 0.007 - d * 0.003, 0.013, 0.012, 6)
    # A linen skirt and a scarf across the ribs.
    cloth(p, "linen", [(1.04, 0.155, 0.125, -0.04), (0.88, 0.19, 0.16, -0.035), (0.68, 0.225, 0.185, -0.035), (0.42, 0.255, 0.21, -0.035)], torso, torn=0.2, folds=0.09, seed=9)
    cloth(p, "linen", [(1.57, 0.085, 0.09, -0.045), (1.52, 0.16, 0.125, -0.04), (1.44, 0.245, 0.165, -0.035), (1.33, 0.25, 0.185, -0.03)], lambda _: {"chest": 1.0}, torn=0.07, folds=0.07, seed=4, slant=0.24)
    belt(p)
    sleeves(p, b, "linen")


def shade_bearer(p, b):
    board = b["of"]("shield")
    at = board.mean(0)
    out = np.linalg.svd(board - at, full_matrices=False)[2][2]
    out = out if out[0] > 0 else -out
    u = unit(np.cross(V(0, 1, 0), out))
    v = np.cross(out, u)
    r = 0.47
    at = at + out * 0.03
    # Hollowed a little, black as pitch, with the sun's rays round its rim.
    for h0, r0, h1, r1, look in ((-0.02, r, 0.012, r, "gilt"), (0.012, r, 0.03, r - 0.02, "gilt"), (0.03, r - 0.02, 0.022, r - 0.055, "gilt"), (0.031, r - 0.05, 0.05, 0.2, "black"), (0.05, 0.2, 0.062, 0.1, "black"), (0.062, 0.1, 0.1, 0.05, "steel")):
        p.rod(look, "shield", at + out * h0, at + out * h1, r0, r1, 28)
    sun(p, "shield", at + out * 0.056, out, 0.1, 0.22, 16)
    for k in range(20):
        t = math.tau * k / 20
        d = u * math.cos(t) + v * math.sin(t)
        p.rod("gilt", "shield", at + d * (r - 0.02), at + d * (r + (0.12 if k % 2 == 0 else 0.07)), 0.018, 0.003, 5)
    arm = b["of"]("forearm.L").mean(0)
    p.rod("leather", "shield", at - out * 0.02, arm, 0.03, 0.03, 6)
    # What is left of the temple's harness.
    cloth(p, "steel", [(1.5, 0.1, 0.1, -0.04), (1.44, 0.18, 0.14, -0.033), (1.3, 0.2, 0.175, -0.027), (1.14, 0.185, 0.165, -0.028), (1.02, 0.17, 0.142, -0.035)], torso)
    sun(p, "chest", V(0, 1.33, 0.147), V(0, 0, 1), 0.04, 0.095, 12)
    cloth(p, "dusk", [(1.03, 0.16, 0.13, -0.04), (0.88, 0.195, 0.165, -0.035), (0.68, 0.23, 0.19, -0.035), (0.44, 0.25, 0.205, -0.035)], torso, torn=0.18, folds=0.09, seed=12)
    belt(p)
    for side, s in (("L", 1), ("R", -1)):
        bone = b["of"](f"upper_arm.{side}")
        top = bone[bone[:, 1] > bone[:, 1].max() - 0.07].mean(0)
        for k, (drop, size) in enumerate(((0.0, 0.1), (0.055, 0.105), (0.11, 0.1))):
            p.dome("gilt" if k == 0 else "steel", f"upper_arm.{side}", top + V(s * 0.02, -0.03 - drop, 0), size, 0.85 - 0.12 * k)
        shin = b["of"](f"shin.{side}")
        knee = shin[shin[:, 1] > shin[:, 1].max() - 0.06].mean(0)
        p.rod("steel", f"shin.{side}", V(knee[0], 0.09, -0.03), V(knee[0], knee[1] - 0.02, -0.01), 0.058, 0.07, 10)
        p.dome("gilt", f"shin.{side}", knee + V(0, -0.045, 0.01), 0.074, 0.9)
    # A helm without a face: a brow band and a crest of rays.
    c = b["crown"]
    p.dome("steel", "head", c - V(0, 0.1, 0.0), 0.122, 1.02)
    p.rod("gilt", "head", c - V(0, 0.11, 0), c - V(0, 0.085, 0), 0.126, 0.126, 16)
    for k in range(7):
        t = math.radians(-54 + 18 * k)
        d = V(math.sin(t), math.cos(t), 0)
        p.rod("gilt", "head", c + V(0, -0.1, 0.02) + d * 0.115, c + V(0, -0.1, 0.02) + d * (0.23 if k % 2 else 0.19), 0.01, 0.002, 5)


def solenne(p, b):
    hand, axis, crown = b["hand"], b["axis"], b["crown"]
    # The eclipse: a black disc, a thin burning rim, and long uneven rays.
    c = crown + V(0, -0.07, -0.15)
    u, v, back = V(1, 0, 0), V(0, 1, 0), V(0, 0, -1)
    p.rod("black", "head", c + back * 0.012, c - back * 0.012, 0.25, 0.25, 40)
    ring(p, "blaze", "head", c, u, v, 0.258, 0.011, 40)
    rng = random.Random(25)
    for k in range(36):
        t = math.tau * k / 36
        d = u * math.sin(t) + v * math.cos(t)
        if d[1] < -0.62:
            continue
        far = (0.56 if k % 9 == 0 else 0.4 if k % 3 == 0 else 0.33) * rng.uniform(0.94, 1.06)
        p.rod("gilt", "head", c + d * 0.255, c + d * far, 0.012, 0.002, 4)
    p.rod("gilt", "head", c + V(0, -0.24, 0), V(0, 1.5, -0.12), 0.013, 0.013, 6)
    p.rod("gilt", "head", crown - V(0, 0.075, 0), crown - V(0, 0.045, 0), 0.112, 0.108, 18)
    sun(p, "head", crown + V(0, -0.06, 0.108), V(0, 0, 1), 0.02, 0.05, 8)
    # Her staff: the hand of the great clock.
    tip = hand + axis * 0.86
    p.rod("gilt", "sword", hand - axis * 0.3, tip, 0.014, 0.014, 8)
    side = unit(np.cross(axis, V(1, 0, 0)))
    ring(p, "gilt", "sword", tip + axis * 0.1, axis, side, 0.1, 0.012, 20)
    p.rod("black", "sword", tip + axis * 0.1 - np.cross(axis, side) * 0.006, tip + axis * 0.1 + np.cross(axis, side) * 0.006, 0.092, 0.092, 20)
    p.rod("gilt", "sword", tip + axis * 0.2, tip + axis * 0.4, 0.02, 0.002, 6)
    p.rod("gilt", "sword", hand - axis * 0.3, hand - axis * 0.42, 0.02, 0.004, 6)
    # A long black robe with a golden hem, and a mantle over it.
    cloth(p, "dusk", [(1.52, 0.07, 0.075, -0.045), (1.45, 0.18, 0.13, -0.035), (1.34, 0.2, 0.172, -0.028), (1.18, 0.195, 0.172, -0.028), (1.0, 0.175, 0.145, -0.035),
                      (0.82, 0.215, 0.18, -0.035), (0.6, 0.26, 0.22, -0.035), (0.4, 0.3, 0.25, -0.04), (0.12, 0.335, 0.28, -0.045)], torso, torn=0.08, folds=0.1, seed=6)
    cloth(p, "gold_cloth", [(1.57, 0.08, 0.085, -0.045), (1.52, 0.16, 0.13, -0.04), (1.44, 0.25, 0.17, -0.035), (1.33, 0.265, 0.19, -0.03)], lambda _: {"chest": 1.0}, torn=0.05, folds=0.06, seed=2)
    sun(p, "chest", V(0, 1.36, 0.165), V(0, 0, 1), 0.035, 0.09, 12)
    cloth(p, "gold_cloth", [(1.0, 0.075, 0.165, -0.03), (0.6, 0.085, 0.235, -0.03), (0.2, 0.095, 0.285, -0.035)], torso, -0.9, 0.9, 8, 0.05, 0.03, 3)
    belt(p)
    sleeves(p, b, "dusk")


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    make("creature_sun_drawer", drawer, SKELETON, worn=WORN)
    make("creature_sun_clerk", clerk, SKELETON, worn=WORN)
    make("creature_sun_acolyte", acolyte, SKELETON, worn=WORN)
    make("creature_sun_shadebearer", shade_bearer, SKELETON, keeps=("sword",), worn=WORN)
    make("creature_sun_solenne", solenne, SKELETON, worn=WORN)

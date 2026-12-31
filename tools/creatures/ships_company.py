"""Makes the drowned company of the Silver Sovereign out of the risen skeleton (needs numpy).

    python3 tools/creatures/ships_company.py

The hand (creature_ship_hand.glb) has a knotted kerchief, a striped shirt in rags and a boarding axe.
The gunner (creature_ship_gunner.glb) has a leather apron, cartridges at the belt and a linstock whose
match still burns. The marine (creature_ship_marine.glb) keeps the sword and shield, in a blue coat with
white cross belts and a tall cap. The quartermaster (creature_ship_quartermaster.glb) wears a
three-cornered hat and a long coat, and strikes with the hammer of the ship's bell. The captain
(creature_ship_captain.glb) has the same coat in black and silver, a cloak and a rapier with stars along
its blade. Bones and clips stay as they are.
"""
import math
import sys

import numpy as np

import thing_body
from risen_miner import BASE, GLOWS, LOOKS, make
from sun_servants import SKELETON, V, WORN, belt, cloth, ring, slab, sleeves, sun, torso, unit

LOOKS.update({
    "shirt": ([0.3, 0.28, 0.24], 0, 0.95), "stripe": ([0.05, 0.075, 0.13], 0, 0.95), "kerchief": ([0.2, 0.035, 0.025], 0, 0.95),
    "navy": ([0.03, 0.048, 0.095], 0, 0.92), "white": ([0.36, 0.34, 0.29], 0, 0.9), "silver": ([0.42, 0.42, 0.4], 0.85, 0.4),
    "bronze": ([0.2, 0.16, 0.08], 0.8, 0.45), "match": ([1.0, 0.36, 0.06], 0, 0.6), "star": ([0.6, 0.45, 1.0], 0, 0.5), "cloak": ([0.05, 0.03, 0.085], 0, 0.93), "coal": ([0.022, 0.021, 0.026], 0, 0.93), "breeches": ([0.13, 0.115, 0.09], 0, 0.95),
})
GLOWS.update({"match": [1.0, 0.32, 0.04], "star": [0.55, 0.35, 1.0]})
WORN = {**WORN, "shirt": (0.36, 0.24), "stripe": (0.3, 0.24), "kerchief": (0.35, 0.24), "navy": (0.34, 0.24), "white": (0.4, 0.16),
        "silver": (0.5, 0.25), "bronze": (0.5, 0.25), "breeches": (0.35, 0.24), "cloak": (0.35, 0.24), "coal": (0.4, 0.3)}


def cone(crown, down=0.1):
    return crown - V(0, down, 0)


def shirt(p, b, look, low=1.02, stripe=None):
    """Down to the belt, in rags, with its sleeves; a stripe every hand's breadth."""
    rings = [(1.53, 0.075, 0.08, -0.045), (1.46, 0.185, 0.135, -0.036), (1.36, 0.2, 0.172, -0.028), (1.26, 0.198, 0.174, -0.028), (1.16, 0.192, 0.168, -0.029), (low + 0.04, 0.178, 0.15, -0.034), (low - 0.1, 0.19, 0.16, -0.035)]
    if stripe is None:
        cloth(p, look, rings, torso, torn=0.08, folds=0.05, seed=3)
    else:
        n = 14
        at = lambda y: [np.interp(-y, [-r[0] for r in rings], [r[i] for r in rings]) for i in (1, 2, 3)]
        ys = [1.53 + (low - 0.1 - 1.53) * k / n for k in range(n + 1)]
        for k in range(n):
            cloth(p, stripe if k % 2 else look, [(y, *at(y)) for y in ys[k:k + 2]], torso, torn=0.06 if k == n - 1 else 0.0, seed=3)
    sleeves(p, b, look)


def breeches(p, look="breeches"):
    cloth(p, look, [(1.03, 0.165, 0.135, -0.036), (0.88, 0.19, 0.155, -0.035), (0.72, 0.205, 0.165, -0.035), (0.52, 0.2, 0.165, -0.035)], torso, torn=0.14, folds=0.07, seed=11)


def hand(p, b):
    grip, axis, crown = b["hand"], b["axis"], b["crown"]
    # A boarding axe: a bit on one side, a spike on the other.
    end = grip + axis * 0.58
    side = unit(np.cross(axis, V(1, 0, 0)))
    flat = np.cross(axis, side)
    p.rod("haft", "sword", grip - axis * 0.18, end + axis * 0.05, 0.016, 0.019)
    p.rod("iron", "sword", end - axis * 0.045, end + axis * 0.045, 0.028, 0.028, 8)
    for s in (-1, 1):
        lip = [end + side * 0.02 + axis * 0.03, end + side * 0.02 - axis * 0.03, end + side * 0.17 - axis * 0.1, end + side * 0.185, end + side * 0.17 + axis * 0.085]
        thick = [q + flat * s * (0.016 if i < 2 else 0.002) for i, q in enumerate(lip)]
        for t in ((0, 1, 2), (0, 2, 3), (0, 3, 4)):
            t = t if s > 0 else t[::-1]
            p.flat("iron", "sword", *(thick[i] for i in t))
    p.rod("iron", "sword", end - side * 0.02, end - side * 0.19 - axis * 0.03, 0.02, 0.003, 6)
    # A kerchief, knotted behind, its ends hanging.
    c = cone(crown)
    p.dome("kerchief", "head", c, 0.122, 1.0)
    p.rod("kerchief", "head", c - V(0, 0.02, 0), c + V(0, 0.012, 0), 0.127, 0.125, 16)
    knot = c + V(0, -0.01, -0.13)
    p.dome("kerchief", "head", knot - V(0, 0.015, 0), 0.03, 0.9)
    for s in (-1, 1):
        p.rod("kerchief", "head", knot, knot + V(s * 0.05, -0.13, -0.035), 0.016, 0.022, 5)
    shirt(p, b, "shirt", stripe="stripe")
    breeches(p)
    belt(p)


def gunner(p, b):
    grip, axis, crown = b["hand"], b["axis"], b["crown"]
    # The linstock: a forked staff with a slow match wound round it, burning at both ends.
    end = grip + axis * 0.74
    side = unit(np.cross(axis, V(1, 0, 0)))
    flat = np.cross(axis, side)
    p.rod("haft", "sword", grip - axis * 0.3, end, 0.015, 0.018)
    p.rod("iron", "sword", grip - axis * 0.3, grip - axis * 0.42, 0.02, 0.003, 7)
    p.rod("bronze", "sword", end - axis * 0.05, end + axis * 0.02, 0.026, 0.024, 9)
    for s in (-1, 1):
        a, m = end + side * s * 0.02, end + side * s * 0.075 + axis * 0.07
        p.rod("bronze", "sword", a, m, 0.012, 0.01, 6)
        p.rod("bronze", "sword", m, m + axis * 0.09 - side * s * 0.02, 0.01, 0.006, 6)
        p.rod("match", "sword", m + axis * 0.085 - side * s * 0.02, m + axis * 0.12 - side * s * 0.03, 0.015, 0.007, 7)
    twist = lambda k: end - axis * (0.05 + 0.02 * k) + (side * math.cos(k * 0.9) + flat * math.sin(k * 0.9)) * 0.022
    for k in range(18):
        p.rod("white", "sword", twist(k), twist(k + 1), 0.007, 0.007, 5)
    c = cone(crown)
    p.rod("stripe", "head", c - V(0, 0.03, 0), c + V(0, 0.022, 0), 0.127, 0.121, 16)
    for s in (-1, 1):
        p.rod("stripe", "head", c + V(0, 0, -0.12), c + V(s * 0.04, -0.15, -0.16), 0.014, 0.02, 5)
    breeches(p)
    cloth(p, "apron", [(1.38, 0.115, 0.115, 0.012), (1.2, 0.165, 0.135, 0.0), (1.02, 0.18, 0.145, -0.03), (0.84, 0.21, 0.165, -0.03), (0.64, 0.225, 0.18, -0.03), (0.46, 0.232, 0.19, -0.03)], torso, -1.25, 1.25, 16, 0.1, 0.05, 6)
    for x in (-0.085, 0.085):
        p.rod("leather", "chest", V(x, 1.38, 0.1), V(x * 0.9, 1.52, 0.0), 0.012, 0.012, 5)
    belt(p)
    # A row of cartridges, and the powder horn on its strap.
    for k in range(5):
        t = math.radians(38 + 15 * k)
        at = V(math.sin(t) * 0.196, 0.955, math.cos(t) * 0.165 - 0.036)
        p.rod("white", "hips", at - V(0, 0.05, 0), at + V(0, 0.045, 0), 0.017, 0.017, 7)
        p.rod("iron", "hips", at + V(0, 0.045, 0), at + V(0, 0.06, 0), 0.018, 0.012, 7)
    horn = [V(-0.2, 0.94, 0.03), V(-0.235, 0.87, 0.07), V(-0.24, 0.81, 0.13), V(-0.225, 0.78, 0.2)]
    for a, c2, r0, r1 in zip(horn, horn[1:], (0.042, 0.036, 0.026), (0.036, 0.026, 0.012)):
        p.rod("bone", "hips", a, c2, r0, r1, 9)
    p.rod("bronze", "hips", horn[0] + V(0.004, 0.012, -0.005), horn[0], 0.045, 0.045, 10)


def cross_belts(p):
    """Two white belts over the breast and a silver plate where they meet."""
    for s in (-1, 1):
        points = [V(s * 0.12, 1.5, 0.02), V(s * 0.1, 1.44, 0.125), V(0, 1.27, 0.166), V(-s * 0.115, 1.12, 0.142), V(-s * 0.175, 1.03, 0.07)]
        for a, c in zip(points, points[1:]):
            along = unit(c - a)
            out = unit(V((a[0] + c[0]) * 0.5, 0, 0.3))
            slab(p, "white", "chest", (a + c) / 2 + out * 0.012, along, unit(np.cross(out, along)), out, (np.linalg.norm(c - a) / 2 + 0.006, 0.026, 0.005))
    slab(p, "silver", "chest", V(0, 1.27, 0.186), V(1, 0, 0), V(0, 1, 0), V(0, 0, 1), (0.032, 0.04, 0.006))


def coat(p, b, look, facing, low, seed):
    """A sea officer's coat: closed over the breast, open below, turned out along both edges."""
    cloth(p, look, [(1.54, 0.075, 0.082, -0.045), (1.46, 0.19, 0.137, -0.036), (1.36, 0.206, 0.176, -0.028), (1.2, 0.2, 0.176, -0.028), (1.02, 0.18, 0.15, -0.035)], torso, seed=seed)
    skirt = [(1.03, 0.182, 0.152, -0.035), (0.84, 0.225, 0.185, -0.04), (0.62, 0.262, 0.215, -0.045), (low, 0.29, 0.245, -0.055)]
    cloth(p, look, skirt, torso, 0.42, math.tau - 0.42, 22, 0.09, 0.07, seed)
    for s in (-1, 1):
        lo, hi = sorted((s * 0.42, s * 0.6))
        cloth(p, facing, [(y, w + 0.006, d + 0.006, f) for y, w, d, f in skirt], torso, lo % math.tau, lo % math.tau + hi - lo, 2, 0.04, 0.0, seed)
    sleeves(p, b, look)
    for side, s in (("L", 1), ("R", -1)):
        arm = b["of"](f"upper_arm.{side}")
        top = arm[arm[:, 1] > arm[:, 1].max() - 0.07].mean(0)
        p.dome("silver", f"upper_arm.{side}", top + V(s * 0.02, 0.012, 0), 0.075, 0.3)
        for k in range(9):
            t = math.tau * k / 9
            d = V(math.cos(t) * 0.07, 0, math.sin(t) * 0.07)
            p.rod("silver", f"upper_arm.{side}", top + V(s * 0.02, 0.014, 0) + d, top + V(s * 0.025, -0.045, 0) + d * 1.08, 0.008, 0.005, 4)
    for k in range(5):
        for s in (-1, 1):
            at = V(s * 0.06, 1.42 - 0.085 * k, 0)
            at[2] = np.interp(-at[1], [-1.46, -1.36, -1.2, -1.02], [0.1, 0.146, 0.146, 0.113]) - 0.004
            p.rod("silver", "chest" if at[1] > 1.08 else "hips", at, at + V(0, 0, 0.012), 0.012, 0.01, 8)


def marine(p, b):
    crown = b["crown"]
    coat(p, b, "navy", "white", 0.58, 9)
    cross_belts(p)
    breeches(p, "white")
    belt(p)
    # A tall cap with a silver plate and a bent plume.
    c = cone(crown, 0.085)
    p.rod("black", "head", c - V(0, 0.012, 0), c + V(0, 0.17, -0.02), 0.12, 0.132, 18)
    p.rod("silver", "head", c - V(0, 0.016, 0), c + V(0, 0.008, 0), 0.125, 0.125, 18)
    p.rod("silver", "head", c + V(0, 0.156, -0.018), c + V(0, 0.176, -0.02), 0.137, 0.137, 18)
    sun(p, "head", c + V(0, 0.085, 0.118), V(0, 0.03, 1), 0.026, 0.05, 8, "silver")
    slab(p, "leather", "head", c + V(0, -0.012, 0.135), V(1, 0, 0), V(0, 1, 0.35), V(0, -0.35, 1), (0.08, 0.004, 0.04))
    stem = [c + V(0.0, 0.17, 0.09), c + V(0.02, 0.27, 0.085), c + V(0.05, 0.34, 0.05), c + V(0.085, 0.36, 0.0)]
    for a, d, r0, r1 in zip(stem, stem[1:], (0.012, 0.026, 0.024), (0.026, 0.024, 0.004)):
        p.rod("white", "head", a, d, r0, r1, 7)


def quartermaster(p, b):
    grip, axis = b["hand"], b["axis"]
    # The hammer of the ship's bell: a bronze head on a long haft, a rope's end at its foot.
    end = grip + axis * 0.62
    side = unit(np.cross(axis, V(1, 0, 0)))
    p.rod("haft", "sword", grip - axis * 0.2, end, 0.018, 0.022)
    p.rod("bronze", "sword", end - side * 0.13, end + side * 0.13, 0.058, 0.058, 12)
    for s in (-1, 1):
        p.rod("silver", "sword", end + side * s * 0.07, end + side * s * 0.09, 0.064, 0.064, 12)
        p.rod("bronze", "sword", end + side * s * 0.13, end + side * s * 0.155, 0.058, 0.044, 12)
    foot = grip - axis * 0.2
    for k in range(5):
        p.rod("white", "sword", foot - V(0, 0.045 * k, 0) - axis * 0.008 * k, foot - V(0, 0.045 * (k + 1), 0) - axis * 0.008 * (k + 1), 0.011, 0.014 if k == 3 else 0.01, 6)
    officer(p, b, "navy")


def captain(p, b):
    grip, axis = b["hand"], b["axis"]
    # The Wrong Star: a rapier with a shell for the hand, and stars in its fuller that still burn.
    tip = grip + axis * 1.02
    side = unit(np.cross(axis, V(1, 0, 0)))
    flat = np.cross(axis, side)
    p.rod("silver", "sword", grip + axis * 0.06, tip, 0.014, 0.003, 6)
    p.rod("silver", "sword", grip + axis * 0.05, grip + axis * 0.085, 0.075, 0.035, 14)
    p.rod("black", "sword", grip - axis * 0.1, grip + axis * 0.05, 0.015, 0.015, 7)
    p.dome("silver", "sword", grip - axis * 0.12, 0.024, 1.0)
    for a, c in ((side * 0.0, axis * 0.05), (side * 0.07, axis * 0.03)):
        p.rod("silver", "sword", grip + a - axis * (0.1 if a @ a == 0 else 0.03), grip + side * 0.07 + c, 0.006, 0.006, 5)
    p.rod("silver", "sword", grip + axis * 0.06 - side * 0.13, grip + axis * 0.06 + side * 0.13, 0.008, 0.008, 6)
    for k in range(7):
        q = grip + axis * (0.16 + 0.11 * k)
        for s in (-1, 1):
            p.rod("star", "sword", q + flat * s * 0.008, q + flat * s * 0.016, 0.011 - 0.0008 * k, 0.002, 4)
    officer(p, b, "coal", low=0.24)
    # A boat cloak from both shoulders.
    cloth(p, "cloak", [(1.55, 0.14, 0.12, -0.055), (1.46, 0.25, 0.18, -0.06), (1.2, 0.29, 0.24, -0.075), (0.8, 0.34, 0.3, -0.1), (0.45, 0.38, 0.35, -0.13), (0.14, 0.41, 0.4, -0.16)],
          torso, 1.75, math.tau - 1.75, 18, 0.14, 0.08, 21)
    for s in (-1, 1):
        sun(p, "chest", V(s * 0.15, 1.475, 0.085), unit(V(s * 0.3, 0.3, 1)), 0.02, 0.045, 8, "silver")


def officer(p, b, cloth_of, low=0.34):
    """An officer's coat, neckcloth, breeches, hat and call."""
    crown = b["crown"]
    coat(p, b, cloth_of, "silver", low, 14)
    cloth(p, "white", [(1.55, 0.055, 0.03, 0.045), (1.44, 0.07, 0.035, 0.085), (1.34, 0.055, 0.03, 0.135)], lambda _: {"chest": 1.0}, -1.4, 1.4, 8, 0.03, 0.08, 4)
    breeches(p, "white")
    belt(p)
    # The hat: a low crown and a brim turned up on three sides, edged with silver.
    c = cone(crown, 0.095)
    p.dome("black", "head", c, 0.126, 0.95)
    p.rod("silver", "head", c - V(0, 0.004, 0), c + V(0, 0.016, 0), 0.129, 0.128, 18)
    n = 30
    rim = lambda t, far: V(math.sin(t) * (0.126 + far * (0.115 - 0.055 * math.cos(3 * t - math.pi))), 0, math.cos(t) * (0.128 + far * (0.115 - 0.055 * math.cos(3 * t - math.pi))))
    up = lambda t: 0.05 + 0.085 * (0.5 + 0.5 * math.cos(3 * t - math.pi))
    for k in range(n):
        t, u = math.tau * k / n, math.tau * (k + 1) / n
        low, high = [c + rim(q, 0) for q in (t, u)], [c + rim(q, 1) + V(0, up(q), 0) for q in (t, u)]
        for q in ((low[0], low[1], high[1], high[0]), (low[1] - V(0, .008, 0), low[0] - V(0, .008, 0), high[0] - V(0, .008, 0), high[1] - V(0, .008, 0))):
            p.flat("black", "head", q[0], q[1], q[2])
            p.flat("black", "head", q[0], q[2], q[3])
        p.rod("silver", "head", high[0], high[1], 0.008, 0.008, 5)
    # His call on its chain.
    ring(p, "silver", "chest", V(0, 1.36, 0.1), V(1, 0, 0), unit(V(0, 1, -0.55)), 0.11, 0.005, 20)
    p.rod("silver", "chest", V(-0.045, 1.245, 0.172), V(0.05, 1.235, 0.172), 0.009, 0.006, 7)
    p.dome("silver", "chest", V(0.05, 1.225, 0.172), 0.017, 1.0)


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    make("creature_ship_hand", hand, BASE, worn=WORN)
    make("creature_ship_gunner", gunner, BASE, worn=WORN)
    make("creature_ship_marine", marine, SKELETON, keeps=("sword", "shield"), worn=WORN)
    make("creature_ship_quartermaster", quartermaster, SKELETON, worn=WORN)
    make("creature_ship_captain", captain, SKELETON, worn=WORN)

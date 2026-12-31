"""Makes the Order of the Weeping Censer as it was before the abbey, and what it burns (needs numpy).

    python3 tools/creatures/censer_order.py

Out of the risen skeleton, all in waxed black with a beaked bronze mask: the warden with a censer on
its chains (creature_censer_warden.glb), the kindler with a shovel of coals and a coal basket on the
back (creature_censer_kindler.glb), and the Reliquary Warden, broader, with a gilt mitre and the great
censer (creature_reliquary_warden.glb). The kept dead wear what is left of their shrouds
(creature_kept_dead.glb). Bones and clips stay as they are. And the standing censer itself, which one
can knock over (creature_censer.glb, body: thing_body.py).
"""
import math
import random
import sys

import numpy as np

import thing_body
from risen_miner import GLOWS, LOOKS, Parts, flat_uv, make, worn_picture
from sun_servants import SKELETON, V, WORN, belt, cloth, ring, sleeves, sun, torso, unit

LOOKS.update({
    "wax": ([0.018, 0.017, 0.016], 0, 0.5), "wax_hem": ([0.05, 0.043, 0.036], 0, 0.85), "bronze": ([0.23, 0.14, 0.055], 0.85, 0.42),
    "verdigris": ([0.06, 0.13, 0.105], 0.4, 0.7), "lens": ([0.05, 0.16, 0.09], 0.1, 0.18), "shroud": ([0.3, 0.27, 0.22], 0, 0.95),
    "thread": ([0.1, 0.02, 0.015], 0, 0.9), "coal": ([0.02, 0.016, 0.014], 0, 0.95), "ash": ([0.27, 0.255, 0.24], 0, 1.0),
})
GLOWS.update({"lens": [0.05, 0.3, 0.13], "coal_lit": [1.0, 0.26, 0.03]})
LOOKS["coal_lit"] = ([0.6, 0.13, 0.02], 0, 0.8)
WORN = WORN | {"wax": (0.45, 0.2), "wax_hem": (0.45, 0.3), "bronze": (0.6, 0.25), "verdigris": (0.5, 0.3), "shroud": (0.42, 0.26), "ash": (0.3, 0.3)}


def mask(p, crown, long=0.4, look="bronze"):
    """A helm of sheet bronze with a beak that bends down, and two lenses of green glass."""
    c = crown - V(0, 0.105, 0.0)
    p.dome(look, "head", c, 0.128, 1.0)
    p.rod(look, "head", c - V(0, 0.15, -0.01), c + V(0, 0.004, 0), 0.098, 0.128, 14)
    root = c + V(0, -0.045, 0.085)
    bend = [(share * long, y * long, r) for share, y, r in ((0.0, 0.0, 0.082), (0.25, -0.01, 0.066), (0.5, -0.07, 0.049), (0.76, -0.19, 0.029), (1.0, -0.36, 0.005))]
    for (z0, y0, r0), (z1, y1, r1) in zip(bend, bend[1:]):
        p.rod(look, "head", root + V(0, y0, z0), root + V(0, y1, z1), r0, r1, 11)
    for z, y, r in ((0.12 * long, -0.005 * long, 0.077), (0.46 * long, -0.06 * long, 0.055)):
        p.rod("verdigris", "head", root + V(0, y, z - 0.006), root + V(0, y - 0.002, z + 0.006), r, r * 0.96, 11)
    for s in (-1, 1):
        # Breathing holes along the beak.
        for k in range(3):
            at = root + V(s * (0.063 - 0.007 * k), 0.004 - 0.008 * k, 0.085 + 0.03 * k)
            p.rod("coal", "head", at, at + V(s * 0.008, 0.002, 0.002), 0.006, 0.006, 6)
        at = c + V(s * 0.052, 0.008, 0.098)
        out = unit(V(s * 0.42, 0.05, 1))
        p.rod("verdigris", "head", at, at + out * 0.03, 0.036, 0.034, 12)
        p.rod("lens", "head", at + out * 0.026, at + out * 0.036, 0.026, 0.02, 12)
    for k in range(7):
        t = math.tau * k / 7 + 0.4
        if math.cos(t) < 0.3:
            at = c + V(math.sin(t) * 0.125, -0.01, math.cos(t) * 0.125)
            p.rod("verdigris", "head", at, at + unit(V(math.sin(t), 0, math.cos(t))) * 0.008, 0.009, 0.007, 6)


def hat(p, crown):
    """The broad waxed hat, its brim gone soft."""
    c = crown - V(0, 0.055, 0.01)
    rng = random.Random(4)
    rows = []
    for r, y in ((0.125, 0.0), (0.2, -0.012), (0.275, -0.045)):
        rows.append([c + V(math.sin(t) * r, y + (rng.uniform(-0.016, 0.012) if r > 0.15 else 0) - 0.03 * abs(math.sin(t)) * (r > 0.25), math.cos(t) * r)
                     for t in (math.tau * k / 20 for k in range(20))])
    for a, b in zip(rows, rows[1:]):
        for k in range(20):
            q = [a[k], b[k], b[(k + 1) % 20], a[(k + 1) % 20]]
            for r in (q, q[::-1]):
                low = V(0, 0.0 if r is q else -0.009, 0)
                p.flat("wax", "head", r[0] + low, r[1] + low, r[2] + low)
                p.flat("wax", "head", r[0] + low, r[2] + low, r[3] + low)
    p.rod("wax", "head", c, c + V(0.004, 0.1, -0.012), 0.127, 0.098, 16)
    p.rod("bronze", "head", c + V(0, 0.008, 0), c + V(0, 0.03, 0), 0.13, 0.127, 16)


def hood(p, crown, look="wax"):
    c = crown
    cloth(p, look, [(c[1] + 0.022, 0.03, 0.03, c[2] - 0.03), (c[1] - 0.02, 0.105, 0.1, c[2] - 0.02), (c[1] - 0.1, 0.15, 0.14, c[2] - 0.02), (c[1] - 0.24, 0.145, 0.145, c[2] - 0.03),
                    (c[1] - 0.33, 0.2, 0.16, c[2] - 0.03)], lambda at: {"head": 1.0} if at[1] > c[1] - 0.26 else {"neck": 0.5, "chest": 0.5}, 0.75, math.tau - 0.75, 18, 0.03, 0.04, 5)


def coat(p, b, hem="wax_hem", wide=1.0, seed=3):
    """Waxed cloth from the neck to the ankles, and gloves: nothing of what is inside shows."""
    cloth(p, "wax", [(1.55, 0.075, 0.08, -0.045), (1.46, 0.185 * wide, 0.135, -0.035), (1.34, 0.21 * wide, 0.178, -0.028), (1.18, 0.205 * wide, 0.178, -0.028), (1.0, 0.185 * wide, 0.152, -0.035),
                     (0.82, 0.22 * wide, 0.182, -0.035), (0.6, 0.255 * wide, 0.215, -0.035), (0.38, 0.28 * wide, 0.235, -0.035), (0.2, 0.295 * wide, 0.25, -0.035)], torso, torn=0.05, folds=0.085, seed=seed)
    cloth(p, hem, [(0.235, 0.297 * wide, 0.252, -0.035), (0.07, 0.31 * wide, 0.265, -0.035)], torso, torn=0.07, folds=0.085, seed=seed)
    cloth(p, "wax", [(1.6, 0.085, 0.09, -0.045), (1.53, 0.17, 0.135, -0.04), (1.44, 0.262 * wide, 0.178, -0.035), (1.3, 0.285 * wide, 0.205, -0.03), (1.2, 0.3 * wide, 0.215, -0.03)],
          lambda _: {"chest": 1.0}, torn=0.04, folds=0.07, seed=seed + 5)
    # Tears of bronze down the breast, one for each year.
    for k in range(4):
        at = V(0.0, 1.4 - 0.062 * k, 0.172 + 0.006 * k)
        p.rod("bronze", "chest", at, at + V(0, 0, 0.012), 0.015, 0.011, 8)
        p.rod("bronze", "chest", at + V(0, 0.01, 0.006), at + V(0, 0.034, 0.004), 0.009, 0.002, 6)
    belt(p, "leather")
    sleeves(p, b, "wax")
    for side in "LR":
        arm, upper = b["of"](f"forearm.{side}"), b["of"](f"upper_arm.{side}")
        top = upper[upper[:, 1] < upper[:, 1].min() + 0.05].mean(0)
        far = np.linalg.norm(arm - top, axis=1)
        low = arm[far > far.max() - 0.05].mean(0)
        d = unit(low - top)
        p.rod("wax", f"forearm.{side}", top - d * 0.05, low - d * 0.02, 0.075, 0.06, 10)
        p.rod("leather", f"forearm.{side}", low - d * 0.1, low + d * 0.01, 0.068, 0.046, 10)
        hand = b["hand"] if side == "R" else low + V(0, -0.03, 0)
        p.rod("leather", f"hand.{side}", low, hand, 0.044, 0.04, 9)
        p.dome("leather", f"hand.{side}", hand - V(0, 0.012, 0), 0.046, 0.8)
        p.dome("leather", f"hand.{side}", hand - V(0, 0.012, 0), 0.046, -0.9)


def links(p, look, bone, a, c, n, r):
    for i in range(n):
        m, q = a + (c - a) * i / n, a + (c - a) * (i + 1) / n
        w = r if i % 2 else r * 0.6
        p.rod(look, bone, m, q, w, w, 4)


def pot(p, look, bone, at, d, size, holes=8, sides=14):
    """A censer with a pierced lid, its foot at `at`, up along `d`."""
    x = unit(np.cross(d, V(0, 0, 1) if abs(d[2]) < 0.9 else V(1, 0, 0)))
    z = np.cross(d, x)
    shape = [(0.0, 0.03), (0.04, 0.05), (0.07, 0.1), (0.14, 0.15), (0.2, 0.165), (0.225, 0.18), (0.245, 0.18), (0.26, 0.16), (0.34, 0.135), (0.42, 0.085), (0.47, 0.045), (0.5, 0.05), (0.52, 0.03), (0.6, 0.006)]
    for (h0, r0), (h1, r1) in zip(shape, shape[1:]):
        p.rod(look, bone, at + d * h0 * size, at + d * h1 * size, r0 * size, r1 * size, sides)
    p.rod("verdigris", bone, at + d * 0.228 * size, at + d * 0.24 * size, 0.186 * size, 0.186 * size, sides)
    for row, (h, r, big) in enumerate(((0.3, 0.147, 0.02), (0.38, 0.11, 0.015))):
        for k in range(holes):
            t = math.tau * (k + 0.5 * row) / holes
            out = x * math.cos(t) + z * math.sin(t)
            q = at + d * h * size + out * r * size
            p.rod("coal_lit", bone, q - out * 0.01 * size, q + out * 0.008 * size + d * 0.003, big * size, big * size * 0.9, 6)
    return x, z


def swung(p, b, size, chain, reach):
    """A censer on three chains at the end of a staff."""
    hand, axis = b["hand"], b["axis"]
    p.rod("haft", "sword", hand - axis * 0.2, hand + axis * reach, 0.018, 0.018)
    p.rod("bronze", "sword", hand + axis * reach, hand + axis * (reach + 0.05), 0.027, 0.02, 8)
    start = hand + axis * (reach + 0.04)
    d = unit(axis + V(0, -0.55, 0))
    foot = start + d * (chain + 0.6 * size)
    x, z = pot(p, "bronze", "sword", foot, -d, size)
    for k in range(3):
        t = math.tau * k / 3
        links(p, "bronze", "sword", start, foot - d * 0.24 * size + (x * math.cos(t) + z * math.sin(t)) * 0.17 * size, 10, 0.009)


def warden(p, b):
    coat(p, b)
    mask(p, b["crown"])
    hat(p, b["crown"])
    swung(p, b, 0.62, 0.24, 0.26)


def kindler(p, b):
    hand, axis = b["hand"], b["axis"]
    coat(p, b, seed=11)
    mask(p, b["crown"], 0.34, "verdigris")
    hood(p, b["crown"])
    # A shovel of coals.
    end = hand + axis * 0.5
    side = unit(np.cross(axis, V(1, 0, 0)))
    up = np.cross(side, axis)
    p.rod("haft", "sword", hand - axis * 0.3, end, 0.017, 0.017)
    for s in (-1, 1):
        q = [end + side * s * 0.1, end + axis * 0.27 + side * s * 0.12, end + axis * 0.27, end]
        for r in (q, q[::-1]):
            p.flat("iron", "sword", r[0], r[1], r[2])
            p.flat("iron", "sword", r[0], r[2], r[3])
        p.rod("iron", "sword", end + side * s * 0.1, end + axis * 0.27 + side * s * 0.12, 0.016, 0.012, 5)
    rng = random.Random(77)
    for k in range(16):
        at = end + axis * rng.uniform(0.04, 0.24) + side * rng.uniform(-0.09, 0.09) + up * rng.uniform(0.0, 0.035)
        p.stone("coal_lit" if k % 3 else "coal", "sword", at, rng.uniform(0.045, 0.075), rng)
    # An iron basket of coals on the back.
    foot, rim = V(0, 1.06, -0.33), V(0, 1.42, -0.37)
    for h in (0.0, 0.35, 0.7, 1.0):
        ring(p, "iron", "chest", foot + (rim - foot) * h, V(1, 0, 0), V(0, 0, 1), 0.13 + 0.05 * h, 0.011, 14)
    for k in range(12):
        t = math.tau * k / 12
        out = V(math.cos(t), 0, math.sin(t))
        p.rod("iron", "chest", foot + out * 0.13, rim + out * 0.18, 0.008, 0.008, 4)
    p.rod("iron", "chest", foot - V(0, 0.012, 0), foot, 0.13, 0.13, 12)
    for k in range(34):
        t, h = rng.uniform(0, math.tau), rng.uniform(0.05, 0.95)
        at = foot + (rim - foot) * h + V(math.cos(t), 0, math.sin(t)) * rng.uniform(0.03, 0.1 + 0.05 * h)
        p.stone("coal_lit" if rng.random() < 0.35 + 0.4 * h else "coal", "chest", at, rng.uniform(0.06, 0.1), rng)


def reliquary_warden(p, b):
    crown = b["crown"]
    coat(p, b, "gold_cloth", 1.16, 21)
    mask(p, crown, 0.46, "gilt")
    hood(p, crown)
    # A tall mitre with the weeping eye on it, and the reliquary worn on the back like a house.
    foot = crown - V(0, 0.035, 0.0)
    for (h0, w0, d0), (h1, w1, d1) in zip([(0, 0.125, 0.125), (0.14, 0.14, 0.1), (0.3, 0.06, 0.05)], [(0.14, 0.14, 0.1), (0.3, 0.06, 0.05), (0.4, 0.008, 0.01)]):
        cloth(p, "gold_cloth", [(foot[1] + h1, w1, d1, foot[2]), (foot[1] + h0, w0, d0, foot[2])], lambda _: {"head": 1.0}, parts=18)
    ring(p, "gilt", "head", foot + V(0, 0.005, 0), V(1, 0, 0), V(0, 0, 1), 0.13, 0.012, 20)
    sun(p, "head", foot + V(0, 0.15, 0.1), V(0, 0, 1), 0.03, 0.062, 10)
    back = V(0, 1.38, -0.32)
    for s in (-1, 1):
        p.rod("gilt", "chest", back + V(s * 0.17, -0.3, 0), back + V(s * 0.17, 0.3, 0), 0.022, 0.018, 7)
        p.rod("gilt", "chest", back + V(s * 0.17, 0.3, 0), back + V(0, 0.52, 0), 0.018, 0.018, 7)
        p.rod("gilt", "chest", back + V(s * 0.17, 0.3, 0), back + V(s * 0.17, 0.43, 0), 0.016, 0.003, 6)
    p.rod("gilt", "chest", back + V(0, 0.52, 0), back + V(0, 0.68, 0), 0.018, 0.003, 6)
    for h in (-0.3, 0.0, 0.3):
        p.rod("gilt", "chest", back + V(-0.17, h, 0), back + V(0.17, h, 0), 0.016, 0.016, 7)
    for h in (-0.15, 0.15):
        for x in (-0.08, 0.08):
            at = back + V(x, h, 0)
            p.rod("shroud", "chest", at - V(0, 0.1, 0), at + V(0, 0.09, 0), 0.03, 0.026, 7)
            p.dome("shroud", "chest", at + V(0, 0.08, 0), 0.045, 1.1)
    swung(p, b, 0.95, 0.3, 0.34)


def kept(p, b):
    """One of the dead the Order kept: a sewn shroud that came open."""
    hand, axis = b["hand"], b["axis"]
    p.rod("haft", "sword", hand - axis * 0.18, hand + axis * 0.5, 0.017, 0.021)
    side = unit(np.cross(axis, V(1, 0, 0)))
    p.rod("bronze", "sword", hand + axis * 0.5, hand + axis * 0.62, 0.05, 0.062, 8)
    for s in (-1, 1):
        p.rod("bronze", "sword", hand + axis * 0.56, hand + axis * 0.56 + side * s * 0.1, 0.02, 0.006, 6)
    cloth(p, "shroud", [(1.58, 0.08, 0.085, -0.045), (1.52, 0.165, 0.13, -0.04), (1.43, 0.24, 0.165, -0.035), (1.24, 0.215, 0.185, -0.03), (1.06, 0.19, 0.16, -0.035)],
          lambda at: {"chest": 1.0} if at[1] > 1.15 else {"chest": 0.4, "hips": 0.6}, 0.35, math.tau - 0.2, 22, 0.1, 0.08, 4)
    cloth(p, "shroud", [(1.04, 0.165, 0.135, -0.04), (0.88, 0.2, 0.165, -0.035), (0.66, 0.225, 0.19, -0.035), (0.44, 0.245, 0.2, -0.035)], torso, 0.2, math.tau - 0.35, 24, 0.24, 0.1, 9)
    crown = b["crown"]
    cloth(p, "shroud", [(crown[1] + 0.012, 0.02, 0.02, crown[2] - 0.03), (crown[1] - 0.03, 0.105, 0.1, crown[2] - 0.02), (crown[1] - 0.12, 0.125, 0.125, crown[2] - 0.02), (crown[1] - 0.27, 0.12, 0.13, crown[2] - 0.05)],
          lambda _: {"head": 1.0}, 0.95, math.tau - 0.95, 16, 0.07, 0.04, 2)
    # The needle went in and out down both edges.
    for s in (-1, 1):
        for k in range(8):
            y = 1.42 - 0.045 * k
            at = V(s * 0.08 + 0.02, y, 0.135 + 0.015 * math.sin(k))
            p.rod("thread", "chest", at, at + V(s * 0.03, 0.012, 0.002), 0.004, 0.004, 4)
    belt(p, "shroud")


def censer():
    """It stands on three lion's feet, hip high, and falls over to one side."""
    p, rng = Parts(), random.Random(613)
    at = V(0, 0.44, 0)
    pot(p, "bronze", "body", at, V(0, 1, 0), 1.35, 10, 20)
    for k in range(3):
        t = math.tau * k / 3 + 0.5
        out = V(math.sin(t), 0, math.cos(t))
        knee, foot = out * 0.27 + V(0, 0.4, 0), out * 0.36 + V(0, 0.03, 0)
        p.rod("bronze", "body", out * 0.15 + V(0, 0.62, 0), knee, 0.028, 0.034, 7)
        p.rod("bronze", "body", knee, foot, 0.034, 0.022, 7)
        p.rod("bronze", "body", foot - V(0, 0.03, 0), foot + V(0, 0.02, 0) + out * 0.05, 0.05, 0.032, 7)
        p.rod("verdigris", "body", knee - out * 0.01, knee + out * 0.03, 0.045, 0.03, 8)
    ring(p, "verdigris", "body", V(0, 0.2, 0), V(1, 0, 0), V(0, 0, 1), 0.3, 0.014, 20)
    # Three tears hang from the rim.
    for k in range(6):
        t = math.tau * k / 6
        q = at + V(math.sin(t) * 0.25, 0.29, math.cos(t) * 0.25)
        links(p, "bronze", "body", q, q - V(0, 0.09, 0), 4, 0.008)
        p.rod("bronze", "body", q - V(0, 0.15, 0), q - V(0, 0.09, 0), 0.019, 0.003, 7)
    for _ in range(20):
        t, r = rng.uniform(0, math.tau), rng.uniform(0.12, 0.42)
        p.stone("ash" if rng.random() < 0.6 else "coal", "body", V(math.cos(t) * r, 0.015, math.sin(t) * r), rng.uniform(0.03, 0.06), rng)
    return p


def plain(p, name):
    """The parts as one mesh of a file of its own."""
    gltf = {"asset": {"version": "2.0"}, "bufferViews": [], "accessors": [], "materials": [], "images": [], "textures": [], "samplers": [{"magFilter": 9729, "minFilter": 9987}],
            "meshes": [{"name": name, "primitives": []}], "nodes": [{"name": name, "mesh": 0}], "scenes": [{"nodes": [0]}], "scene": 0}
    data = bytearray()

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(gltf["bufferViews"]) - 1

    def add(kind, component, rows, **more):
        gltf["accessors"].append({"bufferView": view(rows.tobytes()), "componentType": component, "count": len(rows), "type": kind, **more})
        return len(gltf["accessors"]) - 1

    for look, tris in p.of.items():
        colour, metal, rough = LOOKS[look]
        made = {"name": look, "pbrMetallicRoughness": {"baseColorFactor": [*colour, 1], "metallicFactor": metal, "roughnessFactor": rough}}
        if look in GLOWS:
            made["emissiveFactor"] = GLOWS[look]
        if look in WORN:
            gltf["images"].append({"mimeType": "image/png", "bufferView": view(worn_picture(*WORN[look], len(look) * 97 + ord(look[0])))})
            gltf["textures"].append({"source": len(gltf["images"]) - 1, "sampler": 0})
            made["pbrMetallicRoughness"]["baseColorTexture"] = {"index": len(gltf["textures"]) - 1}
        gltf["materials"].append(made)
        points = np.array([v for _, q, _ in tris for v in q], np.float32)
        normals = np.array([v for _, _, q in tris for v in q], np.float32)
        uv = flat_uv(points, normals) if look in WORN else np.zeros((len(points), 2), np.float32)
        gltf["meshes"][0]["primitives"].append({"material": len(gltf["materials"]) - 1, "indices": add("SCALAR", 5125, np.arange(len(points), dtype=np.uint32)), "attributes": {
            "POSITION": add("VEC3", 5126, points, min=points.min(0).tolist(), max=points.max(0).tolist()), "NORMAL": add("VEC3", 5126, normals),
            "TEXCOORD_0": add("VEC2", 5126, uv), "TANGENT": add("VEC4", 5126, np.tile(np.array([1, 0, 0, 1], np.float32), (len(points), 1)))}})
    return gltf, data


def leaning(seconds, degrees, pivot=0.36, lift=0.0):
    """It turns about the foot on its +x side."""
    a = math.radians(-degrees)
    return (seconds, 1, 1, (pivot - math.cos(a) * pivot, -math.sin(a) * pivot + lift, 0.0), -degrees)


FALLS = {
    "Idle": [leaning(0, 0), leaning(3.2, 0)],
    "Hit": [leaning(0, 0), leaning(0.08, 7), leaning(0.2, 0), leaning(0.28, 2.5), leaning(0.4, 0)],
    "Death": [leaning(0, 0), leaning(0.15, 12), leaning(0.32, 40), leaning(0.48, 82, lift=0.0), leaning(0.58, 74, lift=0.02), leaning(0.7, 83)],
}


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    make("creature_censer_warden", warden, SKELETON, worn=WORN)
    make("creature_censer_kindler", kindler, SKELETON, worn=WORN)
    make("creature_reliquary_warden", reliquary_warden, SKELETON, worn=WORN)
    make("creature_kept_dead", kept, thing_body.GAME / "creatures/creature_risen_skeleton_bleached.glb", worn=WORN)
    gltf, data = plain(censer(), "creature_censer")
    thing_body.body(gltf, data, "creature_censer", FALLS)
    thing_body.write(thing_body.GAME / "creatures/creature_censer.glb", gltf, data)

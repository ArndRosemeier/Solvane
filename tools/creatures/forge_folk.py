"""Makes the people of the Sunken Forge of Bel-Khaz who carry their trade with them (needs numpy).

    python3 tools/creatures/forge_folk.py

A dead dwarven smith (creature_risen_smith.glb: the risen skeleton with a sledge, an apron and a plaited
beard), a goblin who hides behind a furnace door (creature_goblin_plate_bearer.glb) and one with a small
boiler and a steam whistle on the back (creature_goblin_whistler.glb). Bones and clips stay as they are.
"""
import math
import sys

import numpy as np

import risen_miner as folk
import thing_body

folk.LOOKS |= {"beard": ([0.2, 0.12, 0.06], 0, 0.95), "scorched": ([0.05, 0.035, 0.028], 0, 0.9), "enamel": ([0.3, 0.05, 0.03], 0.1, 0.5)}
GOBLIN = thing_body.GAME / "creatures/creature_goblin_scavenger.glb"
SKELETON = thing_body.GAME / "creatures/creature_risen_skeleton.glb"


def box(p, look, bone, at, axes, half):
    """A block about `at`; `axes` is a right-handed frame."""
    at, axes = np.array(at, float), [np.array(a, float) for a in axes]
    corner = lambda *s: at + sum(k * h * a for k, h, a in zip(s, half, axes))
    for i in range(3):
        j, k = (i + 1) % 3, (i + 2) % 3
        for side in (-1, 1):
            q = []
            for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                s = [0, 0, 0]
                s[i], s[j], s[k] = side, u, v
                q.append(corner(*s))
            q = q if side > 0 else q[::-1]
            p.flat(look, bone, q[0], q[1], q[2])
            p.flat(look, bone, q[0], q[2], q[3])


def smith(p, body):
    hand, axis, crown = body["hand"], body["axis"], body["crown"]
    folk.apron(p, "scorched")
    top = hand + axis * 0.62
    side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    p.rod("haft", "sword", hand - axis * 0.24, top + axis * 0.08, 0.021, 0.025)
    box(p, "iron", "sword", top, (side, axis, np.cross(side, axis)), (0.19, 0.085, 0.085))
    for way in (-1, 1):
        box(p, "brass", "sword", top + side * way * 0.13, (side, axis, np.cross(side, axis)), (0.014, 0.092, 0.092))
    # The beard outlived the face: three plaits with a ring on each.
    chin = crown + [0, -0.225, 0.13]
    for x, long in ((-0.055, 0.27), (0, 0.4), (0.055, 0.27)):
        a = chin + [x, 0, -0.35 * abs(x)]
        for i in range(5):
            b = a + [x * 0.12, -long / 5, 0.022 - 0.004 * i]
            p.rod("beard", "head", a, b, 0.032 - 0.004 * i, 0.024 - 0.004 * i, 7)
            a = b
        p.rod("brass", "head", a + [0, 0.02, 0], a - [0, 0.012, 0], 0.017, 0.017, 8)
    p.rod("iron", "head", crown - [0, 0.09, 0], crown - [0, 0.055, 0], 0.115, 0.11, 14)


def plate_bearer(p):
    x, y, z = (np.eye(3)[i] for i in range(3))
    turn = math.radians(24)
    out, along = math.sin(turn) * x + math.cos(turn) * z, math.cos(turn) * x - math.sin(turn) * z
    at = np.array([0.37, 0.47, 0.17])
    box(p, "iron", "hand.L", at, (along, y, out), (0.21, 0.3, 0.014))
    for s in (-1, 1):
        box(p, "enamel", "hand.L", at + y * s * 0.285 + out * 0.012, (along, y, out), (0.222, 0.026, 0.016))
        box(p, "enamel", "hand.L", at + along * s * 0.197 + out * 0.012, (along, y, out), (0.024, 0.3, 0.016))
        for h in (-0.19, 0.19):
            p.rod("brass", "hand.L", at + along * 0.235 + y * (h - 0.04), at + along * 0.235 + y * (h + 0.04), 0.02, 0.02, 8)
    # The peephole, with its three bars: whoever stands behind it looks out there.
    for i in range(4):
        box(p, "brass", "hand.L", at + y * (0.09 + 0.045 * i) + out * 0.022, (along, y, out), (0.11, 0.01, 0.01))
    p.rod("brass", "hand.L", at - along * 0.13 - y * 0.06 + out * 0.012, at - along * 0.13 - y * 0.06 + out * 0.07, 0.022, 0.03, 8)
    p.rod("leather", "hand.L", at - y * 0.1 - out * 0.05, at + y * 0.1 - out * 0.05, 0.014, 0.014, 6)


def whistler(p):
    foot, rim = np.array([0.0, 0.56, -0.3]), np.array([0.0, 0.88, -0.33])
    p.rod("brass", "chest", foot, rim, 0.12, 0.12, 14)
    for t in (0.06, 0.5, 0.94):
        c = foot + (rim - foot) * t
        p.rod("iron", "chest", c - [0, 0.012, 0], c + [0, 0.012, 0], 0.128, 0.128, 14)
    p.rod("iron", "chest", foot - [0, 0.07, 0], foot, 0.07, 0.11, 12)
    # The pipe comes over the right shoulder and ends in the whistle.
    way = [rim + [-0.05, -0.02, 0], rim + [-0.05, 0.14, 0], rim + [-0.13, 0.27, 0.05], rim + [-0.14, 0.42, 0.06]]
    for a, b in zip(way, way[1:]):
        p.rod("brass", "chest", a, b, 0.02, 0.02, 8)
    p.rod("brass", "chest", way[-1], way[-1] + [0, 0.1, 0], 0.042, 0.042, 10)
    p.rod("iron", "chest", way[-1] + [0, 0.13, 0], way[-1] + [0, 0.2, 0], 0.045, 0.03, 10)
    p.rod("iron", "chest", way[-1] + [0, 0.1, 0], way[-1] + [0, 0.13, 0], 0.012, 0.012, 6)
    p.dome("brass", "chest", rim, 0.12, 0.45)
    for x in (-0.11, 0.11):
        p.rod("leather", "chest", rim + [x, -0.03, 0.09], [x * 0.95, 0.83, 0.1], 0.012, 0.012, 5)


def goblin(name, wears):
    gltf, data = thing_body.read(GOBLIN)
    p = folk.Parts()
    wears(p)
    folk.attach(gltf, data, p)
    for node in gltf["nodes"]:
        if node.get("name", "").startswith(GOBLIN.stem):
            node["name"] = node["name"].replace(GOBLIN.stem, name)
    thing_body.write(thing_body.GAME / f"creatures/{name}.glb", gltf, data)
    print(name, sum(len(t) for t in p.of.values()), "new triangles")


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    folk.make("creature_risen_smith", smith, SKELETON)
    goblin("creature_goblin_plate_bearer", plate_bearer)
    goblin("creature_goblin_whistler", whistler)

"""Makes the drowned householders of Vane's Crossing out of the risen skeleton (needs numpy).

    python3 tools/creatures/risen_neighbour.py

Takes sword and shield off creature_risen_skeleton_bog.glb (risen_miner.py does the cutting). The
housewife (creature_risen_goodwife.glb) gets a linen cap, an apron, a shawl and a poker, the eel-man
(creature_risen_goodman.glb) a felt hat, a leather apron and an eel fork. Both carry a lantern.
Prints where the flame of the lantern is in the frame of the left hand, for looks/creatures.json.
"""
import math
import sys

import numpy as np

import risen_miner as body
import thing_body

body.LOOKS |= {"linen": ([0.24, 0.225, 0.165], 0, 0.95), "wool": ([0.07, 0.1, 0.1], 0, 0.95), "felt": ([0.05, 0.042, 0.034], 0, 0.95),
               "tin": ([0.13, 0.12, 0.1], 0.7, 0.55)}
LAMP = {}


def lantern(p, grip):
    """A tin lantern hanging from the left hand by its ring."""
    grip = np.array(grip, float)
    top = grip - [0, 0.1, 0]
    ring = [grip + [0.045 * math.sin(t), -0.045 + 0.05 * math.cos(t), 0] for t in (math.tau * k / 8 for k in range(8))]
    for k in range(8):
        p.rod("tin", "hand.L", ring[k], ring[(k + 1) % 8], 0.006, 0.006, 5)
    p.rod("tin", "hand.L", top - [0, 0.07, 0], top, 0.09, 0.02, 8)
    foot = top - [0, 0.3, 0]
    p.rod("tin", "hand.L", foot - [0, 0.03, 0], foot, 0.09, 0.085, 8)
    for k in range(4):
        t = math.tau * (k + 0.5) / 4
        side = np.array([math.cos(t), 0, math.sin(t)]) * 0.074
        p.rod("tin", "hand.L", foot + side, top - [0, 0.07, 0] + side, 0.008, 0.008, 5)
    p.rod("linen", "hand.L", foot, foot + [0, 0.07, 0], 0.022, 0.02, 8)
    LAMP["at"] = foot + [0, 0.11, 0]


def shawl(p):
    """Wool over both shoulders, with its point down the back."""
    around = [math.tau * k / 16 for k in range(17)]
    rim = lambda t, r, y: np.array([math.sin(t) * r * 1.25, y - 0.1 * max(0.0, -math.cos(t)) * (r > 0.15), math.cos(t) * r * 0.85 - 0.02])
    for a, b in zip(around, around[1:]):
        for (r0, y0), (r1, y1) in (((0.07, 1.6), (0.15, 1.55)), ((0.15, 1.55), (0.215, 1.4)), ((0.215, 1.4), (0.225, 1.3))):
            q = [rim(a, r0, y0), rim(a, r1, y1), rim(b, r1, y1), rim(b, r0, y0)]
            for d in (0, 1):
                r = [v * [0.97, 1, 0.97] for v in q[::-1]] if d else q
                p.flat("wool", "chest", r[0], r[1], r[2])
                p.flat("wool", "chest", r[0], r[2], r[3])


def goodwife(p, body_of):
    hand, axis, crown = (body_of[k] for k in ("hand", "axis", "crown"))
    p.rod("iron", "sword", hand - axis * 0.14, hand + axis * 0.62, 0.012, 0.01, 6)
    hook = hand + axis * 0.62
    side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    p.rod("iron", "sword", hook - axis * 0.1, hook - axis * 0.02 + side * 0.07, 0.01, 0.005, 6)
    p.rod("brass", "sword", hand - axis * 0.17, hand - axis * 0.13, 0.02, 0.016, 8)
    p.dome("linen", "head", crown - [0, 0.12, 0.015], 0.136, 1.02)
    for k in range(18):  # the frill round the cap
        a, b = (math.radians(-125 + 250 * j / 18) for j in (k, k + 1))
        deep = lambda j: 0.166 + 0.012 * (j % 2)
        at = lambda t, r, y: crown + [math.sin(t) * r, y, math.cos(t) * r - 0.015]
        q = [at(a, 0.132, -0.1), at(a, deep(k), -0.135), at(b, deep(k + 1), -0.135), at(b, 0.132, -0.1)]
        for d in (0, 1):
            r = [v - [0, 0.006, 0] for v in q[::-1]] if d else q
            p.flat("linen", "head", r[0], r[1], r[2])
            p.flat("linen", "head", r[0], r[2], r[3])
    shawl(p)
    body.apron(p, "linen")


def goodman(p, body_of):
    hand, axis, crown = (body_of[k] for k in ("hand", "axis", "crown"))
    top = hand + axis * 0.7
    p.rod("haft", "sword", hand - axis * 0.45, top, 0.016, 0.018)
    side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    p.rod("iron", "sword", top - axis * 0.05, top + axis * 0.04, 0.026, 0.024, 8)
    for x in (-0.075, -0.0375, 0.0, 0.0375, 0.075):
        out = top + axis * 0.1 + side * x
        p.rod("iron", "sword", top + axis * 0.02, out, 0.01, 0.01, 6)
        p.rod("iron", "sword", out, out + axis * (0.17 - abs(x)), 0.011, 0.005, 6)
    p.dome("felt", "head", crown - [0, 0.09, 0.0], 0.125, 0.85)
    p.rod("felt", "head", crown - [0, 0.105, 0], crown - [0, 0.09, 0], 0.235, 0.225, 16)
    p.rod("leather", "head", crown - [0, 0.09, 0], crown - [0, 0.065, 0], 0.129, 0.127, 16)
    body.apron(p, "leather")


goodwife.holds = goodman.holds = lantern


def in_hand(point):
    """The point in the frame of the bone hand.L, as it is bound."""
    gltf, data = thing_body.read(body.BASE)
    skin = gltf["skins"][0]
    a = gltf["accessors"][skin["inverseBindMatrices"]]
    v = gltf["bufferViews"][a["bufferView"]]
    k = [gltf["nodes"][j]["name"] for j in skin["joints"]].index("hand.L")
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0) + 64 * k
    return (np.frombuffer(bytes(data), np.float32, 16, at).reshape(4, 4).T @ np.append(point, 1))[:3]


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    body.make("creature_risen_goodwife", goodwife)
    body.make("creature_risen_goodman", goodman)
    print("flame in hand.L:", [round(float(x), 3) for x in in_hand(LAMP["at"])])

"""Makes the dead of the Pyre-Field Catacombs who carry their trade with them (needs numpy).

    python3 tools/creatures/crypt_folk.py

All three are the bleached risen skeleton without its sword and shield (risen_miner.py does the cutting):
the mourner (creature_risen_mourner.glb) in a cowl of Ashbury blue, with a staff that ends in a candle; the
pall-bearer (creature_risen_bearer.glb) with a spade and a coffin lid; the lamplighter
(creature_risen_lamplighter.glb) with a pole and a can of lamp oil. Prints where the flames are.
"""
import math
import sys

import numpy as np

import risen_miner as folk
import thing_body
from forge_folk import box

folk.LOOKS |= {"blue": ([0.028, 0.06, 0.17], 0, 0.95), "pine": ([0.2, 0.125, 0.06], 0, 0.85), "tin": ([0.13, 0.12, 0.1], 0.7, 0.55), "wax": ([0.5, 0.44, 0.3], 0, 0.6)}
BASE = thing_body.GAME / "creatures/creature_risen_skeleton_bleached.glb"
FLAMES = {}


def sheet(p, look, rows):
    """Cloth on both sides through rows of (bone, points)."""
    for (bone, a), (low, b) in zip(rows, rows[1:]):
        for k in range(len(a) - 1):
            q = [np.array(v, float) for v in (a[k], b[k], b[k + 1], a[k + 1])]
            n = np.cross(q[1] - q[0], q[3] - q[0])
            n = n / (np.linalg.norm(n) + 1e-9) * 0.008
            for d in (1, -1):
                r = [v + n * d for v in (q if d > 0 else q[::-1])]
                p.flat(look, low, r[0], r[1], r[2])
                p.flat(look, low, r[0], r[2], r[3])


def cowl(p, crown, look):
    """A hood, open in front, with a peak, and a cape down to the elbows."""
    arc = [math.radians(-138 + 276 * k / 14) for k in range(15)]
    back = lambda t, w, d, y: [math.sin(t + math.pi) * w, y, math.cos(t + math.pi) * d - 0.01]
    sheet(p, look, [
        ("head", [crown + [0, 0.075, 0.03]] * 15),
        ("head", [crown + back(t, 0.125, 0.135, -0.02 + 0.012 * abs(t)) for t in arc]),
        ("head", [crown + back(t, 0.15, 0.16, -0.15) for t in arc]),
        ("chest", [crown + back(t, 0.155, 0.15, -0.27) for t in arc]),
        ("chest", [crown + back(t, 0.27, 0.19, -0.35) for t in arc]),
        ("chest", [crown + back(t, 0.29, 0.21, -0.56 - 0.04 * (k % 2)) for k, t in enumerate(arc)]),
    ])


def mourner(p, body):
    hand, axis = body["hand"], body["axis"]
    cowl(p, body["crown"], "blue")
    folk.apron(p, "blue")
    top = hand + axis * 0.78
    p.rod("haft", "sword", hand - axis * 0.62, top, 0.016, 0.018)
    p.rod("brass", "sword", top, top + axis * 0.03, 0.03, 0.055, 10)
    p.rod("wax", "sword", top + axis * 0.03, top + axis * 0.17, 0.03, 0.026, 10)
    FLAMES["mourner"] = ("sword", top + axis * 0.21)


def spade(p, hand, axis):
    top = hand + axis * 0.5
    side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    p.rod("haft", "sword", hand - axis * 0.32, top, 0.017, 0.018)
    p.rod("haft", "sword", hand - axis * 0.32 - side * 0.055, hand - axis * 0.32 + side * 0.055, 0.015, 0.015, 6)
    box(p, "iron", "sword", top + axis * 0.13, (side, axis, np.cross(side, axis)), (0.095, 0.14, 0.008))
    p.rod("iron", "sword", top - axis * 0.06, top + axis * 0.05, 0.024, 0.02, 8)


def bearer(p, body):
    spade(p, body["hand"], body["axis"])


def lid(p, grip):
    """The lid of a coffin, held before the body like a tall shield: wide at the shoulder, narrow at the foot."""
    y = np.array([0.0, 1.0, 0.0])
    turn = math.radians(26)
    out = np.array([math.sin(turn), 0, math.cos(turn)])
    along = np.array([math.cos(turn), 0, -math.sin(turn)])
    mid = np.array(grip, float) + [0, 0.2, 0] + out * 0.09
    rim = [(-0.13, 0.62), (0.13, 0.62), (0.25, 0.3), (0.14, -0.66), (-0.14, -0.66), (-0.25, 0.3)]
    at = lambda u, v, d: mid + along * u + y * v + out * d
    for k in range(6):
        a, b = rim[k], rim[(k + 1) % 6]
        for d, turned in ((0.02, True), (-0.02, False)):
            tri = [at(0, 0, d), at(*a, d), at(*b, d)]
            p.flat("pine", "hand.L", *(tri if not turned else [tri[0], tri[2], tri[1]]))
        q = [at(*a, 0.02), at(*b, 0.02), at(*b, -0.02), at(*a, -0.02)]
        p.flat("pine", "hand.L", q[0], q[1], q[2])
        p.flat("pine", "hand.L", q[0], q[2], q[3])
        p.rod("iron", "hand.L", at(a[0] * 0.86, a[1] * 0.93, 0.018), at(a[0] * 0.86, a[1] * 0.93, 0.032), 0.012, 0.008, 6)
    for u in (-0.082, 0.082):
        box(p, "haft", "hand.L", at(u, -0.02, 0.0205), (along, y, out), (0.004, 0.55, 0.002))
    box(p, "blue", "hand.L", at(0, 0.12, 0.026), (along, y, out), (0.026, 0.3, 0.007))
    box(p, "blue", "hand.L", at(0, 0.22, 0.026), (along, y, out), (0.12, 0.026, 0.007))


def lamplighter(p, body):
    hand, axis, crown = body["hand"], body["axis"], body["crown"]
    top = hand + axis * 0.72
    p.rod("haft", "sword", hand - axis * 0.5, top, 0.013, 0.015)
    p.rod("brass", "sword", top - axis * 0.03, top + axis * 0.06, 0.022, 0.034, 10)
    FLAMES["lamplighter"] = ("sword", top + axis * 0.1)
    p.rod("leather", "head", crown - [0, 0.095, 0], crown + [0, 0.012, 0], 0.132, 0.122, 14)
    p.rod("leather", "head", crown - [0, 0.1, 0], crown - [0, 0.088, 0], 0.17, 0.165, 14)
    folk.apron(p, "leather")


def can(p, grip):
    """A can of lamp oil with a long spout, by its handle."""
    grip = np.array(grip, float)
    ring = [grip + [0, -0.055 + 0.06 * math.cos(t), 0.075 * math.sin(t)] for t in (math.tau * k / 10 for k in range(10))]
    for k in range(10):
        p.rod("tin", "hand.L", ring[k], ring[(k + 1) % 10], 0.007, 0.007, 5)
    p.rod("tin", "hand.L", grip - [0, 0.34, 0], grip - [0, 0.16, 0], 0.1, 0.095, 14)
    p.rod("tin", "hand.L", grip - [0, 0.16, 0], grip - [0, 0.1, 0], 0.095, 0.03, 14)
    p.rod("brass", "hand.L", grip - [0, 0.28, -0.09], grip + [0, -0.1, 0.24], 0.02, 0.009, 8)


bearer.holds = lid
lamplighter.holds = can


def in_bone(bone, point):
    """The point in the frame of a bone, as it is bound."""
    gltf, data = thing_body.read(BASE)
    skin = gltf["skins"][0]
    a = gltf["accessors"][skin["inverseBindMatrices"]]
    v = gltf["bufferViews"][a["bufferView"]]
    k = [gltf["nodes"][j]["name"] for j in skin["joints"]].index(bone)
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0) + 64 * k
    return (np.frombuffer(bytes(data), np.float32, 16, at).reshape(4, 4).T @ np.append(point, 1))[:3]


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    folk.make("creature_risen_mourner", mourner, BASE)
    folk.make("creature_risen_bearer", bearer, BASE)
    folk.make("creature_risen_lamplighter", lamplighter, BASE)
    for who, (bone, at) in FLAMES.items():
        print(who, "flame in", bone, [round(float(x), 3) for x in in_bone(bone, at)])

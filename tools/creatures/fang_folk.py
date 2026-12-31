"""Makes three more Scale-Kin out of the spear guard, for the Ziggurat of the Shattered Fang (needs numpy).

    python3 tools/creatures/fang_folk.py

The shield-sworn (creature_scale_kin_shield_sworn.glb) carries a tall curved shield, the spear-thrower
(creature_scale_kin_spear_thrower.glb) no shield and a case of spears on the back, the conch-blower
(creature_scale_kin_conch.glb) a great conch in the left hand and a red pennon over the shoulder. All
three keep the guard's bones, clips and spear.
"""
import math
import sys

import numpy as np

import risen_miner as folk
import thing_body

BASE = thing_body.GAME / "creatures/creature_scale_kin_spear_guard.glb"
folk.LOOKS |= {
    "bronze": ([0.4, 0.27, 0.12], 0.75, 0.5), "scale_green": ([0.07, 0.2, 0.13], 0.35, 0.5), "hide": ([0.13, 0.085, 0.05], 0, 0.85),
    "shell": ([0.72, 0.55, 0.42], 0, 0.45), "throat": ([0.1, 0.03, 0.03], 0, 0.6), "shell_lip": ([0.72, 0.3, 0.24], 0, 0.4), "red_cloth": ([0.42, 0.035, 0.025], 0, 0.95),
}
WORN = {"bronze": (0.6, 0.12), "scale_green": (0.65, 0.2), "hide": (0.5, 0.3), "shell": (0.45, 0.1), "red_cloth": (0.4, 0.3), "haft": (0.4, 0.3)}


def quad(p, look, bone, a, b, c, d):
    p.flat(look, bone, a, b, c)
    p.flat(look, bone, a, c, d)


def tall_shield(p, body):
    """Half a cylinder of scales in a bronze rim, where the round shield was."""
    disc = body["of"]("shield")
    middle = disc.mean(0)
    out = np.linalg.svd(disc - middle, full_matrices=False)[2][2]
    out = np.array([out[0], 0, out[2]]) * (1 if out[0] > 0 else -1)
    out /= np.linalg.norm(out)
    up = np.array([0.0, 1.0, 0.0])
    side = np.cross(up, out)
    middle = middle + up * 0.06
    wide, high, bend, rows, cols = 0.37, 0.66, 0.1, 9, 8

    def at(u, v, lift=0.0):
        # Narrower at the foot, and its top edge runs up to a point.
        w = wide * (1 - 0.22 * max(0.0, -v) ** 1.5)
        y = v * high + (0.09 * (1 - abs(u)) if v > 0.99 else 0)
        return middle + side * u * w + up * y + out * (lift - bend * u * u)

    for i in range(rows):
        for k in range(cols):
            u, v = (-1 + 2 * (k + (i % 2) * 0.5 - 0.25) / cols, -1 + 2 * i / rows)
            a, b = max(-0.97, u), min(0.97, u + 2 / cols)
            top = min(0.99, v + 2 / rows + 0.05)
            mid = (a + b) / 2
            # Every scale stands out at its foot and slips under the one above it.
            q = [at(a, v + 0.05, 0.03), at(mid, v - 0.03, 0.045), at(b, v + 0.05, 0.03), at(b, top, 0.006), at(a, top, 0.006)]
            for t in ((0, 1, 2), (0, 2, 3), (0, 3, 4)):
                p.flat("scale_green", "shield", *(q[j] for j in t))
    for k in range(cols):
        a, b = (-1 + 2 * j / cols for j in (k, k + 1))
        quad(p, "hide", "shield", at(b, -1, 0), at(a, -1, 0), at(a, 1, 0), at(b, 1, 0))
        for v in (-1, 1):
            p.rod("bronze", "shield", at(a, v, 0.01), at(b, v, 0.01), 0.022, 0.022, 7)
    for u in (-1, 1):
        for i in range(6):
            p.rod("bronze", "shield", at(u, -1 + i / 3, 0.01), at(u, -1 + (i + 1) / 3, 0.01), 0.022, 0.022, 7)
    # A serpent of bronze climbs it.
    line = [at(0.52 * math.sin(4.6 * t), -0.78 + 1.5 * t, 0.06) for t in (j / 18 for j in range(19))]
    for j, (a, b) in enumerate(zip(line, line[1:])):
        p.rod("bronze", "shield", a, b, 0.014 + 0.0011 * j, 0.0151 + 0.0011 * j, 7)
    p.dome("bronze", "shield", line[-1] - up * 0.02, 0.058, 0.8)


def spear_case(p, body):
    """A hide case across the back with four spears that lean out over the right shoulder."""
    foot, rim = np.array([0.2, 0.98, -0.3]), np.array([-0.1, 1.5, -0.33])
    along = (rim - foot) / np.linalg.norm(rim - foot)
    p.rod("hide", "chest", foot, rim, 0.075, 0.095, 12)
    for t in (0.05, 0.5, 0.95):
        c = foot + (rim - foot) * t
        p.rod("bronze", "chest", c - along * 0.014, c + along * 0.014, 0.082 + 0.02 * t, 0.082 + 0.02 * t, 12)
    p.rod("hide", "chest", rim + [0, -0.05, 0.06], [-0.13, 1.58, 0.07], 0.016, 0.016, 6)
    p.rod("hide", "chest", foot + [0, 0.05, 0.06], [0.17, 1.24, 0.19], 0.016, 0.016, 6)
    p.rod("hide", "chest", [-0.13, 1.58, 0.07], [0.17, 1.24, 0.19], 0.016, 0.016, 6)
    for x, z, far in ((-0.035, 0.03, 0.52), (0.04, 0.02, 0.44), (0.0, -0.04, 0.58), (0.035, -0.03, 0.36)):
        a = rim + [x, 0, z]
        way = along + np.array([x, 0, z]) * 0.7
        way /= np.linalg.norm(way)
        neck = a + way * far
        p.rod("haft", "chest", a - way * 0.1, neck, 0.012, 0.012, 7)
        p.rod("bronze", "chest", neck - way * 0.03, neck + way * 0.01, 0.018, 0.02, 7)
        p.rod("iron", "chest", neck, neck + way * 0.06, 0.012, 0.03, 4)
        p.rod("iron", "chest", neck + way * 0.06, neck + way * 0.22, 0.03, 0.002, 4)


def conch(p, body):
    """The shell winds from its point to the lip; its mouth looks forward and up."""
    hand = body["of"]("hand_l").mean(0)
    axis = np.array([0.15, 0.42, 0.9])
    axis /= np.linalg.norm(axis)
    x = np.cross(axis, [0.0, 1.0, 0.0])
    x /= np.linalg.norm(x)
    y = np.cross(axis, x)
    n = 44
    before = None
    for i in range(n + 1):
        t = i / n
        turn = t * math.tau * 3.6
        r = 0.008 + 0.075 * t ** 1.6
        c = hand + [0.03, -0.02, 0] + axis * (-0.2 + 0.4 * t ** 0.85) + (math.cos(turn) * x + math.sin(turn) * y) * r * 0.75
        if before is not None:
            p.rod("shell", "hand_l", before[0], c, before[1], r, 9)
            if i % 4 == 0 and t > 0.3:
                spike = c + (math.cos(turn) * x + math.sin(turn) * y) * r
                p.rod("shell", "hand_l", spike, spike + (spike - c) * 0.45 - axis * 0.01, r * 0.35, 0.003, 6)
        before = (c, r)
    c, r = before
    p.rod("shell", "hand_l", c, c + axis * 0.08, r * 0.95, r * 1.8, 14, open_top=True)
    ring = lambda k, far, wide: c + axis * far + (math.cos(math.tau * k / 14) * x + math.sin(math.tau * k / 14) * y) * r * wide
    for k in range(14):
        quad(p, "shell_lip", "hand_l", ring(k, 0.08, 1.8), ring(k + 1, 0.08, 1.8), ring(k + 1, 0.0, 0.8), ring(k, 0.0, 0.8))
        p.flat("throat", "hand_l", c, ring(k, 0.0, 0.8), ring(k + 1, 0.0, 0.8))
    p.rod("bronze", "hand_l", hand + [0.03, -0.02, 0] - axis * 0.24, hand + [0.03, -0.02, 0] - axis * 0.18, 0.018, 0.012, 9)
    # A pennon that one sees over everybody's heads. It ends below the point of the spear (2.3 m): Engine
    # knows feet from shins by the height of the whole model, and a higher one sank to its shins.
    foot, top = np.array([0.13, 1.2, -0.27]), np.array([0.2, 2.25, -0.4])
    p.rod("haft", "chest", foot, top, 0.016, 0.013, 7)
    p.dome("bronze", "chest", top, 0.03, 1.4)
    p.rod("hide", "chest", foot + [0, 0.1, 0.02], [0.14, 1.5, 0.1], 0.013, 0.013, 5)
    down = (foot - top) / np.linalg.norm(foot - top)
    for i in range(6):
        for s in (1, -1):
            at = lambda u, v: top + down * (0.05 + 0.44 * u * (0.62 if v and i == 5 and u > 0.99 else 1)) + np.array([0.3 * v, 0, -0.05 * math.sin(5 * u + 2.2 * v) - 0.006 * s]) + down * 0.1 * v
            a, b = i / 6, (i + 1) / 6
            for m, k in ((0, 0.5), (0.5, 1)):
                q = [at(a, m), at(b, m), at(b, k), at(a, k)]
                quad(p, "red_cloth", "chest", *(q if s > 0 else q[::-1]))


def bare_arm(p):
    """The forearm was grown to the shield: a vambrace and a glove go over what is torn there."""
    elbow, wrist = np.array([0.355, 1.3, -0.075]), np.array([0.4, 1.05, 0.03])
    along = (wrist - elbow) / np.linalg.norm(wrist - elbow)
    p.rod("hide", "forearm_l", elbow, wrist, 0.077, 0.052, 12)
    for t, r in ((0.12, 0.082), (0.55, 0.072), (0.98, 0.058)):
        c = elbow + (wrist - elbow) * t
        p.rod("bronze", "forearm_l", c - along * 0.016, c + along * 0.016, r, r, 12)
    p.rod("hide", "forearm_l", elbow - along * 0.05, elbow, 0.05, 0.077, 12)
    fist = wrist + along * 0.09
    p.rod("hide", "hand_l", wrist - along * 0.01, fist, 0.046, 0.058, 10)
    p.rod("hide", "hand_l", fist, fist + along * 0.05, 0.058, 0.03, 10)
    for f in range(4):
        a = fist + [0.045, 0.012 - 0.012 * f, 0.045 - 0.03 * f]
        p.rod("hide", "hand_l", a, a + along * 0.055 - [0.02, 0, 0], 0.018, 0.015, 6)


def make(name, wears):
    gltf, data = thing_body.read(BASE)

    def read(i):
        a = gltf["accessors"][i]
        v = gltf["bufferViews"][a["bufferView"]]
        at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(bytes(data), folk.TYPES[a["componentType"]], a["count"] * folk.WIDTH[a["type"]], at).reshape(a["count"], -1)

    bones = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    part = gltf["meshes"][0]["primitives"][0]
    at = part["attributes"]
    where, joints, weights = read(at["POSITION"]), read(at["JOINTS_0"]), read(at["WEIGHTS_0"])
    owner = joints[np.arange(len(joints)), weights.argmax(1)]
    three = read(part["indices"]).reshape(-1, 3)
    kept = three[~(owner == bones.index("shield"))[three].any(1)]
    if len(kept) == len(three):
        raise SystemExit("the guard has no shield to take off")
    part["indices"] = folk.added(gltf, data, "SCALAR", 5125, kept.reshape(-1, 1))
    p = folk.Parts()
    wears(p, {"of": lambda b: where[owner == bones.index(b)]})
    if wears is not tall_shield:
        bare_arm(p)
    folk.attach(gltf, data, p, WORN)
    for node in gltf["nodes"]:
        if node.get("name", "").startswith(BASE.stem):
            node["name"] = node["name"].replace(BASE.stem, name)
    thing_body.write(thing_body.GAME / f"creatures/{name}.glb", gltf, data)
    print(name, sum(len(t) for t in p.of.values()), "new triangles,", len(kept), "kept of", len(three))


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    make("creature_scale_kin_shield_sworn", tall_shield)
    make("creature_scale_kin_spear_thrower", spear_case)
    make("creature_scale_kin_conch", conch)

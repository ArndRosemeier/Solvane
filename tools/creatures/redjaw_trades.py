"""Gives Redjaw gnolls what they carry on their backs, so one knows from afar who does what (needs numpy).

    python3 tools/creatures/redjaw_trades.py

Reads the plain gnolls and writes creature_redjaw_horn_blower.glb (a long curved horn with iron
bands and a scrap of red cloth: who wakes the next hall), creature_redjaw_raider.glb (a round
shield of planks) and creature_redjaw_hound_whip.glb (a coil of whip and bones to throw). All of
it rides on the chest bone. Bones and clips stay as they are.
"""
import math

import numpy as np

import thing_body
from risen_miner import TYPES, WIDTH, Parts

LOOKS = {"horn": ([0.42, 0.33, 0.2], 0, 0.55), "dark": ([0.09, 0.065, 0.045], 0, 0.5), "iron": ([0.12, 0.11, 0.1], 0.7, 0.6),
         "leather": ([0.1, 0.06, 0.035], 0, 0.85), "wood": ([0.13, 0.085, 0.05], 0, 0.9), "bone": ([0.5, 0.42, 0.29], 0, 0.7),
         "cloth": ([0.36, 0.035, 0.025], 0, 0.95)}
# The horn's line from the mouthpiece at the right hip to the bell over the left shoulder: where, how thick.
LINE = [([-0.27, 0.74, -0.27], 0.014), ([-0.25, 0.84, -0.33], 0.022), ([-0.19, 0.98, -0.385], 0.033), ([-0.1, 1.13, -0.42], 0.046),
        ([0.02, 1.29, -0.44], 0.06), ([0.15, 1.45, -0.44], 0.077), ([0.27, 1.62, -0.42], 0.098), ([0.36, 1.8, -0.375], 0.125), ([0.42, 1.93, -0.32], 0.165)]


def smooth(line, steps):
    """The line rounded off (Catmull-Rom), `steps` pieces to each stretch."""
    pts = np.array([[*p, r] for p, r in line])
    pts = np.vstack([2 * pts[0] - pts[1], pts, 2 * pts[-1] - pts[-2]])
    out = []
    for a, b, c, d in zip(pts, pts[1:], pts[2:], pts[3:]):
        for t in np.arange(steps) / steps:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.array([*out, pts[-2]])


def tube(p, look, line, sides=14, inside=False):
    """A pipe along x, y, z, radius rows, with smooth normals."""
    rings = []
    for i, row in enumerate(line):
        along = line[min(i + 1, len(line) - 1)][:3] - line[max(i - 1, 0)][:3]
        along /= np.linalg.norm(along)
        x = np.cross(along, [0.0, 0.0, 1.0])
        x /= np.linalg.norm(x)
        y = np.cross(along, x)
        way = np.array([math.cos(t) * x + math.sin(t) * y for t in (math.tau * k / sides for k in range(sides))])
        rings.append((row[:3] + way * row[3], -way if inside else way))
    for (a, na), (b, nb) in zip(rings, rings[1:]):
        for k in range(sides):
            m = (k + 1) % sides
            for t in (((a, na, k), (a, na, m), (b, nb, m)), ((a, na, k), (b, nb, m), (b, nb, k))):
                t = t[::-1] if inside else t
                p.tri(look, "chest", [q[i] for q, _, i in t], [n[i] for _, n, i in t])


def horn(p):
    line = smooth(LINE, 6)
    n = len(line)
    # Growth rings, uneven as on a real horn.
    line[2:-2, 3] *= 1 + 0.045 * np.sin(np.arange(n - 4) * 2.4) * (0.5 + 0.5 * np.sin(np.arange(n - 4) * 0.7))
    tube(p, "dark", line[: n // 4 + 1])
    tube(p, "horn", line[n // 4:])
    hollow = line[-10:].copy()
    hollow[:, 3] *= 0.9
    tube(p, "dark", hollow, inside=True)
    lip = np.vstack([line[-1], line[-1]])
    lip[1, 3] *= 0.9
    lip[1, :3] += (line[-1] - line[-2])[:3] * 0.05
    tube(p, "horn", lip)
    for at in (n // 4, n // 2, n * 3 // 4, n - 2):
        band = line[at - 1:at + 1].copy()
        band[:, :3] = line[at, :3] + (band[:, :3] - line[at, :3]) * 0.7
        band[:, 3] = line[at, 3] + 0.01
        tube(p, "iron", band)
    # The scrap of red cloth under the bell, in three rags.
    knot = line[n * 3 // 4]
    for turn, long in ((-0.5, 0.3), (0.05, 0.38), (0.6, 0.26)):
        a = knot[:3] + [math.sin(turn) * 0.05, -knot[3], -0.02]
        rag = [a, a + [math.sin(turn) * 0.05, -long * 0.5, -0.035], a + [math.sin(turn) * 0.1, -long, -0.015]]
        for (u, w), (v, z) in zip(((rag[0], 0.03), (rag[1], 0.04)), ((rag[1], 0.04), (rag[2], 0.012))):
            q = [u - [w, 0, 0], u + [w, 0, 0], v + [z, 0, 0], v - [z, 0, 0]]
            for r in (q, [x - [0, 0, 0.004] for x in q[::-1]]):
                p.flat("cloth", "chest", r[0], r[1], r[2])
                p.flat("cloth", "chest", r[0], r[2], r[3])


def strap(p, where):
    for a, b in zip(where, where[1:]):
        p.rod("leather", "chest", a, b, 0.02, 0.02, 6)


def shield(p):
    """Five split planks in a hoop, an iron boss, and the red jaw painted on with a rag."""
    mid, lean = np.array([0.0, 1.17, -0.44]), 0.16
    at = lambda x, y, z: mid + [x, y * math.cos(lean) - z * math.sin(lean), -z * math.cos(lean) - y * math.sin(lean)]
    for k in range(5):
        x0, x1, up = -0.36 + 0.144 * k + 0.004, -0.36 + 0.144 * (k + 1) - 0.004, 0.006 * (k % 2)
        tall = [math.sqrt(max(0.37**2 - x * x, 0.012)) + 0.016 * (k % 3) for x in (x0, x1)]
        box = [at(x, y, z) for x, h in ((x0, tall[0]), (x1, tall[1])) for y in (-h, h) for z in (0.0, 0.03 + up)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            v = [box[i] for i in q]
            out = np.cross(v[1] - v[0], v[2] - v[0]) @ (sum(v) / 4 - sum(box) / 8) > 0
            v = v if out else v[::-1]
            p.flat("wood", "chest", v[0], v[1], v[2])
            p.flat("wood", "chest", v[0], v[2], v[3])
    ring = [at(0.365 * math.cos(t), 0.365 * math.sin(t), 0.02) for t in (math.tau * k / 20 for k in range(21))]
    for a, b in zip(ring, ring[1:]):
        p.rod("iron", "chest", a, b, 0.019, 0.019, 6)
    p.rod("iron", "chest", at(0, 0, 0.02), at(0, 0, 0.085), 0.085, 0.05, 10)
    for side in (-1, 1):  # two rows of teeth, in red
        for k in range(4):
            x = -0.2 + 0.133 * k
            a, b, c = at(x - 0.05, side * 0.2, 0.041), at(x + 0.05, side * 0.2, 0.041), at(x, side * 0.115, 0.041)
            p.flat("cloth", "chest", *((a, b, c) if np.cross(b - a, c - a)[2] < 0 else (b, a, c)))


def whip(p):
    """The coil at the right shoulder blade, its stock, and three bones on a thong."""
    for turn in range(4):
        r, z = 0.15 - 0.013 * turn, -0.37 - 0.02 * turn
        ring = [np.array([0.05 + r * math.cos(t), 1.12 + r * 1.25 * math.sin(t), z - 0.02 * math.sin(3 * t + turn)]) for t in (math.tau * k / 16 for k in range(17))]
        for a, b in zip(ring, ring[1:]):
            p.rod("leather", "chest", a, b, 0.016, 0.016, 6)
    p.rod("wood", "chest", [0.05, 0.92, -0.42], [0.24, 1.6, -0.38], 0.02, 0.026, 8)
    p.rod("iron", "chest", [0.237, 1.59, -0.381], [0.248, 1.63, -0.379], 0.032, 0.032, 8)
    for k, x in enumerate((-0.24, -0.17, -0.1)):
        top = np.array([x, 1.0 - 0.02 * k, -0.33])
        low = top + [0.02 * (k - 1), -0.24, -0.03]
        p.rod("bone", "chest", top, low, 0.014, 0.012, 7)
        for end in (top, low):
            p.dome("bone", "chest", end - [0, 0.012, 0], 0.024, 0.8)


def make(base, name, carries):
    gltf, data = thing_body.read(thing_body.GAME / f"creatures/{base}.glb")

    def read(i):
        a = gltf["accessors"][i]
        at = gltf["bufferViews"][a["bufferView"]].get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(bytes(data), TYPES[a["componentType"]], a["count"] * WIDTH[a["type"]], at).reshape(a["count"], -1)

    def add(kind, component, rows, **more):
        raw = np.asarray(rows, TYPES[component]).tobytes()
        data.extend(b"\0" * (-len(data) % 4))
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        gltf["accessors"].append({"bufferView": len(gltf["bufferViews"]) - 1, "componentType": component, "count": len(rows), "type": kind, **more})
        return len(gltf["accessors"]) - 1

    bones = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    at = gltf["meshes"][0]["primitives"][0]["attributes"]
    where, joints, weights = read(at["POSITION"]), read(at["JOINTS_0"]), read(at["WEIGHTS_0"])
    owner = joints[np.arange(len(joints)), weights.argmax(1)]
    trunk = where[np.isin(owner, [bones.index("chest"), bones.index("hips")])]
    p = Parts()
    carries(p)
    # The strap lies on the front of the trunk, found where it stands.
    line = []
    for t in np.linspace(0, 1, 9):
        x, y = 0.17 - 0.33 * t, 1.4 - 0.5 * t
        near = trunk[np.hypot(trunk[:, 0] - x, trunk[:, 1] - y) < 0.05]
        if len(near):
            line.append(np.array([x, y, near[:, 2].max() + 0.004]))
    strap(p, [np.array([0.16, 1.47, -0.38]), *line, np.array([-0.21, 0.86, -0.32])])
    for look, tris in p.of.items():
        colour, metal, rough = LOOKS[look]
        gltf["materials"].append({"name": look, "pbrMetallicRoughness": {"baseColorFactor": [*colour, 1], "metallicFactor": metal, "roughnessFactor": rough}})
        n = 3 * len(tris)
        points = np.array([v for _, q, _ in tris for v in q], np.float32)
        normals = np.array([v for _, _, q in tris for v in q], np.float32)
        tie = np.array([[bones.index(b), 0, 0, 0] for b, _, _ in tris for _ in range(3)])
        new = {"POSITION": add("VEC3", 5126, points, min=points.min(0).tolist(), max=points.max(0).tolist()), "NORMAL": add("VEC3", 5126, normals),
               "TEXCOORD_0": add("VEC2", 5126, np.zeros((n, 2))), "TANGENT": add("VEC4", 5126, np.tile([1, 0, 0, 1], (n, 1))),
               "JOINTS_0": add("VEC4", 5121, tie), "WEIGHTS_0": add("VEC4", 5126, np.tile([1, 0, 0, 0], (n, 1)))}
        gltf["meshes"][0]["primitives"].append({"attributes": new, "indices": add("SCALAR", 5125, np.arange(n).reshape(-1, 1)), "material": len(gltf["materials"]) - 1})
    for node in gltf["nodes"]:
        node["name"] = node["name"].replace(base, name)
    thing_body.write(thing_body.GAME / f"creatures/{name}.glb", gltf, data)
    print(name, sum(len(t) for t in p.of.values()), "new triangles")


if __name__ == "__main__":
    make("creature_redjaw_gnoll_duskfang", "creature_redjaw_horn_blower", horn)
    make("creature_redjaw_gnoll_ashpelt", "creature_redjaw_raider", shield)
    make("creature_redjaw_gnoll", "creature_redjaw_hound_whip", whip)

"""Makes the buried miners of the Lost Assay out of the risen skeleton (needs numpy).

    python3 tools/creatures/risen_miner.py

Takes sword and shield off creature_risen_skeleton_bog.glb and gives it a pick, a leather cap and
a cap lamp (creature_risen_miner.glb), and a basket of grey stones on its back besides
(creature_risen_hauler.glb). The weigh-master (creature_risen_assayer.glb) has an apron, an eyeshade,
spectacles and an iron pound weight on a haft instead. Bones and clips stay as they are.
"""
import math
import random
import struct
import sys
import zlib

import numpy as np

import thing_body

BASE = thing_body.GAME / "creatures/creature_risen_skeleton_bog.glb"
TYPES = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
LOOKS = {"haft": ([0.075, 0.045, 0.026], 0, 0.85), "iron": ([0.12, 0.11, 0.1], 0.7, 0.6), "leather": ([0.11, 0.07, 0.045], 0, 0.8),
         "brass": ([0.32, 0.24, 0.12], 0.8, 0.45), "wicker": ([0.085, 0.058, 0.03], 0, 0.95), "stone": ([0.1, 0.107, 0.12], 0, 0.9),
         "bone": ([0.21, 0.155, 0.085], 0, 0.75)}

# Looks that burn by themselves.
GLOWS = {}


class Parts:
    """Triangles with flat or smooth normals, by look. `bone` is one bone, or for cloth a dict of
    shares (bone: weight, four at most) for each of the three corners."""

    def __init__(self):
        self.of = {}

    def tri(self, look, bone, points, normals):
        self.of.setdefault(look, []).append((bone, points, normals))

    def flat(self, look, bone, a, b, c):
        n = np.cross(b - a, c - a)
        if np.linalg.norm(n) > 1e-9:
            self.tri(look, bone, [a, b, c], [n / np.linalg.norm(n)] * 3)

    def rod(self, look, bone, a, b, ra, rb, sides=8, open_top=False):
        a, b = np.array(a, float), np.array(b, float)
        along = (b - a) / np.linalg.norm(b - a)
        x = np.cross(along, [0.0, 0.0, 1.0] if abs(along[2]) < 0.9 else [1.0, 0.0, 0.0])
        x /= np.linalg.norm(x)
        y = np.cross(along, x)
        ring = [(math.cos(t) * x + math.sin(t) * y) for t in (math.tau * k / sides for k in range(sides))]
        for k in range(sides):
            p, q = ring[k], ring[(k + 1) % sides]
            self.tri(look, bone, [a + p * ra, a + q * ra, b + q * rb], [p, q, q])
            self.tri(look, bone, [a + p * ra, b + q * rb, b + p * rb], [p, q, p])
            self.flat(look, bone, a, a + q * ra, a + p * ra)
            if not open_top:
                self.flat(look, bone, b, b + p * rb, b + q * rb)

    def dome(self, look, bone, at, r, squash):
        at = np.array(at, float)
        point = lambda i, k: np.array([math.cos(k) * math.cos(i), math.sin(i) * squash, math.sin(k) * math.cos(i)])
        for i in range(4):
            for k in range(12):
                a, b = math.pi / 2 * i / 4, math.pi / 2 * (i + 1) / 4
                c, d = math.tau * k / 12, math.tau * (k + 1) / 12
                q = [point(a, c), point(b, c), point(b, d), point(a, d)]
                for t in ((0, 1, 2), (0, 2, 3)):
                    self.tri(look, bone, [at + q[j] * r for j in t], [q[j] / np.linalg.norm(q[j]) for j in t])

    def stone(self, look, bone, at, size, rng):
        at = np.array(at, float)
        c = [np.array([sx * rng.uniform(.6, 1), sy * rng.uniform(.6, 1), sz * rng.uniform(.6, 1)]) * size / 2 for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        for q in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            v = [at + c[i] for i in q]
            self.flat(look, bone, v[0], v[1], v[2])
            self.flat(look, bone, v[0], v[2], v[3])


def whole(three, where):
    """Without the crumbs that hung on the shield: pieces of fewer than 40 triangles by the left hand."""
    _, same = np.unique(np.round(where, 4), axis=0, return_inverse=True)
    up = list(range(same.max() + 1))

    def root(i):
        while up[i] != i:
            up[i] = up[up[i]]
            i = up[i]
        return i

    for a, b, c in same.reshape(-1)[three]:
        up[root(a)] = root(b)
        up[root(b)] = root(c)
    piece = np.array([root(i) for i in same.reshape(-1)[three[:, 0]]])
    count = np.bincount(piece)[piece]
    mid = where[three].mean(1)
    return three[(count >= 40) | (mid[:, 0] < 0.25) | (mid[:, 1] > 1.02)]


def pick(p, hand, axis):
    top = hand + axis * 0.66
    p.rod("haft", "sword", hand - axis * 0.2, top + axis * 0.05, 0.017, 0.021)
    side = np.cross(axis, [1.0, 0.0, 0.0])
    side /= np.linalg.norm(side)
    for way in (-1, 1):
        mid, tip = top + side * way * 0.17 - axis * 0.012, top + side * way * 0.33 - axis * 0.075
        p.rod("iron", "sword", top, mid, 0.026, 0.02, 6)
        p.rod("iron", "sword", mid, tip, 0.02, 0.004, 6)


def cap(p, crown):
    p.dome("leather", "head", crown - [0, 0.105, 0.0], 0.128, 0.98)
    p.rod("leather", "head", crown - [0, 0.115, 0], crown - [0, 0.1, 0], 0.158, 0.15, 14)
    front = crown + [0, -0.045, 0.118]
    p.rod("brass", "head", front, front + np.array([0, 0.0, 0.035]), 0.026, 0.03, 10)


def basket(p, rng):
    foot, rim = np.array([0, 1.02, -0.33]), np.array([0, 1.5, -0.38])
    p.rod("wicker", "chest", foot, rim, 0.15, 0.215, 14)
    for t in (0.0, 0.33, 0.66, 1.0):
        c, r = foot + (rim - foot) * t, 0.153 + 0.066 * t
        p.rod("wicker", "chest", c - [0, 0.014, 0], c + [0, 0.014, 0], r + 0.012, r + 0.012, 14)
    for x in (-0.13, 0.13):
        p.rod("leather", "chest", rim + [x, -0.06, 0.17], [x, 1.47, 0.1], 0.013, 0.013, 5)
    for _ in range(17):
        turn, far = rng.uniform(0, math.tau), rng.uniform(0, 0.15)
        p.stone("stone", "chest", rim + [math.cos(turn) * far, rng.uniform(0.0, 0.09) + 0.05 * (1 - far / 0.15), math.sin(turn) * far],
                rng.uniform(0.09, 0.15), rng)


def weigher(p, hand, axis, crown):
    """What the weigh-master wears, and the company's pound on a haft."""
    top = hand + axis * 0.5
    p.rod("haft", "sword", hand - axis * 0.16, top, 0.019, 0.023)
    p.rod("iron", "sword", top - axis * 0.02, top + axis * 0.2, 0.105, 0.09, 12)
    p.rod("brass", "sword", top + axis * 0.2, top + axis * 0.225, 0.05, 0.045, 10)
    for t in (0.03, 0.15):
        p.rod("brass", "sword", top + axis * t, top + axis * (t + 0.022), 0.112 - 0.075 * t, 0.112 - 0.075 * t, 12)
    p.rod("leather", "head", crown - [0, 0.085, 0], crown - [0, 0.055, 0], 0.112, 0.108, 14)
    for a in range(8):
        turn = [math.radians(-72 + 18 * k) for k in (a, a + 1)]
        inner = [crown + [math.sin(t) * 0.11, -0.08, math.cos(t) * 0.115] for t in turn]
        outer = [crown + [math.sin(t) * 0.17, -0.105, math.cos(t) * 0.205] for t in turn]
        for d in (0.0, -0.008):
            q = [v + [0, d, 0] for v in (inner[0], outer[0], outer[1], inner[1])]
            q = q if d == 0 else q[::-1]
            p.flat("leather", "head", q[0], q[1], q[2])
            p.flat("leather", "head", q[0], q[2], q[3])
    for x in (-0.043, 0.043):
        middle = crown + [x, -0.128, 0.112]
        ring = [middle + [math.cos(t) * 0.033, math.sin(t) * 0.033, 0] for t in (math.tau * k / 10 for k in range(10))]
        for k in range(10):
            p.rod("brass", "head", ring[k], ring[(k + 1) % 10], 0.005, 0.005, 4)
    apron(p)


def apron(p, look="leather"):
    """From the breast to the knees, with two straps."""
    rows = [(1.36, 0.1, 0.155, "chest"), (1.2, 0.13, 0.18, "chest"), (1.04, 0.19, 0.16, "hips"), (0.88, 0.21, 0.17, "hips"), (0.7, 0.215, 0.175, None), (0.5, 0.2, 0.17, None)]
    across = [-1, -0.55, 0, 0.55, 1]
    for (y0, w0, z0, b0), (y1, w1, z1, b1) in zip(rows, rows[1:]):
        for a, b in zip(across, across[1:]):
            bone = b1 or ("thigh.L" if a + b > 0 else "thigh.R")
            at = lambda u, y, w, z: np.array([u * w, y, z - 0.09 * u * u])
            q = [at(a, y0, w0, z0), at(a, y1, w1, z1), at(b, y1, w1, z1), at(b, y0, w0, z0)]
            for d in (0, 1):
                r = [v - [0, 0, 0.012] for v in q[::-1]] if d else q
                p.flat(look, bone, r[0], r[1], r[2])
                p.flat(look, bone, r[0], r[2], r[3])
    for x in (-0.085, 0.085):
        p.rod(look, "chest", [x, 1.35, 0.14], [x * 0.8, 1.5, 0.02], 0.012, 0.012, 5)


def added(gltf, data, kind, component, rows, **more):
    """One more list of numbers in the file; its number."""
    raw = np.asarray(rows, TYPES[component]).tobytes()
    data.extend(b"\0" * (-len(data) % 4))
    gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
    data.extend(raw)
    gltf["accessors"].append({"bufferView": len(gltf["bufferViews"]) - 1, "componentType": component,
                              "count": len(rows), "type": kind, **more})
    return len(gltf["accessors"]) - 1


def ties(tris, bones):
    """Joints and weights of every corner."""
    joints, weights = [], []
    for bone, _, _ in tris:
        for shares in ([{bone: 1.0}] * 3 if isinstance(bone, str) else bone):
            row = sorted(shares.items(), key=lambda kv: -kv[1])[:4]
            total = sum(w for _, w in row)
            joints.append([bones.index(b) for b, _ in row] + [0] * (4 - len(row)))
            weights.append([w / total for _, w in row] + [0.0] * (4 - len(row)))
    return np.array(joints), np.array(weights, np.float32)


def worn_picture(stains, grain, seed, size=256):
    """A grey PNG that tiles: soft stains, a fine weave and scratches, to lay over a plain colour."""
    rng = np.random.default_rng(seed)
    wave = np.fft.rfft2(rng.standard_normal((size, size)))
    f = np.hypot(np.fft.fftfreq(size)[:, None], np.fft.rfftfreq(size)[None]) * size
    soft = np.fft.irfft2(wave * np.exp(-((f / 7) ** 2)) + wave * 0.35 * np.exp(-((f / 26) ** 2)), (size, size))
    soft = np.clip(soft / soft.std() * 0.3 + 0.35, 0, 1)
    y, x = np.mgrid[:size, :size]
    weave = 0.5 + 0.25 * np.sin(x * math.tau * 64 / size) + 0.25 * np.sin(y * math.tau * 64 / size) + rng.standard_normal((size, size)) * 0.35
    grey = np.clip(1 - stains * soft - grain * np.clip(weave, 0, 1), 0, 1)
    rows = np.repeat((grey * 255).astype(np.uint8)[:, :, None], 3, 2)
    raw = b"".join(b"\0" + r.tobytes() for r in rows)
    chunk = lambda kind, d: struct.pack(">I", len(d)) + kind + d + struct.pack(">I", zlib.crc32(kind + d))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


def flat_uv(points, normals, metres=0.45):
    """Every triangle laid on the picture along the axis it looks to; `metres` a tile."""
    out = np.zeros((len(points), 2), np.float32)
    for i in range(0, len(points), 3):
        axis = np.abs(normals[i:i + 3].sum(0)).argmax()
        out[i:i + 3] = np.delete(points[i:i + 3], axis, 1) / metres
    return out


def attach(gltf, data, p, worn=None):
    """Gives the body the parts of `p`, each on its bone. `worn`: see `make`."""
    bones = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    add = lambda *a, **more: added(gltf, data, *a, **more)
    for look, tris in p.of.items():
        colour, metal, rough = LOOKS[look]
        gltf["materials"].append({"name": look, "pbrMetallicRoughness": {"baseColorFactor": [*colour, 1], "metallicFactor": metal, "roughnessFactor": rough}})
        if look in GLOWS:
            gltf["materials"][-1]["emissiveFactor"] = GLOWS[look]
        if look in (worn or {}):
            picture = worn_picture(*worn[look], len(look) * 97 + ord(look[0]))
            data.extend(b"\0" * (-len(data) % 4))
            gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(picture)})
            data.extend(picture)
            gltf["images"].append({"mimeType": "image/png", "bufferView": len(gltf["bufferViews"]) - 1})
            gltf["textures"].append({"source": len(gltf["images"]) - 1, "sampler": 0})
            gltf["materials"][-1]["pbrMetallicRoughness"]["baseColorTexture"] = {"index": len(gltf["textures"]) - 1}
        n = 3 * len(tris)
        points = np.array([v for _, q, _ in tris for v in q], np.float32)
        normals = np.array([v for _, _, q in tris for v in q], np.float32)
        tie, share = ties(tris, bones)
        new = {"POSITION": add("VEC3", 5126, points, min=points.min(0).tolist(), max=points.max(0).tolist()), "NORMAL": add("VEC3", 5126, normals),
               "TEXCOORD_0": add("VEC2", 5126, flat_uv(points, normals) if look in (worn or {}) else np.zeros((n, 2))), "TANGENT": add("VEC4", 5126, np.tile([1, 0, 0, 1], (n, 1))),
               "JOINTS_0": add("VEC4", 5121, tie), "WEIGHTS_0": add("VEC4", 5126, share)}
        gltf["meshes"][0]["primitives"].append({"attributes": new, "indices": add("SCALAR", 5125, np.arange(n).reshape(-1, 1)), "material": len(gltf["materials"]) - 1})


def make(name, wears, base=BASE, keeps=(), worn=None):
    """`wears`: "cap", "basket", "apron", or a function (parts, body) that dresses it: `body` has the
    right hand, the axis of what it holds, the crown and the points of every bone. `keeps`: which of
    "sword" and "shield" stay as they are. `worn`: stains and grain of a look, else it is one plain colour."""
    gltf, data = thing_body.read(base)

    def read(i):
        a = gltf["accessors"][i]
        v = gltf["bufferViews"][a["bufferView"]]
        at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(bytes(data), TYPES[a["componentType"]], a["count"] * WIDTH[a["type"]], at).reshape(a["count"], -1)

    add = lambda *a, **more: added(gltf, data, *a, **more)
    bones = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    part = gltf["meshes"][0]["primitives"][0]
    at = part["attributes"]
    where, joints, weights = read(at["POSITION"]), read(at["JOINTS_0"]), read(at["WEIGHTS_0"])
    owner = joints[np.arange(len(joints)), weights.argmax(1)]
    blade = where[owner == bones.index("sword")]
    gone = np.isin(owner, [bones.index(b) for b in ("sword", "shield") if b not in keeps])
    three = read(part["indices"]).reshape(-1, 3)
    kept = whole(three[~gone[three].any(1)], where)
    part["indices"] = add("SCALAR", 5125, kept.reshape(-1, 1))

    # The tool lies where the sword lay: from the hand along the blade.
    hand = where[owner == bones.index("hand.R")].mean(0)
    axis = np.linalg.svd(blade - blade.mean(0), full_matrices=False)[2][0]
    axis = axis if (blade.mean(0) - hand) @ axis > 0 else -axis
    p, rng = Parts(), random.Random(1538)
    skull = where[owner == bones.index("head")]
    crown = np.array([0.0, skull[:, 1].max(), (skull[:, 2].max() + skull[:, 2].min()) / 2])
    if callable(wears):
        wears(p, {"hand": hand, "axis": axis, "crown": crown, "of": lambda b: where[owner == bones.index(b)]})
    elif wears == "apron":
        weigher(p, hand, axis, crown)
    else:
        pick(p, hand, axis)
        cap(p, crown)
        if wears == "basket":
            basket(p, rng)
    # The left hand went with the shield it was grown to.
    left = np.zeros(len(where), bool)
    left[kept.reshape(-1)] = True
    arm = where[(owner == bones.index("forearm.L")) & left]
    low = arm[arm[:, 1] < arm[:, 1].min() + 0.05].mean(0)
    p.rod("bone", "hand.L", low + [0, 0.03, 0], low - [0, 0.045, 0], 0.024, 0.03, 7)
    for f in range(5):
        x = (f - 2) * 0.017
        a = low + [0.004, -0.04, x]
        b = low + [0.006, -0.105 if f else -0.07, x * 1.35 + (0.02 if f == 4 else 0)]
        c = b + [-0.018, -0.045, 0.0]
        d = c + [-0.03, -0.022, 0.0]
        for i, j, r in ((a, b, 0.0095), (b, c, 0.0085), (c, d, 0.007)):
            p.rod("bone", "hand.L", i, j, r, r * 0.85, 6)
    if callable(wears) and hasattr(wears, "holds"):
        wears.holds(p, low - [0.0, 0.14, 0.0])
    attach(gltf, data, p, worn)
    for node in gltf["nodes"]:
        if node["name"].startswith(base.stem):
            node["name"] = node["name"].replace(base.stem, name)
    thing_body.write(thing_body.GAME / f"creatures/{name}.glb", gltf, data)
    print(name, sum(len(t) for t in p.of.values()), "new triangles,", len(kept), "kept of", len(three))


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit(__doc__)
    make("creature_risen_miner", "cap")
    make("creature_risen_hauler", "basket")
    make("creature_risen_assayer", "apron")

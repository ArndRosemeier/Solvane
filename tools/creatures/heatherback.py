"""Makes Heatherback of Greybough Deep out of the brown bear: a bear so old that heather grows on its back,
with a ring of bronze round its neck.

    python3 tools/creatures/heatherback.py calibration/greybough_deep/heather.webp

Reads assets/wildmesh3d/brown-bear.glb and the picture of a tuft of heather, and writes two bodies:
assets/wildmesh3d/heatherback.glb (the bear, with the clip "gets up") and
game/assets/creatures/creature_heather_mound.glb (the same bear as it lies asleep, a thing one can
wake: `heather_mound` in `sources` of data/mobs.json).
"""
import copy
import io
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import thing_body

ROOT = Path(__file__).resolve().parents[2]
BEAR = ROOT / "assets/wildmesh3d/brown-bear.glb"
OUT = ROOT / "assets/wildmesh3d/heatherback.glb"
# Bones whose skin faces up when the bear stands: where seeds would lie for years.
BACK = ("RigPelvis", "RigSpine1", "RigSpine2", "RigChest", "RigNeck1")
KINDS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
TYPES = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}


def get(gltf, data, index):
    a = gltf["accessors"][index]
    view = gltf["bufferViews"][a["bufferView"]]
    n, t = KINDS[a["type"]], np.dtype(TYPES[a["componentType"]])
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    stride = view.get("byteStride", n * t.itemsize)
    rows = [np.frombuffer(bytes(data[start + i * stride:start + i * stride + n * t.itemsize]), t) for i in range(a["count"])]
    out = np.array(rows)
    return out.astype(np.float64) / 255 if a.get("normalized") and t == np.uint8 else out


def put(gltf, data, array, kind, component=5126):
    data.extend(b"\0" * (-len(data) % 4))
    raw = np.ascontiguousarray(array, TYPES[component]).tobytes()
    gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
    data.extend(raw)
    a = {"bufferView": len(gltf["bufferViews"]) - 1, "componentType": component, "count": len(array), "type": kind}
    if component == 5126:
        flat = np.asarray(array, np.float32).reshape(len(array), -1)
        a["min"], a["max"] = flat.min(0).tolist(), flat.max(0).tolist()
    gltf["accessors"].append(a)
    return len(gltf["accessors"]) - 1


def matrix(t, q, s):
    x, y, z, w = q / np.linalg.norm(q)
    m = np.eye(4)
    m[:3, :3] = np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]) * s
    m[:3, 3] = t
    return m


def rest(node):
    if "matrix" in node:
        raise SystemExit("heatherback: a node with a matrix")
    return [np.array(node.get(k, d), float) for k, d in (("translation", [0, 0, 0]), ("rotation", [0, 0, 0, 1]), ("scale", [1, 1, 1]))]


def pose(gltf, data, clip, share):
    """Every node's translation, rotation and scale at `share` of the clip's length."""
    out = [rest(n) for n in gltf["nodes"]]
    anim = next(a for a in gltf["animations"] if a["name"] == clip)
    for c in anim["channels"]:
        s = anim["samplers"][c["sampler"]]
        times, values = get(gltf, data, s["input"])[:, 0], get(gltf, data, s["output"])
        k = {"translation": 0, "rotation": 1, "scale": 2}[c["target"]["path"]]
        out[c["target"]["node"]][k] = values[np.searchsorted(times, times[-1] * share, "right") - 1].astype(float)
    return out


def skinned(gltf, data, posed, points, joints, weights, turn=False):
    parent = {c: i for i, n in enumerate(gltf["nodes"]) for c in n.get("children", [])}

    def world(i):
        m = matrix(*posed[i])
        return world(parent[i]) @ m if i in parent else m
    skin = gltf["skins"][0]
    bind = get(gltf, data, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    bones = np.array([world(j) @ b for j, b in zip(skin["joints"], bind)])
    m = (bones[joints.astype(int)] * weights[..., None, None]).sum(1)
    out = np.einsum("nij,nj->ni", m[:, :3, :3], points) + (0 if turn else m[:, :3, 3])
    return out / np.linalg.norm(out, axis=1, keepdims=True) if turn else out


def slerp(a, b, t):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b)
    d = float(a @ b)
    b, d = (-b, -d) if d < 0 else (b, d)
    if d > 0.9995:
        q = a + (b - a) * t
        return q / np.linalg.norm(q)
    angle = np.arccos(d)
    return (a * np.sin((1 - t) * angle) + b * np.sin(t * angle)) / np.sin(angle)


def gets_up(gltf, data, lying, standing):
    """From lying to standing in 1.35 s: first the forelegs and the head, then the hindquarters."""
    times = np.linspace(0, 1.35, 19)
    sampler_in = put(gltf, data, times[:, None], "SCALAR")
    channels, samplers = [], []
    for j in gltf["skins"][0]["joints"]:
        name = gltf["nodes"][j]["name"]
        hind = "BLeg" in name or "Tail" in name or name == "RigPelvis"
        begin, end = (0.35, 1.0) if hind else (0.05, 0.7)
        share = np.clip((times / times[-1] - begin) / (end - begin), 0, 1)
        share = share * share * (3 - 2 * share)
        for k, (path, kind) in enumerate((("translation", "VEC3"), ("rotation", "VEC4"), ("scale", "VEC3"))):
            a, b = lying[j][k], standing[j][k]
            rows = [slerp(a, b, s) if k == 1 else a + (b - a) * s for s in share]
            samplers.append({"input": sampler_in, "output": put(gltf, data, np.array(rows), kind), "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": j, "path": path}})
    gltf["animations"].append({"name": "gets up", "channels": channels, "samplers": samplers})


def heather(gltf, data, prims, tall):
    """Tufts of crossed cards on the back, and what bones carry each."""
    rng = np.random.default_rng(7)
    names = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    back = [i for i, n in enumerate(names) if n in BACK]
    lows, tufts = [], []
    for p in prims[:1]:
        a = p["attributes"]
        pos, nor, joints, weights = (get(gltf, data, a[k]) for k in ("POSITION", "NORMAL", "JOINTS_0", "WEIGHTS_0"))
        faces = get(gltf, data, p["indices"]).reshape(-1, 3).astype(int)
        posed = pose(gltf, data, "Idle", 0)
        stands = skinned(gltf, data, posed, pos, joints, weights)
        up = skinned(gltf, data, posed, nor, joints, weights, turn=True)
        on = (np.isin(joints, back) * weights).sum(1) > 0.7
        # She has always slept on the same side, so it grows on the flank that lies up, too.
        asleep = skinned(gltf, data, pose(gltf, data, "Lying_Idle_01", 0), nor, joints, weights, turn=True)
        up[:, 1] = np.maximum(up[:, 1], asleep[:, 1] * 0.8)
        good = on & (up[:, 1] > 0.45)
        corner = stands[faces]
        area = np.linalg.norm(np.cross(corner[:, 1] - corner[:, 0], corner[:, 2] - corner[:, 0]), axis=1)
        area = area * good[faces].all(1)
        lows.append(stands[:, 1])
        for f in rng.choice(len(faces), 520, p=area / area.sum()):
            share = rng.dirichlet([1, 1, 1])
            v = faces[f][share.argmax()]
            tufts.append((share @ pos[faces[f]], share @ nor[faces[f]], joints[v], weights[v], share @ up[faces[f]]))
    rows = {k: [] for k in ("POSITION", "NORMAL", "TEXCOORD_0", "JOINTS_0", "WEIGHTS_0")}
    index = []
    for at, normal, joints, weights, up in tufts:
        normal = normal / np.linalg.norm(normal)
        side = np.cross(normal, rng.normal(size=3))
        side /= np.linalg.norm(side)
        # Tallest on the ridge, short where the flanks begin.
        high = tall * rng.uniform(0.4, 1.25) * (0.45 + 0.55 * np.clip((up[1] - 0.45) / 0.45, 0, 1))
        wide = high * rng.uniform(0.9, 1.3)
        lean = normal + rng.normal(size=3) * 0.18
        for turn in (side, np.cross(normal, side)):
            first = len(rows["POSITION"])
            for u, v in ((-0.5, 0), (0.5, 0), (0.5, 1), (-0.5, 1)):
                rows["POSITION"].append(at + turn * u * wide + lean * (v - 0.12) * high)
                rows["NORMAL"].append(normal)
                rows["TEXCOORD_0"].append((u + 0.5, 1 - v))
                rows["JOINTS_0"].append(joints)
                rows["WEIGHTS_0"].append(weights)
            index += [first, first + 1, first + 2, first, first + 2, first + 3]
    return {k: np.array(v) for k, v in rows.items()}, np.array(index)


def torc(gltf, data, prims, bone="RigNeck1"):
    """A heavy ring of bronze round the neck, lying in the fur, thickest under the throat."""
    skin = gltf["skins"][0]
    names = [gltf["nodes"][j]["name"] for j in skin["joints"]]
    b = names.index(bone)
    parent = {c: i for i, n in enumerate(gltf["nodes"]) for c in n.get("children", [])}
    posed = pose(gltf, data, "Idle", 0)

    def world(i):
        m = matrix(*posed[i])
        return world(parent[i]) @ m if i in parent else m
    here = world(skin["joints"][b])
    after = next(world(c)[:3, 3] for c in gltf["nodes"][skin["joints"][b]]["children"])
    a = prims[0]["attributes"]
    pos, joints, weights = (get(gltf, data, a[k]) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0"))
    stands = skinned(gltf, data, posed, pos, joints, weights)
    along = after - here[:3, 3]
    along /= np.linalg.norm(along)
    mid = here[:3, 3] * 0.35 + after * 0.65
    side = np.cross([0, 1, 0], along)
    side /= np.linalg.norm(side)
    up = np.cross(along, side)
    off = stands - mid
    near = np.abs(off @ along) < 0.09
    flat = np.stack([off[near] @ side, off[near] @ up], 1)
    flat = flat[np.linalg.norm(flat, axis=1) < 0.6]
    turn, far = np.arctan2(flat[:, 0], flat[:, 1]), np.linalg.norm(flat, axis=1)
    count, sides = 40, 8
    reach = []
    for i in range(count):
        t = 2 * np.pi * i / count
        by = np.abs((turn - t + np.pi) % (2 * np.pi) - np.pi) < 0.3
        reach.append(np.percentile(far[by], 90) if by.any() else np.nan)
    reach = np.array(reach)
    reach = np.where(np.isnan(reach), np.nanmean(reach), reach)
    reach = sum(np.roll(reach, k) for k in range(-3, 4)) / 7
    bind = get(gltf, data, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)[b]
    back = np.linalg.inv(here @ bind)
    points, normals = [], []
    for i in range(count):
        t = 2 * np.pi * i / count
        out = side * np.sin(t) + up * np.cos(t)
        thick = 0.022 + 0.022 * (0.5 - 0.5 * np.cos(t)) ** 2 + 0.004 * (i % 2)
        for k in range(sides):
            n = out * np.cos(2 * np.pi * k / sides) + along * np.sin(2 * np.pi * k / sides)
            points.append(mid + out * (reach[i] + 0.008) + n * thick)
            normals.append(n)
    points, normals = np.array(points), np.array(normals)
    points = points @ back[:3, :3].T + back[:3, 3]
    normals = normals @ back[:3, :3].T
    normals /= np.linalg.norm(normals, axis=1, keepdims=True)
    index = []
    for i in range(count):
        for k in range(sides):
            a, b2, c, d = i * sides + k, i * sides + (k + 1) % sides, (i + 1) % count * sides + (k + 1) % sides, (i + 1) % count * sides + k
            index += [a, c, b2, a, d, c]
    n = len(points)
    corner = points[np.array(index).reshape(-1, 3)[0]]
    if np.cross(corner[1] - corner[0], corner[2] - corner[0]) @ normals[index[0]] < 0:
        index = np.array(index).reshape(-1, 3)[:, ::-1].ravel()
    rows = {"POSITION": points, "NORMAL": normals, "TEXCOORD_0": np.zeros((n, 2)), "JOINTS_0": np.tile([b, 0, 0, 0], (n, 1)), "WEIGHTS_0": np.tile([1.0, 0, 0, 0], (n, 1))}
    gltf["materials"].append({"name": "torc", "pbrMetallicRoughness": {"baseColorFactor": [0.42, 0.25, 0.09, 1], "metallicFactor": 0.85, "roughnessFactor": 0.42}})
    return rows, np.array(index), len(gltf["materials"]) - 1


def sprig(path):
    """The tuft with its white ground cut away."""
    raw = Image.open(path).convert("RGB").resize((512, 512), Image.LANCZOS)
    rgb = np.asarray(raw).astype(float) / 255
    white = rgb.min(2)
    alpha = np.clip((0.86 - white) / 0.16, 0, 1)
    # What the white shone into takes the colour of its darker neighbours.
    rgb = np.where(alpha[..., None] < 0.9, rgb * np.array([0.42, 0.36, 0.3]), rgb) * 0.8
    out = io.BytesIO()
    Image.fromarray((np.dstack([rgb, alpha]) * 255).astype("uint8")).save(out, "PNG")
    return out.getvalue()


def material(gltf, data, picture):
    data.extend(b"\0" * (-len(data) % 4))
    gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(picture)})
    data.extend(picture)
    gltf["images"].append({"name": "heather", "mimeType": "image/png", "bufferView": len(gltf["bufferViews"]) - 1})
    texture = {"source": len(gltf["images"]) - 1}
    if "sampler" in gltf["textures"][0]:
        texture["sampler"] = gltf["textures"][0]["sampler"]
    gltf["textures"].append(texture)
    gltf["materials"].append({"name": "heather", "alphaMode": "MASK", "alphaCutoff": 0.4, "doubleSided": True, "pbrMetallicRoughness": {
        "roughnessFactor": 0.95, "metallicFactor": 0, "baseColorTexture": {"index": len(gltf["textures"]) - 1}}})
    return len(gltf["materials"]) - 1


def main(picture):
    gltf, data = thing_body.read(BEAR)
    prims = gltf["meshes"][0]["primitives"]
    lying, standing = pose(gltf, data, "Lying_Idle_01", 0), pose(gltf, data, "Idle", 0)
    gets_up(gltf, data, lying, standing)
    pos = get(gltf, data, prims[0]["attributes"]["POSITION"])
    joints, weights = (get(gltf, data, prims[0]["attributes"][k]) for k in ("JOINTS_0", "WEIGHTS_0"))
    height = np.ptp(skinned(gltf, data, standing, pos, joints, weights)[:, 1])
    rows, index = heather(gltf, data, prims, height * 0.13)
    look = material(gltf, data, sprig(picture))
    kinds = {"POSITION": ("VEC3", 5126), "NORMAL": ("VEC3", 5126), "TEXCOORD_0": ("VEC2", 5126), "JOINTS_0": ("VEC4", 5123), "WEIGHTS_0": ("VEC4", 5126)}
    attributes = {k: put(gltf, data, rows[k], *kinds[k]) for k in rows}
    ring, turns, bronze = torc(gltf, data, prims)
    prims.append({"attributes": attributes, "indices": put(gltf, data, index, "SCALAR", 5125), "material": look})
    prims.append({"attributes": {k: put(gltf, data, ring[k], *kinds[k]) for k in ring}, "indices": put(gltf, data, turns, "SCALAR", 5125), "material": bronze})
    thing_body.write(OUT, copy.deepcopy(gltf), bytearray(data))
    print(OUT.name, "stands", round(float(height), 3))

    # The same bear asleep: what is seen of it, without its bones.
    still = {k: copy.deepcopy(gltf[k]) for k in ("asset", "materials", "textures", "images") if k in gltf}
    if "samplers" in gltf:
        still["samplers"] = gltf["samplers"]
    still.update(bufferViews=[], accessors=[], scene=0, scenes=[{"nodes": [0]}], nodes=[{"name": "heather_mound", "mesh": 0}])
    body = bytearray()
    for im in still["images"]:
        view = gltf["bufferViews"][im["bufferView"]]
        body.extend(b"\0" * (-len(body) % 4))
        still["bufferViews"].append({"buffer": 0, "byteOffset": len(body), "byteLength": view["byteLength"]})
        body.extend(data[view["byteOffset"]:view["byteOffset"] + view["byteLength"]])
        im["bufferView"] = len(still["bufferViews"]) - 1
    parts = []
    for p in prims:
        a = {k: get(gltf, data, i) for k, i in p["attributes"].items()}
        points = skinned(gltf, data, lying, a["POSITION"], a["JOINTS_0"], a["WEIGHTS_0"])
        normals = skinned(gltf, data, lying, a["NORMAL"], a["JOINTS_0"], a["WEIGHTS_0"], turn=True)
        at = {"POSITION": put(still, body, points, "VEC3"), "NORMAL": put(still, body, normals, "VEC3"), "TEXCOORD_0": put(still, body, a["TEXCOORD_0"], "VEC2")}
        parts.append({"attributes": at, "indices": put(still, body, get(gltf, data, p["indices"]), "SCALAR", 5125), "material": p["material"]})
    still["meshes"] = [{"name": "heather_mound", "primitives": parts}]
    thing_body.body(still, body, "creature_heather_mound", thing_body.WALL)
    thing_body.write(ROOT / "game/assets/creatures/creature_heather_mound.glb", still, body)


if __name__ == "__main__":
    main(sys.argv[1])

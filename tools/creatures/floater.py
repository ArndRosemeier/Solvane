"""Makes the drowned sailor who floats in the water of the Under-Vaults (`floater`).

    python3 tools/creatures/floater.py

It is the drowned pirate at the end of its own fall, held still: whoever gets up out of it
(`gets_up` in docs/dungeons/nests.md) plays that fall backwards from exactly this pose. So it lies
with its feet at +z, 0.85 m behind where the one who gets up stands, and it floats FLOAT_M over
the floor, because these pools are knee-deep. Gives it a body (thing_body.py) and writes
game/assets/creatures/creature_floater.glb. Needs numpy, no Blender.
"""
import io

import numpy as np
from PIL import Image

import thing_body

SAILOR = thing_body.GAME / "creatures/creature_risen_skeleton_bog.glb"
OUT = thing_body.GAME / "creatures/creature_floater.glb"
FEET_M, FLOAT_M = 0.85, 0.16
TEXELS = 1024
# It bobs, where a heap would swell: seconds, how wide, how high, where to (m), how far turned (degrees).
CLIPS = {
    "Idle": [(0, 1, 1, (0, 0, 0), 0), (1.4, 1, 1, (0, 0.035, 0.01), 3), (2.8, 1, 1, (0, -0.012, 0), -1), (4.2, 1, 1, (0, 0.022, -0.01), -3.5), (5.6, 1, 1, (0, 0, 0), 0)],
    "Hit": [(0, 1, 1, (0, 0, 0), 0), (0.09, 1, 1, (0, -0.09, 0), 9), (0.25, 1, 1, (0, 0.04, 0), -5), (0.45, 1, 1, (0, 0, 0), 0)],
    "Death": [(0, 1, 1, (0, 0, 0), 0), (0.15, 1, 1, (0, 0.05, 0), 12), (0.7, 1, 0.9, (0, -0.1, 0), 24), (1.3, 1, 0.8, (0, -0.2, 0), 30)],
}
KIND = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
WIDE = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def rows(gltf, data, i):
    a = gltf["accessors"][i]
    v = gltf["bufferViews"][a["bufferView"]]
    at, kind, wide = v.get("byteOffset", 0) + a.get("byteOffset", 0), np.dtype(KIND[a["componentType"]]), WIDE[a["type"]]
    step = v.get("byteStride", kind.itemsize * wide)
    raw = np.frombuffer(bytes(data[at:at + step * (a["count"] - 1) + kind.itemsize * wide]) + b"\0" * step, "u1")
    out = np.stack([raw[k * step:k * step + kind.itemsize * wide] for k in range(a["count"])]).copy().view(kind).reshape(a["count"], wide)
    if a.get("normalized"):
        out = out / np.iinfo(kind).max
    return out


def matrix(move, turn, scale):
    x, y, z, w = turn
    m = np.eye(4)
    m[:3, :3] = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                          [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                          [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]) * np.array(scale)
    m[:3, 3] = move
    return m


def fallen(gltf, data):
    """Where every joint is at the end of the fall."""
    pose = {i: {"translation": n.get("translation", [0, 0, 0]), "rotation": n.get("rotation", [0, 0, 0, 1]), "scale": n.get("scale", [1, 1, 1])}
            for i, n in enumerate(gltf["nodes"])}
    clip = next(a for a in gltf["animations"] if a["name"] == "Death")
    for c in clip["channels"]:
        pose[c["target"]["node"]][c["target"]["path"]] = rows(gltf, data, clip["samplers"][c["sampler"]]["output"])[-1]
    world = {}

    def walk(i, above):
        world[i] = above @ matrix(pose[i]["translation"], pose[i]["rotation"], pose[i]["scale"])
        for k in gltf["nodes"][i].get("children", []):
            walk(k, world[i])

    for root in gltf["scenes"][gltf.get("scene", 0)]["nodes"]:
        walk(root, np.eye(4))
    return world


def main():
    gltf, data = thing_body.read(SAILOR)
    world, skin = fallen(gltf, data), gltf["skins"][0]
    back = rows(gltf, data, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    joints = np.stack([world[j] @ b for j, b in zip(skin["joints"], back)])
    part = gltf["meshes"][0]["primitives"][0]
    at = {k: rows(gltf, data, v) for k, v in part["attributes"].items()}
    share = at["WEIGHTS_0"] / np.maximum(at["WEIGHTS_0"].sum(1, keepdims=True), 1e-6)
    m = np.einsum("nk,nkij->nij", share, joints[at["JOINTS_0"].astype(int)])
    p = np.einsum("nij,nj->ni", m[:, :3, :3], at["POSITION"]) + m[:, :3, 3]
    turn = lambda v: (lambda t: t / np.maximum(np.linalg.norm(t, axis=1, keepdims=True), 1e-9))(np.einsum("nij,nj->ni", m[:, :3, :3], v))
    normal, tangent = turn(at["NORMAL"]), np.concatenate([turn(at["TANGENT"][:, :3]), at["TANGENT"][:, 3:]], 1)
    p += [0, FLOAT_M - p[:, 1].min(), -FEET_M]
    print("lies", p.min(0).round(2), p.max(0).round(2))
    out, views, accessors = bytearray(), [], []

    def view(raw):
        out.extend(b"\0" * (-len(out) % 4))
        views.append({"buffer": 0, "byteOffset": len(out), "byteLength": len(raw)})
        out.extend(raw)
        return len(views) - 1

    def add(kind, array, code="<f4", component=5126, **more):
        accessors.append({"bufferView": view(array.astype(code).tobytes()), "componentType": component, "count": len(array), "type": kind, **more})
        return len(accessors) - 1

    index = rows(gltf, data, part["indices"]).reshape(-1)
    made = {"attributes": {"POSITION": add("VEC3", p, min=[float(x) for x in p.min(0).astype("f4")], max=[float(x) for x in p.max(0).astype("f4")]),
                           "NORMAL": add("VEC3", normal), "TEXCOORD_0": add("VEC2", at["TEXCOORD_0"]), "TANGENT": add("VEC4", tangent)},
            "indices": add("SCALAR", index, "<u4", 5125), "material": 0}
    images = []
    for picture in gltf["images"]:
        v = gltf["bufferViews"][picture["bufferView"]]
        image = Image.open(io.BytesIO(bytes(data[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]]))).convert("RGB")
        raw = io.BytesIO()
        image.resize((TEXELS, TEXELS), Image.LANCZOS).save(raw, "JPEG", quality=90)
        images.append({"bufferView": view(raw.getvalue()), "mimeType": "image/jpeg"})
    new = {"asset": {"version": "2.0", "generator": "tools/creatures/floater.py"}, "scene": 0, "scenes": [{"nodes": [0]}],
           "nodes": [{"name": "creature_floater", "mesh": 0}], "meshes": [{"name": "creature_floater", "primitives": [made]}],
           "materials": gltf["materials"], "samplers": gltf["samplers"], "textures": gltf["textures"], "images": images,
           "bufferViews": views, "accessors": accessors}
    thing_body.body(new, out, "creature_floater", CLIPS)
    thing_body.write(OUT, new, out)


if __name__ == "__main__":
    main()

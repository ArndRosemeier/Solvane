"""Gives a prop the body of a thing one can hit: a nest, an egg sac, a heap of bones.

    python3 tools/creatures/thing_body.py pockets/prop_spider_cocoon creature_egg_sac

Reads game/assets/props/<prop>.glb, hangs all of it on one bone and adds the clips Idle, Hit
and Death (it caves in), then writes game/assets/creatures/<name>.glb. After that it needs a
line in `sources` of data/mobs.json and one in data/looks/creatures.json.
"""
import json
import math
import struct
import sys
from pathlib import Path

GAME = Path(__file__).resolve().parents[2] / "game/assets"
# Seconds, and how wide and how high the thing is then.
CLIPS = {
    "Idle": [(0, 1, 1), (1.6, 1.012, 0.985), (3.2, 1, 1)],
    "Hit": [(0, 1, 1), (0.07, 1.07, 0.88), (0.18, 0.98, 1.04), (0.32, 1, 1)],
    "Death": [(0, 1, 1), (0.1, 1.08, 0.85), (0.45, 1.15, 0.35), (0.8, 1.2, 0.22)],
}


# One that fills a passage only trembles, and falls down where it stands (loose_wall.py).
WALL = {
    "Idle": [(0, 1, 1), (3.2, 1, 1)],
    "Hit": [(0, 1, 1), (0.05, 1.012, 0.99), (0.11, 0.995, 1.004), (0.18, 1.01, 0.992), (0.26, 0.997, 1.002), (0.34, 1, 1)],
    "Death": [(0, 1, 1), (0.08, 1.03, 0.95), (0.35, 1.05, 0.3), (0.6, 1.08, 0.13)],
}


def read(path):
    raw = path.read_bytes()
    size = struct.unpack("<I", raw[12:16])[0]
    gltf, rest = json.loads(raw[20:20 + size]), raw[20 + size:]
    return gltf, bytearray(rest[8:8 + struct.unpack("<I", rest[:4])[0]])


def write(path, gltf, data):
    data += b"\0" * (-len(data) % 4)
    gltf["buffers"] = [{"byteLength": len(data)}]
    text = json.dumps(gltf, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    whole = 12 + 8 + len(text) + 8 + len(data)
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, whole) + struct.pack("<I4s", len(text), b"JSON") + text
                     + struct.pack("<I4s", len(data), b"BIN\0") + data)


def body(gltf, data, name, clips):
    """`clips`: keys of (seconds, wide, high), and after them where it is moved to (m) and how
    far it is turned (degrees about its own z), where a clip does that."""
    nodes = [n for n in gltf["nodes"] if "mesh" in n]
    if len(nodes) != 1 or {"translation", "rotation", "scale", "matrix"} & nodes[0].keys():
        raise SystemExit("thing_body: the prop has to be one mesh that lies at its own origin")

    def add(kind, component, count, raw, **more):
        data.extend(b"\0" * (-len(data) % 4))
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        gltf["accessors"].append({"bufferView": len(gltf["bufferViews"]) - 1, "componentType": component,
                                  "count": count, "type": kind, **more})
        return len(gltf["accessors"]) - 1

    for part in gltf["meshes"][nodes[0]["mesh"]]["primitives"]:
        n = gltf["accessors"][part["attributes"]["POSITION"]]["count"]
        part["attributes"]["JOINTS_0"] = add("VEC4", 5121, n, bytes(4 * n))
        part["attributes"]["WEIGHTS_0"] = add("VEC4", 5126, n, struct.pack("<4f", 1, 0, 0, 0) * n)
    identity = struct.pack("<16f", *[float(i % 5 == 0) for i in range(16)])
    gltf["skins"] = [{"name": name, "joints": [1], "inverseBindMatrices": add("MAT4", 5126, 1, identity)}]
    gltf["nodes"] = [{"name": name, "mesh": nodes[0]["mesh"], "skin": 0}, {"name": "body"},
                     {"name": f"{name}_armature", "children": [0, 1]}]
    gltf["scenes"], gltf["scene"] = [{"nodes": [2]}], 0
    gltf["animations"] = []
    for clip, keys in clips.items():
        at = add("SCALAR", 5126, len(keys), struct.pack(f"<{len(keys)}f", *[k[0] for k in keys]),
                 min=[0.0], max=[float(keys[-1][0])])
        tracks = [("scale", "VEC3", [(k[1], k[2], k[1]) for k in keys])]
        if len(keys[0]) > 3:
            half = [math.radians(k[4]) / 2 for k in keys]
            tracks.append(("translation", "VEC3", [k[3] for k in keys]))
            tracks.append(("rotation", "VEC4", [(0, 0, math.sin(a), math.cos(a)) for a in half]))
        made = {"name": clip, "samplers": [], "channels": []}
        for i, (path, kind, values) in enumerate(tracks):
            out = add(kind, 5126, len(keys), b"".join(struct.pack(f"<{len(v)}f", *v) for v in values))
            made["samplers"].append({"input": at, "output": out, "interpolation": "LINEAR"})
            made["channels"].append({"sampler": i, "target": {"node": 1, "path": path}})
        gltf["animations"].append(made)


def sheet(prop, material, p, n, uv, pictures, rough, made_by):
    """Writes game/assets/props/<prop>.glb: one skin over a grid of points `p` (rows, columns, 3)
    with normals `n`, its places in the pictures `uv` and the pictures (colour and relief)."""
    import io

    import numpy as np

    rows, columns = p.shape[:2]
    # Towards +v on the surface, for the relief.
    t = np.gradient(p, axis=1)
    t -= n * (t * n).sum(-1, keepdims=True)
    t /= np.maximum(np.linalg.norm(t, axis=-1, keepdims=True), 1e-9)
    b = np.gradient(p, axis=0)
    hand = np.sign((np.cross(n, t) * b).sum(-1, keepdims=True))
    hand[hand == 0] = 1
    i, k = np.meshgrid(np.arange(rows - 1), np.arange(columns - 1), indexing="ij")
    q = lambda di, dk: ((i + di) * columns + k + dk).ravel()
    faces = np.concatenate([np.stack([q(0, 0), q(1, 0), q(1, 1)], -1), np.stack([q(0, 0), q(1, 1), q(0, 1)], -1)])
    flat, nn = p.reshape(-1, 3), n.reshape(-1, 3)
    face = np.cross(flat[faces[:, 1]] - flat[faces[:, 0]], flat[faces[:, 2]] - flat[faces[:, 0]])
    if (face * nn[faces[:, 0]]).sum() < 0:
        faces = faces[:, ::-1]
    data, views, accessors = bytearray(), [], []

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(views) - 1

    def add(kind, array, code="<f4", component=5126, **more):
        accessors.append({"bufferView": view(array.astype(code).tobytes()), "componentType": component, "count": len(array.reshape(-1, {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[kind])), "type": kind, **more})
        return len(accessors) - 1

    part = {"attributes": {
        "POSITION": add("VEC3", flat, min=[float(x) for x in flat.min(0).astype("f4")], max=[float(x) for x in flat.max(0).astype("f4")]),
        "NORMAL": add("VEC3", nn), "TEXCOORD_0": add("VEC2", uv.reshape(-1, 2)),
        "TANGENT": add("VEC4", np.concatenate([t, hand], -1).reshape(-1, 4))},
        "indices": add("SCALAR", faces.reshape(-1), "<u2", 5123), "material": 0}
    images = []
    for picture in pictures:
        raw = io.BytesIO()
        picture.save(raw, "JPEG", quality=90)
        images.append({"bufferView": view(raw.getvalue()), "mimeType": "image/jpeg"})
    name = prop.split("/")[-1]
    gltf = {"asset": {"version": "2.0", "generator": f"tools/creatures/{Path(made_by).name}"},
            "scene": 0, "scenes": [{"nodes": [0]}],
            "nodes": [{"name": name, "mesh": 0}], "meshes": [{"name": name, "primitives": [part]}],
            "materials": [{"name": material, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": rough},
                           "normalTexture": {"index": 1}}],
            "samplers": [{}], "images": images, "bufferViews": views, "accessors": accessors,
            "textures": [{"sampler": 0, "source": j} for j in range(2)]}
    path = GAME / f"props/{prop}.glb"
    path.parent.mkdir(exist_ok=True)
    write(path, gltf, data)
    return path


def main(prop, name):
    gltf, data = read(GAME / f"props/{prop}.glb")
    body(gltf, data, name, CLIPS)
    write(GAME / f"creatures/{name}.glb", gltf, data)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])

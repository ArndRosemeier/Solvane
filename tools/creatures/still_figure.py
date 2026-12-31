#!/usr/bin/env python3
"""A creature of the game that will never move again: one of its clips, held, as a plain prop.

    python3 tools/creatures/still_figure.py creature_stone_sitter Perch props/pockets/prop_sitting_stone

The prop has the creature's own mesh and pictures, so a living one that stands still beside it (`awakening`,
docs/dungeons/statues.md) differs by nothing but what the land does to it: snow lies on a prop and not on a body.
`--at 0.5` takes a later moment of the clip (a share of it). Needs numpy.
"""
import argparse
import json
import struct
from pathlib import Path

import numpy as np

ASSETS = Path(__file__).resolve().parents[2] / "game/assets"
KINDS = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
WIDE = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def load(path):
    raw = path.read_bytes()
    size = struct.unpack("<I", raw[12:16])[0]
    return json.loads(raw[20:20 + size]), raw[28 + size:]


def values(doc, data, index):
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    if "byteStride" in view or "sparse" in a:
        raise SystemExit(f"accessor {index} is interleaved or sparse: not read here")
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    wide = WIDE[a["type"]]
    return np.frombuffer(data, KINDS[a["componentType"]], a["count"] * wide, start).reshape(-1, wide)


def matrix(move, turn, size):
    x, y, z, w = turn
    m = np.eye(4)
    m[:3, :3] = np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ]) * np.asarray(size)
    m[:3, 3] = move
    return m


def posed(doc, data, clip, at):
    """Every node's place in the world at that moment of the clip."""
    clips = {a["name"]: a for a in doc["animations"]}
    if clip not in clips:
        raise SystemExit(f"no clip {clip}; there are {', '.join(clips)}")
    nodes = [[n.get("translation", [0, 0, 0]), n.get("rotation", [0, 0, 0, 1]), n.get("scale", [1, 1, 1])]
             for n in doc["nodes"]]
    slot = {"translation": 0, "rotation": 1, "scale": 2}
    for channel in clips[clip]["channels"]:
        s = clips[clip]["samplers"][channel["sampler"]]
        if s.get("interpolation", "LINEAR") == "CUBICSPLINE":
            raise SystemExit("cubic keys are not read here")
        times = values(doc, data, s["input"])[:, 0]
        keys = values(doc, data, s["output"])
        k = int(np.argmin(np.abs(times - at * times[-1])))
        nodes[channel["target"]["node"]][slot[channel["target"]["path"]]] = keys[k]
    world = [None] * len(nodes)

    def lay(i, above):
        world[i] = above @ matrix(*nodes[i])
        for child in doc["nodes"][i].get("children", []):
            lay(child, world[i])

    for root in doc["scenes"][doc.get("scene", 0)]["nodes"]:
        lay(root, np.eye(4))
    return world


def freeze(source, clip, at, out):
    doc, data = load(source)
    world = posed(doc, data, clip, at)
    skin = doc["skins"][0]
    back = values(doc, data, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    bones = np.array([world[j] for j in skin["joints"]]) @ back
    blobs, views, accessors = [], [], []

    def keep(raw, **view):
        start = sum(len(b) for b in blobs)
        views.append({"buffer": 0, "byteOffset": start, "byteLength": len(raw), **view})
        blobs.append(raw + b"\0" * (-len(raw) % 4))
        return len(views) - 1

    def lists(array, kind, component, **more):
        accessors.append({"bufferView": keep(array.tobytes()), "componentType": component, "count": len(array),
                          "type": kind, **more})
        return len(accessors) - 1

    parts = []
    for mesh in doc["meshes"]:
        for p in mesh["primitives"]:
            a = p["attributes"]
            joints, weights = values(doc, data, a["JOINTS_0"]), values(doc, data, a["WEIGHTS_0"]).astype(float)
            weights = weights / weights.sum(1, keepdims=True)
            m = np.einsum("nk,nkij->nij", weights, bones[joints])
            at_rest = values(doc, data, a["POSITION"])
            points = (np.einsum("nij,nj->ni", m[:, :3, :3], at_rest) + m[:, :3, 3]).astype("<f4")
            turned = {"POSITION": lists(points, "VEC3", 5126, min=points.min(0).tolist(), max=points.max(0).tolist())}
            for name in ("NORMAL", "TANGENT"):
                if name in a:
                    v = values(doc, data, a[name])
                    d = np.einsum("nij,nj->ni", m[:, :3, :3], v[:, :3])
                    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
                    v = np.hstack([d, v[:, 3:]]).astype("<f4")
                    turned[name] = lists(v, f"VEC{v.shape[1]}", 5126)
            turned["TEXCOORD_0"] = lists(values(doc, data, a["TEXCOORD_0"]).astype("<f4"), "VEC2", 5126)
            faces = values(doc, data, p["indices"]).astype("<u4")
            parts.append({"attributes": turned, "indices": lists(faces.reshape(-1, 1), "SCALAR", 5125),
                          "material": p["material"]})
            print(f"{len(faces) // 3} triangles, from {points.min(0).round(2)} to {points.max(0).round(2)}")
    images = []
    for image in doc["images"]:
        view = doc["bufferViews"][image["bufferView"]]
        start = view.get("byteOffset", 0)
        images.append({"mimeType": image["mimeType"], "bufferView": keep(data[start:start + view["byteLength"]])})
    body = b"".join(blobs)
    new = {"asset": {"version": "2.0", "generator": "tools/creatures/still_figure.py"}, "scene": 0,
           "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": out.stem}], "meshes": [{"primitives": parts}],
           "materials": doc["materials"], "textures": doc["textures"], "samplers": doc.get("samplers", []),
           "images": images, "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(body)}]}
    head = json.dumps(new).encode()
    head += b" " * (-len(head) % 4)
    out.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(body))
                    + struct.pack("<I4s", len(head), b"JSON") + head + struct.pack("<I4s", len(body), b"BIN\0") + body)
    print(out)


if __name__ == "__main__":
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("creature")
    ask.add_argument("clip")
    ask.add_argument("out", help="under game/assets, without .glb")
    ask.add_argument("--at", type=float, default=0.0)
    a = ask.parse_args()
    freeze(ASSETS / f"creatures/{a.creature}.glb", a.clip, a.at, ASSETS / f"{a.out}.glb")

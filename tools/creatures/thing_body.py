"""Gives a prop the body of a thing one can hit: a nest, an egg sac, a heap of bones.

    python3 tools/creatures/thing_body.py pockets/prop_spider_cocoon creature_egg_sac

Reads game/assets/props/<prop>.glb, hangs all of it on one bone and adds the clips Idle, Hit
and Death (it caves in), then writes game/assets/creatures/<name>.glb. After that it needs a
line in `sources` of data/mobs.json and one in data/looks/creatures.json.
"""
import json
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
        size = add("VEC3", 5126, len(keys), b"".join(struct.pack("<3f", wide, high, wide) for _, wide, high in keys))
        gltf["animations"].append({"name": clip, "samplers": [{"input": at, "output": size, "interpolation": "LINEAR"}],
                                   "channels": [{"sampler": 0, "target": {"node": 1, "path": "scale"}}]})


def main(prop, name):
    gltf, data = read(GAME / f"props/{prop}.glb")
    body(gltf, data, name, CLIPS)
    write(GAME / f"creatures/{name}.glb", gltf, data)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])

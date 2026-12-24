#!/usr/bin/env python3
"""Measures the foot of every model that stands in a dungeon and writes
data/looks/dungeons/feet.json: how far it reaches to the sides (half, x and z)
where it touches the ground, and how tall it is, in the model's own metres.
The game lets a thing into a sloping floor by it. Run it after adding a prop
or remaking one:  python3 tools/prop_feet.py   (needs numpy)"""
import json
import re
import struct
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
PROPS = ROOT / "game/assets/props"
LOOKS = ROOT / "data/looks/dungeons"
BAND_M = 0.04  # what lies this near the lowest point is the foot,
BAND = 0.01  # or this share of its height: a statue may stand scaled down


def files(o):
    """Every model a dungeon's looks name."""
    if isinstance(o, dict):
        if str(o.get("file")).endswith(".glb"):
            yield o["file"]
        for v in o.values():
            yield from files(v)
    elif isinstance(o, list):
        for v in o:
            yield from files(v)


def pocket_files():
    """The open land's props, which a dungeon may name without a file."""
    for source in ("habitat_pockets.rs", "pockets.rs"):
        text = (ROOT / "game/src" / source).read_text()
        table = re.search(r"const \w+_PROP_FILES:.*?\n\];", text, re.S)
        yield from re.findall(r'"([^"]+\.glb)"', table[0])


def points(path):
    b = path.read_bytes()
    n = struct.unpack("<I", b[12:16])[0]
    j, rest = json.loads(b[20 : 20 + n]), b[28 + n :]
    out = []

    def local(node):
        if "matrix" in node:
            return np.array(node["matrix"]).reshape(4, 4).T
        x, y, z, w = node.get("rotation", [0, 0, 0, 1])
        turn = np.array([
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
        ])
        m = np.eye(4)
        m[:3, :3] = turn * np.array(node.get("scale", [1, 1, 1]))
        m[:3, 3] = node.get("translation", [0, 0, 0])
        return m

    def walk(i, above):
        node = j["nodes"][i]
        m = above @ local(node)
        for part in j["meshes"][node["mesh"]]["primitives"] if "mesh" in node else ():
            a = j["accessors"][part["attributes"]["POSITION"]]
            if a["componentType"] != 5126:
                raise SystemExit(f"{path}: points are not plain floats")
            v = j["bufferViews"][a["bufferView"]]
            at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
            step = v.get("byteStride", 12) // 4
            raw = np.frombuffer(rest, "<f4", (a["count"] - 1) * step + 3, at)
            p = np.stack([raw[k::step][: a["count"]] for k in range(3)], 1)
            out.append(p @ m[:3, :3].T + m[:3, 3])
        for c in node.get("children", []):
            walk(c, m)

    for i in j["scenes"][j.get("scene", 0)]["nodes"]:
        walk(i, np.eye(4))
    return np.concatenate(out)


def main():
    named = sorted({f for path in LOOKS.glob("*.json") if path.name != "feet.json" for f in files(json.loads(path.read_text()))} | set(pocket_files()))
    feet = {}
    for name in named:
        p = points(PROPS / name)
        low = p[p[:, 1] < p[:, 1].min() + max(BAND_M, BAND * np.ptp(p[:, 1]))]
        half = np.abs(low[:, [0, 2]]).max(0)
        feet[name] = [round(float(v), 2) for v in (*half, p[:, 1].max())]
    rows = ",\n".join(f"  {json.dumps(k)}: {json.dumps(v)}" for k, v in feet.items())
    (LOOKS / "feet.json").write_text("{\n" + rows + "\n}\n")
    print(f"{len(feet)} models")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""The rat king of the Underways: the black-tailed wharf rat with a crown of bent spoons.

`python3 tools/creatures/crowned_rat.py` reads creature_wharf_rat_blacktail.glb and writes
creature_rat_king.glb beside it. The crown is a second primitive that hangs on the `head` bone alone,
so every clip carries it. Needs numpy."""
import json
import math
import struct
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parents[2] / "game/assets/creatures"
SPOONS = 9


def read(path):
    raw = path.read_bytes()
    n = struct.unpack("<I", raw[12:16])[0]
    return json.loads(raw[20:20 + n]), bytearray(raw[28 + n:])


def rows(doc, blob, i):
    a = doc["accessors"][i]
    v = doc["bufferViews"][a["bufferView"]]
    kind = {5126: np.float32, 5123: np.uint16, 5121: np.uint8, 5125: np.uint32}[a["componentType"]]
    wide = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(bytes(blob), kind, a["count"] * wide, at).reshape(-1, wide)


class Crown:
    """Lofted tubes: a band and spoons that stand on it."""

    def __init__(self):
        self.points, self.normals, self.faces = [], [], []

    def tube(self, line, wides, thicks, across, sides=8, closed=False):
        """An oval section swept along `line`; `across[i]` is the direction of its width."""
        line = [np.array(p, float) for p in line]
        first, n = len(self.points), len(line)
        for i, p in enumerate(line):
            before = line[i - 1] if i or closed else p
            after = line[(i + 1) % n] if i + 1 < n or closed else p
            along = (after - before) / np.linalg.norm(after - before)
            side = across[i] - along * np.dot(across[i], along)
            side /= np.linalg.norm(side)
            up = np.cross(along, side)
            for k in range(sides):
                a = 2 * math.pi * k / sides
                self.points.append(p + side * math.cos(a) * wides[i] + up * math.sin(a) * thicks[i])
                normal = side * math.cos(a) / wides[i] + up * math.sin(a) / thicks[i]
                self.normals.append(normal / np.linalg.norm(normal))
        for i in range(n if closed else n - 1):
            for k in range(sides):
                a, b = first + i * sides + k, first + i * sides + (k + 1) % sides
                c, d = first + (i + 1) % n * sides + k, first + (i + 1) % n * sides + (k + 1) % sides
                self.faces += [(a, b, d), (a, d, c)]


def crown(mid, up, front, r):
    """A band round the skull and spoons on it, bowls up and bent outward, no two alike."""
    c, side = Crown(), np.cross(up, front)
    ring = [mid + (side * math.cos(a) + front * math.sin(a)) * r for a in np.linspace(0, 2 * math.pi, 28, endpoint=False)]
    c.tube(ring, [r * 0.16] * 28, [r * 0.06] * 28, [up] * 28, closed=True)
    for i in range(SPOONS):
        a = 2 * math.pi * (i + 0.25 * math.sin(i * 2.3)) / SPOONS
        out = side * math.cos(a) + front * math.sin(a)
        along = np.cross(up, out)
        tall = r * (1.55 + 0.35 * math.sin(i * 4.1) + 0.45 * max(0.0, math.sin(a)))
        lean = 0.32 + 0.16 * math.sin(i * 1.7)
        foot = mid + out * r * 1.05 - up * r * 0.12
        line, wides, thicks = [], [], []
        for t, w, h in [(0, .05, .035), (.35, .055, .035), (.6, .06, .04), (.68, .13, .045), (.78, .2, .05), (.88, .19, .05), (.96, .11, .04), (1, .02, .02)]:
            line.append(foot + up * tall * t + out * r * lean * t * t + along * r * 0.12 * math.sin(i * 3.3) * t)
            wides.append(w * r * 1.25)
            thicks.append(h * r)
        c.tube(line, wides, thicks, [along] * len(line))
    return c


def main():
    doc, blob = read(HERE / "creature_wharf_rat_blacktail.glb")
    skin = doc["skins"][0]
    names = [doc["nodes"][j]["name"] for j in skin["joints"]]
    head = names.index("head")
    prim = doc["meshes"][0]["primitives"][0]
    at = prim["attributes"]
    pos, joints, weights = (rows(doc, blob, at[k]).astype(float) for k in ("POSITION", "JOINTS_0", "WEIGHTS_0"))
    share = (weights * (joints == head)).sum(1) / weights.sum(1)
    skull = pos[share > 0.9]
    front = np.array([0.0, 0.0, 1.0 if skull[:, 2].mean() > 0 else -1.0])
    # Behind the eyes and between the ears, at the top of the head on the middle line.
    deep = skull @ front
    behind = deep.min() - 0.035
    near = pos[(abs(pos[:, 0]) < 0.06) & (abs(pos @ front - behind) < 0.05)]
    top = np.quantile(near[:, 1], 0.85)
    up = np.array([0.0, 0.94, 0.0]) - front * 0.2
    up /= np.linalg.norm(up)
    ahead = front - up * np.dot(front, up)
    ahead /= np.linalg.norm(ahead)
    mid = np.array([0.0, top - 0.01, 0.0]) + front * behind
    c = crown(mid, up, ahead, 0.104)
    print(f"head {deep.min():.2f}..{deep.max():.2f}, crown at {mid.round(3)}, {len(c.faces)} triangles")

    def add(data, kind, wide, target, bounds=False):
        while len(blob) % 4:
            blob.append(0)
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": data.nbytes, "target": target})
        blob.extend(data.tobytes())
        a = {"bufferView": len(doc["bufferViews"]) - 1, "componentType": kind, "count": len(data), "type": wide}
        if bounds:
            a |= {"min": data.min(0).tolist(), "max": data.max(0).tolist()}
        doc["accessors"].append(a)
        return len(doc["accessors"]) - 1

    n = len(c.points)
    on_head = np.zeros((n, 4), np.uint8)
    on_head[:, 0] = head
    whole = np.zeros((n, 4), np.float32)
    whole[:, 0] = 1
    doc["materials"].append({"name": "spoons", "doubleSided": True, "pbrMetallicRoughness": {
        "baseColorFactor": [0.78, 0.66, 0.42, 1], "metallicFactor": 0.85, "roughnessFactor": 0.34}})
    doc["meshes"][0]["primitives"].append({"attributes": {
        "POSITION": add(np.array(c.points, np.float32), 5126, "VEC3", 34962, True),
        "NORMAL": add(np.array(c.normals, np.float32), 5126, "VEC3", 34962),
        "TEXCOORD_0": add(np.zeros((n, 2), np.float32), 5126, "VEC2", 34962),
        "JOINTS_0": add(on_head, 5121, "VEC4", 34962),
        "WEIGHTS_0": add(whole, 5126, "VEC4", 34962)},
        "indices": add(np.array(c.faces, np.uint16).reshape(-1, 1), 5123, "SCALAR", 34963),
        "material": len(doc["materials"]) - 1})
    while len(blob) % 4:
        blob.append(0)
    doc["buffers"][0]["byteLength"] = len(blob)
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    body = struct.pack("<II", len(text), 0x4E4F534A) + text + struct.pack("<II", len(blob), 0x004E4942) + bytes(blob)
    (HERE / "creature_rat_king.glb").write_bytes(struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body)


if __name__ == "__main__":
    main()

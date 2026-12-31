"""Makes Broken-Tusk, the old mammoth cow of the South Rim Fjord, out of the library's mammoth: her right
tusk ends in a splintered stump.

    python3 tools/creatures/broken_tusk.py

Reads assets/wildmesh3d/mammoth.glb and writes assets/wildmesh3d/mammoth-broken-tusk.glb. Every point of
the tusk past the break is laid back onto the break, so the tusk stays closed.
"""
import json
import struct
from pathlib import Path

import numpy as np

from heatherback import get

ROOT = Path(__file__).resolve().parents[2]
WHOLE = ROOT / "assets/wildmesh3d/mammoth.glb"
OUT = ROOT / "assets/wildmesh3d/mammoth-broken-tusk.glb"
KEPT = 0.42  # share of the tusk's length that is left
SPLINTER = 0.05  # how ragged the break is, as a share of the length


def pieces(points, triangles):
    """The loose pieces of a mesh, as lists of its points; points in the same place are one."""
    up = list(range(len(points)))

    def top(i):
        while up[i] != i:
            up[i] = up[up[i]]
            i = up[i]
        return i

    seen = {}
    for i, p in enumerate(points):
        up[top(i)] = top(seen.setdefault(tuple(p.round(5)), i))
    for a, b, c in triangles:
        up[top(a)] = top(b)
        up[top(b)] = top(c)
    found = {}
    for i in range(len(points)):
        found.setdefault(top(i), []).append(i)
    return [np.array(v) for v in found.values()]


def main():
    raw = WHOLE.read_bytes()
    size = struct.unpack("<I", raw[12:16])[0]
    gltf, data = json.loads(raw[20:20 + size]), bytearray(raw[28 + size:])
    head = next(p for m in gltf["meshes"] for p in m["primitives"] if gltf["materials"][p["material"]]["name"] == "Mammoth_Head")
    place = gltf["accessors"][head["attributes"]["POSITION"]]
    view = gltf["bufferViews"][place["bufferView"]]
    start, stride = view.get("byteOffset", 0) + place.get("byteOffset", 0), view.get("byteStride", 12)
    points = get(gltf, data, head["attributes"]["POSITION"])
    triangles = get(gltf, data, head["indices"]).reshape(-1, 3).astype(int)
    # Her right tusk: the loose piece on the right that reaches farthest forward (-Y in the file's own space).
    right = [v for v in pieces(points, triangles) if points[v][:, 0].max() < 0 and len(v) > 200]
    tusk = min(right, key=lambda v: points[v][:, 1].min())
    own = points[tusk].astype(float)
    # Along the tusk: how far from its root, in shares of the way to its farthest point.
    root = own[np.argsort(own[:, 1])[-8:]].mean(0)
    far = np.linalg.norm(own - root, axis=1)
    share = far / far.max()
    ring = own[np.abs(share - KEPT) < 0.06]
    centre = ring.mean(0)
    along = np.linalg.svd(own[np.abs(share - KEPT) < 0.2] - centre)[2][0]
    along *= np.sign(np.dot(along, own[share.argmax()] - root))
    rng = np.random.default_rng(3)
    for k in np.flatnonzero(share > KEPT):
        away = own[k] - ring[np.linalg.norm(ring - own[k], axis=1).argmin()]
        near = ring[np.linalg.norm(ring - own[k], axis=1).argmin()]
        hollow = rng.uniform(0.2, 0.9)  # towards the middle, so the end is no flat disc
        p = near + (centre - near) * hollow + along * far.max() * SPLINTER * rng.uniform(-0.6, 1.4)
        own[k] = p if np.linalg.norm(away) > 1e-6 else own[k]
    for i, p in zip(tusk, own):
        data[start + i * stride:start + i * stride + 12] = np.asarray(p, np.float32).tobytes()
    text = json.dumps(gltf, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    body = bytes(data)
    OUT.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(body)) + struct.pack("<I4s", len(text), b"JSON") + text
                    + struct.pack("<I4s", len(body), b"BIN\0") + body)
    print(f"{OUT.relative_to(ROOT)}: {len(tusk)} points of the tusk")


if __name__ == "__main__":
    main()

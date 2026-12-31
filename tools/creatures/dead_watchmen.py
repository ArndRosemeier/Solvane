"""Makes the dead watchmen of the Inverted Towers out of the living one (needs numpy).

    python3 tools/creatures/dead_watchmen.py

Reads game/assets/creatures/creature_stone_watchman.glb, holds it still in its `Perch` (one hand up:
halt) and writes three props: a whole one with a dark lantern (towers/watchman_statue.glb), its legs
and coat snapped off at the belt (watchman_stump.glb) and what fell off them (watchman_bust.glb).
"""
import copy
import math
import struct

import numpy as np

import thing_body

SOURCE = thing_body.GAME / "creatures/creature_stone_watchman.glb"
OUT = thing_body.GAME / "props/towers"
CLIP = "Perch"
# The belt, and how far the break leans across it.
BREAK_M, LEAN = 1.22, 0.16
# Where the lantern hangs: its middle and half its size, and how dark a dead one is.
LANTERN, LANTERN_HALF, COLD = (0.0, 1.59, 0.28), (0.13, 0.17, 0.14), 0.16
KINDS = {5121: ("B", 1), 5123: ("<H", 2), 5125: ("<I", 4), 5126: ("<f", 4)}
WIDE = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def numbers(gltf, data, index):
    a = gltf["accessors"][index]
    view = gltf["bufferViews"][a["bufferView"]]
    kind, size = KINDS[a["componentType"]]
    n = WIDE[a["type"]]
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    step = view.get("byteStride", size * n)
    rows = [np.frombuffer(data, kind, n, start + step * i) for i in range(a["count"])]
    out = np.array(rows, float)
    if a.get("normalized"):
        out /= {5121: 255, 5123: 65535}[a["componentType"]]
    return out


def matrix(node):
    if "matrix" in node:
        return np.array(node["matrix"], float).reshape(4, 4).T
    x, y, z, w = node.get("rotation", [0, 0, 0, 1])
    m = np.eye(4)
    m[:3, :3] = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                 [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                 [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
    m[:3, :3] *= np.array(node.get("scale", [1, 1, 1]), float)
    m[:3, 3] = node.get("translation", [0, 0, 0])
    return m


def still(gltf, data):
    """The skinned mesh as it stands at the first moment of the clip."""
    nodes = copy.deepcopy(gltf["nodes"])
    clip = next(a for a in gltf["animations"] if a["name"] == CLIP)
    for c in clip["channels"]:
        nodes[c["target"]["node"]][c["target"]["path"]] = list(numbers(gltf, data, clip["samplers"][c["sampler"]]["output"])[0])
    world, parent = {}, {k: i for i, n in enumerate(nodes) for k in n.get("children", [])}

    def at(i):
        if i not in world:
            world[i] = (at(parent[i]) if i in parent else np.eye(4)) @ matrix(nodes[i])
        return world[i]

    body = next(n for n in nodes if "skin" in n)
    skin = gltf["skins"][body["skin"]]
    binds = numbers(gltf, data, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    pose = np.array([at(j) @ b for j, b in zip(skin["joints"], binds)])
    part = gltf["meshes"][body["mesh"]]["primitives"][0]
    got = {k: numbers(gltf, data, v) for k, v in part["attributes"].items()}
    joint = np.einsum("nk,nkij->nij", got["WEIGHTS_0"], pose[got["JOINTS_0"].astype(int)])
    p = np.einsum("nij,nj->ni", joint, np.c_[got["POSITION"], np.ones(len(got["POSITION"]))])[:, :3]
    n = np.einsum("nij,nj->ni", joint[:, :3, :3], got["NORMAL"])
    n /= np.linalg.norm(n, axis=1, keepdims=True)
    return p, n, got["TEXCOORD_0"], numbers(gltf, data, part["indices"]).astype(int).reshape(-1, 3), part["material"]


def over_break(p):
    """How far over the break; the hands and forearms beside the coat went with the arms."""
    over = p[:, 1] - (BREAK_M + LEAN * p[:, 0] + 0.05 * np.sin(p[:, 0] * 19) + 0.04 * np.sin(p[:, 2] * 23))
    beside = (p[:, 1] > 0.75) & (np.abs(p[:, 0]) > 0.31 + (BREAK_M - np.minimum(p[:, 1], BREAK_M)) * 0.3)
    return np.where(beside, np.maximum(over, 0.01), over)


def snapped(p, n, uv, tris, upper):
    """The part over or under the break, closed with the rough face where the stone parted."""
    side = over_break(p) * (1 if upper else -1)
    keep = tris[(side[tris] > 0).all(axis=1)]
    # The points on the edge of what is left are drawn onto the break itself.
    cut = tris[((side[tris] > 0).any(axis=1)) & ~((side[tris] > 0).all(axis=1))]
    p = p.copy()
    for i in np.unique(cut[side[cut] <= 0]):
        p[i, 1] -= over_break(p[i:i + 1])[0]
    keep = np.r_[keep, cut]
    # The coat's own outline there, without the arms.
    rim = p[np.unique(cut[side[cut] <= 0])]
    rim = rim[np.abs(rim[:, 0]) < 0.31]
    c = rim.mean(axis=0)
    turn = np.arctan2(rim[:, 2] - c[2], rim[:, 0] - c[0])
    ring = []
    for k in range(28):
        a = -math.pi + math.tau * (k + 0.5) / 28
        near = np.abs((turn - a + math.pi) % math.tau - math.pi) < 0.2
        far = np.hypot(rim[near, 0] - c[0], rim[near, 2] - c[2]).max() if near.any() else 0.24
        ring.append((a, far * 0.99))
    points, stone = [], uv[np.argmin(np.abs(p[:, 1] - 1.0) + np.abs(p[:, 0]) * 0.3 + (p[:, 2] > 0) * 9)]
    for share in (1.0, 0.72, 0.4, 0.0):
        for k, (a, far) in enumerate(ring):
            x, z = c[0] + math.cos(a) * far * share, c[2] + math.sin(a) * far * share
            y = BREAK_M + LEAN * x + 0.05 * math.sin(x * 19) + 0.04 * math.sin(z * 23)
            rough = 0 if share == 1 else 0.05 * math.sin(k * 7.3 + share * 31)
            points.append((x, y + rough, z))
    faces = []
    for r in range(3):
        for k in range(28):
            a, b = r * 28 + k, r * 28 + (k + 1) % 28
            faces += [(a, a + 28, b), (b, a + 28, b + 28)]
    # Flat faces: broken stone has no smooth skin.
    pts, ns, uvs, out = list(p), list(n), list(uv), list(map(tuple, keep))
    for f in faces:
        q = np.array([points[i] for i in f])
        if np.linalg.norm(np.cross(q[1] - q[0], q[2] - q[0])) < 1e-6:
            continue
        nn = np.cross(q[1] - q[0], q[2] - q[0])
        if (nn[1] > 0) == upper:
            q, nn = q[::-1], -nn
        nn /= np.linalg.norm(nn)
        at = len(pts)
        for v in q:
            pts.append(v)
            ns.append(nn)
            uvs.append(stone + (np.array([v[0], v[2]]) * 0.03))
        out.append((at, at + 1, at + 2))
    used = np.unique(np.array(out))
    back = {o: i for i, o in enumerate(used)}
    return np.array(pts)[used], np.array(ns)[used], np.array(uvs)[used], np.array([[back[i] for i in f] for f in out])


def write(name, gltf, data, p, n, uv, tris, material):
    out = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": name}],
           "materials": [gltf["materials"][material]], "bufferViews": [], "accessors": []}
    for k in ("textures", "samplers"):
        if k in gltf:
            out[k] = gltf[k]
    raw = bytearray()

    def add(blob):
        raw.extend(b"\0" * (-len(raw) % 4))
        out["bufferViews"].append({"buffer": 0, "byteOffset": len(raw), "byteLength": len(blob)})
        raw.extend(blob)
        return len(out["bufferViews"]) - 1

    def accessor(a, component, kind, **more):
        out["accessors"].append({"bufferView": add(a.tobytes()), "componentType": component, "count": len(a), "type": kind, **more})
        return len(out["accessors"]) - 1

    # A dead one's lantern is dark.
    off = np.abs(p - np.array(LANTERN)) / np.array(LANTERN_HALF)
    lamp = (off < 1).all(axis=1) & (p[:, 2] > 0.2) if name != "watchman_bust" else np.zeros(len(p), bool)
    if name == "watchman_bust":
        lamp = bust_lamp(p)
    colour = np.where(lamp[:, None], COLD, 0.92) * np.ones((len(p), 4))
    colour[:, 3] = 1
    p = p.astype("<f4")
    part = {"attributes": {"POSITION": accessor(p, 5126, "VEC3", min=p.min(axis=0).tolist(), max=p.max(axis=0).tolist()),
                           "NORMAL": accessor(n.astype("<f4"), 5126, "VEC3"), "TEXCOORD_0": accessor(uv.astype("<f4"), 5126, "VEC2"),
                           "COLOR_0": accessor(colour.astype("<f4"), 5126, "VEC4")},
            "indices": accessor(tris.astype("<u4").reshape(-1), 5125, "SCALAR"), "material": 0}
    out["meshes"] = [{"name": name, "primitives": [part]}]
    out["images"] = []
    for im in gltf["images"]:
        view = gltf["bufferViews"][im["bufferView"]]
        at = view.get("byteOffset", 0)
        out["images"].append({"mimeType": im["mimeType"], "bufferView": add(bytes(data[at:at + view["byteLength"]]))})
    OUT.mkdir(parents=True, exist_ok=True)
    thing_body.write(OUT / f"{name}.glb", out, raw)
    print(name, len(p), "points", len(tris), "triangles", p.min(axis=0).round(2), p.max(axis=0).round(2))


LAID = []


def bust_lamp(p):
    turn, lift = LAID[0]
    back = (p - lift) @ turn
    off = np.abs(back - np.array(LANTERN)) / np.array(LANTERN_HALF)
    return (off < 1).all(axis=1) & (back[:, 2] > 0.2)


def main():
    gltf, data = thing_body.read(SOURCE)
    p, n, uv, tris, material = still(gltf, data)
    p[:, 1] -= p[:, 1].min()
    write("watchman_statue", gltf, data, p, n, uv, tris, material)
    write("watchman_stump", gltf, data, *snapped(p, n, uv, tris, False), material)
    q, m, u, t = snapped(p, n, uv, tris, True)
    # It lies on its back and side, the hand still up.
    a, b = math.radians(-82), math.radians(24)
    tip = np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])
    roll = np.array([[math.cos(b), -math.sin(b), 0], [math.sin(b), math.cos(b), 0], [0, 0, 1]])
    turn = roll @ tip
    q, m = q @ turn.T, m @ turn.T
    lift = np.array([-(q[:, 0].min() + q[:, 0].max()) / 2, -q[:, 1].min() - 0.07, -(q[:, 2].min() + q[:, 2].max()) / 2])
    LAID.append((turn, lift))
    write("watchman_bust", gltf, data, q + lift, m, u, t, material)


if __name__ == "__main__":
    main()

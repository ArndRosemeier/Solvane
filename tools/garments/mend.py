#!/usr/bin/env python3
"""Shuts the cracks in a tailored garment.

Laying a drawing or a generated model on the body can leave the mesh torn along
a deep fold: a split up a back, a crack under a chest. One sees what is worn
under it there, and the dressing takes every crack for an opening, beside which
it leaves the clothes below drawn, so they come through all around it.

    python3 tools/garments/mend.py jerkin gambeson      # mends them in place
    python3 tools/garments/mend.py --look               # what is torn, changes nothing

A crack is a rim that runs back along itself: narrow for its length. Neck,
sleeves, waist and hem are wide, and stay. `tailor.py` does the same to a
garment whose recipe says `mend`. Not for armour: the gaps between its plates
are narrow too, and meant.
"""
import argparse
import json
import struct
import sys
from pathlib import Path

import numpy as np

TAILORED = Path(__file__).resolve().parents[2] / "assets/metahuman/tailored"
# A rim is a crack where what it encloses is narrower than this on average (metres),
WIDE = 0.012
# or where it is no longer than this all round (a missing triangle or two).
SMALL = 0.07


def loops(points, tris):
    """The rims of a mesh: each a closed run of (vertex, next vertex)."""
    keys = np.round(points * 1e4).astype(np.int64)
    weld = np.unique(keys, axis=0, return_inverse=True)[1].ravel()
    seen = {}
    for t in tris:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            if weld[a] != weld[b]:
                seen.setdefault((min(weld[a], weld[b]), max(weld[a], weld[b])), []).append((a, b))
    after = {}
    for edge in seen.values():
        if len(edge) == 1:
            after.setdefault(weld[edge[0][0]], []).append(edge[0])
    out = []
    while after:
        # Walk on until a point comes round again: that much is one rim.
        run, at = [], next(iter(after))
        place = {at: 0}
        while at in after:
            edge = after[at].pop()
            if not after[at]:
                del after[at]
            run.append(edge)
            at = weld[edge[1]]
            if at in place:
                start = place[at]
                out.append(run[start:])
                run = run[:start]
                place = {weld[e[0]]: k for k, e in enumerate(run)} | {at: start}
                if not run and at not in after:
                    break
            else:
                place[at] = len(run)
    return out


def filled(points):
    """The smallest skin over a closed run of points: triangles of its indices."""
    n = len(points)
    cost = np.zeros((n, n))
    via = np.zeros((n, n), int)
    for span in range(2, n):
        for i in range(n - span):
            j = i + span
            k = np.arange(i + 1, j)
            area = np.linalg.norm(np.cross(points[k] - points[i], points[j] - points[i]), axis=1) / 2
            total = cost[i, k] + cost[k, j] + area
            best = int(total.argmin())
            cost[i, j], via[i, j] = total[best], k[best]
    out, todo = [], [(0, n - 1)]
    while todo:
        i, j = todo.pop()
        if j - i > 1:
            k = via[i, j]
            out.append((i, k, j))
            todo += [(i, k), (k, j)]
    return out, cost[0, n - 1]


def shut(points, normals, uv, tris):
    """The mesh with its cracks filled, and (how long, how wide) each was."""
    p, n, u, t = [points], [normals], [uv], [tris]
    count, found = len(points), []
    for run in loops(points, tris):
        rim = np.array([a for a, _ in run])
        if len(rim) < 3:
            continue
        way = points[rim]
        round_it = np.linalg.norm(way - np.roll(way, -1, axis=0), axis=1).sum()
        if len(rim) > 400:
            continue
        faces, area = filled(way)
        wide = area / (round_it / 2)
        if wide > WIDE and round_it > SMALL:
            continue
        found.append((round_it / 2, wide))
        for i, k, j in faces:
            # Wound against the rim, so it faces the way its neighbours do.
            corners = rim[[j, k, i]]
            # Its two sides may lie far apart on the texture: a patch takes
            # its colour from one place, not from all that lies between.
            nearest = np.linalg.norm(uv[corners] - uv[corners[0]], axis=1) < 0.02
            p.append(points[corners])
            n.append(normals[corners])
            u.append(np.where(nearest[:, None], uv[corners], uv[corners[0]]))
            t.append(np.array([[count, count + 1, count + 2]]))
            count += 3
    return np.vstack(p), np.vstack(n), np.vstack(u), np.vstack(t), found


def read(path):
    """A garment `write_glb` wrote: its lists, triangles by part, pictures and name."""
    data = path.read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    doc, blob = json.loads(data[20 : 20 + size]), data[28 + size :]
    kinds = {5126: "<f4", 5125: "<u4", 5123: "<u2"}

    def view(k):
        v = doc["bufferViews"][k]
        return blob[v.get("byteOffset", 0) :][: v["byteLength"]]

    def array(k, wide):
        a = doc["accessors"][k]
        return np.frombuffer(view(a["bufferView"]), kinds[a["componentType"]]).reshape(-1, wide)

    parts = [part for mesh in doc["meshes"] for part in mesh["primitives"]]
    at = parts[0]["attributes"]
    assert all(part["attributes"] == at for part in parts), f"{path.name}: its parts share no points"
    lists = [array(at[name], wide).astype(float) for name, wide in (("POSITION", 3), ("NORMAL", 3), ("TEXCOORD_0", 2))]
    tris = [array(part["indices"], 3).astype(np.int64) for part in parts]
    images = [(view(i["bufferView"]), i["mimeType"]) for i in doc["images"]]
    return lists, tris, images, doc["nodes"][0]["name"]


def main():
    from tailor import write_glb

    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("garments", nargs="*")
    ask.add_argument("--look", action="store_true", help="only say what is torn")
    asked = ask.parse_args()
    for name in asked.garments or sorted(p.stem for p in TAILORED.glob("*.glb")):
        path = TAILORED / f"{name}.glb"
        (points, normals, uv), parts, images, title = read(path)
        points, normals, uv, top, found = shut(points, normals, uv, parts[0])
        print(name, f"{len(found)} cracks", " ".join(f"{a * 100:.0f}x{b * 1000:.0f}mm" for a, b in sorted(found)[::-1][:12]))
        if found and not asked.look and asked.garments:
            tris = np.vstack([top, *parts[1:]])
            hung = np.arange(len(tris)) >= len(top) if len(parts) > 1 else None
            write_glb(path, points, normals, uv, tris, images, title, hung)


if __name__ == "__main__":
    sys.exit(main())

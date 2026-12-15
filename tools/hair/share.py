#!/usr/bin/env python3
"""Bind a single example of each cut to the common MetaHuman head topology."""
from pathlib import Path
import json
import struct
import numpy as np
from scipy.spatial import cKDTree, Delaunay

from build import ROOT, ears, load_glb, read_accessor

PEOPLES = ROOT / "assets/metahuman/peoples"


def head(path):
    j, b = load_glb(path / "character.glb")
    mesh = next(p for p in j["meshes"][0]["primitives"]
                if j["materials"][p["material"]].get("name") == "head")
    ids = np.unique(read_accessor(j, b, mesh["indices"]))
    return read_accessor(j, b, mesh["attributes"]["POSITION"])[ids], ids


def bind(points, triangles, reference, control):
    # Weights are continuous across tetrahedra, so a lock stays smooth even
    # when its tip hangs far from its root. Keep the local offset in 20 µm
    # steps. The runtime scales it with head size.
    cell = triangles.find_simplex(points)
    assert np.all(cell >= 0)
    transform = triangles.transform[cell]
    abc = np.einsum("ijk,ik->ij", transform[:, :3], points - transform[:, 3])
    weights = np.c_[abc, 1 - abc.sum(1)]
    weights = (weights * 255).round().clip(0, 255).astype("u1")
    indices = control[triangles.simplices[cell]]
    centre = (reference[indices] * weights[:, :, None]).sum(1) / weights.sum(1)[:, None]
    offset = np.rint((points - centre) * 50000)
    assert abs(offset).max() < 32768
    records = np.empty(len(points), dtype=[("index", "<u2", 4), ("weight", "u1", 4), ("offset", "<i2", 3)])
    records["index"], records["weight"], records["offset"] = indices, weights, offset
    return records.tobytes()


def bake(path, eligible):
    xyz, _ = head(path.parents[1])
    scale = np.ptp(xyz[:, 1])
    j, b = load_glb(path)
    def positions(p):
        return read_accessor(j, b, p["attributes"]["POSITION"])[np.unique(read_accessor(j, b, p["indices"]))]
    cards, scalp, core = map(positions, j["meshes"][0]["primitives"])
    # The original cap is offset 0.4 mm from the undressed head.
    cap = j["meshes"][0]["primitives"][1]
    normal = read_accessor(j, b, cap["attributes"]["NORMAL"])[np.unique(read_accessor(j, b, cap["indices"]))]
    error, roots = cKDTree(xyz).query(scalp - normal * .0004)
    assert error.max() < .00005
    # Surround the scalp cage with two extrapolated layers. Each outer node
    # follows its own inner counterpart. Omit projecting ears, lips and nose.
    control = np.flatnonzero(eligible)
    anchors = xyz[control]
    _, first = np.unique(np.round(anchors / (.027 * scale)), axis=0, return_index=True)
    control, anchors = control[first], anchors[first]
    centre = xyz.mean(0)
    corners = np.indices((2, 2, 2)).reshape(3, -1).T * 2 - 1
    outer = centre + corners * scale * 2
    nearest = cKDTree(anchors).query(outer)[1]
    cage = Delaunay(np.vstack((anchors, centre + (anchors - centre) * 1.6, outer)))
    mapping = np.r_[control, control, control[nearest]]
    out = struct.pack("<4sf4I", b"FIT1", scale, len(xyz), len(cards), len(scalp), len(core))
    out += roots.astype("<u2").tobytes()
    out += bind(np.vstack((cards, core)), cage, xyz, mapping)
    return out


def main():
    xyz, ids = head(PEOPLES / "human-m")
    x, y, z = xyz.T
    eligible = ~ears()[ids] & ((z < .055) | (y > 1.727) | (abs(x) > .058))
    # Prefer the human fit. Match anonymous cuts to the first regular donor
    # with that style, leaving all the existing local fits in place.
    order = ["human", "elf", "dwarf", "halfling", "orc", "umbral", "giantkin", "goblin"]
    sources = {}
    for people in order:
        for path in sorted(PEOPLES.glob(f"{people}-*/hair/Hair_*.glb")):
            sources.setdefault(path.stem, path)
    assert len(sources) == 27
    folder = PEOPLES.parent / "hair_fits"
    folder.mkdir(exist_ok=True)
    entries = []
    for name, path in sorted(sources.items()):
        entries.append(dict(id=name, kind="hair", file=path.relative_to(PEOPLES).as_posix()))
        (folder / f"{name}.fit").write_bytes(bake(path, eligible))
        print(name, path.parents[1].name, flush=True)
    (ROOT / "data/looks/shared_hair.json").write_text(json.dumps(entries, indent=2) + "\n")


if __name__ == "__main__":
    main()

"""Joins the oak panel of a servants' door, 4.7 m wide and 4.6 m high (`wall_panel`).

    python3 tools/creatures/wall_panel.py <Engine>/engine/assets/surfaces/oak   (needs bpy)

Two leaves of framed panelling, its good side to -Z, boards and ledges behind. Each hangs on a
bone at its outer edge and swings back along +Z, into the walls of the passage behind it. Set it
with its `yaw_deg` along that passage. Writes game/assets/creatures/creature_wall_panel.glb.
"""
import math
import random
import struct
import sys
import tempfile
from pathlib import Path

import bpy
import bmesh  # (comes with bpy, so after it)
from mathutils import Matrix, Vector

import loose_wall
import thing_body

OUT = thing_body.GAME / "creatures/creature_wall_panel.glb"
HALF, HIGH = 2.35, 4.6
TILE_M = 1.3
# Seconds, and how far each leaf stands open (degrees).
CLIPS = {
    "Idle": [(0, 0), (3.2, 0)],
    "Hit": [(0, 0), (0.05, 2.2), (0.12, -0.3), (0.2, 1.1), (0.3, 0)],
    "Death": [(0, 0), (0.12, 14), (0.42, 84), (0.62, 97), (0.8, 91), (1.0, 94)],
}


def leaf(b, uv, side, rng):
    """One leaf from its hinge at `side` * HALF to the middle."""
    def bar(x0, x1, z0, z1, front, back, soft=0.012):
        # Along the grain: the longer way of the piece.
        lo, hi = Vector((min(x0, x1), front, z0)), Vector((max(x0, x1), back, z1))
        c = bmesh.new()
        bmesh.ops.create_cube(c, size=1.0, matrix=Matrix.Translation((lo + hi) / 2) @ Matrix.Diagonal((*(hi - lo), 1)))
        bmesh.ops.bevel(c, geom=c.edges[:], offset=min(soft, *((hi - lo) * 0.4)), segments=1, affect="EDGES", clamp_overlap=True)
        bmesh.ops.triangulate(c, faces=c.faces)
        upright = hi.z - lo.z > hi.x - lo.x
        off = (rng.random(), rng.random())
        made = {v: b.verts.new(v.co) for v in c.verts}
        for f in c.faces:
            face = b.faces.new([made[v] for v in f.verts])
            axis = max(range(3), key=lambda i: abs(f.normal[i]))
            for loop, v in zip(face.loops, f.verts):
                across = v.co.y if axis != 1 else (v.co.x if upright else v.co.z)
                along = v.co.z if upright else v.co.x
                loop[uv].uv = (across / TILE_M + off[0], along / TILE_M + off[1])
        c.free()

    x = lambda t: side * (HALF - t)
    wide = HALF - 0.012
    # The boards behind it, side by side, and their ledges.
    for i in range(7):
        bar(x(wide * i / 7 + 0.003), x(wide * (i + 1) / 7 - 0.003), 0.01, HIGH - 0.02 * (i % 2), 0.0, 0.045 + 0.006 * (i % 3))
    for z in (0.5, 2.2, 3.9):
        bar(x(0.08), x(wide - 0.08), z, z + 0.22, 0.04, 0.11)
    # The frame: stiles, a muntin, rails.
    for a, c in ((0, 0.2), (wide / 2 - 0.08, wide / 2 + 0.08), (wide - 0.17, wide)):
        bar(x(a), x(c), 0.0, HIGH, -0.07, 0.005)
    rails = [(0.0, 0.3), (1.05, 1.21), (1.95, 2.15), (3.1, 3.26), (4.36, HIGH)]
    for z0, z1 in rails:
        bar(x(0.15), x(wide - 0.12), z0, z1, -0.064, 0.004)
    # Raised fields between them, and a moulding along the middle rail.
    for (_, z0), (z1, _) in zip(rails, rails[1:]):
        for a, c in ((0.2, wide / 2 - 0.08), (wide / 2 + 0.08, wide - 0.17)):
            bar(x(a + 0.03), x(c - 0.03), z0 + 0.03, z1 - 0.03, -0.022, 0.002)
            bar(x(a + 0.11), x(c - 0.11), z0 + 0.11, z1 - 0.11, -0.05, 0.0, 0.028)
    bar(x(0.0), x(wide), 2.0, 2.09, -0.1, 0.0, 0.03)
    bar(x(0.0), x(wide), 0.0, 0.16, -0.09, 0.0, 0.02)


def hang(gltf, data):
    """Gives the mesh its two bones, one at each outer edge, and the clips."""
    node = next(n for n in gltf["nodes"] if "mesh" in n)

    def add(kind, component, count, raw, **more):
        data.extend(b"\0" * (-len(data) % 4))
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        gltf["accessors"].append({"bufferView": len(gltf["bufferViews"]) - 1, "componentType": component,
                                  "count": count, "type": kind, **more})
        return len(gltf["accessors"]) - 1

    for part in gltf["meshes"][node["mesh"]]["primitives"]:
        at = gltf["accessors"][part["attributes"]["POSITION"]]
        view = gltf["bufferViews"][at["bufferView"]]
        start = view.get("byteOffset", 0) + at.get("byteOffset", 0)
        step = view.get("byteStride", 12)
        bones = b"".join(bytes((int(struct.unpack_from("<f", data, start + i * step)[0] > 0), 0, 0, 0)) for i in range(at["count"]))
        part["attributes"]["JOINTS_0"] = add("VEC4", 5121, at["count"], bones)
        part["attributes"]["WEIGHTS_0"] = add("VEC4", 5126, at["count"], struct.pack("<4f", 1, 0, 0, 0) * at["count"])
    binds = b"".join(struct.pack("<16f", 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -s * HALF, 0, 0, 1) for s in (-1, 1))
    gltf["skins"] = [{"name": "wall_panel", "joints": [1, 2], "inverseBindMatrices": add("MAT4", 5126, 2, binds)}]
    gltf["nodes"] = [{"name": "creature_wall_panel", "mesh": node["mesh"], "skin": 0},
                     *({"name": n, "translation": [s * HALF, 0, 0]} for n, s in (("leaf.L", -1), ("leaf.R", 1))),
                     {"name": "creature_wall_panel_armature", "children": [0, 1, 2]}]
    gltf["scenes"], gltf["scene"] = [{"nodes": [3]}], 0
    gltf["animations"] = []
    for clip, keys in CLIPS.items():
        at = add("SCALAR", 5126, len(keys), struct.pack(f"<{len(keys)}f", *[k[0] for k in keys]), min=[0.0], max=[float(keys[-1][0])])
        made = {"name": clip, "samplers": [], "channels": []}
        for i, side in enumerate((-1, 1)):
            # The right leaf is a moment behind the left one.
            turns = [math.radians(k[1] * (1 if i == 0 else 0.96)) * side / 2 for k in keys]
            raw = b"".join(struct.pack("<4f", 0, math.sin(a), 0, math.cos(a)) for a in turns)
            made["samplers"].append({"input": at, "output": add("VEC4", 5126, len(keys), raw), "interpolation": "LINEAR"})
            made["channels"].append({"sampler": i, "target": {"node": 1 + i, "path": "rotation"}})
        gltf["animations"].append(made)


def main(folder):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    b, rng = bmesh.new(), random.Random(1412)
    uv = b.loops.layers.uv.new("UVMap")
    for side in (-1, 1):
        leaf(b, uv, side, rng)
    # Blender's -Y is glTF's +Z: the good side has to look to -Z.
    for v in b.verts:
        v.co = Vector((-v.co.x, -v.co.y, v.co.z))
    mesh = bpy.data.meshes.new("prop_wall_panel")
    b.to_mesh(mesh)
    wood = loose_wall.material(folder)
    mesh.materials.append(wood)
    wall = bpy.data.objects.new("prop_wall_panel", mesh)
    bpy.context.collection.objects.link(wall)
    wall.select_set(True)
    print(len(mesh.polygons), "triangles")
    with tempfile.TemporaryDirectory() as folder:
        prop = Path(folder) / "panel.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="AUTO", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    # Six hundred years of smoke and wax.
    for m in gltf["materials"]:
        m["pbrMetallicRoughness"]["baseColorFactor"] = [0.5, 0.4, 0.34, 1]
        m["pbrMetallicRoughness"]["roughnessFactor"] = 0.62
    hang(gltf, data)
    thing_body.write(OUT, gltf, data)
    print(OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

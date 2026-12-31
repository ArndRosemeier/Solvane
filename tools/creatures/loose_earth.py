"""Heaps loose earth over somebody who was buried in it (`loose_earth`): a hand and a pick stick out.

    python3 tools/creatures/loose_earth.py <Engine>/engine/assets/surfaces   (needs bpy)

The body under it lies along z, its feet at +z, as with `ash_sleeper`: who gets up out of it
(`gets_up` in docs/dungeons/nests.md) stands where the feet are. Gives it a body (thing_body.py)
and writes game/assets/creatures/creature_loose_earth.glb.
"""
import math
import random
import sys
import tempfile
from pathlib import Path

import bpy
import bmesh  # (comes with bpy, so after it)
from mathutils import Euler, Matrix, Vector, noise

import loose_wall
import thing_body

OUT = thing_body.GAME / "creatures/creature_loose_earth.glb"
EARTH = Path(__file__).resolve().parents[2] / "calibration/assets/textures/earth_wall"
LONG, WIDE, HIGH = 2.7, 1.75, 0.62
TILE_M = 1.4


def material(name, folder, tint, rough=0.95, texels=512):
    """The surface in `folder`, times a colour."""
    m = loose_wall.material(folder)
    m.name = name
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]
    old = shader.inputs["Base Color"].links[0].from_node
    image = old.image
    image.scale(texels, texels)
    # The colour goes into the picture itself, so that no exporter drops it.
    px = list(image.pixels)
    for i in range(0, len(px), 4):
        for c in range(3):
            px[i + c] = min(1.0, px[i + c] * tint[c])
    image.pixels = px
    image.pack()
    links.new(old.outputs[0], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = rough
    return m


class Heap:
    def __init__(self):
        self.b = bmesh.new()
        self.uv = self.b.loops.layers.uv.new("UVMap")

    def face(self, verts, own, normal, kind, off=(0, 0), smooth=False):
        try:
            made = self.b.faces.new(verts)
        except ValueError:
            return
        made.material_index, made.smooth = kind, smooth
        axis = max(range(3), key=lambda i: abs(normal[i]))
        a, c = [i for i in range(3) if i != axis]
        for loop, p in zip(made.loops, own):
            loop[self.uv].uv = (p[a] / TILE_M + off[0], p[c] / TILE_M + off[1])

    def lay(self, part, pose, kind, off=(0, 0), smooth=False):
        verts = {v: self.b.verts.new(pose @ v.co) for v in part.verts}
        for f in part.faces:
            self.face([verts[v] for v in f.verts], [v.co for v in f.verts], f.normal, kind, off, smooth)
        part.free()

    def rod(self, a, b, ra, rb, kind, sides=7):
        """A stick or a bone from a to b."""
        a, b = Vector(a), Vector(b)
        part = bmesh.new()
        bmesh.ops.create_cone(part, cap_ends=True, segments=sides, radius1=ra, radius2=rb, depth=(b - a).length)
        bmesh.ops.triangulate(part, faces=part.faces)
        part.normal_update()
        turn = Vector((0, 0, 1)).rotation_difference(b - a).to_matrix().to_4x4()
        self.lay(part, Matrix.Translation((a + b) / 2) @ turn, kind, smooth=True)


def high(x, y):
    """How high the earth lies: a body's length of it, with a hollow where the arm comes out."""
    r = math.hypot(x / (WIDE / 2), y / (LONG / 2))
    if r >= 1:
        return 0.0
    lump = 0.75 + 0.5 * noise.noise(Vector((x * 1.9, y * 1.9, 3.1))) + 0.22 * noise.noise(Vector((x * 6, y * 6, 8.0)))
    return max(0.0, HIGH * (1 - r ** 2.2) * lump)


def main(surfaces):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng, heap = random.Random(1538), Heap()
    # The earth: rings of a round net, so that its edge runs out thin on the floor.
    rings, spokes, net = 15, 34, []
    for i in range(rings + 1):
        row = []
        for k in range(spokes):
            t, turn = i / rings, math.tau * k / spokes
            wave = 1 + 0.13 * noise.noise(Vector((math.cos(turn) * 1.6, math.sin(turn) * 1.6, 5)))
            x, y = math.cos(turn) * WIDE / 2 * t * wave, math.sin(turn) * LONG / 2 * t * wave
            z = high(x / wave, y / wave) if i < rings else -0.03
            row.append(heap.b.verts.new((x, y, z)))
        net.append(row)
    for i in range(rings):
        for k in range(spokes):
            j = (k + 1) % spokes
            quad = [net[i][k], net[i + 1][k], net[i + 1][j], net[i][j]]
            # The innermost ring is one point, so there half of each square is nothing.
            for three in ([quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]])[:2 if i else 1]:
                heap.face(three, [v.co for v in three], (0, 0, 1), 0, smooth=True)
    # Broken stone in it and rolled off it.
    for n in range(46):
        turn, far = rng.uniform(0, math.tau), rng.uniform(0.1, 1.18) if n > 14 else rng.uniform(0.75, 1.2)
        x, y = math.cos(turn) * WIDE / 2 * far, math.sin(turn) * LONG / 2 * far
        size = rng.uniform(0.07, 0.2) if n > 9 else rng.uniform(0.22, 0.36)
        pose = Matrix.Translation((x, y, high(x, y) + size * 0.1)) @ Euler([rng.uniform(-.7, .7), rng.uniform(-.7, .7), rng.uniform(0, 6.3)]).to_matrix().to_4x4()
        heap.lay(loose_wall.stone(rng, (size * rng.uniform(1, 1.6), size, size * 0.75)), pose, 1, (rng.random(), rng.random()))
    # The arm: two bones, a wrist and a hand that has hold of nothing.
    elbow, wrist = Vector((0.2, 0.12, 0.42)), Vector((0.3, 0.02, 0.98))
    for side in (-0.017, 0.017):
        off = Vector((side, side * 0.6, 0))
        heap.rod(elbow + off, wrist + off * 0.7, 0.016, 0.011, 2)
    heap.rod(wrist - Vector((0, 0, 0.012)), wrist + Vector((0, 0, 0.035)), 0.028, 0.03, 2)
    for f, (dx, dy, bend) in enumerate([(-.052, .03, .9), (-.026, .012, .35), (0, 0, .2), (.026, .004, .4), (.05, .02, .7)]):
        root = wrist + Vector((dx * 0.55, dy * 0.4, 0.035))
        palm = wrist + Vector((dx, dy, 0.11 if f else 0.07))
        a = palm + Vector((dx * 0.35, -0.045 * bend, 0.045))
        b = a + Vector((dx * 0.1, -0.05 * bend, 0.022 * (1 - bend)))
        for p, q, r in ((root, palm, .0095), (palm, a, .0085), (a, b, .007)):
            heap.rod(p, q, r, r * 0.85, 2, 6)
    # The pick: its haft leans out of the heap, its iron up.
    foot, top = Vector((-0.42, -0.5, 0.1)), Vector((-0.66, -0.78, 1.02))
    heap.rod(foot, top, 0.021, 0.024, 3, 8)
    along = Vector((0.75, -0.66, 0)).normalized()
    head = top - (top - foot).normalized() * 0.05
    for way in (-1, 1):
        mid, tip = head + along * way * 0.19 + Vector((0, 0, 0.005)), head + along * way * 0.36 - Vector((0, 0, 0.07))
        heap.rod(head, mid, 0.027, 0.021, 4, 6)
        heap.rod(mid, tip, 0.021, 0.005, 4, 6)
    for v in heap.b.verts:
        v.co.z = max(v.co.z, -0.03)
    bmesh.ops.recalc_face_normals(heap.b, faces=heap.b.faces)
    mesh = bpy.data.meshes.new("prop_loose_earth")
    heap.b.to_mesh(mesh)
    for name, folder, tint, rough in (("earth", EARTH, (0.56, 0.62, 0.74), 1.0), ("stone", surfaces / "rock_face", (0.62, 0.64, 0.7), 0.93),
                                      ("bone", surfaces / "limewash", (0.72, 0.64, 0.48), 0.7), ("haft", surfaces / "oak", (0.7, 0.6, 0.5), 0.85),
                                      ("iron", surfaces / "iron", (0.7, 0.55, 0.45), 0.7)):
        mesh.materials.append(material(name, folder, tint, rough, 512 if name in ("earth", "stone") else 128))
    thing = bpy.data.objects.new("prop_loose_earth", mesh)
    bpy.context.collection.objects.link(thing)
    thing.select_set(True)
    print(len(mesh.polygons), "triangles")
    with tempfile.TemporaryDirectory() as folder:
        prop = Path(folder) / "earth.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="WEBP", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    thing_body.body(gltf, data, "creature_loose_earth", thing_body.CLIPS)
    thing_body.write(OUT, gltf, data)
    print(OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

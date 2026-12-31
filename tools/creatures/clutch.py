"""Lays a crocodile's clutch (`clutch`): eggs in a ring of mud and river stones, some of them already hatched.

    python3 tools/creatures/clutch.py <Engine>/engine/assets/surfaces   (needs bpy)

Gives it a body (thing_body.py) and writes game/assets/creatures/creature_clutch.glb.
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
from loose_earth import EARTH, Heap, material

OUT = thing_body.GAME / "creatures/creature_clutch.glb"
WIDE = 1.12


def high(x, y):
    """The mud: a rim round a warm hollow, thin at its edge."""
    r = math.hypot(x, y) / WIDE
    if r >= 1:
        return 0.0
    rim = 0.34 * math.exp(-((r - 0.68) / 0.17) ** 2) + 0.1 * (1 - r * r)
    return rim * (0.8 + 0.45 * noise.noise(Vector((x * 2.6, y * 2.6, 4.2))) + 0.2 * noise.noise(Vector((x * 8, y * 8, 1.0))))


def egg(rng, long, wide, open_top):
    """An egg on its end; `open_top` leaves the lower part with a broken edge."""
    part, rows, sides = bmesh.new(), 9, 14
    last = 5 if open_top else rows
    rings = []
    for i in range(1, last + 1):
        t = math.pi * i / (rows + 1)
        # Blunter below than above.
        r, z = math.sin(t) * wide * (1 + 0.1 * math.cos(t)), -math.cos(t) * long
        rings.append([part.verts.new((math.cos(math.tau * k / sides) * r, math.sin(math.tau * k / sides) * r,
                                      z + (rng.uniform(-0.03, 0.035) if open_top and i == last else 0))) for k in range(sides)])
    foot = part.verts.new((0, 0, -long))
    for k in range(sides):
        j = (k + 1) % sides
        part.faces.new((foot, rings[0][j], rings[0][k]))
        for a, b in zip(rings, rings[1:]):
            part.faces.new((a[k], a[j], b[j]))
            part.faces.new((a[k], b[j], b[k]))
    if open_top:
        # The inside, a hand's breadth down: dark and empty.
        inner = [part.verts.new(v.co * 0.86) for v in rings[-1]]
        deep = part.verts.new((0, 0, -long * 0.55))
        for k in range(sides):
            j = (k + 1) % sides
            part.faces.new((rings[-1][k], rings[-1][j], inner[j]))
            part.faces.new((rings[-1][k], inner[j], inner[k]))
            part.faces.new((inner[k], inner[j], deep))
    else:
        top = part.verts.new((0, 0, long))
        for k in range(sides):
            part.faces.new((rings[-1][k], rings[-1][(k + 1) % sides], top))
    part.normal_update()
    return part


def main(surfaces):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng, heap = random.Random(1212), Heap()
    rings, spokes, net = 16, 36, []
    for i in range(rings + 1):
        row = []
        for k in range(spokes):
            t, turn = i / rings, math.tau * k / spokes
            wave = 1 + 0.12 * noise.noise(Vector((math.cos(turn) * 1.5, math.sin(turn) * 1.5, 9)))
            x, y = math.cos(turn) * WIDE * t, math.sin(turn) * WIDE * t
            row.append(heap.b.verts.new((x * wave, y * wave, high(x, y) if i < rings else -0.03)))
        net.append(row)
    for i in range(rings):
        for k in range(spokes):
            j = (k + 1) % spokes
            a, b, c, d = net[i][k], net[i + 1][k], net[i + 1][j], net[i][j]
            for three in ([a, b, c], [a, c, d])[:2 if i else 1]:
                heap.face(three, [v.co for v in three], (0, 0, 1), 0, smooth=True)
    for n in range(30):
        turn, far = rng.uniform(0, math.tau), rng.uniform(0.6, 1.12)
        x, y, size = math.cos(turn) * WIDE * far, math.sin(turn) * WIDE * far, rng.uniform(0.05, 0.15)
        pose = Matrix.Translation((x, y, high(x, y) + size * 0.1)) @ Euler([rng.uniform(-.4, .4), rng.uniform(-.4, .4), rng.uniform(0, 6.3)]).to_matrix().to_4x4()
        heap.lay(loose_wall.stone(rng, (size * rng.uniform(1, 1.5), size, size * 0.7)), pose, 1, (rng.random(), rng.random()))
    for n in range(11):
        turn = n * 2.4
        far = 0.62 * math.sqrt((n + 0.4) / 11)
        x, y = math.cos(turn) * far, math.sin(turn) * far
        hatched = n in (4, 9)
        pose = Matrix.Translation((x, y, high(x, y) + (0.1 if hatched else 0.13))) @ Euler([rng.uniform(-.45, .45), rng.uniform(-.45, .45), rng.uniform(0, 6.3)]).to_matrix().to_4x4()
        heap.lay(egg(rng, rng.uniform(0.18, 0.21), rng.uniform(0.115, 0.135), hatched), pose, 2, (rng.random(), rng.random()), smooth=True)
    for v in heap.b.verts:
        v.co.z = max(v.co.z, -0.03)
    mesh = bpy.data.meshes.new("prop_clutch")
    heap.b.to_mesh(mesh)
    for name, folder, tint, rough in (("mud", EARTH, (0.62, 0.5, 0.36), 0.6), ("stone", surfaces / "rock_face", (0.78, 0.7, 0.58), 0.8),
                                      ("shell", surfaces / "limewash", (0.98, 0.9, 0.7), 0.45)):
        mesh.materials.append(material(name, folder, tint, rough, 512 if name == "mud" else 256))
    thing = bpy.data.objects.new("prop_clutch", mesh)
    bpy.context.collection.objects.link(thing)
    thing.select_set(True)
    print(len(mesh.polygons), "triangles")
    with tempfile.TemporaryDirectory() as folder:
        prop = Path(folder) / "clutch.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="AUTO", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    thing_body.body(gltf, data, "creature_clutch", thing_body.CLIPS)
    thing_body.write(OUT, gltf, data)
    print(OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

"""Lays a dragon's egg (`dragon_egg`): one great scaled egg in a nest of down, straw and old bones, two broken shells beside it.

    <python with bpy> tools/creatures/dragon_egg.py <Engine>/engine/assets/surfaces <shell folder> <down folder>

The two folders come from tools/texture_maps.py and the pictures in the project's files,
dungeons/sky_roost/art (shell.webp, down.webp). Gives it a body (thing_body.py) and writes
game/assets/creatures/creature_dragon_egg.glb.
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
from loose_earth import Heap, material

OUT = thing_body.GAME / "creatures/creature_dragon_egg.glb"
WIDE, HIGH, THICK = 1.15, 1.02, 0.34
ROWS, SIDES = 16, 28
# The picture of the shell once round the egg twice, and over its height once and a half.
ROUND, UP = 2.0, 1.5


def high(x, y):
    """The nest: a rim of down round a hollow, ragged and thin at its edge."""
    r = math.hypot(x, y) / WIDE
    if r >= 1:
        return 0.0
    rim = 0.3 * math.exp(-((r - 0.62) / 0.2) ** 2) + 0.12 * (1 - r * r)
    return rim * (0.8 + 0.5 * noise.noise(Vector((x * 2.6, y * 2.6, 7.2))) + 0.3 * noise.noise(Vector((x * 9, y * 9, 1.0))))


def shell(heap, rng, pose, size, broken=None):
    """The egg on its end, its foot at the origin. Each row of scales stands out over the one
    below it. `broken`: the share of its height that is left, with a jagged edge."""
    def at(row, side, out, lift=0.0):
        t = math.pi * min(max(row / ROWS, 0.0), 1.0)
        turn = math.tau * (side % SIDES) / SIDES
        r = (math.sin(t) * THICK * (1 + 0.16 * math.cos(t)) + out * math.sin(t)) * size
        z = (0.5 - 0.5 * math.cos(t)) * HIGH * size + lift * size
        return pose @ Vector((math.cos(turn) * r, math.sin(turn) * r, z))

    last = ROWS if broken is None else round(ROWS * broken)
    edge = [rng.uniform(-0.09, 0.07) for _ in range(SIDES)] if broken else [0.0] * SIDES
    rings = []
    for row in range(last + 1):
        lift = edge if broken and row == last else [0.0] * SIDES
        # The upper edge lies flat, the lower edge of the next row stands proud of it.
        for out in ((0.0, 0.017) if 0 < row < last else (0.0,)):
            rings.append(([heap.b.verts.new(at(row, k, out + (rng.uniform(-0.003, 0.004) if out else 0), lift[k])) for k in range(SIDES)], row / ROWS))

    def face(points, uvs, kind):
        made = heap.b.faces.new(points)
        made.material_index, made.smooth = kind, True
        for loop, uv in zip(made.loops, uvs):
            loop[heap.uv].uv = uv

    for (a, va), (b, vb) in zip(rings, rings[1:]):
        for k in range(SIDES):
            j = (k + 1) % SIDES
            u, w = k / SIDES * ROUND, (k + 1) / SIDES * ROUND
            va_, vb_ = va * UP, vb * UP + (0.012 if va == vb else 0)
            face([a[k], a[j], b[j]], [(u, va_), (w, va_), (w, vb_)], 1)
            face([a[k], b[j], b[k]], [(u, va_), (w, vb_), (u, vb_)], 1)
    if broken:
        rim = rings[-1][0]
        middle = pose @ Vector((0, 0, 0.12 * size))
        inner = [heap.b.verts.new(v.co + (middle - v.co) * 0.06) for v in rim]
        half = [heap.b.verts.new(middle + (pose @ Vector((math.cos(math.tau * k / SIDES), math.sin(math.tau * k / SIDES), 1.2)) - pose @ Vector((0, 0, 0))) * THICK * 0.62 * size) for k in range(SIDES)]
        deep = heap.b.verts.new(middle)
        for k in range(SIDES):
            j = (k + 1) % SIDES
            flat = [(k * 0.05, 0), (j * 0.05, 0), (j * 0.05, 0.05)]
            for three in ([rim[k], rim[j], inner[j]], [rim[k], inner[j], inner[k]], [inner[k], inner[j], half[j]], [inner[k], half[j], half[k]], [half[k], half[j], deep]):
                face(three, flat, 4)


def crack(heap, rng):
    """A crack one sees the cold through, down the side of the whole egg."""
    points = []
    turn = -math.pi / 2 + 0.25
    for i in range(12):
        t = math.pi * (0.8 - 0.045 * i)
        turn += rng.uniform(-0.1, 0.12)
        r = math.sin(t) * THICK * (1 + 0.16 * math.cos(t)) + 0.021 * math.sin(t)
        points.append((turn, r, (0.5 - 0.5 * math.cos(t)) * HIGH + 0.1, 0.016 * math.sin(math.pi * (i + 0.15) / 11.3)))
    line = []
    for turn, r, z, wide in points:
        line.append([heap.b.verts.new((math.cos(turn + side * wide) * r, math.sin(turn + side * wide) * r, z)) for side in (-1, 1)])
    for a, b in zip(line, line[1:]):
        for three in ([a[0], b[0], b[1]], [a[0], b[1], a[1]]):
            made = heap.b.faces.new(three)
            made.material_index = 5
            made.normal_update()
            if made.normal.dot(Vector((a[0].co.x, a[0].co.y, 0))) < 0:
                made.normal_flip()
            for loop in made.loops:
                loop[heap.uv].uv = (0.5, 0.5)


def nest(heap, rng):
    rings, spokes, net = 16, 40, []
    for i in range(rings + 1):
        row = []
        for k in range(spokes):
            t, turn = i / rings, math.tau * k / spokes
            wave = 1 + 0.16 * noise.noise(Vector((math.cos(turn) * 2, math.sin(turn) * 2, 3))) + 0.2 * t * noise.noise(Vector((math.cos(turn) * 7, math.sin(turn) * 7, 5)))
            x, y = math.cos(turn) * WIDE * t, math.sin(turn) * WIDE * t
            row.append(heap.b.verts.new((x * wave, y * wave, high(x, y) if i < rings else -0.03)))
        net.append(row)
    for i in range(rings):
        for k in range(spokes):
            j = (k + 1) % spokes
            a, b, c, d = net[i][k], net[i + 1][k], net[i + 1][j], net[i][j]
            for three in ([a, b, c], [a, c, d])[:2 if i else 1]:
                heap.face(three, [v.co for v in three], (0, 0, 1), 0, smooth=True)
    for n in range(150):
        # Straw, bones and spars of old wings, laid round the hollow as a bird lays them.
        turn, far = rng.uniform(0, math.tau), rng.uniform(0.5, 1.0) * WIDE
        along = turn + math.pi / 2 + rng.uniform(-0.6, 0.6)
        bone = n % 6 == 0
        long = rng.uniform(0.2, 0.42) if bone else rng.uniform(0.25, 0.6)
        mid = Vector((math.cos(turn) * far, math.sin(turn) * far, 0))
        half = Vector((math.cos(along), math.sin(along), 0)) * long / 2
        ends = [mid - half, mid + half]
        for e in ends:
            e.z = high(e.x, e.y) + rng.uniform(-0.01, 0.04)
        thick = rng.uniform(0.014, 0.026) if bone else rng.uniform(0.004, 0.009)
        heap.rod(ends[0], ends[1], thick, thick * 0.7, 2 if bone else 6, sides=6 if bone else 4)
        if bone:
            for e in ends:
                knob = bmesh.new()
                bmesh.ops.create_icosphere(knob, subdivisions=1, radius=thick * 1.7)
                knob.normal_update()
                heap.lay(knob, Matrix.Translation(e), 2, smooth=True)
    for n in range(22):
        turn, far, size = rng.uniform(0, math.tau), rng.uniform(0.72, 0.95), rng.uniform(0.05, 0.13)
        x, y = math.cos(turn) * WIDE * far, math.sin(turn) * WIDE * far
        pose = Matrix.Translation((x, y, high(x, y) + size * 0.1)) @ Euler([rng.uniform(-.4, .4), rng.uniform(-.4, .4), rng.uniform(0, 6.3)]).to_matrix().to_4x4()
        heap.lay(loose_wall.stone(rng, (size * rng.uniform(1, 1.5), size, size * 0.7)), pose, 3, (rng.random(), rng.random()))


def main(surfaces, shells, down):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng, heap = random.Random(5303), Heap()
    nest(heap, rng)
    shell(heap, rng, Matrix.Translation((0, 0, 0.1)), 1.0)
    crack(heap, rng)
    for (x, y), low, lean, size, left in (((0.62, -0.34), 0.1, (1.0, 0.2, 0.4), 0.62, 0.5), ((-0.52, 0.5), 0.0, (-0.4, 0.5, 2.0), 0.55, 0.4)):
        shell(heap, rng, Matrix.Translation((x, y, high(x, y) + low)) @ Euler(lean).to_matrix().to_4x4(), size, left)
    for v in heap.b.verts:
        v.co.z = max(v.co.z, -0.03)
    mesh = bpy.data.meshes.new("prop_dragon_egg")
    heap.b.to_mesh(mesh)
    for name, folder, tint, rough, texels in (("down", down, (0.85, 0.87, 0.92), 0.95, 512), ("shell", shells, (1.25, 1.3, 1.35), 0.42, 512),
                                              ("bone", surfaces / "limewash", (0.86, 0.78, 0.62), 0.7, 256), ("stone", surfaces / "rock_face", (0.5, 0.56, 0.66), 0.85, 256),
                                              ("inside", surfaces / "limewash", (0.8, 0.86, 0.9), 0.5, 128)):
        mesh.materials.append(material(name, folder, tint, rough, texels))
    glow = bpy.data.materials.new("cold")
    glow.use_nodes = True
    lit = glow.node_tree.nodes["Principled BSDF"]
    lit.inputs["Base Color"].default_value = (0.5, 0.85, 1.0, 1)
    lit.inputs["Emission Color"].default_value = (0.35, 0.75, 1.0, 1)
    lit.inputs["Emission Strength"].default_value = 1.0
    mesh.materials.append(glow)
    mesh.materials.append(material("straw", surfaces / "thatch", (0.8, 0.72, 0.52), 0.9, 128))
    thing = bpy.data.objects.new("prop_dragon_egg", mesh)
    bpy.context.collection.objects.link(thing)
    thing.select_set(True)
    print(len(mesh.polygons), "triangles")
    with tempfile.TemporaryDirectory() as folder:
        prop = Path(folder) / "egg.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="AUTO", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    thing_body.body(gltf, data, "creature_dragon_egg", thing_body.CLIPS)
    thing_body.write(OUT, gltf, data)
    print(OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(*(Path(a) for a in sys.argv[1:]))

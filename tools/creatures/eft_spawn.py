"""Lays the spawn of the blind efts (`eft_spawn`): eggs of clear jelly as large as heads, heaped in a lost
fishing net, a curled eft in each.

    python3 tools/creatures/eft_spawn.py <Engine>/engine/assets/surfaces   (needs bpy, numpy, Pillow)

Gives it a body (thing_body.py) and writes game/assets/creatures/creature_eft_spawn.glb.
"""
import math
import random
import sys
import tempfile
from pathlib import Path

import bpy
import bmesh  # (comes with bpy, so after it)
import numpy as np
from mathutils import Euler, Matrix, Vector, noise
from PIL import Image, ImageFilter

import thing_body
from loose_earth import Heap, material

TEXTURES = Path(__file__).resolve().parents[2] / "calibration/assets/textures"
OUT = thing_body.GAME / "creatures/creature_eft_spawn.glb"
WIDE = 1.15


def jelly(path):
    """The skin of an egg, once round (u) and from foot to top (v): pale jelly, brighter at its rim, veined, with
    the dark curl of an eft in it that shows from both sides."""
    w, h = 512, 256
    v, u = np.mgrid[0:h, 0:w] / np.array([h, w]).reshape(2, 1, 1)
    base = np.stack([0.66 + 0 * u, 0.80 + 0 * u, 0.80 + 0 * u], -1)
    base += (0.13 * np.cos(v * math.tau))[..., None] * [1, 0.8, 0.8]
    rng = np.random.default_rng(16)
    vein = np.zeros((h, w))
    for _ in range(26):
        x, y, turn = rng.uniform(0, w), rng.uniform(0, h), rng.uniform(0, math.tau)
        for _ in range(130):
            turn += rng.normal(0, 0.22)
            x, y = (x + math.cos(turn)) % w, y + math.sin(turn)
            if 0 <= y < h:
                vein[int(y), int(x)] = 1
    soft = np.asarray(Image.fromarray((vein * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(1.1))) / 255
    base -= soft[..., None] * [0.10, 0.42, 0.36]
    for middle in (0.25, 0.75):
        dark = np.zeros((h, w))
        for t in np.linspace(0, 1, 160):
            # A curl: a thick head, a body that bends round it, a tail that runs out.
            turn, far = -0.5 + 4.6 * t, 0.055 + 0.052 * t
            x, y = middle + math.cos(turn) * far * 1.05, 0.5 + math.sin(turn) * far * 2.1
            wide = (0.036 if t < 0.12 else 0.027 * (1 - t) + 0.004)
            dark = np.maximum(dark, np.clip(1.25 - np.hypot((u - x) * 1.0, (v - y) * 0.5) / wide, 0, 1))
        dark = np.asarray(Image.fromarray((dark * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(2.2))) / 255
        base = base * (1 - 0.72 * dark[..., None]) + np.array([0.34, 0.12, 0.14]) * 0.72 * dark[..., None]
    base += rng.normal(0, 0.012, base.shape)
    Image.fromarray((np.clip(base, 0, 1) * 255).astype("uint8")).save(path)


def skin(path):
    m = bpy.data.materials.new("jelly")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]
    image = nodes.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(str(path))
    image.image.pack()
    links.new(image.outputs[0], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = 0.16
    return m


def egg(heap, at, size, turn, rng):
    """One egg: soft, so it sags a little where it lies."""
    rows, sides = 9, 14
    pose = Matrix.Translation(at) @ Euler((rng.uniform(-.3, .3), rng.uniform(-.3, .3), turn)).to_matrix().to_4x4()
    sag = rng.uniform(0.78, 0.9)
    points = [[pose @ Vector((math.sin(math.pi * i / rows) * math.cos(math.tau * k / sides) * size,
                              math.sin(math.pi * i / rows) * math.sin(math.tau * k / sides) * size,
                              -math.cos(math.pi * i / rows) * size * sag)) for k in range(sides)] for i in range(rows + 1)]
    ring = [[heap.b.verts.new(p) for p in points[i]] if 0 < i < rows else [heap.b.verts.new(points[i][0])] * sides for i in range(rows + 1)]
    for i in range(rows):
        for k in range(sides):
            j = (k + 1) % sides
            four = [(ring[i][k], k, i), (ring[i][j], k + 1, i), (ring[i + 1][j], k + 1, i + 1), (ring[i + 1][k], k, i + 1)]
            for three in ((0, 1, 2), (0, 2, 3)):
                part = [four[n] for n in three]
                if len({id(v) for v, _, _ in part}) < 3:
                    continue
                made = heap.b.faces.new([v for v, _, _ in part])
                made.material_index, made.smooth = 0, True
                for loop, (_, a, b) in zip(made.loops, part):
                    loop[heap.uv].uv = (a / sides, b / rows)


def high(x, y):
    r = math.hypot(x, y) / WIDE
    return 0.0 if r >= 1 else 0.36 * (1 - r ** 1.7) * (0.85 + 0.4 * noise.noise(Vector((x * 2, y * 2, 6.3))))


def main(surfaces):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng, heap = random.Random(1616), Heap()
    # The net it lies in: strands that cross, laid over a low heap of itself.
    n = 19
    knots = {}
    for i in range(n + 1):
        for k in range(n + 1):
            x, y = (2 * i / n - 1) * WIDE * 1.12, (2 * k / n - 1) * WIDE * 1.12
            x, y = x * 0.8 - y * 0.6 + rng.uniform(-.03, .03), x * 0.6 + y * 0.8 + rng.uniform(-.03, .03)
            if math.hypot(x, y) < WIDE * (1.04 + 0.1 * noise.noise(Vector((x, y, 2)))):
                knots[i, k] = Vector((x, y, high(x, y) + 0.018))
    for (i, k), a in knots.items():
        for b in (knots.get((i + 1, k)), knots.get((i, k + 1))):
            if b and rng.random() > 0.07:
                heap.rod(a, b, 0.0095, 0.0095, 1, 5)
    # Weed and slime under it, so that it is no bare net.
    rings, spokes, net = 8, 26, []
    for i in range(rings + 1):
        net.append([])
        for k in range(spokes):
            t, turn = i / rings, math.tau * k / spokes
            wave = 1 + 0.16 * noise.noise(Vector((math.cos(turn) * 1.7, math.sin(turn) * 1.7, 3)))
            x, y = math.cos(turn) * WIDE * t * wave, math.sin(turn) * WIDE * t * wave
            net[i].append(heap.b.verts.new((x, y, high(x, y) - 0.005 if i < rings else -0.03)))
    for i in range(rings):
        for k in range(spokes):
            j = (k + 1) % spokes
            a, b, c, d = net[i][k], net[i + 1][k], net[i + 1][j], net[i][j]
            for three in ([a, b, c], [a, c, d])[:2 if i else 1]:
                heap.face(three, [v.co for v in three], (0, 0, 1), 2, smooth=True)
    # The eggs, largest in the middle, some on top of others.
    laid = []
    for turn_no in range(400):
        size = rng.uniform(0.125, 0.19)
        turn, far = rng.uniform(0, math.tau), 0.74 * math.sqrt(rng.random())
        x, y = math.cos(turn) * far, math.sin(turn) * far
        z = high(x, y) + size * 0.72
        near = [(p, s) for p, s in laid if (Vector((x, y, 0)) - Vector((p.x, p.y, 0))).length < (size + s) * 0.86]
        if len(near) > 2 or (near and len(laid) < 13):
            continue
        if near:
            z = max(z, max(p.z for p, _ in near) + size * 0.95)
            if z > 0.72:
                continue
        laid.append((Vector((x, y, z)), size))
        if len(laid) == 21:
            break
    for p, size in laid:
        egg(heap, p, size, rng.uniform(0, math.tau), rng)
    # Three corks of the net.
    for turn in (0.4, 2.7, 4.6):
        part = bmesh.new()
        bmesh.ops.create_icosphere(part, subdivisions=2, radius=0.1)
        part.normal_update()
        x, y = math.cos(turn) * WIDE * 0.93, math.sin(turn) * WIDE * 0.93
        heap.lay(part, Matrix.Translation((x, y, 0.09)) @ Matrix.Diagonal((1.2, 1, 0.8, 1)), 3, smooth=True)
    mesh = bpy.data.meshes.new("prop_eft_spawn")
    heap.b.to_mesh(mesh)
    with tempfile.TemporaryDirectory() as folder:
        jelly(Path(folder) / "jelly.png")
        mesh.materials.append(skin(Path(folder) / "jelly.png"))
        for name, of, tint, rough in (("net", "canvas", (0.62, 0.52, 0.36), 0.95), ("weed", TEXTURES / "bog_pool", (0.75, 0.95, 0.85), 0.5), ("cork", "oak", (1.0, 0.62, 0.36), 0.8)):
            mesh.materials.append(material(name, surfaces / of, tint, rough, 256))
        thing = bpy.data.objects.new("prop_eft_spawn", mesh)
        bpy.context.collection.objects.link(thing)
        thing.select_set(True)
        print(len(mesh.polygons), "faces,", len(laid), "eggs")
        prop = Path(folder) / "eft_spawn.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="AUTO", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    thing_body.body(gltf, data, "creature_eft_spawn", thing_body.CLIPS)
    thing_body.write(OUT, gltf, data)
    print(OUT.stat().st_size // 1024, "KB")
    if len(sys.argv) > 2:
        look(sys.argv[2], mesh)


def look(path, mesh):
    """A quick picture of it."""
    scene = bpy.context.scene
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.location = (1.9, -2.3, 1.7)
    cam.rotation_euler = (Vector((0, 0, 0.2)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.rotation_euler = 3, (0.7, 0.3, 0.4)
    for o in (cam, sun):
        scene.collection.objects.link(o)
    scene.world = bpy.data.worlds.new("w")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.3, 0.33, 0.36, 1)
    scene.camera, scene.render.engine, scene.cycles.samples = cam, "CYCLES", 24
    scene.render.resolution_x, scene.render.resolution_y, scene.render.filepath = 800, 600, path
    bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

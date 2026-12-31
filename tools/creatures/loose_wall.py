"""Heaps broken rock into the plug of a tunnel mouth, 4.8 m wide and 4.7 m high (`loose_wall`).

    python3 tools/creatures/loose_wall.py <Engine>/engine/assets/surfaces/rock_face   (needs bpy)
    python3 tools/creatures/loose_wall.py calibration/assets/textures/dig_strata loose_clay 5   (the same in striped clay, a tile 5 m)

Every stone is a block with its corners broken off along planes, laid on the ones below, round a
core without a gap. Gives it a body (thing_body.py) and writes
game/assets/creatures/creature_loose_wall.glb.
"""
import random
import sys
import tempfile
from pathlib import Path

import bpy
import bmesh  # (comes with bpy, so after it)
from mathutils import Euler, Matrix, Vector

import thing_body

OUT = thing_body.GAME / "creatures/creature_loose_wall.glb"
WIDE, HIGH, DEEP = 4.8, 4.7, 1.3
TEXELS = 512
# Metres one tile of the rock covers.
TILE_M = 1.6


def material(folder):
    m = bpy.data.materials.new("broken_rock")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]

    def picture(kind, data):
        node = nodes.new("ShaderNodeTexImage")
        node.image = bpy.data.images.load(str(next(folder.glob(f"*{kind}*"))))
        if data:
            node.image.colorspace_settings.name = "Non-Color"
        node.image.scale(TEXELS, TEXELS)
        return node

    links.new(picture(COLOUR, False).outputs[0], shader.inputs["Base Color"])
    bump = nodes.new("ShaderNodeNormalMap")
    links.new(picture(NORMAL, True).outputs[0], bump.inputs["Color"])
    links.new(bump.outputs[0], shader.inputs["Normal"])
    shader.inputs["Roughness"].default_value = 0.93
    shader.inputs["Metallic"].default_value = 0.0
    return m


COLOUR, NORMAL = "albedo", "normal"


def stone(rng, size):
    """A block about the origin, its corners and some edges broken off."""
    b = bmesh.new()
    bmesh.ops.create_cube(b, size=1.0)
    half = Vector(size) / 2
    for v in b.verts:
        v.co = Vector(v.co[i] * size[i] * rng.uniform(0.86, 1.0) for i in range(3))
    for _ in range(rng.randint(6, 9)):
        way = Vector([rng.gauss(0, 1) for _ in range(3)]).normalized()
        reach = sum(abs(way[i]) * half[i] for i in range(3))
        cut = bmesh.ops.bisect_plane(b, geom=b.verts[:] + b.edges[:] + b.faces[:], dist=1e-4,
                                     plane_co=way * reach * rng.uniform(0.62, 0.82), plane_no=way, clear_outer=True)
        edge = [e for e in cut["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
        if edge:
            bmesh.ops.contextual_create(b, geom=edge)
    bmesh.ops.remove_doubles(b, verts=b.verts, dist=0.015)
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    # Nothing that broke has a knife's edge.
    bmesh.ops.bevel(b, geom=b.edges[:], offset=0.035 * min(size), segments=1, affect="EDGES", clamp_overlap=True)
    bmesh.ops.triangulate(b, faces=b.faces)
    return b


def main(folder, name="loose_wall"):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rng = random.Random(916)
    all_of_it = bmesh.new()
    uv = all_of_it.loops.layers.uv.new("UVMap")
    stones = 0

    def lay(at, size, turn):
        nonlocal stones
        stones += 1
        b = stone(rng, size)
        pose = Matrix.Translation(at) @ Euler(turn).to_matrix().to_4x4()
        off = (rng.random(), rng.random())
        verts = {v: all_of_it.verts.new(pose @ v.co) for v in b.verts}
        for f in b.faces:
            try:
                made = all_of_it.faces.new([verts[v] for v in f.verts])
            except ValueError:
                continue
            axis = max(range(3), key=lambda i: abs(f.normal[i]))
            a, c = [i for i in range(3) if i != axis]
            for loop, v in zip(made.loops, f.verts):
                loop[uv].uv = (v.co[a] / TILE_M + off[0], v.co[c] / TILE_M + off[1])
        b.free()

    # The core: great blocks on each other, so that no light comes through.
    for z in (0.55, 1.65, 2.75, 3.8):
        for x in (-1.75, -0.6, 0.6, 1.75):
            lay((x + rng.uniform(-.08, .08), 0, z), (1.9, 1.0, 1.75), [rng.uniform(-.06, .06) for _ in range(3)])
    for side in (-1, 1):
        z = 0.0
        while z < HIGH - 0.35:
            high = rng.uniform(0.95, 1.1) * (0.85 - 0.45 * z / HIGH)
            x = -WIDE / 2 - rng.uniform(0, 0.4)
            while x < WIDE / 2 - 0.1:
                wide = high * rng.uniform(0.9, 1.9)
                roof = HIGH - 1.0 * (abs(x + wide / 2) / (WIDE / 2)) ** 3
                if z + high * 0.5 < roof:
                    lean = DEEP / 2 * (1.2 - 0.6 * z / HIGH) + rng.uniform(-.13, .13)
                    lay((x + wide / 2, side * lean, z + high * rng.uniform(0.4, 0.55)),
                        (wide * 1.12, high * rng.uniform(0.9, 1.3), high * 1.2),
                        (rng.uniform(-.28, .28), rng.uniform(-.22, .22), rng.uniform(-.45, .45)))
                x += wide * 0.92
            z += high * 0.86
        # What has rolled off already.
        for _ in range(22):
            size = rng.uniform(0.1, 0.42)
            lay((rng.uniform(-2.3, 2.3), side * rng.uniform(1.0, 1.75), size * 0.25),
                (size * rng.uniform(0.9, 1.5), size, size * 0.7),
                (rng.uniform(-.3, .3), rng.uniform(-.3, .3), rng.uniform(0, 6.28)))
    # Nothing below the floor or wider than the passage.
    for v in all_of_it.verts:
        v.co.z = max(v.co.z, 0.0)
        v.co.x = max(-WIDE / 2 - 0.1, min(WIDE / 2 + 0.1, v.co.x))
    mesh = bpy.data.meshes.new("prop_loose_wall")
    all_of_it.to_mesh(mesh)
    mesh.materials.append(material(folder))
    wall = bpy.data.objects.new("prop_loose_wall", mesh)
    bpy.context.collection.objects.link(wall)
    wall.select_set(True)
    print(stones, "stones,", len(mesh.polygons), "triangles")
    with tempfile.TemporaryDirectory() as folder:
        prop = Path(folder) / "wall.glb"
        bpy.ops.export_scene.gltf(filepath=str(prop), export_format="GLB", use_selection=True, export_yup=True,
                                  export_image_format="AUTO", export_tangents=True, export_animations=False)
        gltf, data = thing_body.read(prop)
    thing_body.body(gltf, data, f"creature_{name}", thing_body.WALL)
    out = OUT.with_name(f"creature_{name}.glb")
    thing_body.write(out, gltf, data)
    print(out.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) not in (2, 4):
        raise SystemExit(__doc__)
    if len(sys.argv) == 4:
        TILE_M = float(sys.argv[3])
    main(Path(sys.argv[1]), *sys.argv[2:3])

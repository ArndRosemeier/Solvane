#!/usr/bin/env python3
"""Turns creatures of the game to stone: writes game/assets/props/stone/<name>.glb, one figure each,
caught in the middle of a clip, with the creature's own carving in grey rock (docs/overland/the_veil_scarred_basin.md).

    <python with bpy> tools/stone_figures.py            # all
    <python with bpy> tools/stone_figures.py goblin     # those whose name has it

`lamp` lights the panes of the fallen street's lamp (props/stone/prop_fallen_street.glb, from AssetGenerator).
`headless` writes the golem without a head (creatures/) and its head (props/stone/) from the star-ash golem.
Needs Blender as a Python module (bpy) and numpy.
"""
import sys
from pathlib import Path

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
CREATURES = ROOT / "game/assets/creatures"
WILD = ROOT / "assets/wildmesh3d"
OUT = ROOT / "game/assets/props/stone"
TRIS = 4200
SIDE = 512

# name: model, clip, where in the clip (0 to 1)
FIGURES = {
    "goblin": (CREATURES / "creature_goblin_scavenger.glb", "Run", 0.3),
    "goblin_shouting": (CREATURES / "creature_goblin_crier.glb", "Chant", 0.4),
    "gnoll": (CREATURES / "creature_redjaw_raider.glb", "Attack", 0.35),
    "spear_guard": (CREATURES / "creature_scale_kin_spear_guard.glb", "Attack", 0.3),
    "harpy": (CREATURES / "creature_cliff_harpy.glb", "Attack", 0.4),
    "griffin": (CREATURES / "creature_adult_griffin.glb", "Rouse", 0.5),
    "giant": (CREATURES / "creature_hill_giant.glb", "Watch", 0.5),
    "aurochs": (WILD / "aurochs.glb", "Idle", 0.4),
    "ram": (WILD / "ash-ram.glb", "Idle", 0.3),
}


def noise(rng, side, cell):
    """Smooth noise that tiles: 0 to 1, features about `cell` pixels wide."""
    n = max(2, side // cell)
    grid = rng.random((n, n))
    at = np.arange(side) / side * n
    i, f = np.floor(at).astype(int) % n, at % 1
    f = f * f * (3 - 2 * f)
    rows = grid[i][:, i] * (1 - f)[None] + grid[i][:, (i + 1) % n] * f[None]
    next_rows = grid[(i + 1) % n][:, i] * (1 - f)[None] + grid[(i + 1) % n][:, (i + 1) % n] * f[None]
    return rows * (1 - f)[:, None] + next_rows * f[:, None]


def stone_picture(own, seed):
    """Grey rock with what the creature's own picture says of folds and hair, stains and lichen on it."""
    rng = np.random.default_rng(seed)
    if own is None:
        carved = np.zeros((SIDE, SIDE))
    else:
        own.scale(SIDE, SIDE)
        px = np.empty(SIDE * SIDE * 4, np.float32)
        own.pixels.foreach_get(px)
        light = px.reshape(SIDE, SIDE, 4)[..., :3] @ np.array([0.3, 0.59, 0.11])
        carved = np.clip((light - light.mean()) / (light.std() + 1e-3), -2, 2) * 0.055
    broad, fine = noise(rng, SIDE, 90), noise(rng, SIDE, 9)
    grain = rng.random((SIDE, SIDE))
    grey = 0.37 + carved + (broad - 0.5) * 0.16 + (fine - 0.5) * 0.10 + (grain - 0.5) * 0.07
    rgb = grey[..., None] * np.array([1.0, 1.0, 0.97])
    stain = np.clip((noise(rng, SIDE, 60) - 0.62) * 5, 0, 1)[..., None] * 0.55
    rgb = rgb * (1 - stain) + rgb * np.array([0.62, 0.56, 0.48]) * stain
    lichen = np.clip((noise(rng, SIDE, 26) - 0.74) * 8, 0, 1)[..., None] * 0.7
    rgb = rgb * (1 - lichen) + np.array([0.44, 0.48, 0.36]) * lichen
    image = bpy.data.images.new("stone", SIDE, SIDE)
    image.pixels.foreach_set(np.dstack([np.clip(rgb, 0, 1), np.ones((SIDE, SIDE))]).astype(np.float32).ravel())
    image.pack()
    return image


def load(file):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(file))
    meshes = [o for o in bpy.data.objects if o.type == "MESH" and o.find_armature()]
    return meshes, meshes[0].find_armature()


def pose(rig, clip, share):
    action = next(a for a in bpy.data.actions if a.name == clip or a.name.startswith(clip + "_" + rig.name))
    rig.animation_data_create()
    for track in rig.animation_data.nla_tracks:
        track.mute = True
    rig.animation_data.action = action
    if action.slots:
        rig.animation_data.action_slot = action.slots[0]
    first, last = action.frame_range
    at = first + (last - first) * share
    bpy.context.scene.frame_set(int(at), subframe=at % 1)


def own_picture(mesh):
    """The colour picture and the normal map of a creature's first material that has one."""
    for slot in mesh.material_slots:
        for node in slot.material.node_tree.nodes if slot.material else []:
            if node.type == "BSDF_PRINCIPLED" and node.inputs["Base Color"].links:
                back = node.inputs["Base Color"].links[0].from_node
                while back.type != "TEX_IMAGE" and any(i.links for i in back.inputs):
                    back = next(i for i in back.inputs if i.links).links[0].from_node
                bump = node.inputs["Normal"].links
                bump = bump[0].from_node.inputs["Color"].links if bump else []
                return back.image if back.type == "TEX_IMAGE" else None, bump[0].from_node.image if bump else None
    return None, None


def stone(picture, bumps):
    m = bpy.data.materials.new("stone")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    out = nodes["Principled BSDF"]
    out.inputs["Roughness"].default_value = 0.93
    colour = nodes.new("ShaderNodeTexImage")
    colour.image = picture
    links.new(colour.outputs["Color"], out.inputs["Base Color"])
    if bumps:
        bumps.scale(SIDE, SIDE)
        tex, bend = nodes.new("ShaderNodeTexImage"), nodes.new("ShaderNodeNormalMap")
        tex.image = bumps
        links.new(tex.outputs["Color"], bend.inputs["Color"])
        links.new(bend.outputs["Normal"], out.inputs["Normal"])
    return m


def only(thing):
    bpy.ops.object.select_all(action="DESELECT")
    thing.select_set(True)
    bpy.context.view_layer.objects.active = thing


def frozen(meshes):
    """The posed creature as one still mesh, its feet on the ground and its middle over the origin."""
    graph = bpy.context.evaluated_depsgraph_get()
    parts = []
    for m in meshes:
        still = bpy.data.objects.new(m.name + "_still", bpy.data.meshes.new_from_object(m.evaluated_get(graph)))
        still.matrix_world = m.matrix_world.copy()
        bpy.context.scene.collection.objects.link(still)
        parts.append(still)
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    figure = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return figure


def seat(figure):
    at = np.empty(len(figure.data.vertices) * 3, np.float32)
    figure.data.vertices.foreach_get("co", at)
    at = at.reshape(-1, 3)
    low, high = at.min(0), at.max(0)
    at -= [(low[0] + high[0]) / 2, (low[1] + high[1]) / 2, low[2]]
    figure.data.vertices.foreach_set("co", at.ravel())
    figure.data.update()


def thin(figure, tris):
    now = sum(len(p.vertices) - 2 for p in figure.data.polygons)
    if now > tris:
        only(figure)
        fewer = figure.modifiers.new("fewer", "DECIMATE")
        fewer.ratio = tris / now
        bpy.ops.object.modifier_apply(modifier="fewer")


# Tails that hang in the air behind a figure break off so far behind its middle (m): nobody walks into them.
TAILS = {"spear_guard": 0.45}


def break_tail(figure, behind):
    """Breaks off what reaches further back, with a rough face where it broke."""
    import bmesh

    shape = bmesh.new()
    shape.from_mesh(figure.data)
    all_of_it = list(shape.verts) + list(shape.edges) + list(shape.faces)
    cut = bmesh.ops.bisect_plane(shape, geom=all_of_it, plane_co=(0, behind, 0), plane_no=(0.25, 1, 0.3), clear_outer=True)
    edges = [e for e in cut["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
    bmesh.ops.remove_doubles(shape, verts=list({v for e in edges for v in e.verts}), dist=0.0005)
    edges = [e for e in edges if e.is_valid]
    bmesh.ops.contextual_create(shape, geom=edges)
    shape.to_mesh(figure.data)
    shape.free()


def outside_out(figure):
    """Turns round what a creature has inside out (the ram's left horn is a mirrored copy of the right one)."""
    import bmesh

    shape = bmesh.new()
    shape.from_mesh(figure.data)
    welded = {}
    for v in shape.verts:
        welded.setdefault(tuple(round(c, 4) for c in v.co), []).append(v)
    left = set(shape.verts)
    while left:
        piece, edge = [], [left.pop()]
        while edge:
            v = edge.pop()
            piece.append(v)
            near = [e.other_vert(v) for e in v.link_edges] + welded[tuple(round(c, 4) for c in v.co)]
            for w in near:
                if w in left:
                    left.remove(w)
                    edge.append(w)
        faces = {f for v in piece for f in v.link_faces if len(f.verts) == 3}
        middle = sum((v.co for v in piece), piece[0].co * 0) / len(piece)
        full = sum((f.verts[0].co - middle).dot((f.verts[1].co - middle).cross(f.verts[2].co - middle)) for f in faces) / 6
        size = max((v.co - middle).length for v in piece)
        if len(faces) > 200 and full < -0.02 * size**3:
            bmesh.ops.reverse_faces(shape, faces=list(faces))
            print("turned", len(faces), "faces round")
    shape.to_mesh(figure.data)
    shape.free()


def write(things, file, **more):
    bpy.ops.object.select_all(action="DESELECT")
    for t in things:
        t.select_set(True)
    file.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(file), use_selection=True, export_image_format="JPEG", export_image_quality=88, **more)
    print("wrote", file.name, file.stat().st_size // 1024, "KB")


def figure(name, seed):
    file, clip, share = FIGURES[name]
    meshes, rig = load(file)
    pose(rig, clip, share)
    picture, bumps = own_picture(meshes[0])
    body = frozen(meshes)
    if picture is None:
        only(body)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(island_margin=0.01)
        bpy.ops.object.mode_set(mode="OBJECT")
    body.data.materials.clear()
    body.data.materials.append(stone(stone_picture(picture, seed), bumps))
    thin(body, TRIS)
    outside_out(body)
    seat(body)
    if name in TAILS:
        break_tail(body, TAILS[name])
    body.name = f"stone_{name}"
    write([body], OUT / f"stone_{name}.glb", export_animations=False, export_skins=False)


def cap(body, colour):
    """Closes the open neck with a cap that glows."""
    only(body)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="DESELECT")
    bpy.ops.mesh.select_mode(type="VERT")
    bpy.ops.mesh.select_non_manifold()
    before = len(body.data.polygons)
    bpy.ops.mesh.edge_face_add()
    bpy.ops.object.mode_set(mode="OBJECT")
    glow = bpy.data.materials.new("glow")
    glow.use_nodes = True
    out = glow.node_tree.nodes["Principled BSDF"]
    out.inputs["Base Color"].default_value = (*colour, 1)
    out.inputs["Emission Color"].default_value = (*colour, 1)
    out.inputs["Emission Strength"].default_value = 3.0
    body.data.materials.append(glow)
    for face in list(body.data.polygons)[before:]:
        face.material_index = len(body.data.materials) - 1


def headless():
    """The golem that lost its head, and the head it lost."""
    import bmesh

    file = CREATURES / "creature_star_ash_titan.glb"
    for keep_head in (False, True):
        meshes, rig = load(file)
        body = meshes[0]
        head = {g.index for g in body.vertex_groups if g.name.lower().startswith(("head", "jaw"))}
        assert head, [g.name for g in body.vertex_groups]
        share = [sum(g.weight for g in v.groups if g.group in head) for v in body.data.vertices]
        shape = bmesh.new()
        shape.from_mesh(body.data)
        shape.verts.ensure_lookup_table()
        away = [v for v in shape.verts if (share[v.index] > 0.5) != keep_head]
        bmesh.ops.delete(shape, geom=away, context="VERTS")
        shape.to_mesh(body.data)
        shape.free()
        cap(body, (0.25, 1.0, 0.55))
        if keep_head:
            still = frozen([body])
            thin(still, TRIS)
            seat(still)
            write([still], OUT / "golem_head.glb", export_animations=False, export_skins=False)
        else:
            things = [body, rig]
            write(things, CREATURES / "creature_star_ash_headless.glb", export_animations=True, export_animation_mode="ACTIONS")


def warm(file, colour):
    """Colours what glows in a .glb: Blender writes a glowing picture as it is, white panes stay white."""
    import json

    raw = file.read_bytes()
    size = int.from_bytes(raw[12:16], "little")
    head = json.loads(raw[20 : 20 + size])
    for material in head["materials"]:
        if "emissiveTexture" in material:
            material["emissiveFactor"] = list(colour)
    text = json.dumps(head, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    rest = raw[20 + size :]
    total = 20 + len(text) + len(rest)
    file.write_bytes(raw[:8] + total.to_bytes(4, "little") + len(text).to_bytes(4, "little") + raw[16:20] + text + rest)


def lamp():
    """The panes of the street's lamp glow: what looks sideways, close round the top of the post."""
    from mathutils import Vector

    file = OUT / "prop_fallen_street.glb"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(file))
    street = next(o for o in bpy.data.objects if o.type == "MESH")
    only(street)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    top = max((v.co for v in street.data.vertices), key=lambda at: at.z)
    while len(street.data.materials) > 1:
        street.data.materials.pop()
    lit = street.data.materials[0].copy()
    out = next(n for n in lit.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    for link in list(out.inputs["Base Color"].links):
        lit.node_tree.links.new(link.from_socket, out.inputs["Emission Color"])
    out.inputs["Emission Strength"].default_value = 14.0
    street.data.materials.append(lit)
    panes = 0
    for face in street.data.polygons:
        off = face.center - top
        pane = -1.45 < off.z < -0.62 and Vector((off.x, off.y)).length < 0.42 and abs(face.normal.z) < 0.45
        face.material_index = int(pane)
        panes += pane
    assert panes, "no panes found"
    print("panes", panes)
    write([street], file, export_animations=False)
    warm(file, (1.0, 0.5, 0.16))


if __name__ == "__main__":
    wanted = sys.argv[1:]
    if "lamp" in wanted:
        lamp()
    if not wanted or "headless" in wanted:
        headless()
    for seed, name in enumerate(FIGURES):
        if not wanted or any(w in name for w in wanted):
            figure(name, 100 + seed)

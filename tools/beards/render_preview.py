#!/usr/bin/env python3
"""Headless Blender Cycles studio portrait close-up renderer for Solvane beard QA.

Mounts each generated beard .glb onto its actual people character.glb head (with realistic
hair dye tint, studio 3-point portrait lighting, and optional mouthOpen morph test), and
composites crisp 4-angle inspection sheets (front, 3/4 left, 3/4 right, side profile) into
/tmp/beard_gallery/shots/.

Run with headless Blender Python:
  /tmp/bpyenv/bin/python tools/beards/render_preview.py --stage /tmp/beard_gallery/stage --out /tmp/beard_gallery/shots
"""

from __future__ import annotations

import argparse
import json
import math
import os
import sys
from pathlib import Path
import numpy as np
import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from textures import write_png


def _srgb_hex_to_linear(hex_str: str) -> tuple[float, float, float]:
    h = hex_str.lstrip("#")
    out = []
    for i in (0, 2, 4):
        x = int(h[i : i + 2], 16) / 255.0
        lin = x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4
        out.append(float(lin))
    return (out[0], out[1], out[2])


def _reset_scene(samples: int = 32, res: int = 512) -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transparent_max_bounces = 64
    scene.render.resolution_x = res
    scene.render.resolution_y = res
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Punchy"
    scene.view_settings.exposure = 0.15

    # Clean dark studio backdrop
    world = bpy.data.worlds.new("StudioWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.045, 0.052, 0.068, 1.0)
        bg.inputs["Strength"].default_value = 0.55


def _setup_studio_lights(center: Vector, scale_h: float) -> None:
    """Three-point portrait studio lighting scaled proportionally to the character's head."""
    r = scale_h * 4.5
    specs = [
        # Warm key light 35 deg front-right & slightly above
        ("KeyLight", (center.x + 0.72 * r, center.y - 0.85 * r, center.z + 0.55 * r), (1.0, 0.94, 0.86), 55.0 * (scale_h / 0.25) ** 2, 0.9 * scale_h),
        # Cool soft fill light front-left
        ("FillLight", (center.x - 0.95 * r, center.y - 0.65 * r, center.z + 0.15 * r), (0.78, 0.88, 1.0), 22.0 * (scale_h / 0.25) ** 2, 1.4 * scale_h),
        # Crisp warm rim/kicker light behind-left to pop sculpted hair lock silhouettes & bronze clasps
        ("RimLight", (center.x - 0.65 * r, center.y + 0.88 * r, center.z + 0.65 * r), (1.0, 0.92, 0.78), 48.0 * (scale_h / 0.25) ** 2, 0.7 * scale_h),
    ]
    for name, loc, col, energy, sz in specs:
        ld = bpy.data.lights.new(name, type="AREA")
        ld.energy = energy
        ld.color = col
        ld.size = sz
        lo = bpy.data.objects.new(name, ld)
        bpy.context.collection.objects.link(lo)
        lo.location = Vector(loc)
        direction = center - lo.location
        lo.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def _import_glb(path: Path) -> list[bpy.types.Object]:
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(path))
    added = [o for o in bpy.data.objects if o not in before]
    kept: list[bpy.types.Object] = []
    for o in added:
        # glTF importer creates unparented dummy Icosphere bone shapes at origin that occlude the camera!
        if o.type == "MESH" and o.name.startswith("Icosphere") and len(o.material_slots) == 0:
            bpy.data.objects.remove(o, do_unlink=True)
            continue
        kept.append(o)
    return kept


def _attach_to_skeleton(part_objs: list[bpy.types.Object], char_arm: bpy.types.Object) -> None:
    """Re-bind attached hair/beard meshes to character.glb's armature (matching Engine::attach_meshes)."""
    for o in part_objs:
        if o.type == "MESH":
            o.parent = char_arm
            o.matrix_parent_inverse.identity()
            for mod in o.modifiers:
                if mod.type == "ARMATURE":
                    mod.object = char_arm
    for o in list(part_objs):
        if o.type == "ARMATURE" and o != char_arm:
            bpy.data.objects.remove(o, do_unlink=True)


def _apply_hair_tint(objs: list[bpy.types.Object], target_hex: str, base_hair_hex: str) -> None:
    """Apply Solvane-equivalent hair dye tint to hair/beard materials, leaving beard_clasp untinted!"""
    want = _srgb_hex_to_linear(target_hex)
    own = _srgb_hex_to_linear(base_hair_hex)
    k = [min(want[c] / max(own[c], 0.008), 48.0) for c in range(3)]

    seen_mats = set()
    for o in objs:
        if o.type != "MESH":
            continue
        for slot in o.material_slots:
            mat = slot.material
            if not mat or mat.name in seen_mats or not mat.use_nodes:
                continue
            mlow = mat.name.lower()
            if "clasp" in mlow:
                continue
            if not any(mlow.startswith(p) for p in ("beard", "hair", "eyebrows", "mustache", "scalp")):
                continue
            seen_mats.add(mat.name)
            nt = mat.node_tree
            bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if not bsdf:
                continue
            bc_in = bsdf.inputs["Base Color"]
            if bc_in.is_linked:
                src_socket = bc_in.links[0].from_socket
                nt.links.remove(bc_in.links[0])
                mul = nt.nodes.new("ShaderNodeMix")
                mul.data_type = "RGBA"
                mul.blend_type = "MULTIPLY"
                mul.inputs["Factor"].default_value = 1.0
                mul.inputs[7].default_value = (k[0], k[1], k[2], 1.0)
                nt.links.new(src_socket, mul.inputs[6])
                nt.links.new(mul.outputs[2], bc_in)
            if "card" in mlow:
                mat.blend_method = "BLEND"


def _set_shape_key(objs: list[bpy.types.Object], name: str, value: float) -> None:
    for o in objs:
        if o.type == "MESH" and o.data.shape_keys and name in o.data.shape_keys.key_blocks:
            o.data.shape_keys.key_blocks[name].value = value


def _head_frame(char_objs: list[bpy.types.Object]) -> tuple[Vector, float]:
    """Compute Blender-space (+Z up, -Y forward) portrait framing center & head height from head mesh."""
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    pts = []
    for o in char_objs:
        if o.type != "MESH":
            continue
        head_slots = {i for i, s in enumerate(o.material_slots) if s.material and s.material.name == "head"}
        if not head_slots:
            continue
        eo = o.evaluated_get(dg)
        mesh = eo.data
        m = eo.matrix_world
        v_ids = set()
        for poly in mesh.polygons:
            if poly.material_index in head_slots:
                v_ids.update(poly.vertices)
        for vi in v_ids:
            pts.append(m @ mesh.vertices[vi].co)
    arr = np.array([[p.x, p.y, p.z] for p in pts], dtype=np.float32)
    z_min, z_max = float(arr[:, 2].min()), float(arr[:, 2].max())
    h = z_max - z_min
    center = Vector((float(arr[:, 0].mean()), float(arr[:, 1].mean()) - 0.14 * h, z_min + 0.48 * h))
    return center, h


def _render_view_array(cam_obj: bpy.types.Object, target: Vector, dist: float, yaw_deg: float, pitch_deg: float, tmp_png: Path) -> np.ndarray:
    """Render one view and return HxWx3 uint8 array."""
    yr = math.radians(yaw_deg)
    pr = math.radians(pitch_deg)
    offset = Vector((
        dist * math.cos(pr) * math.sin(yr),
        -dist * math.cos(pr) * math.cos(yr),
        dist * math.sin(pr),
    ))
    cam_obj.location = target + offset
    direction = target - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.render.filepath = str(tmp_png)
    bpy.ops.render.render(write_still=True)
    img = bpy.data.images.load(str(tmp_png))
    w, h = img.size[0], img.size[1]
    px = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(img)
    rgb = np.clip(px[::-1, :, :3] * 255.0 + 0.5, 0, 255).astype(np.uint8)
    return rgb


def render_4view_sheet(
    repo: Path,
    people: str,
    beard_glb: Path,
    out_png: Path,
    hair_hex: str,
    hair_glb: Path | None = None,
    mouth_open: float = 0.0,
    samples: int = 28,
    tile_res: int = 448,
    long_beard: bool = False,
) -> None:
    _reset_scene(samples=samples, res=tile_res)
    pdir = repo / "assets" / "metahuman" / "peoples" / people
    look = json.loads((pdir / "look.json").read_text())
    base_hair_hex = look.get("colours", {}).get("hair", "#5a3f26")

    char_objs = _import_glb(pdir / "character.glb")
    char_arm = next(o for o in char_objs if o.type == "ARMATURE")
    beard_objs = _import_glb(beard_glb)
    _attach_to_skeleton(beard_objs, char_arm)
    extra_objs: list[bpy.types.Object] = []
    eyebrow_id = look.get("default", {}).get("eyebrows")
    if eyebrow_id:
        for h in look.get("hair", []):
            if h["id"] == eyebrow_id:
                eo = _import_glb(pdir / h["file"])
                _attach_to_skeleton(eo, char_arm)
                extra_objs.extend(eo)
                break
    if hair_glb and hair_glb.is_file():
        eo = _import_glb(hair_glb)
        _attach_to_skeleton(eo, char_arm)
        extra_objs.extend(eo)
    else:
        def_hair = look.get("default", {}).get("hair")
        if def_hair:
            for h in look.get("hair", []):
                if h["id"] == def_hair:
                    eo = _import_glb(pdir / h["file"])
                    _attach_to_skeleton(eo, char_arm)
                    extra_objs.extend(eo)
                    break

    all_objs = list(bpy.data.objects)
    _apply_hair_tint(all_objs, hair_hex, base_hair_hex)

    # Apply faces.json default lips.fullness so we verify lip clearance in Solvane's real default pose!
    faces_path = repo / "data" / "looks" / "faces.json"
    if faces_path.is_file():
        race = people.split("-")[0]
        lips_off = float(json.loads(faces_path.read_text()).get("people", {}).get(race, {}).get("lips.fullness", 0.0))
        if abs(lips_off) > 1e-4:
            _set_shape_key(all_objs, "face:lips.fullness", lips_off)
    if mouth_open > 0.0:
        _set_shape_key(all_objs, "mouthOpen", mouth_open)

    center, head_h = _head_frame(char_objs)
    if long_beard:
        center.z -= 0.16 * head_h
    _setup_studio_lights(center, head_h)

    cam_data = bpy.data.cameras.new("Cam")
    cam_data.lens = 75.0
    cam_obj = bpy.data.objects.new("Cam", cam_data)
    bpy.context.collection.objects.link(cam_obj)
    bpy.context.scene.camera = cam_obj

    dist = head_h * (2.65 if long_beard else 2.20)
    tmp_png = out_png.parent / f"_tmp_{out_png.stem}.png"

    # 4 angles: Front, 3/4 Right, 3/4 Left, Side Profile
    angles = [
        (0.0, 2.0),
        (36.0, 3.0),
        (-36.0, 3.0),
        (78.0, 2.0),
    ]
    tiles = [_render_view_array(cam_obj, center, dist, yaw, pitch, tmp_png) for yaw, pitch in angles]
    if tmp_png.exists():
        tmp_png.unlink()

    # Compose 2x2 high-res grid with subtle 4px slate divider
    pad = 4
    sheet = np.full((tile_res * 2 + pad, tile_res * 2 + pad, 3), 24, dtype=np.uint8)
    sheet[0:tile_res, 0:tile_res] = tiles[0]
    sheet[0:tile_res, tile_res + pad :] = tiles[1]
    sheet[tile_res + pad :, 0:tile_res] = tiles[2]
    sheet[tile_res + pad :, tile_res + pad :] = tiles[3]
    out_png.parent.mkdir(parents=True, exist_ok=True)
    write_png(out_png, sheet)
    print(f"Rendered {out_png} ({sheet.shape[1]}x{sheet.shape[0]})")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[2])
    ap.add_argument("--stage", type=Path, required=True, help="Directory with <people>/hair/<style>.glb")
    ap.add_argument("--out", type=Path, default=Path("/tmp/beard_gallery/shots"))
    ap.add_argument("--samples", type=int, default=24)
    ap.add_argument("--res", type=int, default=448)
    ap.add_argument("--only", nargs="*", default=None, help="Filter shot names")
    args = ap.parse_args()

    # Complete gallery covering ALL 10 styles, cross-people fit checks, mouthOpen test, and legacy comparison!
    jobs = [
        # All 4 Dwarven styles on dwarf-m (copper-red & dark chestnut)
        ("01_dwarf_m_TwinBraids", "dwarf-m", args.stage / "dwarf-m/hair/Beard_Dwarf_TwinBraids.glb", "#8c3b19", True, 0.0),
        ("02_dwarf_m_RoyalRinged", "dwarf-m", args.stage / "dwarf-m/hair/Beard_Dwarf_RoyalRinged.glb", "#6b240f", True, 0.0),
        ("03_dwarf_m_Forked", "dwarf-m", args.stage / "dwarf-m/hair/Beard_Dwarf_Forked.glb", "#8c3b19", True, 0.0),
        ("04_dwarf_m_FullSculpted", "dwarf-m", args.stage / "dwarf-m/hair/Beard_Dwarf_FullSculpted.glb", "#5c3317", True, 0.0),
        # Cross-people dwarven checks (dwarf-f & giantkin-m)
        ("05_dwarf_f_TwinBraids", "dwarf-f", args.stage / "dwarf-f/hair/Beard_Dwarf_TwinBraids.glb", "#a34e21", True, 0.0),
        ("06_giantkin_m_TwinBraids", "giantkin-m", args.stage / "giantkin-m/hair/Beard_Dwarf_TwinBraids.glb", "#8c8a85", True, 0.0),
        # All 4 Aristocratic styles on human-m & umbral-m
        ("07_human_m_VanDyke", "human-m", args.stage / "human-m/hair/Beard_Noble_VanDyke.glb", "#452d1d", False, 0.0),
        ("08_human_m_RoyalPointed", "human-m", args.stage / "human-m/hair/Beard_Noble_RoyalPointed.glb", "#4d321f", False, 0.0),
        ("09_human_m_Imperial", "human-m", args.stage / "human-m/hair/Beard_Noble_Imperial.glb", "#54351e", False, 0.0),
        ("10_human_m_Tailored", "human-m", args.stage / "human-m/hair/Beard_Noble_Tailored.glb", "#4a301e", False, 0.0),
        ("11_umbral_m_VanDyke_silver", "umbral-m", args.stage / "umbral-m/hair/Beard_Noble_VanDyke.glb", "#d1d6e0", False, 0.0),
        # Classic styles on halfling-m, human-m, orc-m
        ("12_halfling_m_MuttonChops", "halfling-m", args.stage / "halfling-m/hair/Beard_Classic_MuttonChops.glb", "#856640", False, 0.0),
        ("13_human_m_Chinstrap", "human-m", args.stage / "human-m/hair/Beard_Classic_Chinstrap.glb", "#452d1d", False, 0.0),
        ("14_orc_m_Forked", "orc-m", args.stage / "orc-m/hair/Beard_Dwarf_Forked.glb", "#2d231c", True, 0.0),
        # Morph test: mouthOpen = 0.85 on human-m VanDyke (verifies mustache stays on upper lip, goatee opens with jaw!)
        ("15_human_m_VanDyke_mouthOpen", "human-m", args.stage / "human-m/hair/Beard_Noble_VanDyke.glb", "#452d1d", False, 0.85),
        # Legacy comparison: Beard_L_Full on dwarf-m (same framing & lighting as 01/04!)
        ("16_legacy_dwarf_m_Beard_L_Full", "dwarf-m", args.repo / "assets/metahuman/peoples/dwarf-m/hair/Beard_L_Full.glb", "#8c3b19", True, 0.0),
    ]

    for name, people, glb_path, col, is_long, mo in jobs:
        if args.only and not any(o in name for o in args.only):
            continue
        if not glb_path.is_file():
            print(f"Skipping {name}: missing {glb_path}")
            continue
        render_4view_sheet(
            repo=args.repo,
            people=people,
            beard_glb=glb_path,
            out_png=args.out / f"{name}.png",
            hair_hex=col,
            mouth_open=mo,
            samples=args.samples,
            tile_res=args.res,
            long_beard=is_long,
        )


if __name__ == "__main__":
    main()

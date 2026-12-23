"""Item icons from the held models themselves: one per base and metal.

    <bpy python> tools/icons/render_item_icons.py [--only base ...] [--jobs 4]

Each model of data/looks/items.json `held` (all but the instruments, whose icons are painted) is
rendered in studio light, laid across tools/icons/ground.webp with a shadow, and written to
game/ui/icons/items/<base>_t<tier>.webp (256 px). Runs on Blender as a Python module.
"""

import argparse, json, math, os, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SIDE = 384
# How a base lies: its turns (about its own length, toward the eye, in the picture; degrees), copies
# fanned out, and its size: 1 fills the picture, more keeps the business end and lets the rest run out.
LIE = {"yaw": 90, "pitch": 0, "tilt": 45, "size": 0.92, "fan": [0]}
POSES = {
    "spear": {"size": 2.1},
    "polearm": {"size": 1.75},
    "staff": {"size": 1.6},
    "scythe": {"size": 1.2},
    "quarterstaff": {"size": 1.4},
    "greataxe": {"size": 1.3},
    "maul": {"size": 1.25},
    "greatsword": {"size": 1.05},
    "tonfa": {"tilt": 25},
    "buckler": {"yaw": 18, "tilt": 0, "size": 0.86},
    "kite_shield": {"yaw": 22, "tilt": 8, "size": 0.92},
    "tower_shield": {"yaw": 24, "tilt": 8},
    "crossbow": {"yaw": 0, "pitch": 80, "tilt": 225},
    "light_crossbow": {"yaw": 0, "pitch": 80, "tilt": 225},
    "fist_wraps": {"yaw": 60, "tilt": 30, "size": 0.8},
    "throwing_knives": {"fan": [-26, 26, 0]},
    "throwing_axes": {"fan": [18, -18]},
    "shuriken": {"fan": [0, 20], "tilt": 0, "size": 0.84},
}


def shoot(jobs):
    """Renders each (glb, pose, png) in one Blender scene."""
    import bpy
    from mathutils import Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 32
    sc.cycles.use_denoising = True
    sc.cycles.max_bounces = 3
    sc.render.film_transparent = True
    sc.render.resolution_x = sc.render.resolution_y = SIDE
    sc.render.threads_mode = "FIXED"
    sc.render.threads = 1
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.look = "AgX - Medium High Contrast"
    sc.view_settings.exposure = -0.7
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    sc.collection.objects.link(cam)
    sc.camera = cam
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 1
    cam.location = (0, -5, 0)
    cam.rotation_euler = (math.radians(90), 0, 0)
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.5, 0.55, 0.65, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.7
    for power, turn, colour in (
        (5, (50, 0, -35), (1, 0.93, 0.82)),
        (2.2, (-50, 0, 50), (0.75, 0.85, 1)),
        (3, (80, 0, 25), (1, 1, 1)),
    ):
        sun = bpy.data.lights.new("s", "SUN")
        sun.energy = power
        sun.angle = 0.5
        sun.color = colour
        o = bpy.data.objects.new("s", sun)
        o.rotation_euler = [math.radians(a) for a in turn]
        sc.collection.objects.link(o)
    for glb, pose, png in jobs:
        p = {**LIE, **pose}
        before = set(sc.objects)
        bpy.ops.import_scene.gltf(filepath=glb)
        new = [o for o in sc.objects if o not in before]
        meshes = [o for o in new if o.type == "MESH"]
        turn = Matrix.Rotation(math.radians(p["pitch"]), 4, "X") @ Matrix.Rotation(
            math.radians(p["yaw"]), 4, "Z"
        )
        # The item's length is up its Z; tilted, its business end is in the upper left.
        lies = [
            (
                o,
                Matrix.Translation((0, -0.12 * i, 0))
                @ Matrix.Rotation(math.radians(-(p["tilt"] + fan)), 4, "Y")
                @ turn
                @ o.matrix_world,
            )
            for i, fan in enumerate(p["fan"])
            for o in meshes
        ]
        seen = [m @ v.co for o, m in lies for v in o.data.vertices]
        lo, hi = ([f(q[i] for q in seen) for i in (0, 2)] for f in (min, max))
        scale = p["size"] / max(hi[0] - lo[0], hi[1] - lo[1])
        if p["size"] > 1:
            at = (-0.46 - lo[0] * scale, 0, 0.46 - hi[1] * scale)
        else:
            at = (-(lo[0] + hi[0]) / 2 * scale, 0, -(lo[1] + hi[1]) / 2 * scale)
        copies = []
        for o, m in lies:
            c = o.copy()
            sc.collection.objects.link(c)
            c.parent = None
            copies.append(c)
            c.matrix_world = Matrix.Translation(at) @ Matrix.Scale(scale, 4) @ m
        for o in new:
            bpy.data.objects.remove(o)
        sc.render.image_settings.file_format = "PNG"
        sc.render.image_settings.color_mode = "RGBA"
        sc.render.filepath = png
        bpy.ops.render.render(write_still=True)
        for c in copies:
            bpy.data.objects.remove(c)
        bpy.ops.outliner.orphans_purge(do_recursive=True)


def lay(png, ground, out):
    """The render over the painted ground, with its shadow."""
    from PIL import Image, ImageChops, ImageFilter

    item = Image.open(png).convert("RGBA")
    a = item.getchannel("A")
    soft = ImageChops.offset(a, 9, 12).filter(ImageFilter.GaussianBlur(9)).point(lambda v: int(v * 0.75))
    page = ground.copy()
    page.paste((4, 4, 6), (0, 0), soft)
    page.paste(item, (0, 0), a)
    page.resize((256, 256), Image.LANCZOS).save(out, "WEBP", quality=86, method=6)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--tiers", nargs="*", type=int, default=[1, 2, 3, 4, 5, 6])
    ap.add_argument("--out", default=str(ROOT / "game/ui/icons/items"))
    ap.add_argument("--part")
    a = ap.parse_args()
    if a.part:
        return shoot(json.loads(a.part))
    from PIL import Image

    bases = json.loads((ROOT / "data/looks/items.json").read_text())["held"]["bases"]
    tmp = tempfile.TemporaryDirectory()
    todo = []
    for base, h in bases.items():
        if h["model"].startswith("instrument_") or (a.only and base not in a.only):
            continue
        todo += [
            (
                str(ROOT / f"game/assets/items/{h['model']}_t{t}.glb"),
                POSES.get(base, {}),
                f"{tmp.name}/{base}_t{t}.png",
            )
            for t in a.tiers
        ]
    parts = [
        subprocess.Popen(
            [sys.executable, __file__, "--part", json.dumps(todo[i :: a.jobs])], stdout=subprocess.DEVNULL
        )
        for i in range(a.jobs)
        if todo[i :: a.jobs]
    ]
    if any(p.wait() for p in parts):
        sys.exit("a render failed")
    ground = Image.open(ROOT / "tools/icons/ground.webp").convert("RGB").resize((SIDE, SIDE), Image.LANCZOS)
    for _, _, png in todo:
        lay(png, ground, Path(a.out) / f"{Path(png).stem}.webp")
    print(f"{len(todo)} icons")


if __name__ == "__main__":
    main()

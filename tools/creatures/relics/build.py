"""Write the relic expedition specs to an AssetGenerator checkout, inspect or bake."""

import argparse
import io
import json
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from brakk import brakk
from fang import guard, priestess, ssketh
from PIL import Image
from recipe import key

HERE = Path(__file__).resolve().parent
DEST = HERE.parents[2] / "game/assets/creatures"


def ground(spec, path):
    """Solve vertical root motion from the actual skinned silhouette on the floor.

    This keeps the weight on the feet during a step and lets a collapsing animal
    roll onto a shoulder, a hip or the outside of its coil without burying it.
    """
    from assetkit.skinning import deform
    from blender.generators.prop_assembly import build
    from blender.lib.spec import parse_spec

    asset = build(parse_spec(spec, path))
    part = asset.parts[0]
    vertices = np.asarray(part.mesh.vertices)
    for clip in asset.clips:
        frames = clip.frames
        steps = len(frames) if clip.loop else len(frames) - 1
        z = [float(deform(vertices, part.skin, f)[:, 2].min()) for f in frames]
        if max(map(abs, z)) < 0.001:
            continue
        keys = [key(i / steps, move=[0, 0, -v]) for i, v in enumerate(z)]
        spec["params"]["rig"]["clips"][clip.name]["motions"].append(dict(keys=dict(ease="linear", at=keys)))


def install(source):
    sys.path.insert(0, str(HERE.parents[1] / "animals"))
    from coats import image_bytes, read_glb

    doc, binary = read_glb(source)
    if not {"Idle", "Walk", "Run", "Attack", "Death"} <= {c["name"] for c in doc["animations"]}:
        raise ValueError(f"{source} is missing a required clip")
    for i, image in enumerate(doc["images"]):
        tex = Image.open(io.BytesIO(image_bytes(doc, binary, i)))
        if (
            image["mimeType"] not in ("image/png", "image/jpeg")
            or max(tex.size) > 512
            or tex.mode not in ("RGB", "RGBA")
        ):
            raise ValueError(f"{source} has an unsupported texture {tex.mode} {tex.size}")
    shutil.copyfile(source, DEST / source.name)


def main():
    models = {make.__name__: make for make in [brakk, ssketh, priestess, guard]}
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--ag", required=True, type=Path)
    cli.add_argument("--generate", action="store_true", help="Export and install the GLB after inspection")
    cli.add_argument("models", nargs="*", help=", ".join(models))
    args = cli.parse_args()
    ag = args.ag.resolve()
    sys.path.insert(0, str(ag))
    if unknown := set(args.models) - models.keys():
        cli.error("unknown creatures " + ", ".join(sorted(unknown)))
    for name in args.models or models:
        model = models[name]()
        path = ag / "assets/specs" / (model.name + ".json")
        spec = json.loads(json.dumps(model.spec()))
        ground(spec, path)
        path.write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")
        cmd = [sys.executable, "-B", "tools/ag.py"]
        subprocess.run(cmd + ["look", model.name], cwd=ag, check=True)
        if args.generate:
            subprocess.run(cmd + ["generate", model.name, "--no-preview"], cwd=ag, check=True)
            install(ag / "assets/out" / (model.name + ".glb"))


if __name__ == "__main__":
    main()

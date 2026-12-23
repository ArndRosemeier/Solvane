#!/usr/bin/env python3
"""Draws held items with the image model (Meta Muse through OpenRouter): the item on a pink sheet and
its metal mask, `<name>.webp` and `<name>_m.webp`.

    python3 tools/items/drawn/draw.py [name ...] [--mask] [--out DIR]

`name` is one of designs.json (`longsword_t3`); all of them by default. `--mask` makes only the mask
again. Look at every drawing before make.py: the view must be flat and the outline whole."""


import argparse
import concurrent.futures as cf
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).parent
OR = "/mnt/project-files/tools/openrouter/or.py"
M = "meta/muse-image-2"
B = (
    "Product reference of ONE single fantasy game weapon for a 3D artist: exact orthographic front elevation, perfectly flat even shadowless studio lighting, no cast shadow, "
    "no perspective, plain uniform flat background of pure magenta pink (#E040D0), no pink light on the object, the whole object in frame with a small margin, sharp focus, hyper detailed realistic worn materials, "
    "gritty grounded high fantasy, no text, no labels, no hand, no scabbard, no stand. "
)
H = "The weapon lies exactly horizontal along the middle of the picture, handle end at the left, business end at the right. "
K = (
    "Recolour this exact picture into a material mask, same size, same position, every outline kept exactly: every METAL part (iron, steel, bronze, brass, silver, wire, rivets) becomes flat pure white, "
    "every other part (wood, leather, cloth, cord, bone, horn, paint, gems, feathers) becomes flat pure black, the pink background stays flat pure pink. No shading, no texture, no outlines, only these three flat colours."
)


def go(n, p, size, ref=None):
    a = ["python3", OR, "image", p, "--model", M, "--size", size, "--out", f"{OUT}/{n}.png"] + (
        ["--ref", str(ref)] if ref else []
    )
    for t in range(3):
        r = subprocess.run(a, capture_output=True, text=True)
        if r.returncode == 0:
            return Path(r.stdout.strip().splitlines()[-1])
    print(n, "FAILED", r.stderr[-300:])
    return None


def one(n, d, mask_only):
    size = d.get("size", "1920x640")
    if not mask_only:
        f = go(n, B + ("" if d.get("free") else H) + d["prompt"], size)
    else:
        f = OUT / f"{n}.webp"
    if f and not d.get("no_mask"):
        go(n + "_m", K, size, f)
    print(n, "ok", flush=True)


ap = argparse.ArgumentParser()
ap.add_argument("names", nargs="*")
ap.add_argument("--mask", action="store_true")
ap.add_argument("--out", type=Path, default=Path("/mnt/project-files/weapons-fx-polish/drawings"))
args = ap.parse_args()
OUT = args.out
D = json.loads((HERE / "designs.json").read_text())
with cf.ThreadPoolExecutor(8) as ex:
    list(ex.map(lambda n: one(n, D[n], args.mask), args.names or D))

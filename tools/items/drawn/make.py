#!/usr/bin/env python3
"""Builds held items from their drawings into game/assets/items.

    python3 tools/items/drawn/make.py [name ...] [--drawings DIR] [--out DIR] [--jobs 4] [--maps]

`name` is `<model>_t<metal>` (`longsword_t3`, without `weapon_`); all of recipes.json by default
(192 items, about 5 minutes on 4 cores). recipes.json: `metals` (light and roughness of each of the
six materials), `bases` (kind of form, length, grip), `items` (what one item needs of its own) and
`marks` (grip marks, metres). `--maps` writes each item's maps beside it as one picture.
Needs numpy, scipy, Pillow and meshoptimizer.
"""
import argparse
import json
import os
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

os.environ.setdefault("OMP_NUM_THREADS", "1")
HERE = Path(__file__).parent
GAME = HERE.parents[2] / "game/assets/items"
RECIPES = json.loads((HERE / "recipes.json").read_text())


def recipe(name):
    base, tier = name.rsplit("_t", 1)
    metal = RECIPES["metals"][tier]
    r = {**metal, **RECIPES["bases"][base], **RECIPES["items"].get(name, {}), "marks": RECIPES["marks"][base]}
    for part in ("stock", "prod"):
        if part in r:
            r[part] = {**metal, **r[part]}
    return r


def build(name, drawings, out, maps):
    import numpy as np
    from PIL import Image

    import shape

    baked = shape.make(name, recipe(name), drawings, out)
    if maps:
        sheet = [(np.clip(a, 0, 1) * 255).astype("uint8") for a in (*baked[:2], baked[2] * 0.5 + 0.5)]
        Image.fromarray(np.concatenate(sheet, 1)).save(out / f"weapon_{name}_maps.jpg")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("names", nargs="*")
    ap.add_argument("--drawings", type=Path, default=Path("/mnt/project-files/weapons-fx-polish/drawings"))
    ap.add_argument("--out", type=Path, default=GAME)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--maps", action="store_true")
    a = ap.parse_args()
    names = a.names or [f"{b}_t{t}" for b in RECIPES["bases"] for t in RECIPES["metals"]]
    with ProcessPoolExecutor(a.jobs) as pool:
        for done in [pool.submit(build, n, a.drawings, a.out, a.maps) for n in names]:
            done.result()


if __name__ == "__main__":
    main()

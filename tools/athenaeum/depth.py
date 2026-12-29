#!/usr/bin/env python3
"""How near every spot of a picture of the Grand Athenaeum is: writes
`<id>.depth.jpg` beside `<id>.jpg`, white near and black far, for every picture
that has none yet. The game pushes the paint back into the wall by it when the
picture wakes (game/src/pictures.rs).

    python3 tools/athenaeum/depth.py            # what is missing
    python3 tools/athenaeum/depth.py --again barrow_hill

Needs FAL_AI_KEY (Depth Anything v2 at fal.ai, about 0.1 cent a picture),
Pillow and numpy."""
import argparse
import base64
import io
import json
import os
import pathlib
import urllib.request

import numpy as np
from PIL import Image

MODEL = "https://fal.run/fal-ai/image-preprocessors/depth-anything/v2"
PICTURES = pathlib.Path(__file__).resolve().parents[2] / "game/assets/props/athenaeum"


def ask(picture: pathlib.Path) -> Image.Image:
    data = base64.b64encode(picture.read_bytes()).decode()
    request = urllib.request.Request(
        MODEL,
        data=json.dumps({"image_url": "data:image/jpeg;base64," + data}).encode(),
        headers={"Authorization": "Key " + os.environ["FAL_AI_KEY"], "Content-Type": "application/json"},
    )
    answer = json.loads(urllib.request.urlopen(request, timeout=120).read())
    return Image.open(io.BytesIO(urllib.request.urlopen(answer["image"]["url"], timeout=60).read()))


def main() -> None:
    args = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args.add_argument("--again", nargs="*", default=[], help="ids to make anew")
    again = args.parse_args().again
    for picture in sorted(PICTURES.rglob("*.jpg")):
        if picture.name.endswith(".depth.jpg"):
            continue
        out = picture.with_suffix(".depth.jpg")
        if out.exists() and picture.stem not in again:
            continue
        depth = ask(picture).convert("L").resize(Image.open(picture).size, Image.LANCZOS)
        near = np.asarray(depth).astype(float)
        low, high = np.percentile(near, [0.5, 99.5])
        near = np.clip((near - low) / (high - low), 0, 1) * 255
        Image.fromarray(near.astype("uint8")).save(out, quality=88)
        print(out.relative_to(PICTURES))


if __name__ == "__main__":
    main()

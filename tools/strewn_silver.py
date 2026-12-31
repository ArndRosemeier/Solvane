#!/usr/bin/env python3
"""Makes the grey stones of the Lost Assay (`prop_strewn_false_silver`) out of the copper ore that
lies in the mines (`prop_strewn_ore`): the green goes, the bright faces turn pale and glossy.

    python3 tools/strewn_silver.py        same input, same output"""
from __future__ import annotations

import io, sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "animals"))
from coats import base_images, image_bytes, read_glb, replace_image, write_glb  # noqa: E402

LITTER = ROOT / "game" / "assets" / "props" / "litter"


def main() -> None:
    for level in ("", "_lod1", "_lod2"):
        doc, binary = read_glb(LITTER / f"prop_strewn_ore{level}.glb")
        base = base_images(doc)[0]
        maps = doc["materials"][0]["pbrMetallicRoughness"]["metallicRoughnessTexture"]["index"]
        rough = doc["textures"][maps]["source"]
        colour = np.asarray(Image.open(io.BytesIO(image_bytes(doc, binary, base))).convert("RGB")).astype(float)
        light = colour.max(2)
        low, high = np.percentile(light, [3, 97])
        share = np.clip((light - low) / max(high - low, 1.0), 0, 1)
        grey = 48 + 168 * share[..., None] ** 1.25
        out = Image.fromarray(np.clip(grey * [0.95, 1.0, 1.08], 0, 255).astype("uint8"))
        orm = np.asarray(Image.open(io.BytesIO(image_bytes(doc, binary, rough))).convert("RGB")).copy()
        shine = np.asarray(out.resize(orm.shape[1::-1]).convert("L")).astype(float) / 255
        orm[..., 1] = np.clip(210 - 150 * shine, 0, 255).astype("uint8")
        for img, picture in ((base, out), (rough, Image.fromarray(orm))):
            buf = io.BytesIO()
            picture.save(buf, "PNG", optimize=True)
            binary = replace_image(doc, binary, img, buf.getvalue())
        write_glb(LITTER / f"prop_strewn_false_silver{level}.glb", doc, binary)


if __name__ == "__main__":
    main()

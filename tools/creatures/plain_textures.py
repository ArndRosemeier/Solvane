#!/usr/bin/env python3
"""Rewrites a .glb's WebP textures (EXT_texture_webp) as PNG, in place, since Engine's glTF loader
reads PNG and JPEG only. AssetGenerator's kit creatures (creature.quadruped, creature.mushroom:
the feral dog, cave cricket, slimes) export WebP.

    python tools/creatures/plain_textures.py game/assets/creatures/creature_feral_dog.glb [...]

Same input, same output."""
from __future__ import annotations

import io, sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "animals"))
from coats import image_bytes, read_glb, replace_image, write_glb  # noqa: E402


def plain(path: Path) -> int:
    doc, binary = read_glb(path)
    n = 0
    for tex in doc.get("textures", []):
        ext = tex.get("extensions", {}).pop("EXT_texture_webp", None)
        if ext is None:
            continue
        if not tex["extensions"]:
            del tex["extensions"]
        img = ext["source"]
        tex["source"] = img
        if doc["images"][img].get("mimeType") == "image/webp":
            pic = Image.open(io.BytesIO(image_bytes(doc, binary, img)))
            buf = io.BytesIO()
            pic.save(buf, "PNG", optimize=True)
            binary = replace_image(doc, binary, img, buf.getvalue())
            doc["images"][img]["mimeType"] = "image/png"
            n += 1
    for key in ("extensionsUsed", "extensionsRequired"):
        if key in doc:
            doc[key] = [e for e in doc[key] if e != "EXT_texture_webp"]
            if not doc[key]:
                del doc[key]
    write_glb(path, doc, binary)
    return n


if __name__ == "__main__":
    for p in sys.argv[1:]:
        print(f"{p}: {plain(Path(p))} WebP texture(s) -> PNG")

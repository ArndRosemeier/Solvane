#!/usr/bin/env python3
"""Coat variants of the converted animals: the base colour texture of an `assets/wildmesh3d/` model
recoloured with AssetGenerator's recolour rules (`assetkit/recolour.py`: hue range -> colour, with
saturation and brightness ranges), written as a model of its own. The list is `coats.json`:
`"recolour"` rules for every base colour texture, or `"images": {"<n>": {"tint": "#rrggbb",
"recolour": [...]}}` per texture (n counts base colour textures in material order); `tint` gives a
grey coat a colour, keeping its shading (recolour leaves greys alone); `"white": "#rrggbb"` bleaches
a coat of any colour, patches too, to that one, keeping its hairs, and leaves what is black (eyes, nose, hooves).

    python tools/animals/coats.py [--ag ../AssetGenerator]           write every coat
    python tools/animals/coats.py --palette cow.glb [--ag ...]        a texture's colour groups

Run from the Solvane folder. Same rules, same output (no randomness)."""
from __future__ import annotations

import argparse, io, json, struct, sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1] / "assets" / "wildmesh3d"


def read_glb(path: Path) -> tuple[dict, bytearray]:
    b = path.read_bytes()
    magic, _, _ = struct.unpack("<III", b[:12])
    if magic != 0x46546C67:
        raise SystemExit(f"{path}: not a .glb")
    n = struct.unpack("<I", b[12:16])[0]
    doc = json.loads(b[20:20 + n])
    m = struct.unpack("<I", b[20 + n:24 + n])[0]
    return doc, bytearray(b[28 + n:28 + n + m])


def write_glb(path: Path, doc: dict, binary: bytes) -> None:
    js = json.dumps(doc, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    binary = bytes(binary) + b"\0" * (-len(binary) % 4)
    total = 12 + 8 + len(js) + 8 + len(binary)
    path.write_bytes(struct.pack("<III", 0x46546C67, 2, total) + struct.pack("<II", len(js), 0x4E4F534A) + js
                     + struct.pack("<II", len(binary), 0x004E4942) + binary)


def base_images(doc: dict) -> list[int]:
    """Images used as a base colour, in material order."""
    out = []
    for mat in doc.get("materials", []):
        t = mat.get("pbrMetallicRoughness", {}).get("baseColorTexture")
        if t is not None:
            img = doc["textures"][t["index"]]["source"]
            if img not in out:
                out.append(img)
    return out


def image_bytes(doc: dict, binary: bytearray, img: int) -> bytes:
    bv = doc["bufferViews"][doc["images"][img]["bufferView"]]
    o = bv.get("byteOffset", 0)
    return bytes(binary[o:o + bv["byteLength"]])


def replace_image(doc: dict, binary: bytearray, img: int, data: bytes) -> bytearray:
    """The image's bytes swapped; every buffer view after it moves along (4-byte aligned)."""
    view = doc["images"][img]["bufferView"]
    bv = doc["bufferViews"][view]
    start, old = bv.get("byteOffset", 0), bv["byteLength"]
    padded = data + b"\0" * (-len(data) % 4)
    shift = len(padded) - (old + (-old % 4))
    out = binary[:start] + padded + binary[start + old + (-old % 4):]
    for i, other in enumerate(doc["bufferViews"]):
        if i != view and other.get("byteOffset", 0) > start:
            other["byteOffset"] = other.get("byteOffset", 0) + shift
    bv["byteLength"] = len(data)
    doc["buffers"][0]["byteLength"] = len(out)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--ag", default=str(HERE.parents[2] / "AssetGenerator"), help="the AssetGenerator folder")
    ap.add_argument("--palette", help="a model in assets/wildmesh3d: list its base colour groups")
    a = ap.parse_args()
    sys.path.insert(0, a.ag)
    try:
        from assetkit.recolour import check_rules, palette, recolour
    except ImportError:
        raise SystemExit(f"--ag {a.ag}: no AssetGenerator there (assetkit/recolour.py)")
    if a.palette:
        doc, binary = read_glb(ASSETS / a.palette)
        for img in base_images(doc):
            pic = np.asarray(Image.open(io.BytesIO(image_bytes(doc, binary, img))).convert("RGB"), float) / 255.0
            print(f"image {img}:")
            for g in palette(pic):
                print(f"  {g['share'] * 100:5.1f}%  {g['typical']}  hue {g['hue']}  sat {g['sat_range']}  val {g['val_range']}")
        return
    coats = json.loads((HERE / "coats.json").read_text())["coats"]
    for name, c in coats.items():
        doc, binary = read_glb(ASSETS / c["from"])
        images = base_images(doc)
        per = c.get("images") or {str(k): {"recolour": c["recolour"]} for k in range(len(images))}
        which = sorted(int(k) for k in per)
        for k in which:
            how = per[str(k)]
            img = images[k]
            mime = doc["images"][img].get("mimeType", "image/png")
            source = Image.open(io.BytesIO(image_bytes(doc, binary, img)))
            pic = np.asarray(source.convert("RGB"), float) / 255.0
            if "tint" in how:  # a grey coat: shading kept, its typical colour made this one
                to = np.array([int(how["tint"][i:i + 2], 16) / 255.0 for i in (1, 3, 5)])
                pic = np.clip(pic * to / np.maximum(np.median(pic.reshape(-1, 3), axis=0), 1e-3), 0.0, 1.0)
            if "white" in how:
                to = np.array([int(how["white"][i:i + 2], 16) / 255.0 for i in (1, 3, 5)])
                light = pic @ np.array([0.3, 0.59, 0.11])
                t = np.clip((light - 0.05) / 0.1, 0.0, 1.0)[..., None]
                t = t * t * (3.0 - 2.0 * t)
                hairs = (0.5 + 0.6 * light ** 0.55)[..., None]
                pic = np.clip(pic * (1.0 - t) + hairs * to * t, 0.0, 1.0)
            if "recolour" in how:
                pic = recolour(pic, check_rules(how["recolour"]))
            new = Image.fromarray((pic * 255.0 + 0.5).astype(np.uint8))
            if "A" in source.getbands():  # the cut-out of manes and tufts goes along
                new.putalpha(source.getchannel("A"))
            buf = io.BytesIO()
            new.save(buf, "JPEG" if mime == "image/jpeg" else "PNG", **({"quality": 92} if mime == "image/jpeg" else {"optimize": True}))
            binary = replace_image(doc, binary, img, buf.getvalue())
        out = ASSETS / f"{name}.glb"
        write_glb(out, doc, binary)
        print(f"{out.name}: {c['from']} recoloured ({len(which)} texture(s), {out.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main()

"""Copy AssetGenerator's held-item .glb files (weapons, shields, instruments) into the game, with lighter textures.

AssetGenerator bakes PNG textures up to 2048 px. The game ships them as JPEG up to 512 px
(Engine's glTF loader reads PNG and JPEG, not WebP), which cuts each file to about a third.

    python tools/items/ship_weapons.py <AssetGenerator>/assets/out [--size 512] [--tier 3] [--quality 90]

Writes game/assets/items/<model>_t<tier>.glb for every model (bases and props) and built tier
that data/looks/items.json names, and fails if one is missing.
"""

from __future__ import annotations

import argparse
import io
import json
import struct
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]


def read_glb(data: bytes) -> tuple[dict, bytes]:
    magic, _, _ = struct.unpack_from("<III", data, 0)
    if magic != 0x46546C67:
        raise ValueError("not a .glb")
    pos, doc, binary = 12, None, b""
    while pos < len(data):
        length, kind = struct.unpack_from("<II", data, pos)
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == 0x4E4F534A:
            doc = json.loads(chunk)
        elif kind == 0x004E4942:
            binary = chunk
        pos += 8 + length
    if doc is None:
        raise ValueError("no JSON chunk")
    return doc, binary


def write_glb(doc: dict, binary: bytes) -> bytes:
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    binary += b"\0" * (-len(binary) % 4)
    body = struct.pack("<II", len(text), 0x4E4F534A) + text + struct.pack("<II", len(binary), 0x004E4942) + binary
    return struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body


def lighten(data: bytes, size: int, quality: int) -> bytes:
    doc, binary = read_glb(data)
    views = [binary[v.get("byteOffset", 0) : v.get("byteOffset", 0) + v["byteLength"]] for v in doc["bufferViews"]]
    for image in doc.get("images", []):
        view = image["bufferView"]
        picture = Image.open(io.BytesIO(views[view]))
        picture = picture.convert("RGB")
        if max(picture.size) > size:
            scale = size / max(picture.size)
            picture = picture.resize((round(picture.width * scale), round(picture.height * scale)), Image.LANCZOS)
        out = io.BytesIO()
        picture.save(out, "JPEG", quality=quality, optimize=True)
        views[view] = out.getvalue()
        image["mimeType"] = "image/jpeg"
    packed = b""
    for view, chunk in zip(doc["bufferViews"], views, strict=True):
        packed += b"\0" * (-len(packed) % 4)
        view["byteOffset"] = len(packed)
        view["byteLength"] = len(chunk)
        packed += chunk
    doc["buffers"][0]["byteLength"] = len(packed)
    return write_glb(doc, packed)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("source", type=Path, help="AssetGenerator's assets/out")
    ap.add_argument("--size", type=int, default=512)
    ap.add_argument("--tier", type=int, help="ship only this built tier")
    ap.add_argument("--quality", type=int, default=90)
    a = ap.parse_args()
    looks = json.loads((ROOT / "data/looks/items.json").read_text())["held"]
    dest = ROOT / "game" / looks["dir"]
    dest.mkdir(parents=True, exist_ok=True)
    names = {
        looks["file"].format(model=base["model"], tier=tier)
        for group in ("bases", "props")
        for base in looks.get(group, {}).values()
        for tier in [*looks["tiers_built"], *base.get("extra_tiers", [])]
        if a.tier is None or tier == a.tier
    }
    if not names:
        ap.error("no built models for the requested tier")
    missing, total = [], 0
    for name in sorted(names):
        src = a.source / name
        if not src.exists():
            missing.append(name)
            continue
        out = lighten(src.read_bytes(), a.size, a.quality)
        (dest / name).write_bytes(out)
        total += len(out)
        print(f"{name}: {src.stat().st_size // 1024} KB -> {len(out) // 1024} KB")
    print(f"{len(names) - len(missing)} files, {total / 1e6:.1f} MB in {dest}")
    if missing:
        print("missing: " + ", ".join(missing), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""The animal den of dry red land, from the mossy den of the woods.

Reads game/assets/props/pockets/prop_den_mouth.glb and writes prop_den_mouth_dry.glb beside it:
the same shape, its moss turned to cracked red earth and its grey stones to red sandstone. The
dark inside and the normal map stay as they are. Run it again after the woods' den changes.
"""
import io
import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image

PROPS = Path(__file__).resolve().parent.parent / "game/assets/props/pockets"
EARTH = np.array([186, 104, 66], np.float32)
SANDSTONE = np.array([152, 88, 64], np.float32)


def noise(size, seed):
    """Smooth patches of three sizes, about 0 in the mean."""
    rng = np.random.default_rng(seed)
    out = np.zeros((size, size), np.float32)
    for cells, much in ((12, 0.10), (48, 0.10), (190, 0.12)):
        grid = (rng.random((cells, cells)) * 255).astype(np.uint8)
        wide = Image.fromarray(grid).resize((size, size), Image.BICUBIC)
        out += (np.asarray(wide, np.float32) / 255 - 0.5) * 2 * much
    return out


def dry(picture):
    rgb = np.asarray(picture.convert("RGB"), np.float32)
    light = rgb @ np.array([0.3, 0.59, 0.11], np.float32)
    # What is dark is the inside of the burrow and the deep of the cracks.
    lit = np.clip((light - 34) / 30, 0, 1)[..., None]
    grey = rgb.max(-1) - rgb.min(-1)
    stone = np.clip((26 - grey) / 12, 0, 1) * np.clip((light - 95) / 25, 0, 1)
    moss = np.clip((rgb[..., 1] - rgb[..., 0] - 3) / 14, 0, 1)
    # The moss is one flat green: the earth under it gets a grain of its own.
    level = light / 118 * (1 + noise(rgb.shape[0], 7) * (0.35 + 0.65 * moss))
    want = EARTH + (SANDSTONE - EARTH) * stone[..., None]
    made = want * np.clip(level, 0.35, 1.35)[..., None]
    return Image.fromarray(np.clip(rgb + (made - rgb) * lit, 0, 255).astype(np.uint8))


def main():
    data = (PROPS / "prop_den_mouth.glb").read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    doc, body = json.loads(data[20 : 20 + size]), data[28 + size :]
    colour = next(i["bufferView"] for i in doc["images"] if i["name"].endswith("_color"))
    out = b""
    for n, view in enumerate(doc["bufferViews"]):
        start = view.get("byteOffset", 0)
        part = body[start : start + view["byteLength"]]
        if n == colour:
            png = io.BytesIO()
            dry(Image.open(io.BytesIO(part))).save(png, "PNG", optimize=True)
            part = png.getvalue()
        view["byteOffset"], view["byteLength"] = len(out), len(part)
        out += part + b"\0" * (-len(part) % 4)
    doc["buffers"][0]["byteLength"] = len(out)
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    whole = 12 + 8 + len(text) + 8 + len(out)
    (PROPS / "prop_den_mouth_dry.glb").write_bytes(
        struct.pack("<4sII", b"glTF", 2, whole)
        + struct.pack("<I4s", len(text), b"JSON")
        + text
        + struct.pack("<I4s", len(out), b"BIN\0")
        + out
    )


if __name__ == "__main__":
    main()

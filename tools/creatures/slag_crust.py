"""Makes the plug of hot slag (`slag_crust`) from the loose wall: the same broken blocks, of cooled slag
with molten metal in its cracks.

    python3 tools/creatures/slag_crust.py <picture of slag, square>   (numpy and Pillow; no Blender)

Writes game/assets/creatures/creature_slag_crust.glb. The picture came from the image model: "Seamless
tileable flat texture ...: cooled blast-furnace slag crust, almost black, broken by a sparse web of thin
branching cracks through which molten orange-yellow metal glows".
"""
import io
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parents[2] / "game/assets/creatures"
TEXELS = 512
GLOW = 4.0


def tiled(a):
    """Its edges meet: over the outer eighth it goes over into its own other side."""
    n = a.shape[0]
    ramp = np.clip(np.minimum(np.arange(n), n - 1 - np.arange(n)) / (n / 8), 0, 1)
    for axis in (0, 1):
        share = ramp[:, None, None] if axis == 0 else ramp[None, :, None]
        a = a * share + np.roll(a, n // 2, axis) * (1 - share)
    return a


def png(a):
    out = io.BytesIO()
    Image.fromarray((np.clip(a, 0, 1) * 255).astype("uint8")).save(out, "PNG", optimize=True)
    return out.getvalue()


def main(picture):
    raw = (HERE / "creature_loose_wall.glb").read_bytes()
    n = struct.unpack("<I", raw[12:16])[0]
    gltf, data = json.loads(raw[20:20 + n]), raw[28 + n:]
    a = tiled(np.asarray(Image.open(picture).convert("RGB").resize((TEXELS, TEXELS), Image.LANCZOS), float) / 255)
    # Hot is what is red and bright; the rest is stone and gives no light.
    hot = np.clip((a[..., :1] - a[..., 2:]) * 2.2 - 0.45, 0, 1)
    height = a.mean(2) * (1 - hot[..., 0]) - 0.5 * hot[..., 0]
    dx, dy = (np.roll(height, 1, x) - np.roll(height, -1, x) for x in (1, 0))
    normal = np.dstack([dx * 3, -dy * 3, np.ones_like(dx)])
    normal = normal / np.linalg.norm(normal, axis=2, keepdims=True) * 0.5 + 0.5
    parts = {"normal": png(normal), "albedo": png(a * (1 - 0.7 * hot) * 0.8), "glow": png(a * hot)}
    views = gltf["bufferViews"]
    taken = {i["bufferView"] for i in gltf["images"]}
    body = bytearray()
    for i, v in enumerate(views):
        if i in taken:
            continue
        body += b"\0" * (-len(body) % 4)
        start = v.get("byteOffset", 0)
        v["byteOffset"] = len(body)
        body += data[start:start + v["byteLength"]]
    gltf["images"].append({"name": "glow", "mimeType": "image/png", "bufferView": len(views)})
    views.append({"buffer": 0})
    gltf["textures"].append({"sampler": 0, "source": 2})
    for image in gltf["images"]:
        body += b"\0" * (-len(body) % 4)
        part = parts[image["name"]]
        views[image["bufferView"]] = {"buffer": 0, "byteOffset": len(body), "byteLength": len(part)}
        body += part
    body += b"\0" * (-len(body) % 4)
    look = gltf["materials"][0]
    look |= {"name": "hot_slag", "emissiveTexture": {"index": 2}, "emissiveFactor": [1.0] * 3}
    look["pbrMetallicRoughness"]["roughnessFactor"] = 0.7
    look["extensions"] = {"KHR_materials_emissive_strength": {"emissiveStrength": GLOW}}
    gltf["extensionsUsed"] = sorted({*gltf.get("extensionsUsed", []), "KHR_materials_emissive_strength"})
    gltf["buffers"] = [{"byteLength": len(body)}]
    head = json.dumps(gltf, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    out = HERE / "creature_slag_crust.glb"
    out.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(body))
                    + struct.pack("<I4s", len(head), b"JSON") + head + struct.pack("<I4s", len(body), b"BIN\0") + body)
    print(out, out.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

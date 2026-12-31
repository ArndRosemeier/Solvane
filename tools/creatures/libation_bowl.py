"""The bowl that the priests of the Shattered Fang pour into (docs/dungeons/rites.md).

    python3 tools/creatures/libation_bowl.py <AssetGenerator>/assets/out/prop_libation_bowl.glb

AssetGenerator's `prop_libation_bowl` (`ag.py generate`) with its maps as JPEG, hung on one bone:
it rocks when it is struck, and tips over when it is spilt. Writes creature_libation_bowl.glb.
"""
import io
import json
import struct
import sys
from pathlib import Path

from PIL import Image

import thing_body
from censer_order import leaning


def smaller(gltf, data):
    """The same file with every map as a JPEG."""
    out, new = bytearray(), {}
    for image in gltf["images"]:
        view = gltf["bufferViews"][image["bufferView"]]
        raw = bytes(data[view.get("byteOffset", 0):][:view["byteLength"]])
        jpeg = io.BytesIO()
        Image.open(io.BytesIO(raw)).convert("RGB").save(jpeg, "JPEG", quality=88)
        new[image["bufferView"]], image["mimeType"] = jpeg.getvalue(), "image/jpeg"
    for i, view in enumerate(gltf["bufferViews"]):
        raw = new.get(i) or bytes(data[view.get("byteOffset", 0):][:view["byteLength"]])
        out += b"\0" * (-len(out) % 4)
        view.update(byteOffset=len(out), byteLength=len(raw))
        out += raw
    return gltf, out


# It turns about the edge of its foot, and lies on its rim.
FOOT = 0.42
CLIPS = {
    "Idle": [leaning(0, 0, FOOT), leaning(3.2, 0, FOOT)],
    "Hit": [leaning(0, 0, FOOT), leaning(0.08, 5, FOOT), leaning(0.2, 0, FOOT), leaning(0.28, 2, FOOT), leaning(0.4, 0, FOOT)],
    "Death": [leaning(0, 0, FOOT), leaning(0.18, 14, FOOT), leaning(0.38, 48, FOOT), leaning(0.55, 104, FOOT, lift=0.05), leaning(0.66, 97, FOOT, lift=0.07), leaning(0.8, 105, FOOT, lift=0.05)],
}

if __name__ == "__main__":
    gltf, data = smaller(*thing_body.read(Path(sys.argv[1])))
    name = "creature_libation_bowl"
    thing_body.body(gltf, data, name, CLIPS)
    path = thing_body.GAME / f"creatures/{name}.glb"
    thing_body.write(path, gltf, data)
    print(path, path.stat().st_size // 1000, "KB")

"""Draw a top-down picture of an area map from areas/examples/map_dump.rs.

    cargo run --release -p solvane_areas --example map_dump -- suncoast_patch target/area_map
    python tools/area_map.py target/area_map out.png

Hill shading from the heights, golden barley fields, the road, every POI by
recipe, the hand spot and the landmark, and the sight rule: grey where no
POI is within sight_m.
"""
import json, sys, math
import numpy as np
from PIL import Image, ImageDraw, ImageFont

src, out = sys.argv[1], sys.argv[2]
meta = json.load(open(f"{src}/places.json"))
w, h = meta["w"], meta["h"]
g = np.fromfile(f"{src}/grid.bin", dtype="<f4").reshape(h, w, 3)
height, green, field = g[..., 0], g[..., 1], g[..., 2]
step = (meta["bounds"][2] - meta["bounds"][0]) / w
gy, gx = np.gradient(height, step)
light = np.clip(0.75 + (-gx * 0.6 + gy * 0.6) * 1.6, 0.35, 1.25)
t = (height - height.min()) / max(1e-3, np.ptp(height))
grass = np.stack([95 + 40 * t, 125 + 35 * t, 70 + 20 * t], -1)
dry = np.array([184, 147, 82], dtype=float)
col = grass * green[..., None] + dry * (1 - green[..., None])
img = np.clip(col * light[..., None], 0, 255).astype(np.uint8)
im = Image.fromarray(img).resize((w * 2, h * 2), Image.BICUBIC)
S = im.width / (meta["bounds"][2] - meta["bounds"][0])
def px(x, z):
    b = meta["bounds"]
    return ((x - b[0]) * S, (b[3] - z) * S)
d = ImageDraw.Draw(im, "RGBA")
# Contours every 5 m.
try:
    font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 22)
    small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
except OSError:
    font = small = ImageFont.load_default()
road = [px(*p) for p in meta["road"]]
d.line(road, fill=(120, 110, 100, 255), width=int(4 * S) + 2)
colours = {"waypost": (255, 220, 90), "barrow": (150, 90, 200), "concord_fragment": (240, 240, 240)}
for p in meta["places"]:
    x, y = px(p["x"], p["z"])
    if "part" in p:
        c = (250, 250, 235) if p["kind"] == "broken_aqueduct" else (200, 60, 40)
        if p["part"] in ("pier", "tower"):
            d.rectangle([x - 4, y - 4, x + 4, y + 4], fill=c + (255,), outline=(40, 40, 40, 255))
        elif p["part"] in ("cypress",):
            d.ellipse([x - 4, y - 4, x + 4, y + 4], fill=(30, 70, 40, 255))
        else:
            d.ellipse([x - 2, y - 2, x + 2, y + 2], fill=c + (255,))
        continue
    c = colours.get(p["kind"], (255, 0, 0))
    r = 9
    d.ellipse([x - r, y - r, x + r, y + r], fill=c + (255,), outline=(30, 30, 30, 255), width=2)
# Legend.
lx, ly = 16, 16
d.rectangle([lx - 8, ly - 8, lx + 360, ly + 176], fill=(20, 20, 24, 200))
items = [((255, 220, 90), "waypost (road-side recipe)"), ((150, 90, 200), "barrow (open recipe)"),
         ((240, 240, 240), "Concord fragment (open recipe)"), ((250, 250, 235), "Broken Aqueduct (hand spot)"),
         ((200, 60, 40), "Beacon Hill tower (landmark)")]
for i, (c, label) in enumerate(items):
    y = ly + i * 30
    d.ellipse([lx, y + 3, lx + 16, y + 19], fill=c + (255,), outline=(30, 30, 30, 255))
    d.text((lx + 26, y), label, fill="white", font=small)
d.text((lx, ly + 150), f"POI in sight ({meta['sight_m']:.0f} m) from {meta['coverage']*100:.0f}% of the ground", fill="white", font=small)
# Scale bar.
sx, sy = im.width - 16 - 100 * S, im.height - 30
d.rectangle([sx - 10, sy - 26, im.width - 6, im.height - 6], fill=(20, 20, 24, 200))
d.line([sx, sy, sx + 100 * S, sy], fill="white", width=4)
d.text((sx, sy - 24), "100 m", fill="white", font=small)
im.save(out)
print(out, im.size)

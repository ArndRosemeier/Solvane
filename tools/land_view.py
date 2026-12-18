#!/usr/bin/env python3
"""Look at a region's land without a GPU: a map and eye-level views of a grid
written by `cargo run --release -p solvane_game --example land_grid`.

    python3 -B tools/land_view.py map  <grid> <out.png>
    python3 -B tools/land_view.py eye  <grid> <out.png> <eye x,z,height> <look x,z[,height]>
    python3 -B tools/land_view.py tour <grid> <out prefix> <cameras.json>

`<grid>` is the path given to land_grid, without `.bin`. An eye's height is
metres above its ground, a look's height metres above the ground there. The
views show shape and silhouette only (no trees, grass or detail): judge the
skyline, the cliffs and what a bend hides with them, then shoot the game.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SUN = np.array([-0.55, 0.62, -0.56])  # from the south-west, mid afternoon
COLOURS = {
    "turf": (104, 140, 62), "verge": (86, 120, 54), "clover": (96, 150, 70),
    "chalk_bank": (232, 228, 214), "chalk_cliff": (236, 233, 224), "chalk_soil": (206, 198, 176),
    "chalk_track": (214, 200, 168), "chalk_ruts": (190, 176, 146),
    "stubble": (206, 170, 92), "river_stones": (150, 146, 136),
    "bedded_limestone": (226, 220, 204), "sand": (220, 204, 160),
}


def load(grid):
    meta = json.loads(Path(f"{grid}.json").read_text())
    n, b = meta["n"], meta["bytes"]
    raw = np.fromfile(f"{grid}.bin", dtype=np.uint8).reshape(n, n, b)
    meta["h"] = raw[:, :, :4].copy().view("<f4").reshape(n, n)
    for i, name in enumerate(["set", "field", "cliff", "talus", "top", "road", "water", "region"]):
        meta[name] = raw[:, :, 4 + i]
    return meta


def set_colours(meta):
    out = np.zeros((len(meta["sets"]), 3), np.float32)
    for i, name in enumerate(meta["sets"]):
        hit = [c for key, c in COLOURS.items() if key in name]
        out[i] = hit[0] if hit else (120 + i * 37 % 60, 130 + i * 53 % 50, 90 + i * 71 % 50)
    return out


def colour(meta):
    """The ground's colour per sample, lit by the sun."""
    h, step = meta["h"], meta["step"]
    rgb = set_colours(meta)[meta["set"]]
    cliff = (meta["cliff"] / 255.0)[..., None]
    talus = (meta["talus"] / 255.0)[..., None]
    rgb = rgb * (1 - talus * 0.5) + np.array([198, 192, 172]) * talus * 0.5
    rgb = rgb * (1 - cliff) + np.array([236, 232, 220]) * cliff
    rgb[meta["road"] > 0] = (208, 194, 160)
    rgb[meta["water"] > 0] = (70, 110, 140)
    gz, gx = np.gradient(h, step)
    slope = np.hypot(gx, gz)
    # Steep ground shows its rock whatever the paint says.
    rock = np.clip((slope - 0.8) / 0.6, 0, 1)[..., None]
    rgb = rgb * (1 - rock) + np.array([228, 224, 210]) * rock
    normal = np.stack([-gx, np.ones_like(h), -gz], -1)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
    lit = np.clip(normal @ SUN, 0, 1)[..., None]
    return rgb * (0.38 + 0.72 * lit)


def world_overlay(draw, meta, scale):
    world = json.loads((ROOT / "data/world/veridia/map.json").read_text())
    x0, z0, step = meta["x0"], meta["z0"], meta["step"]
    px = lambda p: ((p[0] - x0) / step * scale, (p[1] - z0) / step * scale)
    for road in world["roads"]:
        draw.line([px(p) for p in road.get("points", road.get("line"))], fill=(120, 60, 20), width=2)
    for river in world["rivers"]:
        draw.line([px(p) for p in river.get("points", river.get("line"))], fill=(40, 90, 200), width=2)
    for region in world["regions"]:
        for ring in region["outline"]:
            draw.line([px(p) for p in ring + ring[:1]], fill=(200, 40, 200), width=1)
    for place in world["places"]:
        x, y = px(place["at"])
        draw.ellipse([x - 4, y - 4, x + 4, y + 4], outline=(255, 0, 0), width=2)
        draw.text((x + 6, y - 6), place["id"], fill=(120, 0, 0))
    a, b = px((-500, -500)), px((500, 500))
    draw.rectangle([a[0], a[1], b[0], b[1]], outline=(0, 0, 0), width=1)
    # Tunnels: made ones red, natural ones orange, with their side rooms,
    # roof holes (blue) and mouths (white).
    for way in meta.get("passages", []):
        ink = (220, 0, 40) if way["made"] else (255, 140, 0)
        draw.line([px(p) for p in way["line"]], fill=ink, width=3 if way["made"] else 2)
        for neck, room, r in way["rooms"]:
            (x, y), k = px(room), r / step * scale
            draw.line([px(neck), (x, y)], fill=ink, width=1)
            draw.ellipse([x - k, y - k, x + k, y + k], outline=ink, width=2)
        for centre, r in way["shafts"]:
            (x, y), k = px(centre), max(r / step * scale, 2)
            draw.ellipse([x - k, y - k, x + k, y + k], fill=(60, 160, 255))
        for mouth in way["mouths"]:
            x, y = px(mouth)
            draw.ellipse([x - 3, y - 3, x + 3, y + 3], fill=(255, 255, 255), outline=ink)


def draw_map(meta, out, cameras=()):
    rgb = colour(meta)
    h = meta["h"]
    # A contour every 10 m.
    band = np.floor(h / 10.0)
    edge = (band != np.roll(band, 1, 0)) | (band != np.roll(band, 1, 1))
    rgb[edge] *= 0.8
    img = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))
    draw = ImageDraw.Draw(img)
    world_overlay(draw, meta, 1.0)
    x0, z0, step = meta["x0"], meta["z0"], meta["step"]
    for cam in cameras:
        ex, ez = (cam["eye"][0] - x0) / step, (cam["eye"][1] - z0) / step
        lx, lz = (cam["look"][0] - x0) / step, (cam["look"][1] - z0) / step
        d = np.hypot(lx - ex, lz - ez) or 1.0
        draw.line([ex, ez, ex + (lx - ex) / d * 30, ez + (lz - ez) / d * 30], fill=(255, 220, 0), width=3)
        draw.ellipse([ex - 4, ez - 4, ex + 4, ez + 4], fill=(255, 220, 0))
        draw.text((ex + 6, ez + 4), cam["id"], fill=(60, 40, 0))
    img.save(out)


def sample(meta, field, x, z):
    i = np.clip(((x - meta["x0"]) / meta["step"]).round().astype(int), 0, meta["n"] - 1)
    j = np.clip(((z - meta["z0"]) / meta["step"]).round().astype(int), 0, meta["n"] - 1)
    return field[j, i]


def height_at(meta, x, z):
    """Bilinear, so near ground does not step."""
    u = np.clip((x - meta["x0"]) / meta["step"], 0, meta["n"] - 1.001)
    v = np.clip((z - meta["z0"]) / meta["step"], 0, meta["n"] - 1.001)
    i, j = u.astype(int), v.astype(int)
    fu, fv = u - i, v - j
    h = meta["h"]
    top = h[j, i] * (1 - fu) + h[j, i + 1] * fu
    low = h[j + 1, i] * (1 - fu) + h[j + 1, i + 1] * fu
    return top * (1 - fv) + low * fv


def draw_eye(meta, rgb, out, eye, look, size=(1376, 768), fov_y=55.0, far=4200.0):
    w, hgt = size
    ex, ez = eye[0], eye[1]
    ground = float(height_at(meta, np.array([ex]), np.array([ez]))[0])
    ey = max(ground, 0.0) + eye[2]
    aim = float(height_at(meta, np.array([look[0]]), np.array([look[1]]))[0]) + (look[2] if len(look) > 2 else 1.0)
    flat = np.hypot(look[0] - ex, look[1] - ez)
    yaw = np.arctan2(look[1] - ez, look[0] - ex)
    pitch = np.arctan2(aim - ey, flat)
    focal = hgt * 0.5 / np.tan(np.radians(fov_y) * 0.5)
    cols = (np.arange(w) - w * 0.5 + 0.5) / focal
    angle = yaw + np.arctan(cols)
    stretch = np.sqrt(1 + cols * cols)  # distance along the ground per unit of depth
    # Distances: fine near, coarser far.
    depths, d = [], 1.5
    while d < far:
        depths.append(d)
        d += max(0.75, d * 0.004)
    depths = np.array(depths)
    gx = ex + np.cos(angle)[None, :] * depths[:, None] * stretch[None, :]
    gz = ez + np.sin(angle)[None, :] * depths[:, None] * stretch[None, :]
    h = height_at(meta, gx, gz)
    inside = (gx > meta["x0"]) & (gz > meta["z0"]) & (gx < meta["x0"] + meta["step"] * (meta["n"] - 1)) & (gz < meta["z0"] + meta["step"] * (meta["n"] - 1))
    h = np.where(inside, h, -50.0)
    # Screen row of each sample (a pitched pinhole camera, small-angle in pitch).
    cp, sp = np.cos(pitch), np.sin(pitch)
    forward = depths[:, None] * cp + (h - ey) * sp
    up = (h - ey) * cp - depths[:, None] * sp
    rows = hgt * 0.5 - focal * up / np.maximum(forward, 0.1)
    rows = np.where(forward > 0.1, rows, hgt + 10.0)
    seen = np.minimum.accumulate(rows, axis=0)
    c = sample(meta, rgb, gx, gz)
    fog = 1 - np.exp(-depths / 2600.0)
    sky_low, sky_high = np.array([196, 212, 228.0]), np.array([92, 140, 204.0])
    c = c * (1 - fog[:, None, None]) + sky_low * fog[:, None, None]
    img = np.zeros((hgt, w, 3), np.float32)
    grade = np.linspace(0, 1, hgt)[:, None]
    img[:] = (sky_high * (1 - grade) + sky_low * grade)[:, None, :]
    want = -np.arange(hgt, dtype=np.float32) - 0.5
    for col in range(w):
        idx = np.searchsorted(-seen[:, col], want, side="left")
        hit = idx < len(depths)
        # The first sample that reaches a row is the one seen there.
        first = np.searchsorted(-seen[:, col], -seen[np.minimum(idx, len(depths) - 1), col], side="left")
        img[hit, col] = c[first[hit], col]
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(out)


def numbers(text):
    return [float(v) for v in text.split(",")]


def main():
    mode, grid, out = sys.argv[1:4]
    meta = load(grid)
    if mode == "map":
        cams = json.loads(Path(sys.argv[4]).read_text())["cameras"] if len(sys.argv) > 4 else ()
        draw_map(meta, out, cams)
    elif mode == "eye":
        draw_eye(meta, colour(meta), out, numbers(sys.argv[4]), numbers(sys.argv[5]))
    elif mode == "tour":
        rgb = colour(meta)
        for cam in json.loads(Path(sys.argv[4]).read_text())["cameras"]:
            draw_eye(meta, rgb, f"{out}{cam['id']}.png", cam["eye"], cam["look"])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()

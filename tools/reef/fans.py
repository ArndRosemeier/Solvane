#!/usr/bin/env python3
"""Sea fans for the reefs, built from flat pictures (`game/assets/props/reef/fan_*.glb`).

A sea fan is a net a few millimetres thick, so it is a thin sheet here, bowed and
rippled as the current shapes it, with the net cut out of it by the picture's own
gaps. Smaller fans grow from the same stalk at other angles, and the stalk itself
is round. Every sheet is there twice, once for each side.

    python3 tools/reef/fans.py <pictures>          # crimson.webp, violet.webp, gold.webp
    python3 tools/reef/fans.py --check <picture>   # writes the cut-out beside it

The pictures (white ground, seen from the front) lie in
`calibration/seabed/concept/fans`, with their prompts."""
import argparse
import io
import json
import math
import pathlib
import struct

import numpy as np
from PIL import Image, ImageFilter

OUT = pathlib.Path(__file__).resolve().parents[2] / "game/assets/props/reef"
# How tall each fan stands, m, and the smaller ones on its stalk: how large
# beside it, turned about the stalk, leaning, and mirrored or not. The pair in
# front: how much ink makes a twig (the pale flesh between them is no twig), and
# how much deeper than in the bright picture the colour is.
FANS = {
    "crimson": (0.34, 1.9, 1.45, [(0.6, 24.0, 20.0, True)]),
    "violet": (0.34, 1.25, 1.2, [(0.55, -26.0, 24.0, True)]),
    "gold": (0.62, 1.5, 1.55, [(0.72, 30.0, 18.0, False), (0.6, -34.0, -22.0, True)]),
}
# Texels of each level, cells across the sheet, sides of the stalk, how many
# of the smaller fans it keeps, and how much the twigs swell so that the far
# net does not thin away.
LEVELS = [("", 1024, 14, 8, 9, 0.35), ("_lod1", 512, 8, 6, 9, 0.8), ("_lod2", 256, 4, 4, 1, 1.3)]


def cut(path, least, deep):
    """The fan off its white ground: colour spread under the gaps, and how
    solid each texel is. Cropped to the fan; the stalk's foot is at the bottom."""
    rgb = np.asarray(Image.open(path).convert("RGB")).astype(np.float32) / 255
    white = np.median(rgb[:24].reshape(-1, 3), axis=0)
    ink = np.clip((white - rgb).max(axis=2) / 0.42, 0, 1)
    solid = np.clip((ink - least) / 0.3 + 0.35, 0, 1)
    # The finest twigs are thinner than a texel: a little stouter, they hold together.
    solid = np.asarray(Image.fromarray((solid * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(3)), np.float32) / 255
    ys, xs = np.nonzero(solid > 0.6)
    top, foot, left, right = ys.min(), ys.max(), xs.min(), xs.max()
    side = max(foot - top, right - left) + 8
    mid = (left + right) // 2
    box = (mid - side // 2, foot + 4 - side, mid - side // 2 + side, foot + 4)
    # Take the white out of the soft edges, then let the twigs' colour run
    # into the gaps, so that no pale line is left round them.
    pure = np.clip((rgb - white * (1 - ink[..., None])) / np.maximum(ink[..., None], 0.05), 0, 1)
    pure = pure**deep
    pure[solid < 0.5] = 0
    colour, weight = pure, (solid >= 0.5).astype(np.float32)
    spread, share = colour.copy(), weight.copy()
    for radius in (2, 5, 14, 60):
        blur = lambda a: np.asarray(Image.fromarray((a * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(radius)), np.float32) / 255
        w = blur(weight)
        near = blur(colour) / np.maximum(w[..., None], 1e-3)
        empty = (share < 0.5) & (w > 0.02)
        spread[empty] = np.clip(near[empty], 0, 1)
        share[empty] = 1
    crop = lambda a: np.asarray(Image.fromarray((a * 255).astype(np.uint8)).crop(box))
    return crop(spread), crop(solid)


def sized(colour, solid, size, swell):
    """The two maps at a level's size: colour with the cut, and relief."""
    c = Image.fromarray(colour).resize((size, size), Image.Resampling.LANCZOS)
    a = Image.fromarray(solid).resize((size, size), Image.Resampling.BOX)
    alpha = np.asarray(a, np.float32) / 255
    alpha = np.clip(alpha * (1 + swell), 0, 1)
    rgba = np.dstack([np.asarray(c), (alpha * 255).astype(np.uint8)])
    # Round twigs: the middle of each stands highest.
    high = np.asarray(Image.fromarray((alpha * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(size / 700)), np.float32) / 255
    fine = np.asarray(c.convert("L"), np.float32) / 255
    relief = high * 2.2 + fine * 1.1
    gy, gx = np.gradient(relief)
    n = np.dstack([-gx * 1.6, gy * 1.6, np.ones_like(gx)])
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return Image.fromarray(rgba, "RGBA"), Image.fromarray(((n * 0.5 + 0.5) * 255).astype(np.uint8), "RGB")


class Built:
    def __init__(self):
        self.p, self.n, self.t, self.uv, self.f = [], [], [], [], []
        self.count = 0

    def add(self, p, n, t, uv, f):
        self.p.append(p), self.n.append(n), self.t.append(t), self.uv.append(uv)
        self.f.append(np.asarray(f, np.uint32) + self.count)
        self.count += len(p)


def turn(yaw, lean):
    y, l = math.radians(yaw), math.radians(lean)
    about = np.array([[math.cos(y), 0, math.sin(y)], [0, 1, 0], [-math.sin(y), 0, math.cos(y)]])
    over = np.array([[math.cos(l), -math.sin(l), 0], [math.sin(l), math.cos(l), 0], [0, 0, 1]])
    return about @ over


def sheet(built, solid, tall, stalk_u, cells, way, mirrored, phase):
    """One net, both its sides. It bows towards the current and its rim ripples."""
    steps = np.linspace(0, 1, cells + 1)
    u, v = np.meshgrid(steps, steps)
    def at(u, v):
        x = (u - stalk_u) * tall * (-1 if mirrored else 1)
        y = (1 - v) * tall
        out = np.hypot(x, y * 0.6) / tall
        z = tall * (0.16 * (x / tall) ** 2 + 0.05 * out * np.sin(u * 9 + phase) + 0.04 * out * np.sin(v * 7 - phase * 2))
        return np.stack([x, y, z], -1)
    p = at(u, v)
    e = 0.01
    du, dv = at(u + e, v) - at(u - e, v), at(u, v - e) - at(u, v + e)
    unit = lambda a: a / np.linalg.norm(a, axis=-1, keepdims=True)
    n, t = unit(np.cross(du, dv)), unit(du)
    size = solid.shape[0]
    faces = []
    for r in range(cells):
        for c in range(cells):
            a, b = slice(r * size // cells, (r + 1) * size // cells), slice(c * size // cells, (c + 1) * size // cells)
            if solid[a, b].max() < 128:
                continue
            i = r * (cells + 1) + c
            j = i + cells + 1
            faces += [(i, j, j + 1), (i, j + 1, i + 1)]
    faces = np.array(faces)
    if mirrored:
        # Turned over, du points the other way: the normal already follows it,
        # so only the winding changes.
        faces = faces[:, ::-1]
    p, n, t = (a.reshape(-1, 3) @ way.T for a in (p, n, t))
    # Which way does the winding face? The normal has to agree.
    q = p[faces[0]]
    if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), n[faces[0][0]]) < 0:
        faces = faces[:, ::-1]
    uv = np.stack([u, v], -1).reshape(-1, 2)
    hand = np.ones((len(p), 1))
    built.add(p, n, np.hstack([t, hand]), uv, faces)
    built.add(p, -n, np.hstack([t, -hand]), uv, faces[:, ::-1])


def stalk(built, solid, tall, stalk_u, sides):
    """The round stem from a spread foot up into the net, in the stem's own
    colour from the picture."""
    size = solid.shape[0]
    rings = [(-0.07, 0.075), (0.0, 0.05), (0.045, 0.026), (0.12, 0.02), (0.24, 0.011), (0.32, 0.003)]
    p, n, t, uv, f = [], [], [], [], []
    for r, (y, radius) in enumerate(rings):
        # Where the picture shows the stem at that height.
        row = min(size - 3, int((1 - max(y, 0.01) / 1.45) * size))
        near = slice(int(stalk_u * size) - size // 14, int(stalk_u * size) + size // 14)
        full = np.nonzero(solid[row, near] > 200)[0]
        mid = (near.start + (full[len(full) // 2] if len(full) else size // 14)) / size
        for s in range(sides + 1):
            a = s / sides * math.tau
            bump = 1 + 0.28 * math.sin(a * 3 + r) * (1 if r < 2 else 0.2)
            d = np.array([math.cos(a), 0, math.sin(a)])
            p.append(d * radius * bump * tall / 1.45 + [0, y, 0])
            n.append((d + [0, 0.35, 0]) / np.linalg.norm(d + [0, 0.35, 0]))
            t.append([-math.sin(a), 0, math.cos(a), 1])
            uv.append([mid + 0.003 * math.sin(a), row / size])
            if r and s:
                i = r * (sides + 1) + s
                f += [(i, i - 1, i - sides - 2), (i, i - sides - 2, i - sides - 1)]
    p, n, f = np.array(p), np.array(n), np.array(f)
    q = p[f[0]]
    if np.dot(np.cross(q[1] - q[0], q[2] - q[0]), n[f[0][0]]) < 0:
        f = f[:, ::-1]
    built.add(p, n, np.array(t), np.array(uv), f)


def write(path, built, colour, relief, name):
    p, n, t, uv = (np.vstack(a).astype("<f4") for a in (built.p, built.n, built.t, built.uv))
    f = np.vstack(built.f).astype("<u4")
    used, back = np.unique(f, return_inverse=True)
    p, n, t, uv, f = p[used], n[used], t[used], uv[used], back.reshape(-1).astype("<u4")
    blob, views = b"", []

    def keep(data, target=None):
        nonlocal blob
        blob += b"\0" * (-len(blob) % 4)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), **({"target": target} if target else {})})
        blob += data
        return len(views) - 1

    of = lambda a, kind, **more: {"bufferView": keep(a.tobytes(), 34962), "componentType": 5126, "count": len(a), "type": kind, **more}
    accessors = [of(p, "VEC3", min=p.min(0).tolist(), max=p.max(0).tolist()), of(n, "VEC3"), of(uv, "VEC2"), of(t, "VEC4")]
    accessors.append({"bufferView": keep(f.tobytes(), 34963), "componentType": 5125, "count": len(f), "type": "SCALAR"})
    images = []
    for im in (relief, colour):
        held = io.BytesIO()
        im.save(held, "PNG")
        images.append({"bufferView": keep(held.getvalue()), "mimeType": "image/png"})
    gltf = {
        "asset": {"version": "2.0", "generator": "Solvane tools/reef/fans.py"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": name}],
        "materials": [{"name": "net", "alphaMode": "MASK", "alphaCutoff": 0.5, "normalTexture": {"index": 0},
                       "pbrMetallicRoughness": {"baseColorTexture": {"index": 1}, "metallicFactor": 0, "roughnessFactor": 0.85}}],
        "meshes": [{"name": name, "primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2, "TANGENT": 3}, "indices": 4, "material": 0}]}],
        "textures": [{"source": 0, "sampler": 0}, {"source": 1, "sampler": 0}], "images": images,
        "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}],
        "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(blob) + (-len(blob) % 4)}],
    }
    head = json.dumps(gltf, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    blob += b"\0" * (-len(blob) % 4)
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(blob)) + struct.pack("<I4s", len(head), b"JSON") + head
                     + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    print(f"{path.name}: {len(f) // 3} triangles, {path.stat().st_size // 1024} KB")


def build(name, picture):
    least, deep, tall, others = FANS[name]
    colour, solid = cut(picture, least, deep)
    foot = solid[int(solid.shape[0] * 0.95) :]
    stalk_u = float(np.nonzero(foot > 200)[1].mean() / solid.shape[1])
    for suffix, size, cells, sides, keep, swell in LEVELS:
        rgba, relief = sized(colour, solid, size, swell)
        mask = np.asarray(rgba)[..., 3]
        built = Built()
        sheet(built, mask, tall, stalk_u, cells, np.eye(3), False, 0.6)
        for k, (share, yaw, lean, mirrored) in enumerate(others[:keep]):
            sheet(built, mask, tall * share, stalk_u, max(3, int(cells * 0.6)), turn(yaw, lean), mirrored, 1.7 + k)
        stalk(built, mask, tall, stalk_u, sides)
        write(OUT / f"fan_{name}{suffix}.glb", built, rgba, relief, f"fan_{name}{suffix}")


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("pictures", type=pathlib.Path)
    ask.add_argument("--check", action="store_true", help="only show the cut-out of one picture on blue")
    args = ask.parse_args()
    if args.check:
        rgba, _ = sized(*cut(args.pictures, *FANS[args.pictures.stem][:2]), 1024, 0)
        ground = Image.new("RGBA", rgba.size, (30, 90, 160, 255))
        hard = np.array(rgba)
        hard[..., 3] = np.where(hard[..., 3] > 127, 255, 0)
        ground.alpha_composite(Image.fromarray(hard))
        ground.convert("RGB").save(args.pictures.with_suffix(".cut.png"))
        return
    for name in FANS:
        build(name, args.pictures / f"{name}.webp")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Give the reef's sponges a living skin (`sponges*.glb` and `boulder_*.glb` in
`game/assets/props/reef`).

A model that comes from a picture is as smooth as plastic. This lays the pores,
knobs and grain of a photographed skin over its colour and relief, projected from
the sides so that it neither stretches nor shows the model's seams, and pushes the
tubes and their rims a little out of true. The rock they stand on stays as it is.

    python3 tools/reef/sponge_skin.py <skin picture> <folder with the smooth models>

The skin lies in `calibration/seabed/concept/fans/sponge-skin.webp`; the smooth
models are AssetGenerator's `prop_reef_<name>`, named as here."""
import argparse
import io
import json
import pathlib
import struct

import numpy as np
from PIL import Image, ImageFilter

OUT = pathlib.Path(__file__).resolve().parents[2] / "game/assets/props/reef"
# Each model: what one skin picture covers, m, and whether its tubes are pushed
# out of true. The boulders wear the skin on their sponges and round corals.
MODELS = {"sponges": (0.42, True), "boulder_a": (0.6, False), "boulder_b": (0.6, False)}
KINDS = {5126: "<f4", 5125: "<u4", 5123: "<u2"}
WIDTH = {"VEC2": 2, "VEC3": 3, "VEC4": 4, "SCALAR": 1}


def tiling(path, size=1024):
    """The skin as brightness round 1, without a seam and without its slow shading."""
    im = Image.open(path).convert("L").resize((size, size), Image.Resampling.LANCZOS)
    a = np.asarray(im, np.float32) / 255
    slow = np.asarray(im.filter(ImageFilter.GaussianBlur(size / 9)), np.float32) / 255
    a = a / slow
    rolled = np.roll(a, (size // 2, size // 2), (0, 1))
    ramp = np.abs(np.linspace(-1, 1, size))
    edge = np.clip((np.maximum(ramp[None], ramp[:, None]) - 0.72) / 0.2, 0, 1)
    return a * (1 - edge) + rolled * edge


def look(skin, x, y):
    n = skin.shape[0]
    x, y = (x % 1) * n, (y % 1) * n
    i, j = x.astype(int), y.astype(int)
    fx, fy = x - i, y - j
    at = lambda a, b: skin[b % n, a % n]
    return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fy) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fy


def lump(p, wide, salt):
    """Smooth noise in space, -1 to 1: the same at the same spot, so nothing tears."""
    q = p / wide
    base = np.floor(q).astype(np.int64)
    f = q - base
    f = f * f * (3 - 2 * f)
    out = np.zeros(len(p))
    for c in np.ndindex(2, 2, 2):
        k = base + np.array(c)
        h = (k[:, 0] * 73856093 ^ k[:, 1] * 19349663 ^ k[:, 2] * 83492791 ^ salt * 2654435761) & 0xFFFFFFFF
        h = ((h ^ (h >> 15)) * 2246822519) & 0xFFFFFFFF
        h = (h ^ (h >> 13)) & 0xFFFF
        out += (h / 32767.5 - 1) * np.prod(np.where(np.array(c), f, 1 - f), axis=1)
    return out


def laid_out(size, uv, faces, values):
    """Each texel's value, spread from the corners of the face it belongs to."""
    out = np.zeros((size, size, values.shape[1]), np.float32)
    held = np.zeros((size, size), bool)
    at = uv * size - 0.5
    for f in faces:
        a, b, c = at[f]
        lo, hi = np.floor(np.minimum(np.minimum(a, b), c) - 1).astype(int), np.ceil(np.maximum(np.maximum(a, b), c) + 1).astype(int)
        lo, hi = np.maximum(lo, 0), np.minimum(hi, size - 1)
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9 or (hi < lo).any():
            continue
        x, y = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
        v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        u = 1 - v - w
        inside = np.minimum(np.minimum(u, v), w)
        # A rim round each face, for the filter; a face's own texels win.
        near = (inside > -0.35) & ((inside >= 0) | ~held[y, x])
        out[y[near], x[near]] = u[near, None] * values[f[0]] + v[near, None] * values[f[1]] + w[near, None] * values[f[2]]
        held[y[near], x[near]] |= inside[near] >= 0
    return out


def dress(source, target, skin, tile_m, bent):
    data = source.read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    gltf, blob = json.loads(data[20 : 20 + size]), data[28 + size :]
    views = gltf["bufferViews"]
    parts = [bytearray(blob[v.get("byteOffset", 0) :][: v["byteLength"]]) for v in views]
    prim = gltf["meshes"][0]["primitives"][0]

    def read(k):
        a = gltf["accessors"][k]
        return np.frombuffer(bytes(parts[a["bufferView"]]), KINDS[a["componentType"]]).reshape(-1, WIDTH[a["type"]]).astype(np.float64)

    of = prim["attributes"]
    p, n, uv, faces = read(of["POSITION"]), read(of["NORMAL"]), read(of["TEXCOORD_0"]), read(prim["indices"]).astype(int).reshape(-1, 3)
    material = gltf["materials"][0]
    image_of = lambda slot: gltf["images"][gltf["textures"][slot["index"]]["source"]]["bufferView"]
    colour_at, relief_at = image_of(material["pbrMetallicRoughness"]["baseColorTexture"]), image_of(material["normalTexture"])
    colour = np.asarray(Image.open(io.BytesIO(parts[colour_at])).convert("RGB"), np.float32) / 255
    relief = np.asarray(Image.open(io.BytesIO(parts[relief_at])).convert("RGB"), np.float32) / 127.5 - 1

    where = laid_out(colour.shape[0], uv, faces, np.hstack([p, n]).astype(np.float32))
    at, up = where[..., :3] / tile_m, np.abs(where[..., 3:]) ** 4
    up /= np.maximum(up.sum(-1, keepdims=True), 1e-6)
    pores = up[..., 0] * look(skin, at[..., 2], at[..., 1]) + up[..., 1] * look(skin, at[..., 0], at[..., 2]) + up[..., 2] * look(skin, at[..., 0], at[..., 1])
    strong = (colour.max(-1) - colour.min(-1)) / np.maximum(colour.max(-1), 0.05)
    mask = np.clip((strong - 0.55) / 0.15, 0, 1)
    mask = np.asarray(Image.fromarray((mask * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(3)), np.float32) / 255

    # Pale knobs, dark pores, and a slow drift of the colour itself.
    drift = lump(at.reshape(-1, 3).astype(np.float64), 0.55, 5).reshape(mask.shape)
    shade = np.clip(pores, 0.12, 1.5) ** 1.35 * (1 + 0.16 * drift)
    grown = np.clip(colour * shade[..., None], 0, 1)
    grown += (np.clip(pores - 1.04, 0, 0.3) * 0.7)[..., None] * (1 - grown)
    colour = colour * (1 - mask[..., None]) + grown * mask[..., None]
    gy, gx = np.gradient(pores * mask)
    k = 2.6 * colour.shape[0] / 1024
    relief[..., 0] -= gx * k
    relief[..., 1] += gy * k
    relief /= np.linalg.norm(relief, axis=-1, keepdims=True)

    def put(k, a):
        held = io.BytesIO()
        Image.fromarray(a.astype(np.uint8)).save(held, "PNG")
        parts[k] = bytearray(held.getvalue())

    put(colour_at, colour * 255 + 0.5)
    put(relief_at, relief * 127.5 + 127.5)

    # Out of true: what lies above the rock leans, bulges and has a ragged rim.
    free = np.clip((p[:, 1] - 0.3) / 0.3, 0, 1)[:, None] * bent
    moved = p + free * np.stack([lump(p, 0.17, s) * 0.02 + lump(p, 0.075, s + 9) * 0.011 for s in (1, 2, 3)], -1)
    a = gltf["accessors"][of["POSITION"]]
    parts[a["bufferView"]] = bytearray(moved.astype("<f4").tobytes())
    a["min"], a["max"] = moved.min(0).tolist(), moved.max(0).tolist()

    blob = b""
    for v, part in zip(views, parts):
        blob += b"\0" * (-len(blob) % 4)
        v["byteOffset"], v["byteLength"] = len(blob), len(part)
        blob += bytes(part)
    blob += b"\0" * (-len(blob) % 4)
    gltf["buffers"][0]["byteLength"] = len(blob)
    head = json.dumps(gltf, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    target.write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(blob)) + struct.pack("<I4s", len(head), b"JSON") + head
                       + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    print(f"{target.name}: {target.stat().st_size // 1024} KB")
    return colour


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("skin", type=pathlib.Path)
    ask.add_argument("models", type=pathlib.Path)
    args = ask.parse_args()
    if args.models.resolve() == OUT:
        ask.error("take the smooth models from AssetGenerator: these here have their skin already")
    skin = tiling(args.skin)
    for model, (tile_m, bent) in MODELS.items():
        for level in ("", "_lod1", "_lod2"):
            source = args.models / f"{model}{level}.glb"
            dress(source, OUT / source.name, skin, tile_m, bent)


if __name__ == "__main__":
    main()

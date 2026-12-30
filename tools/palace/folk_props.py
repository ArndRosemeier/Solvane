#!/usr/bin/env python3
"""The small things the ghosts of the palace handle: dough, a cloth to fold, a
page to turn and a blue flower that bites (`things` in data/townsfolk.json).

    python3 -B tools/palace/folk_props.py

writes game/assets/props/palace/palace_{dough,cloth,page,hydrangea_blue}.glb. The
flower is palace_hydrangea.glb in another colour. The same input gives the same files.
"""
import io
import json
import math
import struct
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parents[2] / "game/assets/props/palace"


def noise(n, cells, seed):
    """Smooth noise that tiles, 0 to 1."""
    grid = np.random.default_rng(seed).random((cells, cells))
    at = np.arange(n) * cells / n
    i, f = at.astype(int), at % 1
    f = f * f * (3 - 2 * f)
    j = (i + 1) % cells
    rows = grid[i][:, i] * (1 - f)[:, None] + grid[j][:, i] * f[:, None]
    ends = grid[i][:, j] * (1 - f)[:, None] + grid[j][:, j] * f[:, None]
    return rows * (1 - f)[None] + ends * f[None]


def paint(rgb, rough, seed, n=256):
    speck = 0.5 * noise(n, 6, seed) + 0.3 * noise(n, 23, seed + 1) + 0.2 * noise(n, 90, seed + 2)
    return np.clip(np.array(rgb)[None, None] * (1 + rough * (speck - 0.5))[..., None], 0, 255)


def png(pixels):
    out = io.BytesIO()
    Image.fromarray(np.uint8(pixels)).save(out, "PNG", optimize=True)
    return out.getvalue()


def write(name, points, uvs, faces, image, roughness):
    points, uvs, faces = np.float32(points), np.float32(uvs), np.uint32(faces)
    normals = np.zeros_like(points)
    a, b, c = (points[faces[:, k]] for k in range(3))
    for k in range(3):
        np.add.at(normals, faces[:, k], np.cross(b - a, c - a))
    normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-9)
    blob, views = b"", []
    for data in (points.tobytes(), normals.tobytes(), uvs.tobytes(), faces.tobytes(), image):
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)})
        blob += data + b"\0" * (-len(data) % 4)
    kinds = [(5126, "VEC3", len(points)), (5126, "VEC3", len(points)), (5126, "VEC2", len(points)), (5125, "SCALAR", faces.size)]
    accessors = [{"bufferView": i, "componentType": t, "type": k, "count": n} for i, (t, k, n) in enumerate(kinds)]
    accessors[0] |= {"min": points.min(0).tolist(), "max": points.max(0).tolist()}
    pack(name, {
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": name}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": 0}]}],
        "materials": [{"name": name, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": roughness}}],
        "textures": [{"source": 0}], "images": [{"bufferView": 4, "mimeType": "image/png"}],
        "accessors": accessors, "bufferViews": views, "buffers": [{"byteLength": len(blob)}],
    }, blob)


def pack(name, head, blob):
    text = json.dumps(head, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    size = 12 + 8 + len(text) + 8 + len(blob)
    out = struct.pack("<4sII", b"glTF", 2, size) + struct.pack("<I4s", len(text), b"JSON") + text
    path = HERE / f"{name}.glb"
    path.unlink(missing_ok=True)  # (Never into a file that is linked elsewhere.)
    path.write_bytes(out + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    print(path.name, size)


def dough():
    """A lump 0.24 m across that was pushed and folded over a few times."""
    around, up = 48, 24
    points, uvs, faces = [], [], []
    for j in range(up + 1):
        for i in range(around + 1):
            a, b = math.tau * (i % around) / around, math.pi * j / up
            d = np.array([math.sin(b) * math.cos(a), math.cos(b), math.sin(b) * math.sin(a)])
            r = 1 + 0.07 * math.sin(3 * d[0] + 2 * d[2] + 1) + 0.05 * math.sin(5 * d[2] - 3 * d[1]) + 0.03 * math.sin(9 * d[0] + 4 * d[1])
            # The crease where it was folded over.
            r -= 0.16 * math.exp(-((d[2] + 0.25 * d[0] - 0.12) / 0.10) ** 2) * max(d[1], 0) ** 0.5
            p = d * r * [0.12, 0.055, 0.105] + [0, 0.045, 0]
            p[1] = max(p[1], 0.0) if p[1] < 0.004 else p[1]
            points.append(p)
            uvs.append([i / around, j / up])
    for j in range(up):
        for i in range(around):
            k = j * (around + 1) + i
            faces += [[k, k + 1, k + around + 2], [k, k + around + 2, k + around + 1]]
    write("palace_dough", points, uvs, faces, png(paint((238, 222, 188), 0.22, 11)), 0.85)


def sheet(name, wide, deep, thick, bow, ripple, image, roughness):
    """A closed sheet from its hinge at x = 0 to x = `wide`, bowed up a little."""
    nx, nz = 16, 12
    points, uvs, faces = [], [], []
    for side in (1, -1):
        for j in range(nz + 1):
            for i in range(nx + 1):
                u, v = i / nx, j / nz
                y = bow * math.sin(math.pi * u) + ripple * math.sin(9 * u + 1) * math.sin(7 * v + 2) * u
                points.append([u * wide, y + side * thick / 2, (v - 0.5) * deep])
                uvs.append([u, v])
    n = (nx + 1) * (nz + 1)
    at = lambda s, i, j: s * n + j * (nx + 1) + i
    for j in range(nz):
        for i in range(nx):
            a, b, c, d = at(0, i, j), at(0, i, j + 1), at(0, i + 1, j + 1), at(0, i + 1, j)
            faces += [[a, b, c], [a, c, d], [a + n, c + n, b + n], [a + n, d + n, c + n]]
    rim = [(i, 0) for i in range(nx)] + [(nx, j) for j in range(nz)] + [(i, nz) for i in range(nx, 0, -1)] + [(0, j) for j in range(nz, 0, -1)]
    for (i, j), (k, l) in zip(rim, rim[1:] + rim[:1]):
        a, b = at(0, i, j), at(0, k, l)
        faces += [[a, b, b + n], [a, b + n, a + n]]
    write(name, points, uvs, faces, image, roughness)


def written():
    """A page: faded lines of a clerk's hand."""
    image = Image.fromarray(np.uint8(paint((232, 218, 184), 0.12, 21)))
    draw, rng = ImageDraw.Draw(image), np.random.default_rng(5)
    for row in range(34, 226, 13):
        x, end = 26, 232 if rng.random() > 0.2 else 150
        while x < end:
            w = int(rng.integers(5, 22))
            draw.line([(x + k, row + float(rng.normal(0, 1.1))) for k in range(0, min(w, end - x) + 1, 2)], fill=(92, 72, 58), width=1)
            x += w + 5
    return png(np.asarray(image))


def woven():
    """Linen with a blue border."""
    pixels = paint((229, 222, 205), 0.14, 31)
    pixels *= (0.96 + 0.04 * np.sign(np.sin(np.arange(256) * math.pi / 2 + 0.4)))[None, :, None]
    for at, wide in ((222, 9), (236, 3)):
        pixels[:, at:at + wide] *= np.array([0.42, 0.56, 0.82])
    return png(pixels)


def blue():
    raw = (HERE / "palace_hydrangea.glb").read_bytes()
    size = struct.unpack("<I", raw[12:16])[0]
    head = json.loads(raw[20:20 + size])
    petal = next(m for m in head["materials"] if m["name"] == "petal")
    petal["pbrMetallicRoughness"]["baseColorFactor"] = [0.10, 0.20, 0.80, 1]
    pack("palace_hydrangea_blue", head, raw[20 + size + 8:])


dough()
sheet("palace_cloth", 0.24, 0.34, 0.008, 0.004, 0.004, woven(), 0.95)
sheet("palace_page", 0.24, 0.29, 0.0016, 0.012, 0.0, written(), 0.8)
blue()

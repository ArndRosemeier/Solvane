"""Splits the lid of a barrow's log boat (`barrow_boat`): half a trunk of bog oak, bound with withies.

    python3 tools/creatures/barrow_lid.py <Engine>/engine/assets/surfaces/oak   (needs pillow)

The boat under it is a set piece (`log_boat` in game/src/dungeon/landmarks/barrow_hill.rs), 3 m
long along z with its rim 0.62 m up. The lid jolts while somebody pushes from inside, and slides
down on its +x side, where it leans against the hull. Writes
game/assets/creatures/creature_barrow_lid.glb.
"""
import io
import math
import random
import struct
import sys
from pathlib import Path

from PIL import Image

import thing_body

OUT = thing_body.GAME / "creatures/creature_barrow_lid.glb"
LONG, RADIUS, HIGH, RIM = 3.12, 0.66, 0.4, 0.625
TEXELS = 512
# Metres one tile of the oak covers.
TILE_M = 0.9


def turned(at_m, degrees):
    """Where the bone goes so that the middle of the lid's flat side lies at `at_m`."""
    a = math.radians(degrees)
    return (at_m[0] + math.sin(a) * RIM, at_m[1] - math.cos(a) * RIM, at_m[2] if len(at_m) > 2 else 0.0), degrees


def pose(seconds, at_m, degrees):
    return (seconds, 1, 1, *turned(at_m, degrees))


SHUT = (0.0, RIM)
CLIPS = {
    "Idle": [pose(0, SHUT, 0), pose(3.2, SHUT, 0)],
    "Hit": [pose(0, SHUT, 0), pose(0.06, (0.02, RIM + 0.075), -4.5), pose(0.13, (0.03, RIM), 0), pose(0.2, (0.0, RIM + 0.03), 2.5),
            pose(0.28, (-0.01, RIM), 0), pose(0.42, SHUT, 0)],
    "Death": [pose(0, SHUT, 0), pose(0.12, (0.05, RIM + 0.16), 7), pose(0.34, (0.55, RIM + 0.1), -8), pose(0.62, (1.0, 0.5), -36),
              pose(0.74, (1.19, 0.36), -27), pose(0.86, (1.2, 0.335), -31)],
}


class Skin:
    """Triangles with hard edges: every face has its own points."""

    def __init__(self):
        self.at, self.normal, self.uv, self.tangent = [], [], [], []

    def face(self, points, uvs):
        a, b, c = points[:3]
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
        size = math.sqrt(sum(x * x for x in n))
        if size < 1e-9:
            return
        n = [x / size for x in n]
        # The grain runs along z everywhere, so u does.
        along = [-n[2] * n[0], -n[2] * n[1], 1 - n[2] * n[2]]
        size = math.sqrt(sum(x * x for x in along))
        along = [x / size for x in along] if size > 1e-4 else [1.0, 0.0, 0.0]
        for i in range(1, len(points) - 1):
            for j in (0, i, i + 1):
                self.at.append(points[j])
                self.normal.append(n)
                self.uv.append(uvs[j])
                self.tangent.append([*along, 1.0])


def hull(skin, rng):
    """The split trunk, hewn in long facets, its butts cut off a little askew."""
    along, around = 14, 9
    bumps = [rng.uniform(0.93, 1.05) for _ in range(around + 1)]

    def ring(i):
        t = i / along
        end = 1 - 0.13 * abs(2 * t - 1) ** 6
        z = (t - 0.5) * LONG
        out = []
        for j in range(around + 1):
            a = math.pi * j / around
            r = bumps[j] * end * (1 + 0.035 * math.sin(i * 1.7 + j * 2.3))
            skew = 0.05 * math.cos(a * 2 + 1) if i in (0, along) else 0
            y = RIM + (math.sin(a) * HIGH * r if 0 < j < around else 0)
            out.append((math.cos(a) * RADIUS * (r if 0 < j < around else end), y, z + skew))
        return out

    rows = [ring(i) for i in range(along + 1)]
    round_m = math.pi * (RADIUS + HIGH) / 2

    def uv(i, j):
        return (i / along * LONG / TILE_M, j / around * round_m / TILE_M)

    for i in range(along):
        for j in range(around):
            skin.face([rows[i][j], rows[i][j + 1], rows[i + 1][j + 1], rows[i + 1][j]], [uv(i, j), uv(i, j + 1), uv(i + 1, j + 1), uv(i + 1, j)])
    # The flat side, seen once it has slid off.
    for i in range(along):
        a, b, c, d = rows[i][0], rows[i + 1][0], rows[i + 1][around], rows[i][around]
        skin.face([a, b, c, d], [(p[2] / TILE_M, p[0] / TILE_M) for p in (a, b, c, d)])
    for row, flip in ((rows[0], True), (rows[along], False)):
        points = row[::-1] if flip else row
        skin.face(points, [(p[0] / TILE_M, p[1] / TILE_M) for p in points])


def tube(skin, path, thick, sides=5):
    """A withy along `path`."""
    rings = []
    for i, p in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        d = [b[k] - a[k] for k in range(3)]
        size = math.sqrt(sum(x * x for x in d))
        d = [x / size for x in d]
        side = (0.0, 0.0, 1.0)
        up = [d[1] * side[2] - d[2] * side[1], d[2] * side[0] - d[0] * side[2], d[0] * side[1] - d[1] * side[0]]
        size = math.sqrt(sum(x * x for x in up))
        up = [x / size for x in up]
        rings.append([tuple(p[k] + thick * (math.cos(q) * side[k] + math.sin(q) * up[k]) for k in range(3))
                      for q in (2 * math.pi * s / sides for s in range(sides))])
    for i in range(len(rings) - 1):
        for s in range(sides):
            t = (s + 1) % sides
            quad = [rings[i][s], rings[i][t], rings[i + 1][t], rings[i + 1][s]]
            skin.face(quad, [(0.1 * i, 0.05 * s), (0.1 * i, 0.05 * s + 0.05), (0.1 * i + 0.1, 0.05 * s + 0.05), (0.1 * i + 0.1, 0.05 * s)])
    for ring, flip in ((rings[0], False), (rings[-1], True)):
        points = ring[::-1] if flip else ring
        skin.face(points, [(0, 0)] * sides)


def bands(skin, rng):
    for z in (-1.05, 0.02, 1.08):
        for turn in range(3):
            shift = z + 0.062 * (turn - 1)
            path = []
            for i in range(13):
                a = math.pi * i / 12
                wave = 0.012 * math.sin(i * 1.9 + turn * 2)
                path.append((math.cos(a) * (RADIUS + 0.035), RIM + 0.01 + math.sin(a) * (HIGH + 0.03 + wave), shift + wave))
            tube(skin, path, 0.031 + rng.uniform(0, 0.008))
        # The knot that holds them, on the side one sees.
        knot = [(-0.33 + 0.05 * i, RIM + HIGH * 0.93 + 0.05 * math.sin(i * 1.3), z + 0.13 * math.cos(i * 1.5)) for i in range(6)]
        tube(skin, knot, 0.03)


def pictures(folder):
    """The oak as the bog left it: nearly black, grey where it dried."""
    albedo = Image.open(folder / "albedo.jpg").convert("RGB").resize((TEXELS, TEXELS))
    dark = [albedo.getchannel(i).point(lambda v, k=k: min(255, int(12 + v * k))) for i, k in enumerate((0.62, 0.52, 0.45))]
    normal = Image.open(folder / "normal.jpg").convert("RGB").resize((TEXELS, TEXELS))
    for image, quality in ((Image.merge("RGB", dark), 88), (normal, 92)):
        out = io.BytesIO()
        image.save(out, "JPEG", quality=quality)
        yield out.getvalue()


def main(folder):
    rng, skin = random.Random(77), Skin()
    hull(skin, rng)
    bands(skin, rng)
    gltf = {"asset": {"version": "2.0", "generator": "barrow_lid.py"}, "bufferViews": [], "accessors": [], "images": [],
            "samplers": [{}], "textures": [{"source": i, "sampler": 0} for i in range(2)]}
    data = bytearray()

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(gltf["bufferViews"]) - 1

    def points(kind, values, **more):
        raw = b"".join(struct.pack(f"<{len(v)}f", *v) for v in values)
        gltf["accessors"].append({"bufferView": view(raw), "componentType": 5126, "count": len(values), "type": kind, **more})
        return len(gltf["accessors"]) - 1

    ends = [[f(p[i] for p in skin.at) for i in range(3)] for f in (min, max)]
    part = {"attributes": {"POSITION": points("VEC3", skin.at, min=ends[0], max=ends[1]), "NORMAL": points("VEC3", skin.normal),
                           "TEXCOORD_0": points("VEC2", skin.uv), "TANGENT": points("VEC4", skin.tangent)}, "material": 0}
    n = len(skin.at)
    gltf["accessors"].append({"bufferView": view(struct.pack(f"<{n}I", *range(n))), "componentType": 5125, "count": n, "type": "SCALAR"})
    part["indices"] = len(gltf["accessors"]) - 1
    for raw in pictures(folder):
        gltf["images"].append({"bufferView": view(raw), "mimeType": "image/jpeg"})
    gltf["materials"] = [{"name": "bog_oak", "normalTexture": {"index": 1}, "pbrMetallicRoughness": {
        "baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": 0.86}}]
    gltf["meshes"] = [{"name": "barrow_lid", "primitives": [part]}]
    gltf["nodes"] = [{"name": "barrow_lid", "mesh": 0}]
    thing_body.body(gltf, data, "creature_barrow_lid", CLIPS)
    thing_body.write(OUT, gltf, data)
    print(n // 3, "triangles,", OUT.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

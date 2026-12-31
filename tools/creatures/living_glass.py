"""Builds the standing mirror somebody steps out of (`living_glass`): a pointed glass 2.9 m high in a
tarnished silver frame under a sickle moon.

    python3 tools/creatures/living_glass.py <picture of the glass>   (needs numpy and pillow)

The glass is one picture on fifteen splinters, each on a bone of its own. They fit without a gap until
the thing dies: then they burst out towards +Z and come to rest on the floor, and the empty frame
stays. It faces +Z, so set it with its `yaw_deg` into the room. The picture (Meta Muse) is the pale
figure behind the glass; its prompt is in calibration/pale_conclave/concept/README.md. Writes
game/assets/creatures/creature_living_glass.glb.
"""
import io
import math
import random
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import thing_body

OUT = thing_body.GAME / "creatures/creature_living_glass.glb"
HALF, FOOT, SPRING, TOP = 0.86, 0.46, 2.35, 3.36
DEEP = 0.018


def outline(grow=0.0, n=9):
    """The glass from its lower left corner round: two uprights and a pointed arch."""
    h = HALF + grow
    # Each side of the arch is part of a circle about a point beyond the middle.
    rise = TOP + grow * 1.5 - SPRING
    r = (h * h + rise * rise) / (2 * h)
    a = math.asin(min(rise / r, 1.0))
    right = [(h - r + r * math.cos(a * i / n), SPRING + r * math.sin(a * i / n)) for i in range(n + 1)]
    left = [(-x, y) for x, y in reversed(right[:-1])]
    return [(-h, FOOT - grow), (h, FOOT - grow), *right, *left]


def cut(poly, p, q):
    """What of the convex `poly` lies nearer to `p` than to `q`."""
    mid, d = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2), (q[0] - p[0], q[1] - p[1])
    side = [(x - mid[0]) * d[0] + (y - mid[1]) * d[1] for x, y in poly]
    out = []
    for i, a in enumerate(poly):
        j = (i + 1) % len(poly)
        if side[i] <= 0:
            out.append(a)
        if (side[i] < 0) != (side[j] < 0) and side[i] != side[j]:
            t = side[i] / (side[i] - side[j])
            b = poly[j]
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    return out


class Skin:
    """Triangles with hard edges: every face has its own points."""

    def __init__(self):
        self.at, self.normal, self.uv, self.bone = [], [], [], []

    def face(self, points, uv, bone=0):
        a, b, c = (np.array(p, float) for p in points[:3])
        n = np.cross(b - a, c - a)
        size = np.linalg.norm(n)
        if size < 1e-9:
            return
        for i in range(1, len(points) - 1):
            for j in (0, i, i + 1):
                self.at.append(points[j])
                self.normal.append(n / size)
                self.uv.append(uv(points[j]))
                self.bone.append(bone)

    def box(self, lo, hi, uv):
        (x0, y0, z0), (x1, y1, z1) = lo, hi
        c = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
        for f in ((4, 6, 7, 5), (0, 1, 3, 2), (2, 3, 7, 6), (0, 4, 5, 1), (1, 5, 7, 3), (0, 2, 6, 4)):
            self.face([c[i] for i in f], uv)


def frame(skin):
    metal = lambda p: ((p[0] + p[2]) * 0.8, p[1] * 0.8)
    # Three mouldings, one behind the other, each a band between two outlines.
    for inner, outer, front, back in ((-0.03, 0.07, 0.07, -0.05), (0.07, 0.15, 0.13, -0.09), (0.15, 0.2, 0.05, -0.05)):
        a, b = outline(inner), outline(outer)
        for i in range(len(a)):
            j = (i + 1) % len(a)
            p, q, r, s = a[i], a[j], b[j], b[i]
            skin.face([(*s, front), (*r, front), (*q, front), (*p, front)], metal)
            skin.face([(*p, back), (*q, back), (*r, back), (*s, back)], metal)
            skin.face([(*s, back), (*r, back), (*r, front), (*s, front)], metal)
            skin.face([(*p, front), (*q, front), (*q, back), (*p, back)], metal)
    # Its foot: two steps and two claws.
    skin.box((-1.16, 0.0, -0.36), (1.16, 0.13, 0.36), metal)
    skin.box((-1.04, 0.13, -0.25), (1.04, 0.27, 0.25), metal)
    for s in (-1, 1):
        skin.box((s * 0.95 - 0.12, 0.0, -0.44), (s * 0.95 + 0.12, 0.09, 0.44), metal)
    # A sickle moon on the point, its horns up.
    mid, n = (0.0, TOP + 0.62), 18
    rim = lambda t, r, up: (mid[0] + r * math.sin(t), mid[1] + up - r * math.cos(t))
    turn = [(-2.3 + 4.6 * i / n) for i in range(n + 1)]
    for t, u in zip(turn, turn[1:]):
        p, q = rim(t, 0.34, 0.0), rim(u, 0.34, 0.0)
        thin = lambda v: 0.16 * max(math.cos(v / 2.3 * math.pi / 2), 0.02)
        r, s = rim(u, 0.34 - thin(u), 0.0), rim(t, 0.34 - thin(t), 0.0)
        skin.face([(*p, 0.045), (*q, 0.045), (*r, 0.045), (*s, 0.045)], metal)
        skin.face([(*s, -0.045), (*r, -0.045), (*q, -0.045), (*p, -0.045)], metal)
        skin.face([(*p, -0.045), (*q, -0.045), (*q, 0.045), (*p, 0.045)], metal)
        skin.face([(*s, 0.045), (*r, 0.045), (*r, -0.045), (*s, -0.045)], metal)


def splinters(skin, back, rng):
    """The glass in pieces, and where the middle of each is."""
    whole, spots = outline(), []
    while len(spots) < 15:
        p = (rng.uniform(-HALF, HALF), rng.uniform(FOOT, TOP - 0.2))
        if all(math.dist(p, q) > 0.42 for q in spots) or rng.random() < 0.002:
            spots.append(p)
    high = TOP - FOOT
    picture = lambda p: ((p[0] / HALF + 1) / 2, 1 - (p[1] - FOOT) / high)
    dark = lambda p: (p[0], p[1])
    for i, p in enumerate(spots):
        piece = whole
        for q in spots:
            if q != p:
                piece = cut(piece, p, q)
        skin.face([(*v, DEEP) for v in piece], picture, i + 1)
        back.face([(*v, 0.0) for v in reversed(piece)], dark, i + 1)
        for a, b in zip(piece, piece[1:] + piece[:1]):
            skin.face([(*a, 0.0), (*b, 0.0), (*b, DEEP), (*a, DEEP)], picture, i + 1)
    # The board the glass was laid on.
    board = outline(0.02)
    back.face([(*v, -0.03) for v in board], dark, 0)
    back.face([(*v, -0.045) for v in reversed(board)], dark, 0)
    return spots


def turned(axis, degrees):
    a = math.radians(degrees) / 2
    size = math.sqrt(sum(x * x for x in axis))
    return tuple(math.sin(a) * x / size for x in axis) + (math.cos(a),)


def fall(spot, rng):
    """One splinter's way to the floor: keys of (seconds, where its middle is, how it is turned)."""
    x, y = spot
    out = rng.uniform(0.5, 2.1)
    down = math.sqrt(2 * y / 9.8)
    side = rng.uniform(-0.5, 0.5)
    axis = (1.0, rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25))
    keys = [(0.0, (x, y, 0.0), 0.0), (0.05, (x, y, 0.04), rng.uniform(2, 9))]
    for i in range(1, 6):
        t = i / 5
        keys.append((0.05 + down * t, (x + side * t, max(y - 4.9 * (down * t) ** 2, 0.012), 0.04 + out * t), 9 + t * 200))
    end = keys[-1]
    keys[-1] = (end[0], end[1], 262)
    keys.append((end[0] + 0.1, (x + side, 0.05, out + 0.12), 275))
    keys.append((end[0] + 0.2, (x + side, 0.012 + 0.002 * rng.random(), out + 0.16), 270))
    # (Flat on its back or its face: a quarter turn about x and no other.)
    return [(t, p, turned(axis if t < end[0] else (1.0, 0.0, 0.0), a)) for t, p, a in keys]


def main(picture):
    rng = random.Random(1212)
    metal, glass, back = Skin(), Skin(), Skin()
    frame(metal)
    spots = splinters(glass, back, rng)
    data, views, accessors = bytearray(), [], []

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(views) - 1

    def add(kind, array, code="<f4", component=5126, **more):
        a = np.asarray(array, dtype=code)
        accessors.append({"bufferView": view(a.tobytes()), "componentType": component, "count": len(a), "type": kind, **more})
        return len(accessors) - 1

    def image(im, **how):
        raw = io.BytesIO()
        im.save(raw, how.pop("format"), **how)
        return view(raw.getvalue())

    parts = []
    for material, skin in enumerate((metal, glass, back)):
        at = np.array(skin.at, "<f4")
        parts.append({"material": material, "attributes": {
            "POSITION": add("VEC3", at, min=at.min(0).tolist(), max=at.max(0).tolist()),
            "NORMAL": add("VEC3", skin.normal), "TEXCOORD_0": add("VEC2", skin.uv),
            "JOINTS_0": add("VEC4", [(b, 0, 0, 0) for b in skin.bone], "u1", 5121),
            "WEIGHTS_0": add("VEC4", [(1, 0, 0, 0)] * len(skin.bone))},
            "indices": add("SCALAR", np.arange(len(at)), "<u4", 5125)})
    # Tarnish: grey silver with brown clouds and pits.
    noise = np.random.default_rng(5)
    clouds = sum(np.asarray(Image.fromarray(noise.random((n, n)).astype("f4")).resize((256, 256), 3)) * w for n, w in ((5, 0.5), (17, 0.3), (70, 0.2)))
    t = np.clip((clouds - 0.36) * 3.2, 0, 1)[..., None]
    silver = (np.array([92, 82, 76]) * (1 - t) + np.array([196, 200, 206]) * t) * (0.9 + 0.1 * noise.random((256, 256, 1)))
    images = [{"mimeType": "image/png", "bufferView": image(Image.fromarray(silver.astype("u1")), format="PNG", optimize=True)},
              {"mimeType": "image/jpeg", "bufferView": image(Image.open(picture).convert("RGB").resize((512, 896), Image.LANCZOS), format="JPEG", quality=88)}]
    binds = []
    for x, y in [(0.0, 0.0), *spots]:
        binds.append([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -x, -y, 0, 1])
    n = len(spots)
    gltf = {"asset": {"version": "2.0", "generator": "tools/creatures/living_glass.py"},
            "meshes": [{"name": "living_glass", "primitives": parts}],
            "images": images, "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}],
            "textures": [{"source": 0, "sampler": 0}, {"source": 1, "sampler": 0}],
            "materials": [
                {"name": "tarnished_silver", "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.7, "roughnessFactor": 0.42}},
                {"name": "glass", "pbrMetallicRoughness": {"baseColorTexture": {"index": 1}, "metallicFactor": 0.1, "roughnessFactor": 0.14},
                 "emissiveTexture": {"index": 1}, "emissiveFactor": [0.8, 0.85, 1.0]},
                {"name": "back", "pbrMetallicRoughness": {"baseColorFactor": [0.03, 0.03, 0.045, 1], "metallicFactor": 0.0, "roughnessFactor": 0.8}}],
            "skins": [{"name": "living_glass", "joints": list(range(1, n + 2)), "inverseBindMatrices": add("MAT4", binds)}],
            "nodes": [{"name": "creature_living_glass", "mesh": 0, "skin": 0}, {"name": "frame", "children": list(range(2, n + 2))},
                      *({"name": f"splinter{i:02}", "translation": [x, y, 0]} for i, (x, y) in enumerate(spots)),
                      {"name": "creature_living_glass_armature", "children": [0, 1]}],
            "scenes": [{"nodes": [n + 2]}], "scene": 0, "animations": []}
    still = turned((1, 0, 0), 0)
    falls = [fall(p, rng) for p in spots]
    end = max(f[-1][0] for f in falls)
    clips = {"Idle": [[(0, (x, y, 0), still), (3.2, (x, y, 0), still)] for x, y in spots],
             "Hit": [[(0, (x, y, 0), still), (0.05, (x, y, rng.uniform(0.005, 0.03)), turned((1, rng.uniform(-1, 1), 0), rng.uniform(-3, 3))),
                      (0.13, (x, y, 0), turned((1, 0, 0), rng.uniform(-1, 1))), (0.3, (x, y, 0), still)] for x, y in spots],
             "Death": [[*f, *([(end, *f[-1][1:])] if f[-1][0] < end else [])] for f in falls]}
    for name, tracks in clips.items():
        made = {"name": name, "samplers": [], "channels": []}
        for i, keys in enumerate(tracks):
            when = add("SCALAR", [k[0] for k in keys], min=[0.0], max=[float(keys[-1][0])])
            for path, kind, k in (("translation", "VEC3", 1), ("rotation", "VEC4", 2)):
                made["samplers"].append({"input": when, "output": add(kind, [key[k] for key in keys]), "interpolation": "LINEAR"})
                made["channels"].append({"sampler": len(made["samplers"]) - 1, "target": {"node": 2 + i, "path": path}})
        gltf["animations"].append(made)
    gltf["accessors"], gltf["bufferViews"] = accessors, views
    thing_body.write(OUT, gltf, data)
    print(len(metal.at) // 3 + len(glass.at) // 3 + len(back.at) // 3, "triangles,", OUT.stat().st_size // 1024, "KB,", round(end, 2), "s to fall")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]))

#!/usr/bin/env python3
"""The mushroom people of Lanterncap Wood, and their young in the bud.

    python3 tools/creatures/cap_folk.py

Reads creature_briar_spriggan.glb and grows mushrooms on it: a cap on the head, brackets on
shoulders, back and arms, for the mother a second cap over the first and a mantle of gills. Each hangs on
one bone, so every clip carries it. Writes creature_cap_tender.glb, creature_cap_walker.glb,
creature_gillmother.glb, a cave cricket overgrown with caps
(creature_cap_spitter.glb) and the thing they get up from, creature_cap_bud.glb (thing_body.py), all in
game/assets/creatures. Needs numpy and Pillow, no Blender."""
import io
import json
import math
import struct

import numpy as np
from PIL import Image

import thing_body
from crowned_rat import HERE, read, rows

SIZE = 512
Y = np.array([0.0, 1.0, 0.0])


def noise(rng, cells):
    """Soft noise that closes round the edge, -0.5 to 0.5."""
    small = np.pad(rng.random((cells, cells)), 1, mode="wrap")
    big = Image.fromarray((small * 255).astype("uint8")).resize((SIZE, SIZE), Image.BICUBIC)
    return np.asarray(big, float) / 255 - 0.5


def paint(seed, top, spots, under):
    """The atlas: a cap from above on the left, its gills from below on the right."""
    rng = np.random.default_rng(seed)
    v, u = np.mgrid[0:SIZE, 0:SIZE] / (SIZE - 1) * 2 - 1
    r, a = np.hypot(u, v), np.arctan2(v, u)
    top, spots, under = (np.array(c, float) for c in (top, spots, under))
    grain = noise(rng, 9) * 0.5 + noise(rng, 31) * 0.4 + noise(rng, 90) * 0.3
    streak = np.sin(a * 46 + 5 * noise(rng, 7)) * np.clip(r - 0.45, 0, 1)
    light = 1.02 - 0.42 * r ** 3 + grain * 0.45 + streak * 0.14
    cap = top * light[..., None]
    # The crown is darker, the rim paler, and warts of the old veil sit between them.
    cap = cap * (0.72 + 0.28 * np.clip(r / 0.5, 0, 1))[..., None]
    for _ in range(90):
        d, w = rng.random() ** 0.6 * 0.86, rng.uniform(0.012, 0.045)
        t = rng.random() * 2 * math.pi
        wart = np.clip(1.4 - np.hypot(u - d * math.cos(t), v - d * math.sin(t)) / w, 0, 1)[..., None]
        cap = cap * (1 - wart) + spots * (0.75 + grain[..., None] * 0.6) * wart
    rim = np.clip((r - 0.93) / 0.05, 0, 1)[..., None]
    cap = cap * (1 - 0.6 * rim) + spots * 0.6 * rim
    gill = 0.62 + 0.38 * np.abs(np.sin(a * 60 + 0.8 * noise(rng, 11))) ** 0.6
    low = under * (gill * (0.55 + 0.5 * np.clip(r, 0, 1)) + grain * 0.25)[..., None]
    out = io.BytesIO()
    Image.fromarray(np.clip(np.concatenate([cap, low], 1), 0, 255).astype("uint8")).save(out, "JPEG", quality=90)
    return out.getvalue()


class Flesh:
    def __init__(self):
        self.p, self.uv, self.f, self.bone = [], [], [], []

    def grid(self, points, uv, bone, flip=False):
        first, (n, m) = len(self.p), points.shape[:2]
        self.p += list(points.reshape(-1, 3))
        self.uv += list(uv.reshape(-1, 2))
        self.bone += [bone] * (n * m)
        for i in range(n - 1):
            for k in range(m - 1):
                a, b, c, d = (first + i * m + k, first + i * m + k + 1, first + (i + 1) * m + k + 1, first + (i + 1) * m + k)
                self.f += [(a, c, b), (a, d, c)] if flip else [(a, b, c), (a, c, d)]

    def cap(self, rng, at, r, high, bone, up=Y, around=48, share=1.0, facing=0.0, sag=0.25, torn=0.0):
        """A cap whose rim lies round `at`; `share` of a circle for a bracket on bark, looking `facing`."""
        up = np.array(up, float) / np.linalg.norm(up)
        x = np.cross(up, [0, 0, 1]) if abs(up[2]) < 0.9 else np.cross(up, [1, 0, 0])
        x /= np.linalg.norm(x)
        z = np.cross(x, up)
        a = facing + (np.linspace(0, 1, around + 1) - 0.5) * 2 * math.pi * share
        p1, p2 = rng.random(2) * 6
        wave = 1 + 0.05 * np.sin(a * 5 + p1) + 0.03 * np.sin(a * 11 + p2)
        droop = 0.05 * np.sin(a * 4 + p2)
        if torn:
            wave = wave - torn * np.clip(np.sin(a * 7 + p1) - 0.62, 0, 1)
        if share == 1:
            wave[-1], droop[-1] = wave[0], droop[0]

        def ring(t, y, w):
            d = x * np.cos(a)[:, None] + z * np.sin(a)[:, None]
            return at + d * (t * r * (1 + (wave - 1) * w))[:, None] + up * (y * high + droop * w * high)[:, None]

        def flat(t, side):
            return np.stack([0.25 + side * 0.5 + 0.245 * t * np.cos(a), 0.5 + 0.49 * t * np.sin(a)], 1)

        one = np.ones_like(a)
        over = [(0.0, 1.0), (0.12, 0.99), (0.3, 0.93), (0.5, 0.8), (0.7, 0.57), (0.86, 0.28), (0.96, 0.0), (1.0, -sag)]
        self.grid(np.stack([ring(t * one, y * one, t) for t, y in over]), np.stack([flat(t, 0) for t, _ in over]), bone, True)
        fold = np.where(np.arange(len(a)) % 2 == 0, 0.11, 0.0)
        under = [(1.0, -sag, 0.0), (0.94, -sag * 0.75, 0.5), (0.7, 0.12, 1.0), (0.4, 0.26, 1.0), (0.14, 0.22, 0.3)]
        self.grid(np.stack([ring(t * one, y - fold * k, t) for t, y, k in under]), np.stack([flat(t, 1) for t, *_ in under]), bone)

    def stem(self, foot, top, r0, r1, bone, sides=14):
        a = np.linspace(0, 2 * math.pi, sides + 1)
        t = np.linspace(0, 1, 6)
        ring = np.stack([np.cos(a), np.zeros_like(a), np.sin(a)], 1)
        foot, top = np.array(foot, float), np.array(top, float)
        r = r0 + (r1 - r0) * t ** 0.7
        pts = np.stack([foot + (top - foot) * s + ring * w * (1 + 0.05 * np.sin(a * 5))[:, None] for s, w in zip(t, r)])
        uv = np.stack([np.stack([0.75 + 0.07 * np.cos(a), 0.5 + 0.1 * np.sin(a) + 0.05 * s], 1) for s in t])
        self.grid(pts, uv, bone, True)

    def mantle(self, rng, high, low, r0, r1, bone, folds=17):
        """Gills that hang from a body like a robe, open in front."""
        a = np.linspace(-0.86 * math.pi, 0.86 * math.pi, 120) - math.pi / 2
        t = np.linspace(0, 1, 9)
        hang = 1 - 0.16 * np.abs(np.sin(a * 3.5 + rng.random() * 6))
        pts, uv = [], []
        for s in t:
            r = (r0 + (r1 - r0) * s ** 0.8) * (1 + (0.02 + 0.1 * s) * np.sin(a * folds))
            pts.append(np.stack([np.cos(a) * r, high + (low - high) * s * hang, np.sin(a) * r * 0.85], 1))
            uv.append(np.stack([0.75 + (0.1 + 0.14 * s) * np.cos(a), 0.5 + (0.2 + 0.28 * s) * np.sin(a)], 1))
        self.grid(np.stack(pts), np.stack(uv), bone, True)

    def arrays(self):
        p, f = np.array(self.p, float), np.array(self.f)
        n = np.zeros_like(p)
        side = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
        for k in range(3):
            np.add.at(n, f[:, k], side)
        n /= np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]
        return p.astype(np.float32), n.astype(np.float32), np.array(self.uv, np.float32), f


def attach(doc, blob, flesh, picture, joints):
    """`flesh` as one more primitive of the mesh; `joints` says whether a skeleton holds it."""
    def add(data, kind, wide, bounds=False):
        blob.extend(b"\0" * (-len(blob) % 4))
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": data.nbytes})
        blob.extend(data.tobytes())
        a = {"bufferView": len(doc["bufferViews"]) - 1, "componentType": kind, "count": len(data), "type": wide}
        doc["accessors"].append(a | ({"min": data.min(0).tolist(), "max": data.max(0).tolist()} if bounds else {}))
        return len(doc["accessors"]) - 1

    p, n, uv, f = flesh.arrays()
    blob.extend(b"\0" * (-len(blob) % 4))
    doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(picture)})
    blob.extend(picture)
    for key in ("images", "textures", "samplers", "materials"):
        doc.setdefault(key, [])
    doc["images"].append({"bufferView": len(doc["bufferViews"]) - 1, "mimeType": "image/jpeg"})
    doc["samplers"].append({"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071})
    doc["textures"].append({"source": len(doc["images"]) - 1, "sampler": len(doc["samplers"]) - 1})
    doc["materials"].append({"name": "cap", "doubleSided": True, "pbrMetallicRoughness": {
        "baseColorTexture": {"index": len(doc["textures"]) - 1}, "metallicFactor": 0.0, "roughnessFactor": 0.62}})
    at = {"POSITION": add(p, 5126, "VEC3", True), "NORMAL": add(n, 5126, "VEC3"), "TEXCOORD_0": add(uv, 5126, "VEC2")}
    if joints:
        on = np.zeros((len(p), 4), np.uint8)
        on[:, 0] = flesh.bone
        whole = np.zeros((len(p), 4), np.float32)
        whole[:, 0] = 1
        at |= {"JOINTS_0": add(on, 5121, "VEC4"), "WEIGHTS_0": add(whole, 5126, "VEC4")}
    doc["meshes"][0]["primitives"].append({"attributes": at, "indices": add(f.astype(np.uint32).reshape(-1, 1), 5125, "SCALAR"),
                                           "material": len(doc["materials"]) - 1})
    return len(f)


def folk(name, seed, colours, grow, on="creature_briar_spriggan"):
    doc, blob = read(HERE / f"{on}.glb")
    bones = [doc["nodes"][j]["name"] for j in doc["skins"][0]["joints"]]
    flesh, rng = Flesh(), np.random.default_rng(seed)
    grow(flesh, rng, bones.index)
    n = attach(doc, blob, flesh, paint(seed, *colours), True)
    thing_body.write(HERE / f"{name}.glb", doc, blob)
    print(f"{name}: {n} triangles of mushroom")


def brackets(flesh, rng, bone, spots):
    for on, at, r, facing, tilt in spots:
        flesh.cap(rng, np.array(at), r, r * 0.42, bone(on), up=tilt, around=16, share=0.62, facing=facing, sag=0.3)


BACK = math.pi * 1.5
SHOULDERS = [("chest", (0.13, 1.03, -0.13), 0.13, BACK, (0.1, 1, -0.1)), ("chest", (-0.1, 0.93, -0.16), 0.11, BACK, (-0.1, 1, -0.1)),
             ("chest", (0.05, 0.82, -0.17), 0.09, BACK, (0, 1, -0.2)), ("upper_arm.L", (0.24, 0.98, -0.03), 0.1, 0.0, (0.3, 1, 0)),
             ("upper_arm.R", (-0.25, 0.92, -0.03), 0.085, math.pi, (-0.3, 1, 0)), ("forearm.L", (0.32, 0.73, -0.02), 0.06, 0.0, (0.3, 1, 0))]


def tender(flesh, rng, bone):
    flesh.stem((0, 1.3, -0.02), (0, 1.5, -0.04), 0.1, 0.07, bone("head"))
    flesh.cap(rng, np.array([0, 1.45, -0.03]), 0.34, 0.2, bone("head"), up=(0.06, 1, 0.12), sag=0.35)
    brackets(flesh, rng, bone, SHOULDERS[:4])


def walker(flesh, rng, bone):
    flesh.stem((0, 1.3, -0.02), (0.02, 1.52, -0.05), 0.12, 0.1, bone("head"))
    flesh.cap(rng, np.array([0.02, 1.5, -0.04]), 0.56, 0.17, bone("head"), up=(-0.1, 1, 0.1), around=64, sag=0.5, torn=0.5)
    flesh.cap(rng, np.array([0.2, 1.66, -0.16]), 0.13, 0.09, bone("head"), up=(0.4, 1, -0.2), around=20)
    brackets(flesh, rng, bone, SHOULDERS + [("chest", (-0.16, 1.06, -0.1), 0.15, BACK, (-0.2, 1, -0.1))])


def mother(flesh, rng, bone):
    flesh.stem((0, 1.28, -0.02), (0, 1.86, -0.08), 0.14, 0.08, bone("head"))
    flesh.cap(rng, np.array([0, 1.5, -0.04]), 0.68, 0.24, bone("head"), up=(0, 1, 0.08), around=80, sag=0.42)
    flesh.cap(rng, np.array([0, 1.84, -0.08]), 0.36, 0.2, bone("head"), up=(0.05, 1, 0.02), around=56, sag=0.4)
    flesh.mantle(rng, 1.12, 0.34, 0.2, 0.44, bone("chest"))
    brackets(flesh, rng, bone, SHOULDERS)


def spitter(flesh, rng, bone):
    """A cave cricket that carries what it eats: caps out of its back, a swollen one behind."""
    for z, y, on, r, lean in [(0.17, 0.41, "body", 0.1, 0.25), (-0.02, 0.42, "abdomen", 0.15, -0.1), (-0.2, 0.4, "abdomen", 0.19, 0.12), (-0.38, 0.33, "abdomen", 0.12, -0.3)]:
        at = np.array([lean * 0.12, y, z])
        up = np.array([lean, 1.0, -0.25])
        flesh.stem(at - Y * 0.03, at + up * r * 0.75, r * 0.34, r * 0.26, bone(on), 9)
        flesh.cap(rng, at + up * r * 0.62, r, r * 0.75, bone(on), up=up, around=28, sag=0.45)
    for x, z in [(0.13, 0.02), (-0.14, -0.1), (0.12, -0.28), (-0.11, 0.14)]:
        at = np.array([x, 0.35, z])
        flesh.cap(rng, at, 0.06, 0.045, bone("abdomen"), up=(x * 5, 1, 0), around=14)


def bud(flesh, rng):
    """A cap as big as a cartwheel that has not opened yet, a ring of small ones round it."""
    flesh.stem((0, -0.06, 0), (0, 0.42, 0), 0.27, 0.2, 0)
    flesh.cap(rng, np.array([0, 0.36, 0]), 0.42, 0.42, 0, up=(0.05, 1, 0.08), around=56, sag=0.5)
    for i in range(7):
        a = i * 0.9 + rng.uniform(-0.2, 0.2)
        d, r = rng.uniform(0.44, 0.66), rng.uniform(0.07, 0.15)
        at = np.array([math.cos(a) * d, 0, math.sin(a) * d])
        flesh.stem(at - Y * 0.04, at + Y * r * 1.1, r * 0.36, r * 0.3, 0, 8)
        flesh.cap(rng, at + Y * r, r, r * 0.8, 0, around=20, sag=0.4)


def main():
    folk("creature_cap_tender", 11, [(196, 116, 66), (240, 214, 168), (232, 206, 158)], tender)
    folk("creature_cap_walker", 23, [(142, 104, 78), (206, 190, 158), (214, 186, 140)], walker)
    folk("creature_gillmother", 37, [(38, 134, 150), (214, 240, 226), (206, 246, 226)], mother)
    folk("creature_cap_spitter", 41, [(206, 176, 66), (250, 240, 190), (240, 226, 150)], spitter, "creature_cave_cricket")
    flesh = Flesh()
    bud(flesh, np.random.default_rng(5))
    doc, blob = {"asset": {"version": "2.0"}, "bufferViews": [], "accessors": [], "meshes": [{"primitives": []}], "nodes": [{"mesh": 0}]}, bytearray()
    attach(doc, blob, flesh, paint(5, (196, 116, 66), (240, 214, 168), (232, 206, 158)), False)
    thing_body.body(doc, blob, "creature_cap_bud", thing_body.CLIPS)
    thing_body.write(HERE / "creature_cap_bud.glb", doc, blob)


if __name__ == "__main__":
    main()

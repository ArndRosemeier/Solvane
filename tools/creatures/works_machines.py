#!/usr/bin/env python3
"""The machines of the Rustworks: boiler hands, riveters, the press hand, belt mites, Rivetjaw, and
the alarm bell that wakes them.

    python3 tools/creatures/works_machines.py

Each takes the skeleton and the clips of a creature that is there already and nothing of its skin:
boxes, drums and domes of iron, each riveted to one bone, so that a machine moves like one. The
four plates they are cut from are pictures beside this file (works/*.jpg). Writes creature_works_*.glb
and creature_alarm_bell.glb into game/assets/creatures, and the hand that will never wake again into
game/assets/props/works. Needs numpy and Pillow, no Blender."""
import io
import math

import numpy as np
from PIL import Image

import thing_body
from crowned_rat import HERE, read, rows

PLATES = HERE.parents[2] / "tools/creatures/works"
TILE = 512
IRON, BRASS, RUST, GRATE, BRICK, BELT, SLAG, WOOD, BRONZE, MARBLE, TEAL = range(11)
NAMES = ("iron", "brass", "rust", "grate", "brick", "belt", "slag", "wood", "bronze", "marble", "teal")
# Of brick to wood only the props of the works are made (tools/works_props.py), of the last three
# the machines round the heart (heart_machines.py).
ROUGH = (0.0, -0.16, 0.22, 0.0, 0.28, 0.1, 0.2, 0.15, -0.1, 0.05, 0.0)
METAL = (0.75, 0.9, 0.2, 0.3, 0.0, 0.0, 0.0, 0.0, 0.85, 0.0, 0.3)
Y = np.array([0.0, 1.0, 0.0])
Z = np.array([0.0, 0.0, 1.0])


def jpeg(pixels):
    out = io.BytesIO()
    Image.fromarray(np.clip(pixels, 0, 255).astype("uint8")).save(out, "JPEG", quality=88)
    return out.getvalue()


def atlas(kinds):
    """These plates in two rows; what glows of them; how rough and how much metal."""
    n = len(kinds)
    tiles = [np.asarray(Image.open(PLATES / f"{NAMES[k]}.jpg").convert("RGB").resize((TILE, TILE), Image.LANCZOS), float) for k in kinds]

    def rows_of(parts):
        return np.concatenate([np.concatenate(parts[:n // 2], 1), np.concatenate(parts[n // 2:], 1)], 0)

    def hot(k):
        lit = {GRATE: 0, SLAG: 0, TEAL: 1}.get(kinds[k])
        return np.zeros_like(tiles[k]) if lit is None else np.clip((tiles[k][..., lit] - 120) / 90, 0, 1)[..., None] * tiles[k]

    def kind(k):
        grey = tiles[k].mean(2)
        rough = np.clip(0.62 - 0.12 * (grey - grey.mean()) / 60 + ROUGH[kinds[k]], 0.2, 1) * 255
        return np.stack([np.zeros_like(rough), rough, np.full_like(rough, METAL[kinds[k]] * 255)], 2)

    return tuple(jpeg(rows_of([of(k) for k in range(n)])) for of in (lambda k: tiles[k], hot, kind))


def turned(a, b):
    """Two directions across the way from `a` to `b`."""
    along = (b - a) / np.linalg.norm(b - a)
    x = np.cross(along, Z if abs(along[2]) < 0.9 else Y)
    x /= np.linalg.norm(x)
    return along, x, np.cross(along, x)


class Iron:
    """Hard parts, each on one bone. Every face has corners of its own, so edges stay sharp.
    `kinds`: what each plate is cut from, four, six or eight of them."""

    def __init__(self, rng, kinds=(IRON, BRASS, RUST, GRATE)):
        self.rng, self.kinds, self.plates = rng, tuple(kinds), len(kinds)
        self.p, self.n, self.uv, self.f, self.bone = [], [], [], [], []

    def _uv(self, u, v, plate, whole):
        """Metres on a face to a place on its plate: somewhere on it, or the whole of it."""
        u, v = np.asarray(u, float), np.asarray(v, float)
        wide, high = np.ptp(u) or 1e-6, np.ptp(v) or 1e-6
        u, v = u - u.min(), v - v.min()
        if whole:
            u, v = u / wide, v / high
        else:
            k = min(1.25, 0.94 / wide, 0.94 / high)
            u, v = u * k, v * k
            u, v = u + self.rng.random() * (0.96 - np.ptp(u)), v + self.rng.random() * (0.96 - np.ptp(v))
        u, v = 0.015 + 0.97 * u, 0.015 + 0.97 * v
        wide = self.plates // 2
        return np.stack([(plate % wide + u) / wide, (plate // wide + v) / 2], -1)

    def face(self, points, plate, bone, inside, whole=False):
        """A flat piece that looks away from `inside`, a point behind it."""
        q = np.array(points, float)
        n = np.cross(q[1] - q[0], q[2] - q[0])
        if n @ (q.mean(0) - inside) < 0:
            q = np.concatenate([q[1::-1], q[:1:-1]])
            n = -n
        n /= np.linalg.norm(n)
        x = (q[1] - q[0]) / np.linalg.norm(q[1] - q[0])
        first = len(self.p)
        self.p += list(q)
        self.n += list(np.repeat(n[None], len(q), 0))
        self.uv += list(self._uv((q - q[0]) @ x, -(q - q[0]) @ np.cross(n, x), plate, whole))
        self.bone += [bone] * len(q)
        self.f += [(first, first + i, first + i + 1) for i in range(1, len(q) - 1)]

    def box(self, at, size, plate, bone, turn=(0, 0, 0), taper=1.0, edge=0.02, front=None):
        """A box with cut edges. `taper` narrows its top, `front` is the plate of the side toward +Z."""
        h = np.array(size, float) / 2
        edge = min(edge, *(h * 0.45))
        cx, cy, cz = (math.cos(math.radians(t)) for t in turn)
        sx, sy, sz = (math.sin(math.radians(t)) for t in turn)
        spin = (np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
                @ np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]))

        def put(p):
            p = np.array(p, float)
            k = 1 + (taper - 1) * (p[1] / h[1] + 1) / 2
            return np.array(at, float) + spin @ (p * [k, 1, k])

        mid, corner = np.array(at, float), {}
        for sx_ in (-1, 1):
            for sy_ in (-1, 1):
                for sz_ in (-1, 1):
                    s = np.array([sx_, sy_, sz_])
                    for axis in range(3):
                        inner = h - edge
                        inner[axis] = h[axis]
                        corner[(sx_, sy_, sz_, axis)] = put(s * inner)
        for axis in range(3):
            u, v = (axis + 1) % 3, (axis + 2) % 3
            for s in (-1, 1):
                ring = []
                for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    k = [0, 0, 0]
                    k[axis], k[u], k[v] = s, a, b
                    ring.append(corner[(*k, axis)])
                shows = front is not None and axis == 2 and s == 1
                self.face(ring, front if shows else plate, bone, mid, shows)
            # The cut edge between this pair of sides and the next.
            for s in (-1, 1):
                for t in (-1, 1):
                    ring = []
                    for w, side in ((-1, axis), (1, axis), (1, u), (-1, u)):
                        k = [0, 0, 0]
                        k[axis], k[u], k[v] = s, t, w
                        ring.append(corner[(*k, side)])
                    self.face(ring, plate, bone, mid)
        for sx_ in (-1, 1):
            for sy_ in (-1, 1):
                for sz_ in (-1, 1):
                    self.face([corner[(sx_, sy_, sz_, a)] for a in range(3)], plate, bone, mid)

    def turn(self, a, b, profile, plate, bone, sides=16, caps=True, hollow=False):
        """Turned on a lathe from `a` to `b`: `profile` is (share of the way, radius).
        `hollow`: seen from within, like the mouth of a bell."""
        a, b = np.array(a, float), np.array(b, float)
        along, x, z = turned(a, b)
        long = np.linalg.norm(b - a)
        ang = np.linspace(0, 2 * math.pi, sides + 1)
        ring = np.cos(ang)[:, None] * x + np.sin(ang)[:, None] * z
        for (t0, r0), (t1, r1) in zip(profile, profile[1:]):
            slope = np.hypot(r1 - r0, (t1 - t0) * long) or 1.0
            n = (ring * (t1 - t0) * long - along * (r1 - r0)) / slope
            n = -n if hollow else n
            if plate == BRICK:
                self._courses(a, along, ring, n, [(t0 * long, r0), (t1 * long, r1)], bone)
                continue
            first, girth = len(self.p), 2 * math.pi * max(r0, r1)
            for t, r in ((t0, r0), (t1, r1)):
                self.p += list(a + along * long * t + ring * r)
                self.n += list(n)
            u = np.tile(np.linspace(0, min(girth, 0.75), sides + 1), 2)
            v = np.repeat([0, min(slope, 0.75)], sides + 1)
            self.uv += list(self._uv(u, v, plate, False))
            self.bone += [bone] * (2 * sides + 2)
            for i in range(sides):
                p, q, r, s = first + i, first + i + 1, first + sides + 2 + i, first + sides + 1 + i
                self.f += [(p, s, r), (p, r, q)] if hollow else [(p, r, s), (p, q, r)]
        if caps:
            for t, r in (profile[0], profile[-1]):
                if r > 1e-3:
                    self.face(a + along * long * t + ring[:-1] * r, plate, bone, (a + b) / 2)

    def _courses(self, a, along, ring, n, ends, bone):
        """A ring of masonry: every side has its own bricks in their true size, and the courses meet."""
        wide = self.plates // 2
        (h0, r0), (h1, r1) = ends
        for i in range(len(ring) - 1):
            first = len(self.p)
            for k, h, r in ((i, h0, r0), (i + 1, h0, r0), (i + 1, h1, r1), (i, h1, r1)):
                self.p.append(a + along * h + ring[k] * r)
                self.n.append(n[k])
            side = min(np.linalg.norm(self.p[first + 1] - self.p[first]) * 1.1, 0.9)
            left, high = (i * 0.37) % (0.96 - side) + 0.02, min(abs(h1 - h0) * 1.1, 0.96)
            uv = np.array([(left, 0.98), (left + side, 0.98), (left + side, 0.98 - high), (left, 0.98 - high)])
            self.uv += list(np.stack([(BRICK % wide + uv[:, 0]) / wide, (BRICK // wide + uv[:, 1]) / 2], -1))
            self.bone += [bone] * 4
            self.f += [(first, first + 2, first + 3), (first, first + 1, first + 2)]

    def rod(self, a, b, r, plate, bone, sides=10, collar=None):
        """A bar, with a collar of brass at either end if asked."""
        self.turn(a, b, [(0, r), (1, r)], plate, bone, sides)
        a, b = np.array(a, float), np.array(b, float)
        for t in (0.12, 0.88) if collar is not None else ():
            mid, d = a + (b - a) * t, (b - a) / np.linalg.norm(b - a)
            self.turn(mid - d * r * 0.5, mid + d * r * 0.5, [(0, r * 1.35), (1, r * 1.35)], collar, bone, sides)

    def ball(self, at, r, plate, bone, sides=14):
        at = np.array(at, float)
        steps = [(0.5 - 0.5 * math.cos(a), math.sin(a) * r) for a in np.linspace(0, math.pi, 7)]
        self.turn(at - Y * r, at + Y * r, steps, plate, bone, sides, caps=False)

    def rivets(self, at, step, n, r, bone, out=(0, 0, 1)):
        """Heads in a row, looking `out`."""
        out = np.array(out, float)
        for i in range(n):
            p = np.array(at, float) + np.array(step, float) * i
            self.turn(p - out * r * 0.3, p + out * r * 0.7, [(0, r), (0.6, r * 0.85), (1, r * 0.35)], BRASS, bone, 6)

    def gear(self, at, axis, r, thick, teeth, plate, bone):
        at, axis = np.array(at, float), np.array(axis, float)
        self.turn(at - axis * thick / 2, at + axis * thick / 2, [(0, r), (1, r)], plate, bone, teeth * 2)
        _, x, z = turned(at, at + axis)
        for i in range(teeth):
            a = 2 * math.pi * i / teeth
            d = x * math.cos(a) + z * math.sin(a)
            side = np.cross(axis, d)
            w, tall = math.pi * r / teeth * 0.5, r * 0.2
            low, high = at + d * r * 0.97, at + d * (r + tall)
            for s in (1, -1):
                o = axis * thick / 2 * s
                ring = [low - side * w + o, low + side * w + o, high + side * w * 0.6 + o, high - side * w * 0.6 + o]
                self.face(ring, plate, bone, at)
            for p, q in ((low + side * w, high + side * w * 0.6), (high + side * w * 0.6, high - side * w * 0.6), (high - side * w * 0.6, low - side * w)):
                o = axis * thick / 2
                self.face([p + o, p - o, q - o, q + o], plate, bone, (low + high) / 2)


def attach(doc, blob, iron, name, joints, glows):
    """`iron` as the one skin of the mesh of `doc`."""
    def add(data, kind, wide, bounds=False):
        blob.extend(b"\0" * (-len(blob) % 4))
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": data.nbytes})
        blob.extend(data.tobytes())
        a = {"bufferView": len(doc["bufferViews"]) - 1, "componentType": kind, "count": len(data), "type": wide}
        doc["accessors"].append(a | ({"min": data.min(0).tolist(), "max": data.max(0).tolist()} if bounds else {}))
        return len(doc["accessors"]) - 1

    p, n, uv = (np.array(a, np.float32) for a in (iron.p, iron.n, iron.uv))
    f = np.array(iron.f, np.uint32)
    side = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
    f = f[np.linalg.norm(side, axis=1) > 1e-9]
    turned_over = (np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]) * n[f].mean(1)).sum(1) < 0
    if turned_over.any():
        raise SystemExit(f"{name}: {turned_over.sum()} faces look inward")
    doc |= {"images": [], "textures": [], "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}]}

    def texture(data):
        blob.extend(b"\0" * (-len(blob) % 4))
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)})
        blob.extend(data)
        doc["images"].append({"bufferView": len(doc["bufferViews"]) - 1, "mimeType": "image/jpeg"})
        doc["textures"].append({"source": len(doc["images"]) - 1, "sampler": 0})
        return {"index": len(doc["textures"]) - 1}

    skin, light, kind = atlas(iron.kinds)
    look = {"name": "works", "pbrMetallicRoughness": {"baseColorTexture": texture(skin), "metallicRoughnessTexture": texture(kind)}}
    if glows:
        look |= {"emissiveTexture": texture(light), "emissiveFactor": [1.0] * 3,
                 "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": glows}}}
        doc["extensionsUsed"] = ["KHR_materials_emissive_strength"]
    doc["materials"] = [look]
    at = {"POSITION": add(p, 5126, "VEC3", True), "NORMAL": add(n, 5126, "VEC3"), "TEXCOORD_0": add(uv, 5126, "VEC2")}
    if joints:
        on, whole = np.zeros((len(p), 4), np.uint8), np.zeros((len(p), 4), np.float32)
        on[:, 0], whole[:, 0] = iron.bone, 1
        at |= {"JOINTS_0": add(on, 5121, "VEC4"), "WEIGHTS_0": add(whole, 5126, "VEC4")}
    doc["meshes"] = [{"name": name, "primitives": [{"attributes": at, "indices": add(f.reshape(-1, 1), 5125, "SCALAR"), "material": 0}]}]
    print(f"{name}: {len(f)} triangles")


def bare(rig):
    """A creature without its skin: skeleton and clips alone, in a file of their own."""
    doc, blob = read(HERE / f"{rig}.glb")
    used = {doc["skins"][0]["inverseBindMatrices"]}
    for clip in doc["animations"]:
        used |= {s[k] for s in clip["samplers"] for k in ("input", "output")}
    data, views, accessors, moved = bytearray(), [], [], {}
    for i in sorted(used):
        raw = rows(doc, blob, i).tobytes()
        data.extend(b"\0" * (-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        moved[i] = len(accessors)
        accessors.append({k: v for k, v in doc["accessors"][i].items() if k != "byteOffset"} | {"bufferView": len(views) - 1})
    doc["skins"][0]["inverseBindMatrices"] = moved[doc["skins"][0]["inverseBindMatrices"]]
    for clip in doc["animations"]:
        for s in clip["samplers"]:
            s["input"], s["output"] = moved[s["input"]], moved[s["output"]]
    for key in ("images", "textures", "samplers", "materials", "extensionsUsed", "extensionsRequired"):
        doc.pop(key, None)
    return doc | {"bufferViews": views, "accessors": accessors}, data


def machine(name, rig, build, seed, glows=2.2, kinds=(IRON, BRASS, RUST, GRATE)):
    doc, blob = bare(rig)
    bones = [doc["nodes"][j]["name"] for j in doc["skins"][0]["joints"]]
    iron = Iron(np.random.default_rng(seed), kinds)
    build(iron, bones.index)
    attach(doc, blob, iron, name, True, glows)
    for node in doc["nodes"]:
        if "mesh" in node:
            node["mesh"], node["name"] = 0, name
    thing_body.write(HERE / f"{name}.glb", doc, blob)


def mirrored(sides, make):
    for s, side in ((1, "L"), (-1, "R")):
        if side in sides:
            make(s, side)


# --- the hands: a boiler on two legs -----------------------------------------------------------


def legs(m, bone, thick=1.0):
    def one(s, side):
        x = 0.19 * s
        thigh, shin, foot = (bone(f"{b}.{side}") for b in ("thigh", "shin", "foot"))
        m.ball((x, 0.95, 0), 0.105 * thick, BRASS, thigh)
        m.rod((x, 0.95, 0.0), (x, 0.62, 0.02), 0.07 * thick, IRON, thigh, 12, BRASS)
        m.rod((x + 0.09 * s, 0.92, -0.05), (x + 0.09 * s, 0.63, -0.02), 0.022, BRASS, thigh, 8)
        m.turn((x - 0.1, 0.59, 0.03), (x + 0.1, 0.59, 0.03), [(0, 0.075 * thick), (0.2, 0.1 * thick), (0.8, 0.1 * thick), (1, 0.075 * thick)], RUST, shin, 14)
        m.box((x, 0.38, 0.03), (0.17 * thick, 0.36, 0.19 * thick), IRON, shin, taper=1.15)
        m.rivets((x - 0.05, 0.27, 0.132 * thick), (0, 0.09, 0), 3, 0.014, shin)
        m.rivets((x + 0.05, 0.27, 0.132 * thick), (0, 0.09, 0), 3, 0.014, shin)
        m.box((x, 0.07, 0.05), (0.24 * thick, 0.13, 0.42), RUST, foot, edge=0.03)
        m.box((x, 0.055, 0.24), (0.26 * thick, 0.1, 0.08), IRON, foot)
        m.rod((x, 0.12, -0.02), (x, 0.22, 0.0), 0.05, BRASS, foot, 10)

    mirrored("LR", one)


def trunk(m, bone, lens=1):
    """Hips, a boiler for a chest with its fire door in front, a pipe behind the shoulder, a dome for a head."""
    hips, chest, head = bone("hips"), bone("chest"), bone("head")
    m.turn((0, 0.86, 0), (0, 1.12, 0), [(0, 0.17), (0.25, 0.25), (0.8, 0.25), (1, 0.2)], RUST, hips, 18)
    m.turn((0, 0.965, 0), (0, 1.02, 0), [(0, 0.275), (1, 0.275)], BRASS, hips, 18)
    m.rod((-0.27, 0.95, 0), (0.27, 0.95, 0), 0.06, IRON, hips, 12)
    # The boiler.
    m.turn((0, 1.1, 0), (0, 1.74, 0), [(0, 0.25), (0.08, 0.345), (0.5, 0.375), (0.88, 0.345), (1, 0.22)], IRON, chest, 24)
    for y, r in ((1.17, 0.365), (1.62, 0.367)):
        m.turn((0, y - 0.022, 0), (0, y + 0.022, 0), [(0, r), (1, r)], BRASS, chest, 24)
        for i in range(12):
            a = 2 * math.pi * (i + 0.5) / 12
            out = np.array([math.sin(a), 0, math.cos(a)])
            m.rivets(np.array([0, y, 0]) + out * r, (0, 0, 0), 1, 0.013, chest, out)
    m.box((0, 1.385, 0.335), (0.37, 0.33, 0.13), IRON, chest, front=GRATE, edge=0.012)
    m.box((0, 1.575, 0.36), (0.42, 0.035, 0.13), BRASS, chest)
    m.rod((0.205, 1.25, 0.36), (0.205, 1.52, 0.36), 0.018, BRASS, chest, 8)
    # Its chimney, with a cowl, and a gauge.
    m.rod((-0.17, 1.3, -0.33), (-0.17, 2.0, -0.33), 0.066, RUST, chest, 12, BRASS)
    m.turn((-0.17, 1.98, -0.33), (-0.17, 2.1, -0.33), [(0, 0.1), (0.5, 0.1), (1, 0.03)], IRON, chest, 12)
    m.rod((-0.17, 1.34, -0.33), (-0.1, 1.3, -0.2), 0.06, RUST, chest, 10)
    m.turn((0.2, 1.52, -0.28), (0.24, 1.55, -0.38), [(0, 0.08), (1, 0.08)], BRASS, chest, 14)
    # The head: a collar, a dome, a slit or a lamp to look through.
    m.turn((0, 1.7, 0), (0, 1.8, 0), [(0, 0.17), (1, 0.14)], BRASS, head, 16)
    if lens == 1:
        m.turn((0, 1.78, 0), (0, 2.1, 0), [(0, 0.17), (0.35, 0.185), (0.7, 0.15), (0.92, 0.07), (1, 0.0)], IRON, head, 18, caps=False)
        m.box((0, 1.885, 0.165), (0.25, 0.075, 0.05), GRATE, head, edge=0.008, front=GRATE)
        m.box((0, 1.945, 0.17), (0.3, 0.035, 0.09), BRASS, head)
        m.box((0, 1.83, 0.17), (0.28, 0.03, 0.06), BRASS, head)
        m.turn((0, 2.08, 0), (0, 2.16, 0), [(0, 0.035), (0.6, 0.045), (1, 0.01)], BRASS, head, 10)
    else:
        m.turn((0, 1.9, -0.17), (0, 1.9, 0.2), [(0, 0.1), (0.2, 0.15), (0.75, 0.15), (1, 0.19)], RUST, head, 18)
        m.turn((0, 1.9, 0.2), (0, 1.9, 0.225), [(0, 0.19), (1, 0.19)], BRASS, head, 18)
        m.turn((0, 1.9, 0.222), (0, 1.9, 0.232), [(0, 0.12), (1, 0.12)], GRATE, head, 16)
        m.rod((0, 1.78, 0), (0, 1.8, 0), 0.09, IRON, head)


def arm(m, bone, s, side, thick=1.0):
    upper, fore = bone(f"upper_arm.{side}"), bone(f"forearm.{side}")
    m.turn((0.33 * s, 1.56, 0), (0.6 * s, 1.56, 0), [(0, 0.09), (0.2, 0.165 * thick), (0.85, 0.165 * thick), (1, 0.09)], RUST, upper, 18)
    m.turn((0.585 * s, 1.56, 0), (0.625 * s, 1.56, 0), [(0, 0.06), (1, 0.05)], BRASS, upper, 10)
    m.rod((0.46 * s, 1.5, 0), (0.47 * s, 1.2, 0), 0.062 * thick, IRON, upper, 12, BRASS)
    m.ball((0.47 * s, 1.16, 0), 0.088 * thick, BRASS, fore)
    m.rod((0.47 * s, 1.14, 0), (0.47 * s, 0.86, 0), 0.075 * thick, IRON, fore, 12, BRASS)
    return fore


def claw(m, bone, s, side):
    fore = arm(m, bone, s, side)
    x = 0.47 * s
    m.box((x, 0.83, 0), (0.17, 0.08, 0.17), RUST, fore)
    for dx, dz in ((0.055, 0.06), (-0.055, 0.06), (0, -0.075)):
        m.box((x + dx, 0.75, dz), (0.045, 0.13, 0.05), IRON, fore, turn=(-12 if dz > 0 else 14, 0, 0))
        m.box((x + dx * 0.8, 0.665, dz * 0.75), (0.035, 0.08, 0.04), IRON, fore, turn=(16 if dz > 0 else -18, 0, 0), taper=1.2)


def hammer(m, bone, s, side, big=1.0):
    fore = arm(m, bone, s, side, 1.0 + 0.15 * big)
    x = 0.47 * s
    m.rod((x, 0.88, 0), (x, 0.74, 0), 0.06, BRASS, fore, 12)
    m.box((x, 0.68, 0.02), (0.24 * big, 0.2 * big, 0.36 * big), IRON, fore, edge=0.035)
    m.box((x, 0.68, 0.02 + 0.19 * big), (0.21 * big, 0.17 * big, 0.05), RUST, fore, edge=0.012)
    m.turn((x, 0.68, -0.2 * big), (x, 0.68, -0.3 * big), [(0, 0.08), (1, 0.05)], RUST, fore, 10)


def rivet_gun(m, bone, s, side):
    """A barrel with a drum of rivets on top."""
    fore = arm(m, bone, s, side, 1.1)
    x = 0.47 * s
    m.turn((x, 0.98, 0), (x, 0.52, 0), [(0, 0.1), (0.3, 0.105), (0.34, 0.07), (0.85, 0.06), (0.88, 0.085), (1, 0.085)], RUST, fore, 14)
    m.turn((x, 0.525, 0), (x, 0.515, 0), [(0, 0.045), (1, 0.045)], GRATE, fore, 10)
    m.turn((x - 0.07, 0.85, 0.16), (x + 0.07, 0.85, 0.16), [(0, 0.11), (1, 0.11)], BRASS, fore, 16)
    for y in (0.6, 0.66, 0.72):
        m.turn((x, y, 0), (x, y + 0.02, 0), [(0, 0.09), (1, 0.09)], BRASS, fore, 14)


def hand(m, bone):
    legs(m, bone)
    trunk(m, bone)
    claw(m, bone, 1, "L")
    hammer(m, bone, -1, "R")


def riveter(m, bone):
    legs(m, bone, 0.85)
    trunk(m, bone, lens=2)
    claw(m, bone, 1, "L")
    rivet_gun(m, bone, -1, "R")
    m.box((0.1, 1.42, -0.42), (0.32, 0.42, 0.18), RUST, bone("chest"))
    m.rivets((-0.02, 1.58, -0.515), (0.08, 0, 0), 4, 0.016, bone("chest"), (0, 0, -1))


# --- the press hand, on the earth elemental's shoulders -------------------------------------------


def press(m, bone):
    hips, chest, head = bone("hips"), bone("chest"), bone("head")
    m.box((0, 0.86, 0), (0.52, 0.3, 0.42), RUST, hips, edge=0.04)
    m.rod((-0.32, 0.8, 0), (0.32, 0.8, 0), 0.08, BRASS, hips, 12)
    # Its body is a stamping press: a frame, the ram in it, the fire under the ram.
    m.box((0, 1.5, -0.08), (1.02, 0.86, 0.6), IRON, chest, edge=0.05, taper=1.12)
    m.box((0, 1.32, 0.2), (0.5, 0.34, 0.12), IRON, chest, front=GRATE, edge=0.015)
    m.box((0, 1.66, 0.235), (0.7, 0.14, 0.14), BRASS, chest)
    for x in (-0.4, 0.4):
        m.rod((x, 1.14, 0.25), (x, 1.92, 0.27), 0.05, BRASS, chest, 12, RUST)
        m.rod((x * 0.8, 1.6, -0.42), (x * 0.8, 2.16, -0.42), 0.075, RUST, chest, 12, BRASS)
    m.box((0, 1.98, -0.06), (1.2, 0.12, 0.66), RUST, chest, edge=0.03)
    m.rivets((-0.5, 1.98, 0.275), (0.125, 0, 0), 9, 0.02, chest)
    m.gear((0.0, 1.55, -0.44), (0, 0, 1), 0.3, 0.09, 14, BRASS, chest)
    m.turn((0, 1.98, 0.1), (0, 2.2, 0.12), [(0, 0.2), (0.55, 0.19), (0.9, 0.1), (1, 0.0)], IRON, head, 18, caps=False)
    m.box((0, 2.06, 0.285), (0.24, 0.06, 0.05), GRATE, head, front=GRATE, edge=0.008)
    m.box((0, 2.11, 0.29), (0.3, 0.03, 0.09), BRASS, head)

    def one(s, side):
        upper, fore = bone(f"upper_arm.{side}"), bone(f"forearm.{side}")
        m.turn((0.5 * s, 1.52, -0.02), (0.84 * s, 1.52, -0.02), [(0, 0.12), (0.2, 0.21), (0.85, 0.21), (1, 0.12)], RUST, upper, 18)
        m.rod((0.62 * s, 1.5, -0.02), (0.66 * s, 1.24, -0.02), 0.09, IRON, upper, 12)
        m.ball((0.67 * s, 1.22, -0.02), 0.12, BRASS, fore)
        m.rod((0.67 * s, 1.2, -0.02), (0.72 * s, 0.94, 0.1), 0.095, IRON, fore, 12, BRASS)
        m.box((0.74 * s, 0.78, 0.18), (0.36, 0.34, 0.42), IRON, fore, edge=0.05)
        m.box((0.74 * s, 0.59, 0.19), (0.3, 0.06, 0.36), RUST, fore, edge=0.015)
        m.rivets((0.63 * s, 0.86, 0.395), (0.11 * s, 0, 0), 3, 0.02, fore)
        thigh, shin, foot = (bone(f"{b}.{side}") for b in ("thigh", "shin", "foot"))
        m.rod((0.2 * s, 0.82, 0), (0.28 * s, 0.47, 0.07), 0.11, IRON, thigh, 12, BRASS)
        m.ball((0.28 * s, 0.46, 0.08), 0.12, RUST, shin)
        m.box((0.28 * s, 0.28, 0.05), (0.26, 0.3, 0.27), IRON, shin, edge=0.03, taper=0.9)
        m.box((0.3 * s, 0.075, 0.08), (0.36, 0.15, 0.5), RUST, foot, edge=0.035)

    mirrored("LR", one)


# --- what runs on eight legs -------------------------------------------------------------------


def spider_legs(m, doc_joints, bone, thick, plate=IRON):
    def one(s, side):
        for i in range(1, 5):
            femur, tibia = f"femur{i}.{side}", f"tibia{i}.{side}"
            hip, knee, tip = doc_joints[femur], doc_joints[tibia], doc_joints[f"tip{i}.{side}"]
            m.ball(hip, thick * 1.5, BRASS, bone("body"), 10)
            m.rod(hip, knee, thick, plate, bone(femur), 8)
            m.ball(knee, thick * 1.45, BRASS, bone(tibia), 10)
            m.turn(knee, tip, [(0, thick * 0.95), (0.55, thick * 0.7), (0.58, thick * 1.1), (0.7, thick * 1.1), (0.74, thick * 0.6), (1, thick * 0.25)], RUST, bone(tibia), 8)

    mirrored("LR", one)


KNEES = {"femur1": (0.12, 0.32, 0.25), "tibia1": (0.24, 0.57, 0.33), "tip1": (0.35, 0.0, 0.6),
         "femur2": (0.15, 0.32, 0.15), "tibia2": (0.32, 0.57, 0.2), "tip2": (0.6, 0.0, 0.35),
         "femur3": (0.13, 0.33, 0.05), "tibia3": (0.35, 0.55, -0.09), "tip3": (0.61, 0.0, -0.25),
         "femur4": (0.09, 0.39, -0.02), "tibia4": (0.24, 0.62, -0.19), "tip4": (0.36, 0.0, -0.6)}
JOINTS = {f"{k}.{side}": np.array([v[0] * s, v[1], v[2]]) for k, v in KNEES.items() for s, side in ((1, "L"), (-1, "R"))}


def mite(m, bone):
    """A cogwheel that has learnt to walk."""
    spider_legs(m, JOINTS, bone, 0.021)
    body, back = bone("body"), bone("abdomen")
    m.turn((0, 0.26, 0.17), (0, 0.42, 0.17), [(0, 0.09), (0.3, 0.14), (0.8, 0.14), (1, 0.09)], IRON, body, 14)
    m.turn((0, 0.33, 0.3), (0, 0.335, 0.35), [(0, 0.075), (1, 0.06)], BRASS, body, 12)
    m.turn((0, 0.335, 0.348), (0, 0.335, 0.356), [(0, 0.045), (1, 0.045)], GRATE, body, 10)
    m.gear((0, 0.47, -0.2), (0, 0.97, 0.24), 0.24, 0.06, 12, BRASS, back)
    m.turn((0, 0.3, -0.16), (0, 0.45, -0.19), [(0, 0.08), (0.5, 0.17), (1, 0.18)], RUST, back, 14)
    m.turn((0, 0.49, -0.195), (0, 0.6, -0.17), [(0, 0.1), (0.5, 0.09), (1, 0.03)], IRON, back, 12)
    for s, side in ((1, "L"), (-1, "R")):
        m.box((0.1 * s, 0.24, 0.41), (0.035, 0.2, 0.05), IRON, bone(f"palp.{side}"), turn=(-20, 0, 10 * s), taper=1.4)


def rivetjaw(m, bone):
    """A travelling press on eight legs. What it takes between its jaws comes out riveted."""
    spider_legs(m, JOINTS, bone, 0.034)
    body, back = bone("body"), bone("abdomen")
    m.box((0, 0.42, 0.13), (0.36, 0.26, 0.4), IRON, body, edge=0.03, taper=0.9)
    m.rivets((-0.13, 0.51, 0.327), (0.065, 0, 0), 5, 0.011, body)
    m.box((0, 0.42, 0.33), (0.22, 0.1, 0.04), IRON, body, front=GRATE, edge=0.006)
    m.box((0, 0.57, 0.17), (0.4, 0.05, 0.42), BRASS, body, edge=0.012)
    for x in (-0.12, 0.12):
        m.rod((x, 0.55, 0.05), (x, 0.74, 0.0), 0.032, RUST, body, 10, BRASS)
    # The boiler behind, a gear on either side of it.
    m.turn((0, 0.44, 0.0), (0, 0.5, -0.5), [(0, 0.13), (0.12, 0.2), (0.85, 0.2), (1, 0.1)], RUST, back, 20)
    for t in (0.25, 0.72):
        m.turn((0, 0.44 + 0.06 * t, -0.5 * t - 0.015), (0, 0.44 + 0.06 * t, -0.5 * t + 0.02), [(0, 0.212), (1, 0.212)], BRASS, back, 20)
    for s in (1, -1):
        m.gear((0.215 * s, 0.47, -0.24), (1, 0, 0), 0.13, 0.035, 10, BRASS, back)
    m.rod((0, 0.62, -0.36), (0, 0.83, -0.4), 0.045, IRON, back, 12, BRASS)
    for s, side in ((1, "L"), (-1, "R")):
        palp = bone(f"palp.{side}")
        m.ball((0.12 * s, 0.33, 0.35), 0.042, BRASS, palp, 10)
        m.box((0.13 * s, 0.24, 0.42), (0.1, 0.2, 0.13), IRON, palp, edge=0.015)
        m.box((0.075 * s, 0.17, 0.44), (0.05, 0.08, 0.14), RUST, palp, edge=0.01)
        m.rivets((0.13 * s, 0.18, 0.487), (0, 0.06, 0), 3, 0.01, palp)


# --- the bell ----------------------------------------------------------------------------------


def bell(m, _):
    """On a post, with the wound spring that strikes it. High enough to be seen across a hall, low enough to be hit."""
    m.box((0, 0.06, 0), (0.62, 0.12, 0.62), IRON, 0, edge=0.03)
    m.rivets((-0.22, 0.125, 0.22), (0.22, 0, 0), 3, 0.03, 0, (0, 1, 0))
    m.rivets((-0.22, 0.125, -0.22), (0.22, 0, 0), 3, 0.03, 0, (0, 1, 0))
    m.rod((0, 0.1, -0.12), (0, 2.5, -0.12), 0.065, IRON, 0, 12, BRASS)
    m.box((0, 2.44, 0.08), (0.11, 0.11, 0.62), RUST, 0)
    m.rod((0, 2.05, -0.1), (0, 2.4, 0.18), 0.026, RUST, 0, 8)
    m.turn((0, 2.4, 0.2), (0, 1.86, 0.2), [(0, 0.05), (0.08, 0.12), (0.25, 0.17), (0.62, 0.21), (0.86, 0.29), (1, 0.35)], BRASS, 0, 28, caps=False)
    m.turn((0, 1.86, 0.2), (0, 2.38, 0.2), [(0, 0.35), (0.02, 0.32), (0.4, 0.185), (0.75, 0.15), (0.95, 0.0)], RUST, 0, 28, caps=False, hollow=True)
    m.rod((0, 2.3, 0.2), (0, 1.88, 0.2), 0.018, IRON, 0, 8)
    m.ball((0, 1.85, 0.2), 0.06, IRON, 0)
    # The clockwork: a box with a spring drum and a red-hot pilot light, at the height of a hand.
    m.box((0, 1.25, 0.04), (0.42, 0.5, 0.26), IRON, 0, edge=0.025)
    m.box((0, 1.38, 0.172), (0.2, 0.14, 0.03), IRON, 0, front=GRATE, edge=0.006)
    m.gear((0, 1.16, 0.19), (0, 0, 1), 0.1, 0.035, 10, BRASS, 0)
    m.gear((0.27, 1.25, 0.04), (1, 0, 0), 0.15, 0.05, 12, BRASS, 0)
    m.rod((0.16, 1.48, 0.1), (0.3, 1.98, 0.2), 0.02, BRASS, 0, 8)
    m.ball((0.36, 1.98, 0.2), 0.05, IRON, 0)
    m.rod((0.29, 1.96, 0.2), (0.36, 1.98, 0.2), 0.02, BRASS, 0, 8)


def still(name, build, seed, glows, out, as_thing=False, kinds=(IRON, BRASS, RUST, GRATE)):
    """Something without a skeleton: a prop, or a thing one can hit."""
    doc, blob = {"asset": {"version": "2.0"}, "bufferViews": [], "accessors": [], "nodes": [{"mesh": 0}], "scenes": [{"nodes": [0]}], "scene": 0}, bytearray()
    iron = Iron(np.random.default_rng(seed), kinds)
    build(iron, lambda _: 0)
    attach(doc, blob, iron, name, False, glows)
    if as_thing:
        thing_body.body(doc, blob, name, thing_body.WALL | {"Death": [(0, 1, 1), (0.1, 1.04, 0.9), (0.4, 1.1, 0.4), (0.7, 1.25, 0.14)]})
    thing_body.write(out / f"{name}.glb", doc, blob)


def main():
    machine("creature_works_hand", "creature_sun_guard", hand, 3)
    machine("creature_works_riveter", "creature_sun_guard", riveter, 5)
    machine("creature_works_press", "creature_earth_elemental", press, 7)
    machine("creature_works_mite", "creature_forest_spider", mite, 9)
    machine("creature_rivetjaw", "creature_forest_spider", rivetjaw, 11, 3.0)
    still("creature_alarm_bell", bell, 13, 2.0, HERE, as_thing=True)
    out = HERE.parent / "props/works"
    out.mkdir(exist_ok=True)
    still("hand_cold", hand, 3, 0, out)
    still("riveter_cold", riveter, 5, 0, out)


if __name__ == "__main__":
    main()

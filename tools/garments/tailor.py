#!/usr/bin/env python3
"""From a generated 3D garment to a game garment on the reference body.

    python3 tools/garments/tailor.py <id> [<id> ...] --work <folder>

`recipes.json` beside this file says for each garment where its three-view
sheet was drawn (`region`), how it is cut and what of it takes a dye. The
folder holds, per garment, the generator's model `<id>.glb` (too large for the
repository) and a new sheet `<id>.png` if there is one (else `sheets/<id>.jpg`). The result is
`assets/metahuman/tailored/<id>.glb`, on the body of `human-m` in its rest
pose; the game carries it over to every other body (`game/src/outfit/tailored.rs`).

Steps: place the model where its sheet shows it, fit it round the body, cut it
down to game size without the walls nobody sees, unwrap it, and bake the
detail of the full model (relief, colour, roughness, crevices) into its maps.

Needs numpy, scipy, Pillow, meshoptimizer, xatlas and embreex.
"""

import argparse
import io
import json
import struct
import sys
from pathlib import Path

import meshoptimizer
import numpy as np
import xatlas
from embreex.mesh_construction import TriangleMesh
from embreex.rtcore_scene import EmbreeScene
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.optimize import least_squares
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(REPO / "tools" / "beards"))
import drape  # noqa: E402
import fingers  # noqa: E402
import mend  # noqa: E402
from gltf_io import load_glb, read_accessor  # noqa: E402

OUT = REPO / "assets" / "metahuman" / "tailored"
REFERENCE = REPO / "assets" / "metahuman" / "peoples" / "human-m" / "character.glb"
# Metres a sheet's 1024 rows show, and the point (engine axes) at its middle.
REGIONS = {
    "full": ((0.0, 0.9, 0.0), 1.96),
    "head": ((0.0, 1.66, 0.02), 0.44),
    "shoulder": ((0.24, 1.36, 0.0), 0.52),
    "arm": ((0.42, 1.10, 0.08), 0.68),
    "arm_near": ((0.44, 1.08, 0.10), 0.52),
    "hips": ((0.0, 1.02, 0.0), 0.62),
    "leg": ((0.13, 0.44, 0.0), 1.0),
    "foot": ((0.13, 0.22, 0.03), 0.52),
    "hand": ((0.50, 0.98, 0.13), 0.42),
}
# The left shoulder and elbow of the reference body, at rest.
SHOULDER, ELBOW = np.array([0.167, 1.42, -0.023]), np.array([0.339, 1.195, -0.015])
# Where a closed glove's hand and a boot's foot begin on that body, and which way they lie.
JOINTS = {"hand": ((0.473, 1.035, 0.148), (0.044, -0.048, 0.055)), "foot": ((0.138, 0.13, -0.01), (0.0, -1.0, 0.1))}


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def vertex_normals(points, tris):
    a, b, c = (points[tris[:, k]] for k in range(3))
    face = np.cross(b - a, c - a)
    out = np.zeros_like(points, dtype=np.float64)
    for k in range(3):
        for axis in range(3):
            out[:, axis] += np.bincount(tris[:, k], face[:, axis], len(points))
    return unit(out)


class Rays:
    """The nearest hit of many rays on a triangle mesh."""

    def __init__(self, points, tris):
        self.scene = EmbreeScene()
        self.mesh = TriangleMesh(self.scene, points[tris].astype(np.float32))

    def hit(self, origins, directions, reach):
        r = self.scene.run(
            origins.astype(np.float32),
            directions.astype(np.float32),
            dists=np.full(len(origins), reach, np.float32),
            output=1,
        )
        return r["primID"], r["u"], r["v"], r["tfar"]


class Body:
    """The reference body's skin: points, triangles and normals."""

    def __init__(self):
        doc, blob = load_glb(REFERENCE)
        points, tris, base = [], [], 0
        for mesh in doc["meshes"]:
            for p in mesh["primitives"]:
                name = doc["materials"][p["material"]].get("name", "")
                if name not in ("skin_body", "head"):
                    continue
                t = read_accessor(doc, blob, p["indices"]).reshape(-1, 3).astype(np.int64)
                used, t = np.unique(t, return_inverse=True)
                if name == "skin_body":
                    self.body_points = len(used)
                points.append(read_accessor(doc, blob, p["attributes"]["POSITION"])[used])
                tris.append(t.reshape(-1, 3) + base)
                base += len(used)
        self.points = np.concatenate(points).astype(np.float64)
        self.tris = np.concatenate(tris)
        self.normals = vertex_normals(self.points, self.tris)
        self.tree = cKDTree(self.points)

    def beyond(self, joint):
        """The body's points (not the head's) on the far side of a left joint and
        of its right twin: what a closed pair hides whatever the pose."""
        if joint is None:
            return []
        at, way, near = np.array(JOINTS[joint][0]), np.array(JOINTS[joint][1]), 0.25
        q = self.points[: self.body_points].copy()
        q[:, 0] = np.abs(q[:, 0])
        q -= at
        return np.where((q @ unit(way) > 0) & (np.linalg.norm(q, axis=1) < near))[0].tolist()

    def height(self, p):
        """How far out of the skin each point is (inside: below 0)."""
        d, i = self.tree.query(p, k=6, workers=-1)
        w = 1.0 / np.maximum(d, 1e-4) ** 2
        w /= w.sum(1, keepdims=True)
        n = unit((self.normals[i] * w[..., None]).sum(1))
        s = (self.points[i] * w[..., None]).sum(1)
        return ((p - s) * n).sum(1), n


def sheet_file(work, name):
    """The garment's three-view sheet: a new one in the work folder, else the one it was made from."""
    fresh = work / f"{name}.png"
    return fresh if fresh.is_file() else HERE / "sheets" / f"{name}.jpg"


def sheet_box(sheet, view):
    """The drawn piece in one view of a sheet: x0, y0, x1, y1 in pixels."""
    px = np.asarray(sheet).astype(int)
    wide = px.shape[1] // 3
    ground = np.median(px[:40, :40].reshape(-1, 3), 0)
    ink = np.abs(px[:, view * wide : (view + 1) * wide] - ground).max(2) > 14
    ys, xs = np.where(ink.sum(1) > 2)[0], np.where(ink.sum(0) > 2)[0]
    return xs[0], ys[0], xs[-1] + 1, ys[-1] + 1


def turned(p, centre, turn):
    """`p` turned about `centre`; `turn` is an axis times radians, one or one per point."""
    turn = np.broadcast_to(turn, p.shape)
    angle = np.linalg.norm(turn, axis=1, keepdims=True)
    axis = turn / np.maximum(angle, 1e-9)
    q = p - centre
    c, s = np.cos(angle), np.sin(angle)
    return centre + q * c + np.cross(axis, q) * s + axis * (axis * q).sum(1, keepdims=True) * (1 - c)


def place(points, sheet, recipe):
    """How to move the model to where the sheet's front and side views show it.

    A sheet of a single piece is often drawn larger than the body it was made
    for: `span` (lowest and highest point, metres) then says its true height,
    and `at` its middle in x and z. The generator sometimes turns a small piece
    to face the front: such a one says itself how it lies, by `pose` (degrees
    to turn it about the upright, the way its long side runs on the body, its
    length that way and its middle; `roll`: degrees to turn it about its long side).
    """
    if "drawn" in recipe:  # made on the body (`drawn.py`)
        return lambda p: p
    lo, hi = points.min(0), points.max(0)
    centre = (lo + hi) / 2
    if "pose" in recipe:
        yaw, along, long, at = (recipe["pose"][k] for k in ("yaw", "along", "long", "at"))
        q = turned(points - centre, np.zeros(3), np.array([0, np.radians(yaw), 0]))
        way = np.linalg.eigh(np.cov(q[:: max(1, len(q) // 200000)].T))[1][:, 2]
        way *= -np.sign(way[1])
        along = unit(np.array(along, float)) if along else way
        axis = np.cross(way, along)
        turn = unit(axis) * np.arctan2(np.linalg.norm(axis), way @ along)
        scale = long / np.ptp(q @ way)
        roll = along * np.radians(recipe["pose"].get("roll", 0))
        turns = np.array([0, np.radians(yaw), 0]), turn, roll

        def lie(p):
            p = p - centre
            for t in turns:
                p = turned(p, np.zeros(3), t)
            return p * scale + at

        return lie
    (cx, cy, cz), tall = REGIONS[recipe["region"]]
    m = tall / sheet.height
    mid = sheet.width / 6, sheet.height / 2
    front, side = sheet_box(sheet, 0), sheet_box(sheet, 1)
    drawn = (front[3] - front[1]) * m
    at = np.array([
        ((front[0] + front[2]) / 2 - mid[0]) * m,
        cy - ((front[1] + front[3]) / 2 - mid[1]) * m,
        -((side[0] + side[2]) / 2 - mid[0]) * m,
    ])
    if "span" in recipe:
        low, high = recipe["span"]
        at[[0, 2]] *= (high - low) / drawn
        drawn, at[1] = high - low, (high + low) / 2
    at += [cx, 0, cz]
    if "at" in recipe:
        at[[0, 2]] = recipe["at"]
    return lambda p: (p - centre) * drawn / (hi[1] - lo[1]) + at


def sleeves_moved(p, down, forward, longer):
    """Both sleeves swung at the shoulder and made longer or shorter."""
    side = np.where(p[:, :1] < 0, -1.0, 1.0)
    q = p * np.concatenate([side, np.ones((len(p), 2))], 1)
    out = (q - SHOULDER) @ unit(ELBOW - SHOULDER)
    # The body of a coat hangs below the shoulder: only what is outside it moves.
    share = np.clip((out - 0.02) / 0.10, 0, 1) * np.clip((q[:, 0] - 0.155) / 0.06, 0, 1)
    share = (share * share * (3 - 2 * share))[:, None]
    q = turned(q, SHOULDER, share * np.array([0.0, -forward, -down]))
    along = unit(ELBOW - SHOULDER)
    q = q + share * np.clip((q - SHOULDER) @ along, 0, None)[:, None] * along * (np.exp(longer) - 1)
    return q * np.concatenate([side, np.ones((len(p), 2))], 1)


def past_shoulder(p, past):
    """Above 0 where a point of a garment lies on a sleeve, `past` metres beyond the
    shoulder: the arm hangs away from the body, so they are outside the flank."""
    way = unit(ELBOW - SHOULDER)
    out = np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1) - SHOULDER
    # The forearm hangs steeper, so from there on the limit moves out no more.
    flank = out[:, 0] - np.minimum(out[:, 1] * way[0] / way[1] - 0.085, 0.10)
    return np.min([out @ way - past, flank, np.abs(p[:, 0]) - 0.13], 0)


def on_arm(p, past):
    return past_shoulder(p, past) > 0


def settle(points, body, recipe, rng):
    """How to move, turn and scale the whole piece a little so that it fits the body.

    What lies in the skin costs most, then what stands far off it (`loose`,
    small for a skirt or a wide sleeve), then the change itself: `free` says
    how far (metres, scale, stretch per axis, radians) a change is cheap.
    """
    clear, loose = recipe.get("clear", 0.006), recipe.get("loose", 1.0)
    some = points[rng.choice(len(points), min(3000, len(points)), replace=False)]
    mid = some.mean(0)
    move, scale, stretch, turn = recipe.get("free", [0.03, 0.08, 0.05, 0.04])
    sleeves = recipe.get("sleeves", False)
    known = np.array([move] * 3 + [scale] + [stretch] * 3 + [turn] * 3 + ([0.3, 0.3, 0.2] if sleeves else []))
    if sleeves:  # a coat made for both sides stays straight
        known[[0, 8, 9]] = 1e-3

    def moved(x, p):
        x = x * known
        p = turned((p - mid) * np.exp(x[3] + x[4:7]) + mid, mid, x[7:10]) + x[:3]
        return sleeves_moved(p, *x[10:]) if sleeves else p

    def errors(x):
        h, _ = body.height(moved(x, some))
        inside = np.clip(clear - h, 0, 0.05) / 0.004
        off = np.sqrt(np.clip(h - clear - 0.010, 0, 0.12) / 0.02) * loose
        return np.concatenate([inside, off]) / len(some) ** 0.5, x * 0.12

    best = least_squares(lambda x: np.concatenate(errors(x)), np.zeros(len(known)), diff_step=0.02, max_nfev=30)
    return lambda p: moved(best.x, p), best.x * known


def weld(points, tris):
    _, first, back = np.unique((points * 2e5).round().astype(np.int64), axis=0, return_index=True, return_inverse=True)
    t = back.reshape(-1)[tris]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 2] != t[:, 0])]
    return points[first], t


def compact(points, tris):
    used, t = np.unique(tris, return_inverse=True)
    return points[used], t.reshape(-1, 3)


def reduce_to(points, tris, count):
    out = np.zeros(tris.size, np.uint32)
    p = np.ascontiguousarray(points, np.float32)
    n = meshoptimizer.simplify(out, np.ascontiguousarray(tris.reshape(-1), np.uint32), p,
                               target_index_count=count * 3, target_error=1.0)
    return compact(points, out[:n].reshape(-1, 3).astype(np.int64))


def pieces(tris, count):
    """Which connected piece each triangle belongs to."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]]])
    _, label = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (count, count)), False)
    return label[tris[:, 0]]


def seen(points, tris, body, directions=160):
    """How many of the ways out of each face are free, with the body in it."""
    rays = Rays(np.concatenate([points, body.points]), np.concatenate([tris, body.tris + len(points)]))
    k = np.arange(directions) + 0.5
    phi, z = np.pi * (1 + 5**0.5) * k, 1 - 2 * k / directions
    ways = np.stack([np.cos(phi) * np.sqrt(1 - z * z), z, np.sin(phi) * np.sqrt(1 - z * z)], 1)
    mid = points[tris].mean(1)
    n = unit(np.cross(points[tris[:, 1]] - points[tris[:, 0]], points[tris[:, 2]] - points[tris[:, 0]]))
    free = np.zeros(len(tris))
    for d in ways:
        up = n @ d > 0.05
        o = mid[up] + n[up] * 4e-4
        prim, *_ = rays.hit(o, np.broadcast_to(d, o.shape).copy(), 5.0)
        free[np.where(up)[0]] += prim < 0
    return free / directions


def linings(points, tris, body, thick=0.03):
    """Faces turned to the body with the piece's own outer wall just behind.

    The game draws both sides of a wall, so the outer one is its own lining;
    a second one only comes through it when the piece is fitted.
    """
    mid = points[tris].mean(1)
    n = unit(np.cross(points[tris[:, 1]] - points[tris[:, 0]], points[tris[:, 2]] - points[tris[:, 0]]))
    height, out = body.height(mid)
    rays = Rays(points, tris)
    prim, _, _, _ = rays.hit(mid - n * 4e-4, -n, thick)
    walled = (prim >= 0) & ((n[prim] * n).sum(1) < -0.3)
    return ((n * out).sum(1) < -0.3) & (height < 0.12) & walled


def open_out(points, tris, body, clear, layers=8):
    """Lifts what lies in or on the skin out to `clear`, its neighbours with it."""
    h, n = body.height(points)
    need = np.clip(clear - h, 0, 0.05)
    lift = need[:, None] * n
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    degree = np.bincount(e.reshape(-1), minlength=len(points)).astype(float)
    for _ in range(layers):
        total = np.zeros_like(lift)
        for a, b in ((0, 1), (1, 0)):
            for k in range(3):
                total[:, k] += np.bincount(e[:, a], lift[e[:, b], k], len(points))
        smooth = total / np.maximum(degree, 1)[:, None]
        # Never less than the point itself needs.
        short = need - (smooth * n).sum(1)
        lift = smooth + np.clip(short, 0, None)[:, None] * n
    return points + lift


def made_room(points, body, clear, near=0.045):
    """Makes room for the body in a stiff piece whose walls are double: what
    lies in the skin moves out to `clear` and all of the piece round it moves as
    far, so that the lining never comes through the outer wall."""
    p = points.copy()
    for _ in range(3):
        h, n = body.height(p)
        need = np.clip(clear - h, 0, 0.05)
        tight = np.where(need > 1e-4)[0]
        if not len(tight):
            break
        d, i = cKDTree(p[tight]).query(p, k=range(1, 49), distance_upper_bound=near, workers=-1)
        there = np.isfinite(d)
        i = tight[np.where(there, i, 0)]
        by = np.where(there, need[i] * (1 - np.minimum(d / near, 1) ** 2), 0)
        # One way for all of a spot: between arm and flank the skin faces both ways.
        p += by.max(1)[:, None] * unit((by[..., None] * n[i]).sum(1))
    return p


def hug(points, tris, body, clear, rounds=36):
    """Draws a tight piece (a glove) onto the skin: broad moves first, then finer.

    Each point aims at skin that faces the way it does, so a finger finds its
    own finger and not the side of the next one.
    """
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    degree = np.maximum(np.bincount(e.reshape(-1), minlength=len(points)), 1)[:, None]
    p = points.copy()
    for step in range(rounds):
        n = vertex_normals(p, tris)
        d, i = body.tree.query(p, k=24, workers=-1)
        d = d + np.where((body.normals[i] * n[:, None]).sum(2) < 0.35, 1.0, 0.0)
        best = i[np.arange(len(p)), d.argmin(1)]
        found = d.min(1) < 0.04
        aim = np.where(found[:, None], body.points[best] + body.normals[best] * clear - p, 0)
        aim *= np.minimum(1, 0.02 / np.maximum(np.linalg.norm(aim, axis=1, keepdims=True), 1e-9))
        for _ in range(int(60 * (1 - step / rounds) ** 2) + 3):
            total = np.zeros_like(aim)
            for x, y in ((0, 1), (1, 0)):
                for k in range(3):
                    total[:, k] += np.bincount(e[:, x], aim[e[:, y], k], len(p))
            aim = 0.5 * aim + 0.5 * total / degree
        p += aim * 0.6
    return p


def texel_map(uv, tris, size):
    """Which triangle covers each texel's middle, and where in it."""
    face = np.full((size, size), -1, np.int32)
    share = np.zeros((size, size, 3), np.float32)
    q = uv * size - 0.5
    for f, t in enumerate(tris):
        a, b, c = q[t]
        lo = np.maximum(np.floor(np.minimum(np.minimum(a, b), c)).astype(int), 0)
        hi = np.minimum(np.ceil(np.maximum(np.maximum(a, b), c)).astype(int), size - 1)
        det = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(det) < 1e-12 or (hi < lo).any():
            continue
        x, y = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
        v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / det
        w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / det
        u = 1 - v - w
        inside = (u >= -1e-4) & (v >= -1e-4) & (w >= -1e-4)
        face[y[inside], x[inside]] = f
        share[y[inside], x[inside]] = np.stack([u, v, w], -1)[inside]
    return face, share


def frame(points, uv, tris):
    """Per triangle: the directions the texture's +U and up (-V) run."""
    a, b, c = (points[tris[:, k]] for k in range(3))
    ua, ub, uc = (uv[tris[:, k]] for k in range(3))
    e1, e2, d1, d2 = b - a, c - a, ub - ua, uc - ua
    det = d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]
    det = np.where(np.abs(det) < 1e-14, 1e-14, det)[:, None]
    along = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) / det
    down = (e2 * d1[:, :1] - e1 * d2[:, :1]) / det
    return along, -down


def sample(image, uv):
    h, w = image.shape[:2]
    x, y = (uv[:, 0] % 1) * w - 0.5, (uv[:, 1] % 1) * h - 0.5
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = (x - x0)[:, None], (y - y0)[:, None]
    at = lambda i, j: image[np.clip(j, 0, h - 1), np.clip(i, 0, w - 1)].astype(np.float32)  # noqa: E731
    return (at(x0, y0) * (1 - fx) + at(x0 + 1, y0) * fx) * (1 - fy) + (at(x0, y0 + 1) * (1 - fx) + at(x0 + 1, y0 + 1) * fx) * fy


def shaded(normal, along, up):
    """Tangent directions square to a normal, as the shader's frame has them."""
    t = unit(along - normal * (along * normal).sum(1, keepdims=True))
    b = np.cross(normal, t)
    return t, b * np.sign((b * up).sum(1, keepdims=True) + 1e-20)


def bake(low, uv, tris, high, size, reach=0.05):
    """The full model's colour, relief, roughness and crevices on `low`."""
    face, share = texel_map(uv, tris, size)
    on = face >= 0
    f, s = face[on], share[on]
    normals = vertex_normals(*weld_normals(low, tris))[weld_back(low)]
    p = (low[tris[f]] * s[..., None]).sum(1)
    n = unit((normals[tris[f]] * s[..., None]).sum(1))
    span = np.ptp(low, axis=0).max()
    rays = Rays(high["points"], high["tris"])
    # The nearest wall that faces the same way, inwards or outwards: a thin
    # plate's lining lies closer than its face where the cut went deep.
    prim = np.full(len(p), -1)
    u, v = np.zeros(len(p)), np.zeros(len(p))
    best = np.full(len(p), np.inf)
    corners = high["points"][high["tris"]]
    facing = unit(np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]))
    for way in (1.0, -1.0):
        start, gone = p - n * way * 2e-4 * span, np.zeros(len(p))
        open_ = np.arange(len(p))
        for _ in range(4):  # past walls that face away
            hit, hu, hv, far = rays.hit(start[open_], n[open_] * way, reach * span)
            gone[open_] += far
            there = hit >= 0
            good = there & ((facing[hit] * n[open_]).sum(1) > 0.15)
            i = open_[good]
            nearer = gone[i] < best[i]
            i, h = i[nearer], np.where(good)[0][nearer]
            best[i], prim[i], u[i], v[i] = gone[i], hit[h], hu[h], hv[h]
            onward = there & ~good
            start[open_[onward]] += n[open_[onward]] * way * (far[onward, None] + 1e-4 * span)
            open_ = open_[onward]
            if not len(open_):
                break
    lost = prim < 0
    if lost.any():
        prim[lost] = cKDTree(corners.mean(1)).query(p[lost], workers=-1)[1]
        u[lost] = v[lost] = 1 / 3
    t = high["tris"][prim]
    w = np.stack([1 - u - v, u, v], 1)[..., None]
    huv = (high["uv"][t] * w).sum(1)
    hn = unit((high["normals"][t] * w).sum(1))
    hn *= np.where((hn * n).sum(1, keepdims=True) < -0.2, -1, 1)
    along, up = frame(high["points"], high["uv"], t)
    ht, hb = shaded(hn, along, up)
    m = sample(high["normal"], huv) / 127.5 - 1
    world = unit(ht * m[:, :1] + hb * m[:, 1:2] + hn * m[:, 2:])
    along, up = frame(low, uv, tris[f])
    lt, lb = shaded(n, along, up)
    local = np.stack([(world * lt).sum(1), (world * lb).sum(1), np.maximum((world * n).sum(1), 0.05)], 1)
    local = unit(local)
    maps = {}
    for name, value in {
        "normal": (local + 1) * 127.5,
        "albedo": sample(high["albedo"], huv),
        "orm": sample(high["orm"], huv),
    }.items():
        out = np.zeros((size, size, 3), np.float32)
        out[on] = value
        maps[name] = out
    maps["orm"][..., 0] = 0
    # From the full model's own surface: the light one lies under it in places.
    top = (high["points"][t] * w).sum(1)
    maps["orm"][on, 0] = np.maximum(crevices(rays, top, n, span), 0.2) * 255
    near = distance_transform_edt(~on, return_distances=False, return_indices=True)
    return {k: m[near[0], near[1]] for k, m in maps.items()}, on


def halved(m, is_normal):
    m = (m[::2, ::2] + m[1::2, ::2] + m[::2, 1::2] + m[1::2, 1::2]) / 4
    return (unit(m / 127.5 - 1) + 1) * 127.5 if is_normal else m


def crevices(rays, p, n, span, ways=20):
    """How open each point is to what lies within a few centimetres of it."""
    free = np.zeros(len(p), np.float32)
    k = np.arange(ways) + 0.5
    z = np.sqrt(1 - k / ways)
    phi = np.pi * (1 + 5**0.5) * k
    t = unit(np.cross(n, np.where(np.abs(n[:, :1]) < 0.7, [[1.0, 0, 0]], [[0, 1.0, 0]])))
    b = np.cross(n, t)
    for x, y, h in zip(np.cos(phi) * np.sqrt(1 - z * z), np.sin(phi) * np.sqrt(1 - z * z), z):
        d = unit(t * x + b * y + n * h)
        prim, _, _, far = rays.hit(p + n * 0.004 * span, d, 0.06 * span)
        free += np.where(prim < 0, 1.0, np.clip(far / (0.06 * span), 0, 1))
    return np.clip(free / ways * 1.15, 0, 1)


def weld_back(points):
    return np.unique((points * 2e5).round().astype(np.int64), axis=0, return_inverse=True)[1].reshape(-1)


def weld_normals(points, tris):
    back = weld_back(points)
    first = np.zeros(back.max() + 1, int)
    first[back] = np.arange(len(points))
    return points[first], back[tris]


def lab(rgb):
    c = np.asarray(rgb, np.float32) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    xyz = c @ np.array([[0.4124, 0.2126, 0.0193], [0.3576, 0.7152, 0.1192], [0.1805, 0.0722, 0.9505]], np.float32)
    f = np.cbrt(np.maximum(xyz / np.array([0.9505, 1, 1.089], np.float32), 1e-5))
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def dye_mask(albedo, recipe):
    """How much of each texel takes the dye (red) and the trim's dye (green).
    Blue is left for the ornament of higher tiers (`ornament.py`)."""
    groups = [(k, c) for k in ("dye", "trim", "keep") for c in recipe.get(k, [])]
    if not groups:
        return np.zeros(albedo.shape, np.uint8)
    colour = lab(gaussian_filter(albedo, (1.2, 1.2, 0)))
    weigh = np.array([0.35, 1.0, 1.0], np.float32)
    near = np.stack([((colour - lab([int(c[i : i + 2], 16) for i in (1, 3, 5)])) * weigh) for _, c in groups])
    share = np.exp(-((near**2).sum(-1)) / (2 * 7.0**2))
    share = share / np.maximum(share.sum(0), 1e-9)
    out = np.zeros(albedo.shape, np.float32)
    for (kind, _), s in zip(groups, share):
        if kind != "keep":
            out[..., 0 if kind == "dye" else 1] += s
    return np.clip(gaussian_filter(out, (0.8, 0.8, 0)) * 255, 0, 255).astype(np.uint8)


def picture(array, kind="JPEG", **how):
    out = io.BytesIO()
    Image.fromarray(np.clip(np.round(array), 0, 255).astype(np.uint8)).save(out, kind, **how)
    return out.getvalue()


def write_glb(path, points, normals, uv, tris, images, name, hung=None):
    """`hung`: which triangles are a mesh of their own, `<name> skirt`."""
    parts = [tris] if hung is None else [tris[~hung], tris[hung]]
    views, accessors, blob = [], [], bytearray()

    def view(data, target=None):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)} | ({"target": target} if target else {}))
        blob.extend(data)
        return len(views) - 1

    def accessor(array, kind, component, target, bounds=False):
        a = {"bufferView": view(array.tobytes(), target), "componentType": component, "count": len(array), "type": kind}
        if bounds:
            a |= {"min": array.min(0).tolist(), "max": array.max(0).tolist()}
        accessors.append(a)
        return len(accessors) - 1

    parts = [part.reshape(-1).astype(np.uint16 if len(points) < 65536 else np.uint32) for part in parts]
    # Engine reads worn things as skinned models: one joint, which the game
    # replaces by the wearer's own.
    joints = np.zeros((len(points), 4), np.uint8)
    weights = np.tile(np.array([1, 0, 0, 0], np.float32), (len(points), 1))
    attributes = {
        "JOINTS_0": accessor(joints, "VEC4", 5121, 34962),
        "WEIGHTS_0": accessor(weights, "VEC4", 5126, 34962),
        "POSITION": accessor(points.astype(np.float32), "VEC3", 5126, 34962, True),
        "NORMAL": accessor(normals.astype(np.float32), "VEC3", 5126, 34962),
        "TEXCOORD_0": accessor(uv.astype(np.float32), "VEC2", 5126, 34962),
    }
    indices = [accessor(part, "SCALAR", 5123 if part.dtype == np.uint16 else 5125, 34963) for part in parts]
    doc = {
        "asset": {"version": "2.0", "generator": "solvane tools/garments/tailor.py"},
        "scene": 0, "scenes": [{"nodes": [0, 1]}],
        "nodes": [{"mesh": 0, "skin": 0, "name": name}, {"name": "pelvis"}],
        "skins": [{"joints": [1], "inverseBindMatrices": accessor(np.eye(4, dtype=np.float32).reshape(1, 16), "MAT4", 5126, None)}],
        "meshes": [{"primitives": [{"attributes": attributes, "indices": part, "material": k} for k, part in enumerate(indices)]}],
        "materials": [{"name": part, "doubleSided": True, "normalTexture": {"index": 1}, "occlusionTexture": {"index": 2},
                       "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicRoughnessTexture": {"index": 2}}}
                      for part in (name, f"{name} skirt")[: len(parts)]],
        "textures": [{"source": k} for k in range(len(images))],
        "images": [{"bufferView": view(data), "mimeType": mime} for data, mime in images],
        "accessors": accessors, "bufferViews": views,
    }
    while len(blob) % 4:
        blob.append(0)
    doc["buffers"] = [{"byteLength": len(blob)}]
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    path.write_bytes(struct.pack("<4sIIII", b"glTF", 2, 28 + len(text) + len(blob), len(text), 0x4E4F534A) + text
                     + struct.pack("<II", len(blob), 0x004E4942) + blob)


def load_raw(path):
    doc, blob = load_glb(path)
    p, t, uv, base = [], [], [], 0
    for mesh in doc["meshes"]:
        for q in mesh["primitives"]:
            x = read_accessor(doc, blob, q["attributes"]["POSITION"])
            p.append(x)
            uv.append(read_accessor(doc, blob, q["attributes"]["TEXCOORD_0"]))
            t.append(read_accessor(doc, blob, q["indices"]).reshape(-1, 3).astype(np.int64) + base)
            base += len(x)
    m = doc["materials"][0]

    def image(ref):
        v = doc["bufferViews"][doc["images"][doc["textures"][ref["index"]]["source"]]["bufferView"]]
        at = v.get("byteOffset", 0)
        return np.asarray(Image.open(io.BytesIO(bytes(blob[at : at + v["byteLength"]]))).convert("RGB"))

    pbr = m["pbrMetallicRoughness"]
    return {
        "points": np.concatenate(p).astype(np.float64), "tris": np.concatenate(t), "uv": np.concatenate(uv).astype(np.float64),
        "albedo": image(pbr["baseColorTexture"]), "orm": image(pbr["metallicRoughnessTexture"]), "normal": image(m["normalTexture"]),
    }


def cut_off(p, tris, uv, off, shreds=0.05):
    """Without what lies where `off` is above 0, the faces across cut along its 0;
    nor what is left in pieces of less than `shreds` of it all."""
    p, uv, off = list(p), list(uv), list(off)
    kept, cuts = [], {}

    def between(a, b):
        key = (min(a, b), max(a, b))
        if key not in cuts:
            a, b = key
            t = off[a] / (off[a] - off[b])
            cuts[key] = len(p)
            p.append(p[a] + (p[b] - p[a]) * t)
            uv.append(uv[a] + (uv[b] - uv[a]) * t)
        return cuts[key]

    for t in tris.tolist():
        gone = [bool(off[k] > 0) for k in t]
        if not any(gone):
            kept.append(t)
        elif not all(gone):
            k = next(k for k in range(3) if gone.count(gone[k]) == 1)  # alone on its side
            a, b, c = t[k], t[(k + 1) % 3], t[(k + 2) % 3]
            ab, ca = between(a, b), between(c, a)
            kept += [[ab, b, c], [ab, c, ca]] if gone[k] else [[a, ab, ca]]
    p, tris, uv = np.array(p), np.array(kept), np.array(uv)
    # Shreds that hung on by what was cut go too.
    joined, corners = weld_normals(p, tris)
    label = pieces(corners, len(joined))
    return p, tris[np.bincount(label)[label] > len(tris) * shreds], uv


def new_skirt(points, tris, full, at, how):
    """The skirt below the belt made anew as one even sheet round the outside of
    the model's: a generated skirt is flaps and folds inside each other, which
    neither hang nor swing as one cloth. The folds come back as its relief.
    Returns the points, the triangles and the first point of the new skirt."""
    worn = at(points)
    arm = lambda p: on_arm(p, 0.0) & (np.abs(p[:, 0]) > 0.36)  # not the hips  # noqa: E731
    low = np.where(arm(worn), -1.0, how["from"] - worn[:, 1])
    points, tris, _ = cut_off(points, tris, points, low)
    keep, back = np.unique(tris, return_inverse=True)
    points, tris = points[keep], back.reshape(-1, 3)
    worn = at(full)
    below = (worn[:, 1] < how["from"] + 0.03) & ~arm(worn)
    # In the model's own space, upright as the body is.
    slope, base = np.polyfit(worn[below][:, 1], full[below][:, 1], 1)
    sheet, more = drape.skirt(full[below], slope * how["from"] + base, slope * how["to"] + base, slope, how)
    if how.get("sewn"):
        points, tris = sewn_on(points, tris, sheet, how.get("around", 96), slope, np.abs(at(points)[:, 1] - how["from"]) < 1e-3)
    return np.concatenate([points, sheet]), np.concatenate([tris, more + len(points)]), len(points)


def sewn_on(points, tris, sheet, around, metre, on_cut):
    """The cut edge of the top moved onto the skirt's first ring, with a point
    wherever the ring has one, so that no seam shows between the two. A strip of
    the top goes on behind the skirt, which moves a little against it."""
    ring = sheet[:around]
    e = np.concatenate([tris[:, [0, 1, 2]], tris[:, [1, 2, 0]], tris[:, [2, 0, 1]]])
    _, index, count = np.unique(np.sort(e[:, :2], 1), axis=0, return_inverse=True, return_counts=True)
    open_ = (count[index.reshape(-1)] == 1) & on_cut[e[:, 0]] & on_cut[e[:, 1]]
    edge = np.unique(e[open_][:, :2])
    spot = np.full(len(points), -1)
    far, near = cKDTree(ring).query(points[edge])
    edge, near = edge[far < 0.1 * np.ptp(ring[:, 0])], near[far < 0.1 * np.ptp(ring[:, 0])]  # not a sleeve's
    spot[edge] = near
    open_ &= (spot[e[:, 0]] >= 0) & (spot[e[:, 1]] >= 0)
    gone = {tuple(sorted(t)) for t in e[open_].tolist()}
    kept = [t for t in tris.tolist() if tuple(sorted(t)) not in gone]
    behind = ring + unit((np.median(ring, 0) - ring) * [1, 0, 1]) * 0.005 * metre - [0, 0.02 * metre, 0]
    points = np.concatenate([points, ring, behind])  # its own copy: the skirt is a mesh of its own
    base = len(points) - 2 * around
    k, after = np.arange(around), (np.arange(around) + 1) % around
    strip = [np.stack([k, after, k + around], 1), np.stack([after, after + around, k + around], 1)]
    for a, b, c in e[open_].tolist():
        step = (spot[b] - spot[a] + around // 2) % around - around // 2
        way = 1 if step > 0 else -1
        for k in range(abs(step)):
            kept.append([base + (spot[a] + k * way) % around, base + (spot[a] + (k + 1) * way) % around, c])
    tris = np.array(kept)
    move = np.concatenate([np.where(spot >= 0, base + spot, np.arange(len(spot))), base + np.arange(2 * around)])
    tris = np.concatenate([move[tris], *(base + t for t in strip)])
    flat = (tris[:, 0] == tris[:, 1]) | (tris[:, 1] == tris[:, 2]) | (tris[:, 2] == tris[:, 0])
    return compact(points, tris[~flat])


def lain(p, body, outer, inner, clear):
    """A shoulder's end by the neck, from `outer` to `inner` metres off the middle,
    drawn down to `clear` over the skin, so that it lies on what is worn there."""
    h, n = body.height(p)
    share = np.clip((outer - p[:, 0]) / (outer - inner), 0, 1)
    share = share * share * (3 - 2 * share)
    # Its two walls keep their order.
    return p - (share * np.clip(h - clear, 0, None) * 0.75)[:, None] * n


def cinched(p, body, belt, clear):
    """Drawn in to `clear` off the skin between the two heights of a belt, and less
    and less two hands' breadth above and below it."""
    low, high = belt
    away = np.maximum(np.maximum(low - p[:, 1], p[:, 1] - high), 0)
    share = np.clip(1 - away / 0.16, 0, 1)
    share = share * share * (3 - 2 * share)
    h, n = body.height(p)
    # What is left of a fold's height keeps its sides apart.
    return p - (share * np.clip(h - clear, 0, None) * 0.88)[:, None] * n


def shorter(p, how):
    """What hangs between two x below `from` (a belt's end), drawn up by `by`."""
    hangs = (p[:, 0] > how["x"][0]) & (p[:, 0] < how["x"][1]) & (p[:, 1] < how["from"])
    q = p.copy()
    q[hangs, 1] = how["from"] - (how["from"] - p[hangs, 1]) * how["by"]
    return q


def smoothed(points, tris, moves, rounds=40):
    """Without nails, knuckles and sinews, but nowhere into the body."""
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    degree = np.maximum(np.bincount(e.reshape(-1), minlength=len(points)), 1)[:, None]
    n, p = vertex_normals(points, tris), points
    for step in range(rounds):
        total = np.zeros_like(p)
        for a, b in ((0, 1), (1, 0)):
            for k in range(3):
                total[:, k] += np.bincount(e[:, a], p[e[:, b], k], len(p))
        p = p + moves[:, None] * (0.55 if step % 2 == 0 else -0.57) * (total / degree - p)
    return p + np.clip(((points - p) * n).sum(1), 0, None)[:, None] * n


def skin_form(recipe, body):
    """A glove's or a bracer's form: the left arm's own skin, a little out of it,
    so that it has no holes and bends as the arm does.

    `form` says from where to where along the hand's `JOINTS` line (metres, up
    the arm below 0; no `to`: the whole hand), how much farther up it reaches on
    the outer side (`peak`), how far it stands off at the upper end (`flare`)
    and how thick its edges look (`rim`)."""
    how = recipe["form"]
    joint, way = np.array(JOINTS["hand"][0]), unit(np.array(JOINTS["hand"][1]))
    own = (body.tris < body.body_points).all(1)
    near = np.linalg.norm(body.points - joint, axis=1) < 0.36
    points, tris = weld_normals(body.points, body.tris[own & near[body.tris].all(1)])
    d = (points - joint) @ way
    side = unit(points - joint - d[:, None] * way) @ unit(np.array([1.0, 0, 0]) - way[0] * way)
    start = how["from"] - how.get("peak", 0) * np.clip(side, 0, 1) ** 2
    points, tris, _ = cut_off(points, tris, points, np.maximum(start - d, d - how.get("to", 1)))
    keep, back = np.unique(tris, return_inverse=True)
    points, tris = points[keep], back.reshape(-1, 3)
    # The arm, not the hip beside it.
    label = pieces(tris, len(points))
    tris = tris[label == label[np.abs(((points - joint) @ way)[tris].mean(1) - how["from"] / 2).argmin()]]
    keep, back = np.unique(tris, return_inverse=True)
    points, tris = points[keep], back.reshape(-1, 3)
    d = (points - joint) @ way
    moves = np.clip((d - how["from"]) / 0.01, 0, 1) * np.clip((how.get("to", 1) - d) / 0.01, 0, 1)
    points = smoothed(points, tris, moves)
    up = np.clip(d / how["from"], 0, 1)[:, None]
    points = points + vertex_normals(points, tris) * (recipe["clear"] + how["flare"] * up**4)
    points = straight_ends(points, tris, d, joint, way)
    points, tris = reduce_to(points, tris, recipe["triangles"])
    if "rim" not in how:
        return points, tris
    return rimmed(points, tris, how["rim"])


def straight_ends(points, tris, d, joint, way):
    """With the open edges back where they were cut, `d` along the limb from its joint."""
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    _, index, count = np.unique(np.sort(e, 1), axis=0, return_inverse=True, return_counts=True)
    ends = np.unique(e[count[index.reshape(-1)] == 1])
    out = points.copy()
    out[ends] += (d[ends] - (points[ends] - joint) @ way)[:, None] * way
    return out


def rimmed(points, tris, thick):
    """With the open edges turned in, so that they show a thickness."""
    points, tris = weld_normals(points, tris)
    n = vertex_normals(points, tris)
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    _, index, count = np.unique(np.sort(e, 1), axis=0, return_inverse=True, return_counts=True)
    e = e[count[index.reshape(-1)] == 1]
    a, b = e[:, 0], e[:, 1]
    c, d = len(points) + a, len(points) + b
    tris = np.concatenate([tris, np.stack([b, a, c], 1), np.stack([b, c, d], 1)])
    return compact(np.concatenate([points, points - n * thick]), tris)


def spread_even(value, tris, rounds):
    """A value per point, smoothed over the mesh but nowhere made less at a peak's own ring."""
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    for step in range(rounds):
        most = value.copy()
        if step < 2:
            np.maximum.at(most, e[:, 0], value[e[:, 1]])
            np.maximum.at(most, e[:, 1], value[e[:, 0]])
            value = most
            continue
        total = np.bincount(e[:, 0], value[e[:, 1]], len(value)) + np.bincount(e[:, 1], value[e[:, 0]], len(value))
        value = 0.5 * value + 0.5 * total / np.maximum(np.bincount(e.reshape(-1), minlength=len(value)), 1)
    return value


def unwrapped(points, tris, size, padding=None):
    """Points, triangles and texture places of a mesh, cut open into charts."""
    atlas = xatlas.Atlas()
    atlas.add_mesh(points.astype(np.float32), tris.astype(np.uint32), vertex_normals(points, tris).astype(np.float32))
    chart, pack = xatlas.ChartOptions(), xatlas.PackOptions()
    chart.max_iterations = 2
    chart.normal_deviation_weight, chart.max_cost = 1.0, 6.0
    pack.resolution, pack.padding, pack.bilinear = size, padding or max(2, size // 256), True
    atlas.generate(chart, pack)
    again, index, uv = atlas[0]
    uv = uv * [atlas.width / max(atlas.width, atlas.height), atlas.height / max(atlas.width, atlas.height)]
    return again, index.astype(np.int64), uv


def tailor(name, recipe, work, body):
    rng = np.random.default_rng(1)
    whole = recipe.get("of", name)  # a part of another garment (its sleeves) is cut out of that one
    raw = load_raw(work / f"{whole}.glb")
    sheet = Image.open(sheet_file(work, whole)).convert("RGB")
    points, tris = weld(raw["points"], raw["tris"])
    if "tone" in recipe:  # another colour than the garment it is a part of
        raw["albedo"] = np.clip(raw["albedo"] * np.array(recipe["tone"]), 0, 255).astype(np.uint8)
    raw["normals"] = vertex_normals(*weld_normals(raw["points"], raw["tris"]))[weld_back(raw["points"])]
    # A first cut, small enough to work on; crumbs and what `cut` names go.
    want = recipe["triangles"]
    points, tris = reduce_to(points, tris, max(want * 6, 40000))
    lie = place(raw["points"], sheet, recipe)
    lay = (lambda p: shorter(lie(p), recipe["shorter"])) if "shorter" in recipe else lie
    at = lay(points)
    label = pieces(tris, len(points))
    big = np.bincount(label)
    tris = tris[big[label] >= recipe.get("crumb", 60)]
    for axis, low, high in recipe.get("cut", []):
        # Along the plane itself, so that the end is straight.
        q = at[:, "xyz".index(axis)] if isinstance(axis, str) else at @ unit(np.array(axis, float))
        points, tris, at = cut_off(points, tris, at, np.maximum(low - q, q - high), 0)
    keep, back = np.unique(tris, return_inverse=True)
    points, at, tris = points[keep], at[keep], back.reshape(-1, 3)
    if recipe.get("fingers"):
        laid, onto = lay, fingers.onto_hand(at, tris, body, *JOINTS["hand"])
        lay, at = (lambda p: onto(laid(p))), onto(at)
    if "drawn" in recipe or recipe.get("fingers"):
        move, moved = (lambda p: p), [0.0]
    else:
        move, moved = settle(at, body, recipe, rng)
    at = move(at)
    # The walls nobody sees with a body in it go, then the rest to size.
    clear = made_room(at, body, 0.003) if recipe.get("stiff") else open_out(at, tris, body, 0.003)
    free = seen(clear, tris, body)
    shown = free > recipe.get("seen", 0.05)
    shown &= ~linings(clear, tris, body) | (free > 0.25)
    for _ in range(2):  # a face between shown ones stays
        corner = np.zeros(len(points), bool)
        corner[tris[shown].reshape(-1)] = True
        shown |= corner[tris].all(1)
    tris = tris[shown]
    label = pieces(tris, len(points))
    tris = tris[np.bincount(label)[label] >= recipe.get("crumb", 60) // 3]
    points, tris = reduce_to(points, tris, want)
    if "rim" in recipe:
        points, tris = rimmed(points, tris, recipe["rim"])
    first = None
    if "skirt" in recipe:
        points, tris, first = new_skirt(points, tris, raw["points"], lambda p: move(lay(p)), recipe["skirt"])
    if "form" in recipe:
        # The full model drawn onto the body as its light twin is, and baked
        # onto the body's own form there.
        start = move(lay(points))
        fitted = hug(start, tris, body, recipe["hug"]) if "hug" in recipe else made_room(start, body, recipe["clear"])
        shift = open_out(fitted, tris, body, recipe["clear"]) - start
        whole = move(lay(raw["points"]))
        far, i = cKDTree(start).query(whole, k=6, workers=-1)
        w = 1 / np.maximum(far, 1e-4) ** 2
        raw["points"] = whole + (shift[i] * (w / w.sum(1, keepdims=True))[..., None]).sum(1)
        raw["normals"] = vertex_normals(*weld_normals(raw["points"], raw["tris"]))[weld_back(raw["points"])]
        points, tris = skin_form(recipe, body)
        lay = move = lambda p: p
    # Unwrap in the model's own space, where the full model lies on it.
    size = recipe.get("texture", 1024)
    again, tris, uv = unwrapped(points, tris, size)
    points = points[again]
    hung = None if first is None else (again[tris] >= first).all(1)
    # Twice as fine as it is kept, so that rings and seams do not crawl.
    maps, on = bake(points, uv, tris, raw, size * 2, recipe.get("reach", 0.05))
    maps, on = {k: halved(m, k == "normal") for k, m in maps.items()}, on[::2, ::2]
    at = move(lay(points))
    if first is not None:
        # Room for a full stride: wider toward the hem, once the maps are made.
        low = again >= first
        how, axis = recipe["skirt"], np.median(at[low], 0)
        out = (at[low] - axis) * [1, 0, 1]
        fall = np.clip((how["from"] - at[low][:, 1:2]) / (how["from"] - how["to"]), 0, 1)
        at[low] += unit(out) * fall * how["flare"]
    back = weld_back(at)
    joined, corners = weld_normals(at, tris)
    if recipe.get("hug") and "form" not in recipe:
        joined = hug(joined, corners, body, recipe["hug"])
    if recipe.get("stiff"):
        joined = made_room(joined, body, recipe["clear"])
    joined = open_out(joined, corners, body, recipe.get("clear", 0.006))
    if "belt" in recipe:
        joined = cinched(joined, body, *recipe["belt"])
    if "lies" in recipe:
        joined = lain(joined, body, *recipe["lies"])
    at, normals = joined[back], vertex_normals(joined, corners)[back]
    images = [
        (picture(maps["albedo"], quality=90, subsampling=0), "image/jpeg"),
        (picture(maps["normal"], quality=92, subsampling=0), "image/jpeg"),
        (picture(maps["orm"], quality=88, subsampling=0), "image/jpeg"),
    ]
    if recipe.get("mend"):
        whole = len(tris) if hung is None else int((~hung).sum())
        tris = tris if hung is None else np.vstack([tris[~hung], tris[hung]])
        at, normals, uv, top, _ = mend.shut(at, normals, uv, tris[:whole])
        tris = np.vstack([top, tris[whole:]])
        hung = None if hung is None else np.arange(len(tris)) >= len(top)
    write_glb(OUT / f"{name}.glb", at, normals, uv, tris, images, name, hung)
    print(f"{name}: {len(tris)} triangles, {len(at)} points, moved {np.round(moved, 3).tolist()}, "
          f"sheet used {on.mean():.0%}, deepest {body.height(at)[0].min() * 1000:.1f} mm")
    side(name, recipe, body, maps["albedo"], on)


def side(name, recipe, body, albedo, on):
    """What goes beside the model: where it takes dyes, and what it covers."""
    import ornament  # it uses this file

    mask = dye_mask(albedo, recipe)
    gilded = ornament.lay(name, len(mask))
    if gilded is not None:
        mask[..., 2] = np.round(gilded * 255)
    (OUT / f"{name}.dye.jpg").write_bytes(picture(mask if len(mask) <= 512 else mask[::2, ::2], quality=88, subsampling=0))
    mean = {}
    for k, channel in (("dye", 0), ("trim", 1), ("ornament", 2)):
        w = mask[..., channel][on].astype(float) / 255
        if w.sum() > 200:
            c = np.asarray(albedo[on]) / 255
            c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
            mean[k] = round(float((c @ [0.2126, 0.7152, 0.0722] * w).sum() / w.sum()), 4)
    text = {"layer": recipe["layer"], "mean": mean, "hides": body.beyond(recipe.get("hides"))}
    text |= {k: recipe[k] for k in ("mirror", "joint", "swing", "strength", "cloth", "strap", "over_ears", "stands") if k in recipe}
    (OUT / f"{name}.json").write_text(json.dumps(text) + "\n")
    print(f"{name}: dyed {mask[..., 0][on].mean() / 255:.0%}, trim {mask[..., 1][on].mean() / 255:.0%}, "
          f"ornament {mask[..., 2][on].mean() / 255:.0%}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="*")
    parser.add_argument("--work", type=Path)
    parser.add_argument("--dyes", action="store_true", help="only make the dye masks and sidecars again")
    args = parser.parse_args()
    recipes = json.loads((HERE / "recipes.json").read_text())["garments"]
    body = Body()
    if args.work is None and not args.dyes:
        parser.error("--work says where the sheets and the generator's models are")
    OUT.mkdir(parents=True, exist_ok=True)
    # What the game measures every other body against.
    (OUT / "body.bin").write_bytes(body.points[: body.body_points].astype("<f4").tobytes())
    (OUT / "head.bin").write_bytes(body.points[body.body_points :].astype("<f4").tobytes())
    for name in args.ids or recipes:
        if args.dyes:
            made = load_raw(OUT / f"{name}.glb")
            on = texel_map(made["uv"], made["tris"], len(made["albedo"]))[0] >= 0
            side(name, recipes[name], body, made["albedo"], on)
        else:
            tailor(name, recipes[name], args.work, body)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""A held item's model from its drawing.

The drawing is an orthographic front view on a pink sheet, with a second one that says where it is
metal. The outline and the shading give the thickness, the drawing gives the paint: `make` cuts the
item out, stretches the haft or the blade to the length the item has (the grip as thick as the hand
closes on), raises both sides to a mesh of about 3000 triangles, bakes colour, occlusion-roughness-
metal and normal maps into one 512 px set and writes a .glb with the grip marks. The metal and the
rest (wood, leather, cloth) are two materials on the same maps: only metal takes an enchantment's
sheen in the game. Kinds of form: `sword`, `axe`, `hammer`, `spear`, `rod`, `plate`; put together
from several drawings or by numbers: bows, crossbows, tonfas, shields, fist wraps.
Used by make.py.
"""

import io, json, struct, sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from scipy.sparse import coo_matrix
from scipy.sparse.linalg import cg, spsolve
import meshoptimizer

SIDE = 512
PAD = 3


def read(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(np.float32) / 255


def lin(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def ink(px):
    """Where the thing is: not the sheet's pink, and one piece (holes stay holes)."""
    pinkness = np.minimum(px[..., 0], px[..., 2]) - px[..., 1]
    paper = np.median(px[:12].reshape(-1, 3), 0)
    far = np.abs(px - paper).max(2)
    m = (far > 0.2) & (pinkness < 0.5 * (min(paper[0], paper[2]) - paper[1]))
    m = nd.binary_opening(m, iterations=1)
    lab, n = nd.label(m)
    size = nd.sum(m, lab, range(1, n + 1))
    m = np.isin(lab, 1 + np.flatnonzero(size > 0.01 * size.max()))
    holes, n = nd.label(~m)
    size = nd.sum(~m, holes, range(1, n + 1))
    m = m | np.isin(holes, 1 + np.flatnonzero(size < 60))
    # The sheet's pink bleeds a few pixels into the outline: leave those out.
    m = nd.distance_transform_edt(nd.gaussian_filter(m.astype(np.float32), 1.2) > 0.5) > 2.5
    lab, n = nd.label(m)
    size = nd.sum(m, lab, range(1, n + 1))
    return np.isin(lab, 1 + np.flatnonzero(size > 0.004 * size.max()))


def despill(px, m, reach=14):
    """Takes the sheet's pink light off the pixels near the outline."""
    near = np.clip(1.4 - nd.distance_transform_edt(m) / reach, 0, 1)[..., None]
    over = np.maximum(np.minimum(px[..., 0], px[..., 2]) - px[..., 1], 0)[..., None]
    return np.clip(px - near * over * np.array([1.0, 0.0, 1.0], np.float32), 0, 1)


def stretched(a, cols):
    """a, its columns read at the (broken) numbers cols."""
    lo = np.clip(np.floor(cols).astype(int), 0, a.shape[1] - 1)
    hi = np.minimum(lo + 1, a.shape[1] - 1)
    t = (cols - lo).astype(np.float32)
    t = t[(None, slice(None)) + (None,) * (a.ndim - 2)]
    return a[:, lo] * (1 - t) + a[:, hi] * t


def fitted(px, m, metal, r):
    """The sheet with its handle as thick as the hand closes on and the length the item has:
    what is drawn at the ends keeps its shape, the haft (or the blade) gives the length.
    Returns the pictures, the metres of a pixel and the height of the left end."""
    xs = np.flatnonzero(m.any(0))
    x0, x1 = xs[0], xs[-1] + 1
    L = x1 - x0
    tall = m.sum(0).astype(float)
    lo, hi = r["span"]
    long = hi - lo
    ga, gb = r["grip_px"] if "grip_px" in r else (None, None)
    if ga is None:
        if r["kind"] == "sword":
            a, _ = guard_of(tall, x0, L, r)
            low = np.percentile(tall[x0 + int(0.02 * L) : a], 45)
            on = [
                q
                for q in runs(
                    (tall < 1.25 * low) & (np.arange(len(tall)) < a) & (np.arange(len(tall)) >= x0 + 0.02 * L)
                )
                if q[1] - q[0] > 8
            ]
            ga, gb = on[0][0], on[-1][1]
        else:
            ga, gb = (x0 + int((v - lo) / long * L) for v in (-0.05, 0.05))
    thick = r["grip"] / np.median(tall[ga:gb])
    scale = thick * r.get("scale", 1.0)
    if r["kind"] == "sword":
        keep = np.arange(len(tall)) < guard_of(tall, x0, L, r)[1]
    else:
        q = r.get("head_from", 0.72)
        keep = np.arange(len(tall)) >= x0 + q * L
        if r.get("foot"):
            keep |= np.arange(len(tall)) < x0 + r["foot"] * L
    k = (long / scale - keep[x0:x1].sum()) / max((~keep[x0:x1]).sum(), 1)
    step = np.where(keep, 1.0, k)
    at = np.concatenate([[0], np.cumsum(step[x0:x1])])
    n = int(round(at[-1]))
    pad = 12
    cols = np.interp(np.arange(-pad, n + pad), at, np.arange(x0, x1 + 1), left=0, right=0)
    out = np.arange(-pad, n + pad)
    cols = np.where(out < 0, max(x0 - 6, 0), np.where(out >= n, min(x1 + 5, len(tall) - 1), cols))
    px, m, metal = (
        stretched(px, cols),
        stretched(m.astype(np.float32), cols) > 0.5,
        stretched(metal.astype(np.float32), cols) > 0.5,
    )
    if r.get("drop"):  # what hangs off the haft, drawn too short
        rows = np.flatnonzero(m[:, : int(0.6 * m.shape[1])].any(1))
        a = rows[-1] + 8
        b = np.flatnonzero(m.any(1))[-1]
        out = np.concatenate(
            [
                np.arange(a),
                np.linspace(a, b, int((b - a) * r["drop"])),
                np.arange(b + 1, min(b + 12, m.shape[0])),
            ]
        )
        px, m, metal = (
            np.swapaxes(stretched(np.swapaxes(f.astype(np.float32), 0, 1), out), 0, 1) for f in (px, m, metal)
        )
        m, metal = m > 0.5, metal > 0.5
    if r["kind"] == "sword" and "hold" in r:
        lo = r["hold"] - (np.interp((ga + gb) / 2, np.arange(x0, x1 + 1), at)) * scale
    return px, m, metal, scale, lo, k


def guard_of(tall, x0, L, r):
    """The columns of a sword's crossguard: the widest place between grip and blade."""
    if r.get("no_guard"):
        a = int(x0 + r["no_guard"] * L)
        return a, a + 1
    x = np.arange(len(tall))
    lo, hi = r.get("guard_in", [0.06, 0.5])
    top = np.where((x > x0 + lo * L) & (x < x0 + hi * L), tall, 0)
    p = int(top.argmax())
    blade = np.median(tall[int(x0 + 0.55 * L) : int(x0 + 0.75 * L)])
    wide = tall > max(blade + 0.35 * (top[p] - blade), 0.35 * top[p])
    return next(q for q in runs(wide) if q[0] <= p < q[1])


def inflate(m):
    """Height of a round body with this outline, in pixels: a strip becomes a rod."""
    pad = np.pad(m, 1)
    idx = -np.ones(pad.shape, int)
    at = np.flatnonzero(pad)
    idx.flat[at] = np.arange(len(at))
    w = pad.shape[1]
    rows, cols = [], []
    for d in (1, -1, w, -w):
        j = idx.flat[at + d]
        ok = j >= 0
        rows.append(np.flatnonzero(ok))
        cols.append(j[ok])
    r, c = np.concatenate(rows), np.concatenate(cols)
    n = len(at)
    A = coo_matrix(
        (
            np.concatenate([np.full(n, 4.0), -np.ones(len(r))]),
            (np.concatenate([np.arange(n), r]), np.concatenate([np.arange(n), c])),
        ),
        (n, n),
    ).tocsr()
    u, _ = cg(A, np.full(n, 2.0), rtol=1e-4, maxiter=3000)
    out = np.zeros(pad.size)
    out[at] = np.sqrt(np.maximum(u, 0))
    return out.reshape(pad.shape)[1:-1, 1:-1]


def body(m):
    """inflate, worked out on half the pixels."""
    h, w = m.shape
    H, W = h + h % 2, w + w % 2
    M = np.zeros((H, W), bool)
    M[:h, :w] = m
    half = M.reshape(H // 2, 2, W // 2, 2).mean((1, 3)) >= 0.5
    z = nd.zoom(inflate(half) ** 2, 2, order=1)[:h, :w] * 4
    # Near the outline the half picture is coarse: a rod's own rim there.
    d = nd.distance_transform_edt(m)
    return np.where(m, np.sqrt(np.maximum(z, 0)), 0), d


def soft_cap(z, top, knee=0.6):
    """z, levelling out to `top` from `knee` of it on."""
    a = knee * top
    over = np.maximum(z - a, 0)
    return np.where(z <= a, z, a + (top - a) * (1 - np.exp(-over / np.maximum(top - a, 1e-6))))


def runs(on):
    e = np.flatnonzero(np.diff(np.concatenate([[0], on.astype(int), [0]])))
    return list(zip(e[::2], e[1::2]))


class Form:
    """Heights (pixels) of the front over the sheet, from the kind of thing it is."""

    def __init__(self, m, metal, r, px_m):
        self.m, self.metal, self.r, self.px = m, metal, r, 1 / px_m  # px per metre
        self.z0, self.d = body(m)
        xs = np.flatnonzero(m.any(0))
        self.x0, self.x1 = xs[0], xs[-1] + 1
        self.tall = m.sum(0)
        self.z = getattr(self, r["kind"])()
        self.z = np.where(m, np.minimum(self.z, 60 * self.d), 0)

    def mm(self, key, default):
        return self.r.get(key, default) / 1000 * self.px

    def rod(self):
        self.round = self.m
        return soft_cap(self.z0 * self.r.get("round", 1.0), self.mm("thick", 400) / 2)

    def lens(self, zone, spine, bevel):
        """A blade: a ground edge up to `bevel` of its half width, then nearly flat to the ridge."""
        half = nd.maximum_filter1d(np.where(zone, self.d, 0).max(0), 15)
        half = nd.gaussian_filter1d(half, 12)
        t = np.clip(self.d / np.maximum(half, 1), 0, 1)
        f = np.where(t < bevel, 0.72 * t / bevel, 0.72 + 0.28 * (t - bevel) / (1 - bevel))
        along = np.clip(
            (self.x1 - np.arange(self.m.shape[1])) / max(np.ptp(np.flatnonzero(zone.any(0))), 1), 0, 1
        )
        return f * spine / 2 * (0.45 + 0.55 * along)

    def sword(self):
        a, b = guard_of(self.tall.astype(float), self.x0, self.x1 - self.x0, self.r)
        self.cut = (a, b)
        x = np.arange(self.m.shape[1])[None]
        hilt = soft_cap(self.z0 * self.r.get("round", 0.95), self.mm("thick", 44) / 2)
        self.round = self.m & (x < a)
        blade = self.m & (x >= b)
        z = np.where(blade, self.lens(blade, self.mm("spine", 6.5), self.r.get("bevel", 0.3)), hilt)
        g = self.m & (x >= a) & (x < b)
        return np.where(
            g, np.maximum(soft_cap(z, self.mm("guard_thick", 24) / 2), self.mm("spine", 6.5) * 0.6), z
        )

    def heads(self):
        lab, n = nd.label(nd.binary_opening(self.metal & self.m, iterations=2))
        size = nd.sum(self.m, lab, range(1, n + 1))
        lo, hi = self.r.get("head_in", [0.6, 1.0])
        L = self.x1 - self.x0
        out = np.zeros_like(self.m)
        for k in range(n):
            if size[k] < self.r.get("head_min", 0.02) * self.m.sum():
                continue
            c = nd.center_of_mass(lab == k + 1)[1]
            if self.x0 + lo * L <= c <= self.x0 + hi * L:
                out |= lab == k + 1
        return nd.binary_dilation(out, iterations=3) & self.m

    def axe(self):
        """A head thick at its eye (over the haft) and thin at its edges."""
        head = self.heads()
        haft = self.m & ~head
        L = self.x1 - self.x0
        xs = np.arange(self.m.shape[1])
        rod = soft_cap(self.z0 * self.r.get("round", 0.95), self.mm("thick", 44) / 2)
        cols = np.flatnonzero((haft.sum(0) > 4) & (xs < self.x0 + 0.7 * L))
        mid = np.array([np.flatnonzero(haft[:, c]).mean() for c in cols])
        half = np.median([haft[:, c].sum() / 2 for c in cols[-60:]])
        c = (
            np.polyval(np.polyfit(cols[-200:], mid[-200:], 1), xs)
            if len(cols) > 200
            else np.full(len(xs), mid[-1])
        )
        self.haft_mid = c
        away = np.abs(np.arange(self.m.shape[0])[:, None] - c[None])
        ys = np.where(head, away, 0)
        eye = half * 1.15
        # Edges on both sides (a double axe) or one: each side thins to its own reach.
        up = np.arange(self.m.shape[0])[:, None] < c[None]
        z = np.zeros_like(self.d)
        for side in (up, ~up):
            reach = np.where(head & side, away, 0).max()
            blunt = reach < self.r.get("blunt", 2.4) * half
            t = np.clip((away - eye) / max(reach - eye, 1), 0, 1)
            thin = self.mm("eye", 30) / 2 * ((1 - t) ** 1.35 * 0.92 + 0.08 if not blunt else 1.0)
            z = np.where(
                side, np.minimum(thin, self.d * (1.3 if blunt else self.r.get("bevel_slope", 0.45))), z
            )
        # The haft goes on inside its eye, a little thicker with the iron round it.
        z = np.maximum(
            nd.gaussian_filter(z, 2.0),
            1.12
            * np.sqrt(np.maximum((1.1 * half) ** 2 - away**2, 0))
            * np.minimum(1, self.d / max(half * 0.5, 1))
            * np.clip((np.where(away < half, self.d, 0).max(0) / half - 1.05) / 0.3, 0, 1),
        )
        self.round = haft
        return np.where(head, z, rod)

    def hammer(self):
        """A head that is a block: flat sides with a chamfer all round."""
        head = self.heads()
        haft = np.median(
            self.tall[int(self.x0 + 0.4 * (self.x1 - self.x0)) : int(self.x0 + 0.6 * (self.x1 - self.x0))]
        )
        head &= (nd.maximum_filter1d(np.where(self.tall > 2.1 * haft, 1, 0), 5) > 0)[
            None
        ]  # its socket is still a rod
        rod = soft_cap(self.z0 * self.r.get("round", 0.95), self.mm("thick", 60) / 2)
        self.round = self.m & ~head
        top = self.mm("block", 70) / 2
        steep = self.r.get("chamfer", 2.4)
        z = nd.gaussian_filter(np.minimum(self.d * steep, top), 1.5)
        self.block = (head, top / steep)
        return np.where(head, z, rod)

    def spear(self):
        head = self.heads()
        a = np.flatnonzero(head.any(0))
        x = np.arange(self.m.shape[1])[None]
        b = self.r.get("blade_from")
        b = self.x0 + b * (self.x1 - self.x0) if b else a[0]
        rod = soft_cap(self.z0 * self.r.get("round", 1.0), self.mm("thick", 36) / 2)
        blade = self.m & (x >= b)
        self.round = self.m & ~blade
        z = self.lens(blade, self.mm("spine", 16), self.r.get("bevel", 0.5))
        L = self.x1 - b
        neck = np.clip(1 - (x - b) / (self.r.get("neck", 0.45) * L), 0, 1)
        return np.where(
            blade, np.maximum(z, soft_cap(self.z0, self.mm("socket", 30) / 2) * np.sqrt(neck)), rod
        )

    def plate(self):
        self.round = np.zeros_like(self.m)
        t = self.mm("thick", 4) / 2
        return np.minimum(self.d * self.r.get("bevel_slope", 0.35), t)


def wrapped(m, zone, z, a=0.45):
    """How far up the picture a point of a round part finds its paint: the sides of a rod, which
    a drawing squeezes to nothing, get their share of it."""
    h, w = m.shape
    rows = np.arange(h)[:, None]
    n = m & zone
    out = np.zeros((h, w), np.float32)
    cols = np.flatnonzero(n.any(0))
    t, u = n.argmax(0), h - n[::-1].argmax(0)
    one = n.sum(0) >= 0.98 * (u - t)
    c, R = (t + u) / 2, np.maximum((u - t) / 2, 1)
    deep = np.clip(np.where(n, z, 0).max(0) / R, 0, 1)
    s = np.clip((rows + 0.5 - c) / R, -1, 1)
    to = a * s + (1 - a) * 2 / np.pi * np.arcsin(s)
    amount = nd.gaussian_filter1d((one & n.any(0)).astype(float) * deep, 6) * (n.any(0) & one)
    return np.where(n, (to - s) * R * amount, 0).astype(np.float32)


def walled(sd, wall, p, share=1.8):
    """Where the points p of a block's walls, `wall` pixels wide on the sheet, read their paint:
    from the flat side next to them, mirrored over the edge."""
    at = lambda f: nd.map_coordinates(f, [p[..., 1] - 0.5, p[..., 0] - 0.5], order=1, mode="nearest")
    gy, gx = np.gradient(nd.gaussian_filter(sd, 3.0))
    n = unit(np.stack([at(gx), at(gy)], -1))
    d = np.maximum(at(sd), 0)[..., None]
    return p[..., :2] + n * np.maximum(wall - d, 0) * (1 + share)


def grid_mesh(m, z, sd, g, flat=True):
    """A dense front face, its rim on the outline."""
    h, w = m.shape
    ys, xs = np.mgrid[0:h:g, 0:w:g].astype(np.float32)
    p = np.stack([xs, ys], 2)
    gy, gx = np.gradient(nd.gaussian_filter(sd, 1.0))
    at = lambda f, q: nd.map_coordinates(f, [q[..., 1], q[..., 0]], order=1, mode="nearest")
    s = at(sd, p)
    near = np.abs(s) < 0.62 * g
    q = p.copy()
    for _ in range(3):
        s1, n = at(sd, q), np.stack([at(gx, q), at(gy, q)], 2)
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-3)
        q = np.where(near[..., None], q - s1[..., None] * n, q)
    keep = near | (s > 0)
    H, W = keep.shape
    i = np.arange(H * W).reshape(H, W)
    a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel()
    f = np.concatenate([np.stack([a, c, b], 1), np.stack([b, c, d], 1)])
    k = keep.ravel()
    f = f[k[f].all(1)]
    P = q.reshape(-1, 2)
    f = f[at(sd, P[f].mean(1)[None])[0] > 0]
    rim = near.ravel()
    used, f = np.unique(f, return_inverse=True)
    f = f.reshape(-1, 3)
    P, rim = P[used], rim[used]
    Z = at(z, P[None])[0]
    Z = np.where(rim, 0, Z) if flat else Z
    return P, Z, f, rim


def simplify(v, f, tris, err=0.02):
    out = np.zeros(f.size, np.uint32)
    e = np.zeros(1, np.float32)
    n = meshoptimizer.simplify(
        out,
        f.astype(np.uint32).ravel(),
        v.astype(np.float32),
        target_index_count=tris * 3,
        target_error=err,
        result_error=e,
    )
    f = out[:n].reshape(-1, 3)
    used, f = np.unique(f, return_inverse=True)
    return v[used], f.reshape(-1, 3), float(e[0])


def cut_at(v, f, x):
    """Splits triangles along the line where the first coordinate is x."""
    s = v[:, 0] - x
    s[np.abs(s) < 1e-3] = 0
    v = list(map(tuple, v))
    out = []
    made = {}

    def mid(a, b):
        k = (min(a, b), max(a, b))
        if k not in made:
            t = s[k[0]] / (s[k[0]] - s[k[1]])
            made[k] = len(v)
            v.append(tuple(np.array(v[k[0]]) * (1 - t) + np.array(v[k[1]]) * t))
        return made[k]

    for t in f:
        q = s[t]
        if (q >= 0).all() or (q <= 0).all():
            out.append(t)
            continue
        poly = {1: [], -1: []}
        for i in range(3):
            a, b = t[i], t[(i + 1) % 3]
            if s[a] >= 0:
                poly[1].append(a)
            if s[a] <= 0:
                poly[-1].append(a)
            if s[a] * s[b] < 0:
                k = mid(a, b)
                poly[1].append(k)
                poly[-1].append(k)
        for p in poly.values():
            for i in range(1, len(p) - 1):
                out.append([p[0], p[i], p[i + 1]])
    return np.array(v, np.float32), np.array(out)


def pieces(m, cost=26):
    """Column ranges whose boxes hold the outline with the least empty paper."""

    def box(a, b):
        r = np.flatnonzero(m[:, a:b].any(1))
        return (r[0], r[-1] + 1) if len(r) else (0, 0)

    def area(a, b):
        t, u = box(a, b)
        return (b - a + cost) * (u - t + cost)

    xs = np.flatnonzero(m.any(0))
    todo, done = [(xs[0], xs[-1] + 1)], []
    while todo:
        a, b = todo.pop()
        whole = area(a, b)
        best = min(((area(a, c) + area(c, b), c) for c in range(a + 24, b - 24, 6)), default=(whole, 0))
        if best[0] < 0.9 * whole:
            todo += [(a, best[1]), (best[1], b)]
        else:
            done.append((a, b))
    return [(a, b, *box(a, b)) for a, b in sorted(done)]


def pack(boxes, scale, side=SIDE):
    """Shelves of the scaled boxes, long ones cut; None if they do not fit."""
    room = side - 2 * PAD
    parts = []
    for a, b, t, u in boxes:
        n = int(np.ceil((b - a) * scale / room))
        c = np.linspace(a, b, n + 1)
        parts += [(c[i], c[i + 1], t, u) for i in range(n)]
    parts.sort(key=lambda p: -(p[3] - p[2]))
    free = [(0, 0, side, side)]
    out = []
    for a, b, t, u in parts:
        w, h = int(np.ceil((b - a) * scale)) + 2 * PAD, int(np.ceil((u - t) * scale)) + 2 * PAD
        fit = [r for r in free if r[2] >= w and r[3] >= h]
        if not fit:
            return None
        r = min(fit, key=lambda r: (min(r[2] - w, r[3] - h), r[1]))
        x, y = r[0], r[1]
        out.append((a, b, t, u, x + PAD, y + PAD))
        new = []
        for fx, fy, fw, fh in free:
            if x >= fx + fw or x + w <= fx or y >= fy + fh or y + h <= fy:
                new.append((fx, fy, fw, fh))
                continue
            if x > fx:
                new.append((fx, fy, x - fx, fh))
            if x + w < fx + fw:
                new.append((x + w, fy, fx + fw - x - w, fh))
            if y > fy:
                new.append((fx, fy, fw, y - fy))
            if y + h < fy + fh:
                new.append((fx, y + h, fw, fy + fh - y - h))
        free = [
            r
            for i, r in enumerate(new)
            if not any(
                j != i
                and s[0] <= r[0]
                and s[1] <= r[1]
                and s[0] + s[2] >= r[0] + r[2]
                and s[1] + s[3] >= r[1] + r[3]
                and (s != r or j < i)
                for j, s in enumerate(new)
            )
        ]
    return out


def layout(m, side=SIDE):
    boxes = pieces(m)
    lo, hi = 0.05, 1.6
    for _ in range(14):
        s = (lo + hi) / 2
        if pack(boxes, s, side):
            lo = s
        else:
            hi = s
    return pack(boxes, lo, side), lo


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def lum(c):
    return c @ np.array([0.2126, 0.7152, 0.0722], np.float32)


class Paint:
    """The sheet as maps over its own pixels: colour, metal, roughness, crevices, relief."""

    def __init__(self, px, m, metal, r):
        inner = nd.binary_erosion(m, iterations=2)
        near = nd.distance_transform_edt(~inner, return_distances=False, return_indices=True)
        px = px[near[0], near[1]]
        metal = metal[near[0], near[1]]
        c = lin(px)
        L = lum(c)
        s = np.sqrt(L)  # an eye's brightness
        soft, wide = nd.gaussian_filter(s, 6), nd.gaussian_filter(s, 30)
        self.fine = np.clip(s - soft, -0.2, 0.2)
        broad = np.clip(soft - wide, -0.15, 0.15)
        met = nd.gaussian_filter(metal.astype(np.float32), 0.8)
        on = m & metal
        gain = np.ones_like(L)
        if on.any() and r.get("metal_light"):
            gain = 1 + met * (np.clip(r["metal_light"] / np.median(L[on]), 0.5, 6) - 1)
        c = c * gain[..., None]
        top = c.max(2, keepdims=True)
        c = np.where(top > 0.7, c * (0.7 + 0.3 * (1 - np.exp(-(top - 0.7) / 0.3))) / np.maximum(top, 1e-6), c)
        self.colour = c
        self.metal = met
        rm, rn = r.get("rough", [0.45, 0.8])
        self.rough = np.clip(
            met * (rm - 1.3 * self.fine - 0.5 * broad) + (1 - met) * (rn - 0.5 * self.fine), 0.16, 0.97
        )
        self.ao = np.clip(1 + 3.0 * np.minimum(self.fine, 0) + 1.2 * np.minimum(broad, 0), 0.35, 1)
        self.relief = (
            self.fine * (r.get("relief", [4.0, 6.0])[0] * met + r.get("relief", [4.0, 6.0])[1] * (1 - met))
            + broad * 5
        )


def raster(tri_uv, vals, side):
    """Values at the texels under the triangles (a texel beyond them keeps nan)."""
    out = np.full((side, side, vals.shape[2]), np.nan, np.float32)
    for p, v in zip(tri_uv, vals):
        lo = np.maximum(np.floor(p.min(0) - 1.5).astype(int), 0)
        hi = np.minimum(np.ceil(p.max(0) + 1.5).astype(int), side)
        if (hi <= lo).any():
            continue
        X, Y = np.meshgrid(np.arange(lo[0], hi[0]) + 0.5, np.arange(lo[1], hi[1]) + 0.5)
        d = (p[1, 1] - p[2, 1]) * (p[0, 0] - p[2, 0]) + (p[2, 0] - p[1, 0]) * (p[0, 1] - p[2, 1])
        if abs(d) < 1e-6:
            continue
        a = ((p[1, 1] - p[2, 1]) * (X - p[2, 0]) + (p[2, 0] - p[1, 0]) * (Y - p[2, 1])) / d
        b = ((p[2, 1] - p[0, 1]) * (X - p[2, 0]) + (p[0, 0] - p[2, 0]) * (Y - p[2, 1])) / d
        w = np.stack([a, b, 1 - a - b], 2)
        inside = w.min(2) > -0.02
        blank = np.isnan(out[lo[1] : hi[1], lo[0] : hi[0], 0]) & (w.min(2) > -0.6)
        sel = inside | blank
        out[lo[1] : hi[1], lo[0] : hi[0]][sel] = (
            np.clip(w, 0, 1) / np.clip(w, 0, 1).sum(2, keepdims=True) @ v
        )[sel]
    return out


def fill(a):
    bad = np.isnan(a[..., 0]) if a.dtype.kind == "f" else a.max(2) < 0
    if not bad.any():
        return a
    i = nd.distance_transform_edt(bad, return_distances=False, return_indices=True)
    return a[i[0], i[1]]


def write_glb(path, prims, images, nodes, name, mats, loose=()):
    blob, views, acc = b"", [], []

    def add(data, target=None):
        nonlocal blob
        blob += b"\0" * (-len(blob) % 4)
        v = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)}
        if target:
            v["target"] = target
        blob += data
        views.append(v)
        return len(views) - 1

    def arr(a, kind, comp):
        a = np.ascontiguousarray(a)
        d = {
            "bufferView": add(a.tobytes(), 34963 if kind == "SCALAR" else 34962),
            "componentType": comp,
            "count": len(a),
            "type": kind,
        }
        if kind == "VEC3":
            d["min"], d["max"] = a.min(0).tolist(), a.max(0).tolist()
        acc.append(d)
        return len(acc) - 1

    pack_ = lambda p: {
        "attributes": {
            "POSITION": arr(p["v"].astype("<f4"), "VEC3", 5126),
            "NORMAL": arr(p["n"].astype("<f4"), "VEC3", 5126),
            "TEXCOORD_0": arr(p["uv"].astype("<f4"), "VEC2", 5126),
        },
        "indices": arr(p["f"].astype("<u4").ravel(), "SCALAR", 5125),
        "material": p["mat"],
    }
    P = [pack_(p) for p in prims]
    more = [(n, [pack_(p)]) for n, p in loose]
    im = [{"bufferView": add(b), "mimeType": "image/jpeg"} for b in images]
    doc = {
        "asset": {"version": "2.0", "generator": "Solvane tools/items/drawn.py"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(nodes) + 1 + len(more)))}],
        "nodes": [{"name": name, "mesh": 0}]
        + [{"name": n, "mesh": i + 1} for i, (n, _) in enumerate(more)]
        + nodes,
        "meshes": [{"name": name, "primitives": P}] + [{"name": n, "primitives": q} for n, q in more],
        "materials": mats,
        "textures": [{"source": i, "sampler": 0} for i in range(len(im))],
        "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}],
        "images": im,
        "accessors": acc,
        "bufferViews": views,
        "buffers": [{"byteLength": len(blob)}],
    }
    t = json.dumps(doc, separators=(",", ":")).encode()
    t += b" " * (-len(t) % 4)
    blob += b"\0" * (-len(blob) % 4)
    Path(path).write_bytes(
        struct.pack("<III", 0x46546C67, 2, 28 + len(t) + len(blob))
        + struct.pack("<II", len(t), 0x4E4F534A)
        + t
        + struct.pack("<II", len(blob), 0x4E4942)
        + blob
    )


def jpeg(a, q=92):
    b = io.BytesIO()
    Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(b, "JPEG", quality=q, optimize=True)
    return b.getvalue()


def bake(X, low, true, paint, z, m, dens):
    """The maps of texels that show the sheet's points X: `low` is the normal of the surface the
    texel lies on, `true` where that is on the sheet (a rod's side shows paint from further in)."""
    blur = max(0, 0.5 / dens - 0.5)

    def pick(a, at=X):
        if a.ndim == 3:
            return np.stack([pick(a[..., i], at) for i in range(a.shape[2])], 2)
        return nd.map_coordinates(
            nd.gaussian_filter(a, blur) if blur > 0.05 else a,
            [at[..., 1] - 0.5, at[..., 0] - 0.5],
            order=1,
            mode="nearest",
        )

    # High detail: the form (its edges a little inside the outline) with the relief on it.
    near = nd.distance_transform_edt(
        ~nd.binary_erosion(m, iterations=2), return_distances=False, return_indices=True
    )
    zz = nd.gaussian_filter(z, 0.8)
    hy, hx = np.gradient(zz)
    hy, hx = hy[near[0], near[1]], hx[near[0], near[1]]
    ry, rx = np.gradient(paint.relief)
    N = unit(pick(np.stack([-hx, -hy, np.ones_like(hx)], 2), true))
    G = pick(np.stack([rx, ry], 2))
    # The relief lies on the slope: along the picture's axes laid down on it.
    along = unit(np.array([1.0, 0, 0]) - N * N[..., :1])
    down = np.cross(N, along)
    N = unit(N - along * G[..., :1] - down * G[..., 1:])
    T = unit(np.array([1, 0, 0]) - low * low[..., :1])
    Bt = np.cross(low, T)
    Bt = np.where((Bt[..., 1:2] > 0), -Bt, Bt)  # up the picture
    ts = np.stack([(N * T).sum(2), (N * Bt).sum(2), np.maximum((N * low).sum(2), 0.15)], 2)
    ts = unit(ts)
    return srgb(pick(paint.colour)), np.stack([pick(paint.ao), pick(paint.rough), pick(paint.metal)], 2), ts


def welded(pos, nor, uv):
    """Triangles' corners as shared points, wound the way their normals say."""
    key = np.round(np.column_stack([pos * 2e4, nor * 200, uv * 8000])).astype(np.int64)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    I = inv.reshape(-1, 3)
    I = I[(I[:, 0] != I[:, 1]) & (I[:, 1] != I[:, 2]) & (I[:, 0] != I[:, 2])]
    a = pos[first]
    ng = np.cross(a[I[:, 1]] - a[I[:, 0]], a[I[:, 2]] - a[I[:, 0]])
    flip = (ng * nor[first][I].mean(1)).sum(1) < 0
    if flip.mean() > 0.5:
        I = I[:, ::-1]
    return dict(v=a, n=nor[first], uv=uv[first], f=I[np.argsort(I[:, 0], kind="stable")]), flip.mean()


def shape(name, r, folder, SIDE=SIDE):
    """The thing drawn on sheet `name`: its surface in the hand's space and its maps."""
    px = read(folder / f"{name}.webp")
    m = ink(px)
    mk = read(folder / f"{name}_m.webp")
    metal = lum(mk) > 0.55
    pink = (np.minimum(mk[..., 0], mk[..., 2]) - mk[..., 1]) > 0.25
    good = ~pink
    i = nd.distance_transform_edt(~good, return_distances=False, return_indices=True)
    metal = metal[i[0], i[1]]
    px = despill(px, m)
    more = 1
    if r.get(
        "rise"
    ):  # a handle that stands up from the baton, drawn too short: its shaft grows, its knob stays
        rows = np.flatnonzero(m.any(1))
        low = np.flatnonzero(m[:, np.flatnonzero(m.any(0))[0] + 40])[0] - 6
        top = rows[0]
        knob = int(top + 0.35 * (low - top))
        out_ = np.concatenate(
            [
                np.arange(knob),
                np.linspace(knob, low, int((low - knob) * r["rise"])),
                np.arange(low + 1, m.shape[0]),
            ]
        )
        px, m, metal = (
            np.swapaxes(stretched(np.swapaxes(f.astype(np.float32), 0, 1), out_), 0, 1)
            for f in (px, m, metal)
        )
        m, metal = m > 0.5, metal > 0.5
    if "grip" in r:
        px, m, metal, px_m, lo, more = fitted(px, m, metal, r)
    xs = np.flatnonzero(m.any(0))
    x0, x1 = xs[0], xs[-1] + 1
    if "grip" not in r:
        lo, hi = r["span"]
        px_m = (hi - lo) / (x1 - x0)  # metres a pixel shows
    form = Form(m, metal, r, px_m)
    z = form.z
    rows = np.flatnonzero(m[:, int(x0 + (-lo) / px_m) - 4 : int(x0 + (-lo) / px_m) + 5].any(1))
    mid = (rows[0] + rows[-1] + 1) / 2
    paint = Paint(px, m, metal, r)
    sd = np.where(m, form.d - 0.5, 0.5 - nd.distance_transform_edt(~m))
    g = r.get("grid", 3)
    P, Z, f, rim = grid_mesh(m, z, sd, g)
    # Front and back meet at the rim.
    n = len(P)
    back = np.where(rim, np.arange(n), np.arange(n) + n)
    v = np.concatenate([np.column_stack([P, Z]), np.column_stack([P, -Z])])
    F = np.concatenate([f, back[f][:, ::-1]])
    used, F = np.unique(F, return_inverse=True)
    v, F = v[used], F.reshape(-1, 3)
    v, F, err = simplify(v, F, r.get("triangles", 2600))
    # One half is enough to lay out: the back is its mirror picture.
    boxes, dens = layout(m, SIDE)
    for c in sorted({b[0] for b in boxes} | {b[1] for b in boxes}):
        v, F = cut_at(v, F, c)
    c = v[F].mean(1)
    chart = np.full(len(F), -1)
    for k, b in enumerate(boxes):
        chart[(c[:, 0] >= b[0]) & (c[:, 0] <= b[1])] = k
    # Smooth normals of the front from the heights, taken a little inside the rim.
    zs = nd.gaussian_filter(np.where(m, z, 0), 1.2)
    gy, gx = np.gradient(zs)
    sy, sx = np.gradient(nd.gaussian_filter(sd, 1.0))

    def normal(p, front):
        s = nd.map_coordinates(sd, [p[:, 1], p[:, 0]], order=1, mode="nearest")
        push = np.clip(2.5 - s, 0, 4)[:, None]
        q = p[:, :2] + push * np.column_stack(
            [nd.map_coordinates(a, [p[:, 1], p[:, 0]], order=1, mode="nearest") for a in (sx, sy)]
        )
        n = np.column_stack(
            [-nd.map_coordinates(a, [q[:, 1], q[:, 0]], order=1, mode="nearest") for a in (gx, gy)]
            + [np.ones(len(p))]
        )
        n = unit(n)
        n[:, 2] *= front
        return n

    fn = np.cross(v[F[:, 1]] - v[F[:, 0]], v[F[:, 2]] - v[F[:, 0]])
    side = np.where(c[:, 2] >= 0, 1, -1)
    tri_n = np.empty((len(F), 3, 3), np.float32)
    for s in (1, -1):
        k = side == s
        tri_n[k] = normal(v[F[k]].reshape(-1, 3), s).reshape(-1, 3, 3)
    B = np.array([[b[0], b[2], b[4], b[5]] for b in boxes])[chart]
    across = None
    if r.get("rise"):
        zone = np.arange(m.shape[0])[:, None] < np.flatnonzero(m[:, np.flatnonzero(m.any(0))[0] + 40])[0]
        across = wrapped(m.T, (form.round & zone).T, z.T).T
        form.round = form.round & ~zone
    shift = wrapped(m, form.round, z)
    flat = v.copy()
    flat[:, 1] += nd.map_coordinates(shift, [v[:, 1] - 0.5, v[:, 0] - 0.5], order=1, mode="nearest")
    flat[:, 0] += (
        nd.map_coordinates(across, [v[:, 1] - 0.5, v[:, 0] - 0.5], order=1, mode="nearest")
        if across is not None
        else 0
    )
    flat = flat[F][:, :, :2]
    wall = np.zeros(len(F), bool)
    if hasattr(form, "block"):
        zone, wide = form.block
        near = np.clip(c[:, :2].astype(int), 0, [m.shape[1] - 1, m.shape[0] - 1])
        wall = zone[near[:, 1], near[:, 0]] & (sd[near[:, 1], near[:, 0]] < wide)
        # A sheet's box ends where the next begins: the walls read inside their own.
        lo_, hi_ = (
            np.array([[b[0], b[2]] for b in boxes])[chart][:, None],
            np.array([[b[1], b[3]] for b in boxes])[chart][:, None],
        )
        flat[wall] = np.clip(
            walled(sd, wide, v[F[wall]], r.get("wall_paint", 1.8)), lo_[wall] + 1, hi_[wall] - 1
        )
    tri_uv = (flat - B[:, None, :2]) * dens + B[:, None, 2:]
    # The maps, texel by texel.
    q = (side == 1) & ~wall
    low = raster(tri_uv[q], np.concatenate([tri_n[q], v[F[q]][:, :, :2]], 2), SIDE)
    true = fill(low[..., 3:])
    low = low[..., :3]
    X = np.full((SIDE, SIDE, 2), np.nan, np.float32)
    for a, b, t, u, ox, oy in boxes:
        w, h = int(np.ceil((b - a) * dens)), int(np.ceil((u - t) * dens))
        yy, xx = np.mgrid[
            max(oy - PAD, 0) : min(oy + h + PAD, SIDE), max(ox - PAD, 0) : min(ox + w + PAD, SIDE)
        ]
        X[yy, xx, 0] = a + (xx + 0.5 - ox) / dens
        X[yy, xx, 1] = t + (yy + 0.5 - oy) / dens
    colour, orm, ts = bake(fill(X), unit(fill(low)), true, paint, z, m, dens)
    # Into the game's space: +Y up the handle, +Z the edge (down the picture), the drawn side facing -X.
    vv = v[F].reshape(-1, 3)
    nn = tri_n.reshape(-1, 3)
    wide = r.get("wide", 1.0)
    pos = np.column_stack(
        [-vv[:, 2] * px_m * r.get("deep", 1.0), lo + (vv[:, 0] - x0) * px_m, (vv[:, 1] - mid) * px_m * wide]
    )
    nor = unit(np.column_stack([-nn[:, 2], nn[:, 0], nn[:, 1]]))
    uv = tri_uv.reshape(-1, 2) / SIDE
    p, flip = welded(pos, nor, uv)
    note = f"{dens / px_m:.0f} texels/m, flipped {flip:.3f}, lo {lo:.3f} guard {[round(lo + (q - x0) * px_m, 3) for q in getattr(form, 'cut', [])]} stretch {more:.2f}"
    return dict(p, maps=(colour, orm, ts), note=note, px_m=px_m, m=m, x0=x0, x1=x1, mid=mid, lo=lo)


def turned(p, axes, off=(0, 0, 0)):
    """p with its (x, y, z) laid along the given signed axes: "-zyx" puts x along -z."""
    A = np.zeros((3, 3))
    sign, k = 1, 0
    for c in axes:
        if c == "-":
            sign = -1
            continue
        A[k, "xyz".index(c)] = sign
        sign, k = 1, k + 1
    p = dict(p, v=p["v"] @ A + np.array(off), n=p["n"] @ A)
    if np.linalg.det(A) < 0:
        p["f"] = p["f"][:, ::-1]
    return p


def tube(path, rx, ry, side, sides=8, uv=(0, 0, 1, 1), ends=True):
    """A rod or a strap along `path` (its section `rx` wide along `side`, `ry` deep)."""
    path = np.asarray(path, float)
    t = unit(np.gradient(path, axis=0))
    side = np.asarray(side, float)
    s = unit(side - t * (t @ side)[:, None])
    d = np.cross(t, s)
    a = np.linspace(0, 2 * np.pi, sides + 1)
    c, q = np.cos(a), np.sin(a)
    far = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    far /= far[-1]
    v = path[:, None] + s[:, None] * (rx * c)[None, :, None] + d[:, None] * (ry * q)[None, :, None]
    n = unit(s[:, None] * (c / rx)[None, :, None] + d[:, None] * (q / ry)[None, :, None])
    k = sides + 1
    U = np.stack(
        np.broadcast_arrays(
            uv[0] + (uv[2] - uv[0]) * far[:, None],
            uv[1] + (uv[3] - uv[1]) * np.abs(1 - 2 * np.linspace(0, 1, k))[None],
        ),
        2,
    )
    f = [[i * k + j, i * k + j + 1, (i + 1) * k + j] for i in range(len(path) - 1) for j in range(sides)] + [
        [i * k + j + 1, (i + 1) * k + j + 1, (i + 1) * k + j]
        for i in range(len(path) - 1)
        for j in range(sides)
    ]
    f = np.array(f)
    v, n, U = v.reshape(-1, 3), n.reshape(-1, 3), U.reshape(-1, 2)
    g = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    if ((g * n[f[:, 0]]).sum(1)).mean() < 0:
        f = f[:, ::-1]
    return dict(v=v, n=n, uv=U, f=f)


def joined(*parts):
    at = np.cumsum([0] + [len(p["v"]) for p in parts])
    return dict(
        parts[0],
        v=np.concatenate([p["v"] for p in parts]),
        n=np.concatenate([p["n"] for p in parts]),
        uv=np.concatenate([p["uv"] for p in parts]),
        f=np.concatenate([p["f"] + a for p, a in zip(parts, at)]),
    )


def end_of(p, right, inside=0.012):
    """The middle of a bow's tip (where its string sits), in the hand's space."""
    i = int(inside / p["px_m"])
    x = p["x1"] - i if right else p["x0"] + i
    rows = np.flatnonzero(p["m"][:, x])
    return np.array(
        [0, p["lo"] + (x - p["x0"]) * p["px_m"], ((rows[0] + rows[-1] + 1) / 2 - p["mid"]) * p["px_m"]]
    )


def picture(name, folder):
    """A sheet and its mask: colours, outline, metal."""
    px = read(folder / f"{name}.webp")
    m = ink(px)
    mk = read(folder / f"{name}_m.webp")
    pink = (np.minimum(mk[..., 0], mk[..., 2]) - mk[..., 1]) > 0.25
    i = nd.distance_transform_edt(pink, return_distances=False, return_indices=True)
    return despill(px, m), m, (lum(mk) > 0.55)[i[0], i[1]]


def laid_on(px, metal, m, onto):
    """A picture with the outline m, pulled row by row onto the outline `onto`."""

    def sides(q):
        rows = np.flatnonzero(q.any(1))
        return rows, q.argmax(1).astype(float), (q.shape[1] - q[:, ::-1].argmax(1)).astype(float)

    r0, a0, b0 = sides(m)
    r1, a1, b1 = sides(onto)
    h, w = onto.shape
    ys = np.interp(np.arange(h), [r1[0], r1[-1]], [r0[0], r0[-1]])
    a, b = np.interp(ys, r0, a0[r0]), np.interp(ys, r0, b0[r0])
    A, B = np.interp(np.arange(h), r1, a1[r1]), np.interp(np.arange(h), r1, b1[r1])
    xs = a[:, None] + (np.arange(w)[None] - A[:, None]) / np.maximum(B - A, 1)[:, None] * (b - a)[:, None]
    at = [np.broadcast_to(ys[:, None], xs.shape), xs]
    q = lambda f: nd.map_coordinates(f, at, order=1, mode="nearest")
    return np.stack([q(px[..., i]) for i in range(3)], 2), q(metal.astype(np.float32)) > 0.5


def leather(name, folder, wide, high):
    """The grip of the sword of the same make, as a patch for handles and straps."""
    t = name.rsplit("_t", 1)[1][0]
    px, m, metal = picture(f"longsword_t{t}", folder)
    tall = m.sum(0).astype(float)
    xs = np.flatnonzero(m.any(0))
    L = xs[-1] - xs[0]
    a, _ = guard_of(tall, xs[0], L, {})
    c = (xs[0] + a) / 2 + 0.1 * (a - xs[0])
    w = 0.3 * (a - xs[0])
    c0, c1 = int(c - w), int(c + w)
    rows = np.flatnonzero(m[:, int(c)])
    r0, r1 = rows[0] + 5, rows[-1] - 5
    f = (
        lambda q, k=None: np.asarray(
            Image.fromarray((q[r0:r1, c0:c1] * 255).astype(np.uint8)).resize((wide, high), Image.LANCZOS),
            np.float32,
        )
        / 255
    )
    return f(px), f(metal.astype(np.float32))


def shield(name, r, folder):
    """A bowed board with a raised rim and a boss; front and back are drawn, the grip and the
    arm strap are solid."""
    px, m, metal = picture(name, folder)
    rows = np.flatnonzero(m.any(1))
    cols = np.flatnonzero(m.any(0))
    y0, x0, x1 = rows[0], cols[0], cols[-1] + 1
    lo, hi = r["span"]
    H = rows[-1] + 1 - y0
    mm = (hi - lo) / H
    cx = (x0 + x1) / 2
    half = (x1 - x0) / 2
    bpx, bm, bmetal = picture(name + "_back", folder)
    bpx, bmetal = laid_on(bpx, bmetal, bm, m[:, ::-1])  # as seen from behind
    d = nd.distance_transform_edt(m)
    sd = np.where(m, d - 0.5, 0.5 - nd.distance_transform_edt(~m))
    yy, xx = np.mgrid[: m.shape[0], : m.shape[1]] + 0.5
    u = (xx - cx) / half
    top, bow = r["top"], r["bow"]
    base = top - bow * (u**2 + (((yy - y0 - H / 2) / (H / 2)) ** 2 if r.get("round") else 0))
    bx, by, br, bh = r["boss"]
    rho = np.hypot(xx - cx, yy - y0 - by * H) / (br * half)
    boss = bh * np.sqrt(np.clip(1 - rho**2, 0, 1))
    collar = 0.004 * (np.clip((1.22 - rho) / 0.06, 0, 1))
    rim = r.get("rim", 0.026) / mm
    lip = 0.005 * np.clip((rim - d) / 3, 0, 1)
    round_ = np.sqrt(1 - (1 - np.minimum(d / (0.006 / mm), 1)) ** 2)
    thick = r.get("thick", 0.012)
    middle = base - thick / 2
    front = middle + (thick / 2 + lip) * round_ + np.maximum(boss, collar * (rho < 1.22))
    back = middle - (thick / 2) * round_ + r.get("hollow", 0) * nd.gaussian_filter(boss, 7)
    g = r.get("grid", 5)
    P, Z, f, edge = grid_mesh(m, front, sd, g, False)
    at = lambda q: nd.map_coordinates(q, [P[:, 1] - 0.5, P[:, 0] - 0.5], order=1, mode="nearest")
    Zm, Zb = at(middle), at(back)
    n = len(P)
    other = np.where(edge, np.arange(n), np.arange(n) + n)
    v = np.concatenate([np.column_stack([P, np.where(edge, Zm, Z) / mm]), np.column_stack([P, Zb / mm])])
    F = np.concatenate([f, other[f][:, ::-1]])
    used, F = np.unique(F, return_inverse=True)
    v, F = v[used], F.reshape(-1, 3)
    v, F, _ = simplify(v, F, r.get("triangles", 2600), 0.01)
    c = v[F].mean(1)
    nz = np.cross(v[F[:, 1]] - v[F[:, 0]], v[F[:, 2]] - v[F[:, 0]])[:, 2]
    ahead = nz * np.sign(nz[c[:, 2] > np.nanpercentile(c[:, 2], 90)].mean()) > 0
    s = min((SIDE - 2 * PAD) / H, (SIDE - 4 * PAD) / (2 * half * (1 + r["back"])))
    sb = s * r["back"]
    w1 = int(np.ceil(2 * half * s))
    ob = (w1 + 3 * PAD, PAD)
    out = [np.zeros((SIDE, SIDE, 3), np.float32) for _ in range(3)]
    out[2][:] = (0, 0, 1)
    parts = []
    for sheet, met, z, k, scale, (ox, oy), sgn in (
        (px, metal, front / mm, ahead, s, (PAD, PAD), 1),
        (bpx, bmetal, -back[:, ::-1] / mm, ~ahead, sb, ob, -1),
    ):
        tri = v[F[k]].copy()
        mk = m if sgn > 0 else m[:, ::-1]
        q = sd if sgn > 0 else sd[:, ::-1]
        left = x0 if sgn > 0 else m.shape[1] - x1
        if sgn < 0:
            tri[..., 0] = m.shape[1] - tri[..., 0]
            tri[..., 2] *= -1
        zs = nd.gaussian_filter(np.where(mk, z, z), 1.5)
        gy, gx = np.gradient(zs)
        sy, sx = np.gradient(nd.gaussian_filter(q, 1.0))
        t = tri.reshape(-1, 3)
        look = lambda a, p: nd.map_coordinates(a, [p[:, 1] - 0.5, p[:, 0] - 0.5], order=1, mode="nearest")
        push = np.clip(2.0 - look(q, t), 0, 4)[:, None] * np.column_stack([look(sx, t), look(sy, t)])
        w = t[:, :2] + push
        tn = unit(np.column_stack([-look(gx, w), -look(gy, w), np.ones(len(t))]))
        uv = (t[:, :2] - [left, y0]) * scale + [ox, oy]
        low = raster(uv.reshape(-1, 3, 2), tn.reshape(-1, 3, 3), SIDE)
        yv, xv = np.mgrid[:SIDE, :SIDE] + 0.5
        X = np.stack([(xv - ox) / scale + left, (yv - oy) / scale + y0], 2)
        maps = bake(X.astype(np.float32), unit(fill(low)), X, Paint(sheet, mk, met, r), z, mk, scale)
        a, b = max(int(ox) - PAD, 0), min(int(np.ceil(ox + 2 * half * scale)) + PAD, SIDE)
        e = min(int(np.ceil(oy + H * scale)) + PAD, SIDE)
        for o, q in zip(out, maps):
            o[:e, a:b] = q[:e, a:b]
        x = (t[:, 0] - (cx if sgn > 0 else m.shape[1] - cx)) * mm * sgn
        pos = np.column_stack([x, hi - (t[:, 1] - y0) * mm, t[:, 2] * mm * sgn])
        parts.append(welded(pos, tn * [sgn, -1, sgn], uv / SIDE)[0])
    # A patch of leather and one of metal below the back.
    oy = int(PAD + H * sb) + 3 * PAD
    pw, ph = SIDE - ob[0] - PAD, min(SIDE - oy - PAD, 90)
    ox = ob[0]
    lw = pw - 34
    lp, lm = leather(name, folder, lw, ph)
    q = Paint(lp, np.ones((ph, lw), bool), lm > 0.5, r)
    gy, gx = np.gradient(q.relief)
    out[0][oy : oy + ph, ox : ox + lw] = srgb(q.colour)
    out[1][oy : oy + ph, ox : ox + lw] = np.stack([q.ao, q.rough, q.metal], 2)
    out[2][oy : oy + ph, ox : ox + lw] = unit(np.stack([-gx, gy, np.ones_like(gx)], 2))
    ty, tx = int(PAD + by * H * s), int(PAD + half * s)
    a = 13
    mw = min(ph, 26)
    for o in out:
        o[oy : oy + mw, ox + lw + PAD : ox + lw + PAD + 26] = o[ty - a : ty - a + mw, tx - a : tx + a]
    box = lambda x, y, w, h: (x / SIDE, y / SIDE, (x + w) / SIDE, (y + h) / SIDE)
    hide, iron = box(ox + 2, oy + 2, lw - 4, ph - 4), box(ox + lw + PAD + 2, oy + 2, 22, mw - 4)

    def inside(x, y):
        i, j = int(round(cx + x / mm)), int(round(y0 + (hi - y) / mm))
        return float(back[j, i])

    long, zb = 0.062, inside(0, 0.085)
    bend = [
        (0, 0.088, zb),
        (0, 0.084, zb * 0.55),
        (0, 0.07, zb * 0.12),
        (0, 0.05, 0),
        (0, 0, 0),
        (0, -0.05, 0),
        (0, -0.07, zb * 0.12),
        (0, -0.084, zb * 0.55),
        (0, -0.088, inside(0, -0.085)),
    ]
    parts.append(tube(bend, 0.0145, 0.0145, (1, 0, 0), 9, hide))
    plates = [(0, 0.092), (0, -0.092)]
    if r.get("strap"):
        x = r["strap"]
        w = 0.07
        a = np.linspace(-1, 1, 9)
        zs = np.array([inside(x, w * q) for q in a])
        path = [(x, w * q, z - 0.088 * (1 - q**4) - 0.001) for q, z in zip(a, zs)]
        parts.append(tube(path, 0.021, 0.0028, (1, 0, 0), 8, hide))
        plates += [(x, w + 0.006), (x, -w - 0.006)]
    for x, y in plates:
        z = inside(x, y)
        parts.append(
            tube(
                [
                    (x, y - 0.022, z + 0.003),
                    (x, y - 0.019, z - 0.002),
                    (x, y + 0.019, z - 0.002),
                    (x, y + 0.022, z + 0.003),
                ],
                0.019,
                0.0045,
                (1, 0, 0),
                8,
                iron,
            )
        )
    return [dict(joined(*parts), maps=out, note=f"{s / mm:.0f} and {sb / mm:.0f} texels/m")], [], r["marks"]


def wrap(name, r, folder):
    """A strap round the fist: the middle of the sheet over the knuckles, its ends in the palm."""
    px, m, metal = picture(name, folder)
    rows = np.flatnonzero(m.sum(1) > 0.5 * m.sum(1).max())
    y0, y1 = rows[0] + 3, rows[-1] - 3
    h = y1 - y0
    xs = np.flatnonzero(m.any(0))
    mid = (xs[0] + xs[-1]) / 2
    rx, rz = r["wide"]
    lo, hi = r["span"]
    t = np.linspace(-np.pi, np.pi, 721)
    p = 2.6
    sx, sz = (
        np.sign(np.sin(t)) * np.abs(np.sin(t)) ** (2 / p) * rx,
        np.sign(np.cos(t)) * np.abs(np.cos(t)) ** (2 / p) * rz,
    )
    arc = np.concatenate([[0], np.cumsum(np.hypot(np.diff(sx), np.diff(sz)))])
    round_ = arc[-1]
    W = min(round_ / (hi - lo) * h, xs[-1] - xs[0] - 12)
    x0 = mid - W / 2
    knob = np.zeros_like(m)
    c = metal & m
    near = np.abs(np.arange(m.shape[1]) - mid) < 0.12 * W
    knob[:, near] = c[:, near]
    knob = nd.binary_opening(knob, iterations=4)
    up = np.minimum(body(knob)[0] / h * (hi - lo), 0.011)
    A, B = r.get("steps", (80, 20))
    q = np.linspace(0, 1, A + 1)
    e = np.linspace(0, 1, B + 1)
    q = q + 0.25 / (2 * np.pi) * np.sin(2 * np.pi * q)  # closer together over the knuckles
    U, V = np.meshgrid(q, e)
    lift = nd.map_coordinates(nd.gaussian_filter(up, 1.5), [y0 + V * h, x0 + U * W], order=1)
    pad = 0.0045 * np.sqrt(np.clip(1 - (2 * V - 1) ** 6, 0, 1))
    a = np.interp(U * round_, arc, t)
    X, Z = np.interp(a, t, sx), np.interp(a, t, sz)
    n = unit(
        np.stack(
            [np.sign(X) * np.abs(X / rx) ** (p - 1) / rx, 0 * X, np.sign(Z) * np.abs(Z / rz) ** (p - 1) / rz],
            2,
        )
    )
    pos = np.stack([X, hi - V * (hi - lo), Z], 2) + n * (lift + pad)[..., None]
    du, dv = np.gradient(pos, axis=1), np.gradient(pos, axis=0)
    du[:, 0] = du[:, -1] = du[:, 0] + du[:, -1]
    nn = unit(np.cross(dv, du))
    nn *= np.sign((nn * n).sum(2, keepdims=True))
    k = A + 1
    i = np.arange(B * k).reshape(B, k)[:, :-1].ravel()
    f = np.concatenate([np.stack([i, i + k, i + 1], 1), np.stack([i + 1, i + k, i + k + 1], 1)])
    uv = np.stack([U, V], 2).reshape(-1, 2) * 0.98 + 0.01
    o = welded(
        pos.reshape(-1, 3)[f].reshape(-1, 3), nn.reshape(-1, 3)[f].reshape(-1, 3), uv[f].reshape(-1, 2)
    )[0]
    inner = np.stack([X, hi - V * (hi - lo), Z], 2)[[0, -1]][:, ::4] - n[[0, -1]][:, ::4] * 0.001
    w = inner.shape[1]
    i = np.arange(w - 1)
    g = np.concatenate([np.stack([i, i + 1, i + w], 1), np.stack([i + 1, i + w + 1, i + w], 1)])
    iv = inner.reshape(-1, 3)
    iu = np.stack([U, V], 2)[[0, -1]][:, ::4].reshape(-1, 2) * 0.98 + 0.01
    lining = welded(
        iv[g].reshape(-1, 3), -n[[0, -1]][:, ::4].reshape(-1, 3)[g].reshape(-1, 3), iu[g].reshape(-1, 2)
    )[0]
    high = 256
    yv, xv = np.mgrid[:high, :SIDE] + 0.5
    at = np.stack([x0 + (xv / SIDE - 0.01) / 0.98 * W, y0 + (yv / high - 0.01) / 0.98 * h], 2).astype(
        np.float32
    )
    paint = Paint(px, m, metal, r)
    maps = bake(
        at,
        np.broadcast_to(np.array([0, 0, 1.0], np.float32), (high, SIDE, 3)),
        at,
        paint,
        np.zeros(m.shape, np.float32),
        m,
        SIDE / W,
    )
    return [dict(joined(o, lining), maps=maps, note=f"{SIDE / round_:.0f} texels/m")], [], r["marks"]


STRING = {
    "name": "string",
    "pbrMetallicRoughness": {
        "baseColorFactor": [0.3, 0.25, 0.17, 1],
        "metallicFactor": 0,
        "roughnessFactor": 0.8,
    },
}


def bow(name, r, folder):
    p = shape(name, r, folder)
    a, b = end_of(p, False), end_of(p, True)
    z = (a[2] + b[2]) / 2
    for q in (a, b):
        q[2] = z
    marks = [dict(q) for q in r["marks"]]
    for q in marks:
        if q["name"] in ("nock", "tip", "tip2"):
            q["translation"] = [
                0.0,
                0.0 if q["name"] == "nock" else round(float((b if q["name"] == "tip" else a)[1]), 4),
                round(float(z), 4),
            ]
    s = tube(np.linspace(a, b, 9), 0.0016, 0.0016, (1, 0, 0), 5)
    return [p], [("string", s)], marks


def tonfa(name, r, folder):
    """The baton lies along Z, its handle is what the hand closes on."""
    p = shape(name, r, folder)
    m = p["m"]
    top = m.argmax(0).astype(float)
    top[~m.any(0)] = 1e9
    on = np.flatnonzero(top < top.min() + 12)
    at = (on[0] + on[-1]) / 2
    low = np.median(np.flatnonzero(m[:, p["x0"] + 40]))
    hilt = p["lo"] + (at - p["x0"]) * p["px_m"]
    q = turned(p, "xzy", (0, 0.082 - (low - p["mid"]) * p["px_m"], -hilt))
    return [q], [], r["marks"]


def crossbow(name, r, folder):
    base, t = name.rsplit("_t", 1)
    s = shape(name + "_stock", r["stock"], folder)
    m = s["m"]
    L = s["x1"] - s["x0"]
    top = np.median(
        [np.flatnonzero(m[:, c])[0] for c in range(s["x0"] + int(0.55 * L), s["x0"] + int(0.8 * L))]
    )
    rail = 0.036
    s = turned(s, "x" + "z" + "-y", (0, rail + (top - s["mid"]) * s["px_m"], 0))
    b = shape(f"crossbow_t{t}_prod", r["prod"], folder, 256)
    z = r["prod_at"]
    mb = b["m"]
    rows = np.arange(mb.shape[0])[:, None] + 0.5
    # The sheet shows its broad face; the bow that is drawn as a curve on it bends back instead.
    on = np.flatnonzero(mb.any(0))
    c = nd.gaussian_filter1d(((mb * rows).sum(0)[on] / mb.sum(0)[on] - b["mid"]) * b["px_m"], 25)
    c -= c[len(c) // 2]
    c = c * r.get("bend", 1.0)
    along = b["lo"] + (on + 0.5 - b["x0"]) * b["px_m"]
    slope = np.gradient(c, along)
    v, n = b["v"], b["n"].copy()
    at, k = np.interp(v[:, 1], along, c), np.interp(v[:, 1], along, slope)
    ends = [np.array([along[q], rail - 0.006, c[q] + z - 0.012]) for q in (25, -25)]
    b = dict(
        b,
        f=b["f"][:, ::-1],
        v=np.column_stack([v[:, 1], rail - 0.012 - (v[:, 2] - at / r.get("bend", 1.0)), v[:, 0] + at + z]),
        n=unit(
            np.column_stack([n[:, 1] + k / r.get("bend", 1.0) * n[:, 2] - k * n[:, 0], -n[:, 2], n[:, 0]])
        ),
    )
    nut = np.array([0, rail + 0.004, r["nut"]])
    string = joined(*(tube(np.linspace(e, nut, 6), 0.0022, 0.0022, (0, 1, 0), 5) for e in ends))
    return [s, b], [("string", string)], r["marks"]


def material(i, name="item"):
    return {
        "name": name,
        "pbrMetallicRoughness": {
            "baseColorTexture": {"index": 3 * i},
            "metallicRoughnessTexture": {"index": 3 * i + 1},
        },
        "normalTexture": {"index": 3 * i + 2},
        "occlusionTexture": {"index": 3 * i + 1},
    }


def make(name, r, folder, out):
    made = {"bow": bow, "tonfa": tonfa, "crossbow": crossbow, "shield": shield, "wrap": wrap}.get(
        r.get("made")
    )
    if made:
        parts, loose, marks = made(name, r, folder)
    else:
        p = shape(name, r, folder)
        parts, loose, marks = [p], [], [dict(q) for q in r["marks"]]
        pos = p["v"]
        far = pos[pos[:, 1 if r["kind"] in ("sword", "rod", "spear", "plate") else 2].argmax()]
        for q in marks:
            if q["name"] == "tip":
                q["translation"] = [0.0, round(float(far[1]), 4), round(float(far[2]), 4)]
    mats, prims = (
        [],
        [],
    )  # what is metal takes an enchantment's sheen in the game, the "grip" (wood, leather, cloth) does not
    for i, p in enumerate(parts):
        metal = p["maps"][1][..., 2]
        at = (p["uv"][p["f"]].mean(1) * metal.shape[::-1]).astype(int)
        on = (
            nd.uniform_filter(metal, 5)[
                np.clip(at[:, 1], 0, metal.shape[0] - 1), np.clip(at[:, 0], 0, metal.shape[1] - 1)
            ]
            > 0.5
        )
        for q, n in ((on, "metal"), (~on, "grip")):
            if not q.any():
                continue
            used, f = np.unique(p["f"][q], return_inverse=True)
            prims.append(
                dict(v=p["v"][used], n=p["n"][used], uv=p["uv"][used], f=f.reshape(-1, 3), mat=len(mats))
            )
            mats.append(material(i, n))
    if loose:
        mats.append(STRING)
    images = [
        b
        for p in parts
        for b in (jpeg(p["maps"][0], 86), jpeg(p["maps"][1], 80), jpeg(p["maps"][2] * 0.5 + 0.5, 88))
    ]
    write_glb(
        out / f"weapon_{name}.glb",
        prims,
        images,
        marks,
        f"weapon_{name}",
        mats,
        [(n, dict(p, mat=len(mats) - 1)) for n, p in loose],
    )
    a = np.concatenate([p["v"] for p in parts])
    print(
        f"{name}: {sum(len(p['f']) for p in parts)} tris, box {a.min(0).round(3)} {a.max(0).round(3)}, {parts[0].get('note', '')}, {(out / f'weapon_{name}.glb').stat().st_size // 1024} KB",
        flush=True,
    )
    return parts[0]["maps"]


def marks_of(path):
    b = Path(path).read_bytes()
    n = struct.unpack("<I", b[12:16])[0]
    return [x for x in json.loads(b[20 : 20 + n])["nodes"] if "mesh" not in x]

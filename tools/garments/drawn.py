#!/usr/bin/env python3
"""A full-detail garment from its drawn sheet alone, for pieces that are tubes
round a leg (boots, greaves), lie close on a form there is (trousers) or are
draped over one (a cape, `drape.py`).

    python3 tools/garments/drawn.py <id> [<id> ...] --work <folder>

Reads the three-view sheet (`<id>.png` in the folder, else `sheets/<id>.jpg`) and `drawn` in
`recipes.json`, and writes `<id>.glb` there, which `tailor.py` then takes like
a generated model. Slice by slice up the leg, the body's own outline is
stretched to the width the front view shows and the depth the side view shows;
the three views are then laid onto that form as its colours, the outer side's
picture mirrored on the inside of the leg.
"""

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import binary_erosion, distance_transform_edt, gaussian_filter, gaussian_filter1d, median_filter
from scipy.spatial import ConvexHull

import drape
import tailor
from tailor import HERE, REPO, cut_off, on_arm, past_shoulder, unit

MAP = 2048


class Sheet:
    """The views of one sheet, each as the extent of the piece per height."""

    def __init__(self, path, low, high, smooth):
        self.px = np.asarray(Image.open(path).convert("RGB")).astype(np.float32)
        self.wide = self.px.shape[1] // 3
        self.low, self.high = low, high
        ground = np.median(self.px[:40, :40].reshape(-1, 3), 0)
        ink = np.abs(self.px - ground).max(2) > 16
        # Past the piece's edge its own colour goes on, never the paper's.
        near = distance_transform_edt(~binary_erosion(ink, iterations=3), return_distances=False, return_indices=True)
        self.px = self.px[near[0], near[1]]
        self.views = [ink[:, k * self.wide : (k + 1) * self.wide] for k in range(3)]
        rows = np.where(self.views[0].sum(1) > 3)[0]
        self.top, self.bottom = rows[0], rows[-1]
        self.smooth = smooth  # rows; steel shows every step
        # Metres a pixel shows, by the height the piece has on the body.
        self.metre = (high - low) / (self.bottom - self.top)

    def row(self, y):
        return self.top + (self.high - y) / self.metre

    def extent(self, view, part, heights):
        """Left and right edge (pixels in the view) of a part at each height:
        "all" of it, the leg on the "left" or "right" half of the picture, or
        below the armpits the "trunk" and the sleeve "left arm" or "right arm"."""
        out = []
        for r in np.clip(np.round(self.row(heights)).astype(int), self.top + 2, self.bottom - 7):
            line = self.views[view][r].copy()
            middle = self.middle(view)
            if part == "left":
                line[middle:] = False
            elif part == "right":
                line[:middle] = False
            elif part != "all":
                line = self.run(line, part, middle)
            xs = np.where(line)[0]
            out.append((xs[0], xs[-1] + 1) if len(xs) > 2 else (np.nan, np.nan))
        out = np.array(out, float)
        for k in range(2):
            bad = np.isnan(out[:, k])
            out[bad, k] = np.interp(np.where(bad)[0], np.where(~bad)[0], out[~bad, k])
            out[:, k] = gaussian_filter1d(median_filter(out[:, k], 9), self.smooth)
        return out

    @staticmethod
    def run(line, part, middle):
        """Of a row through trunk and sleeves, the one wanted (no sleeve where they touch)."""
        at = np.flatnonzero(np.diff(np.concatenate([[0], line.astype(int), [0]])))
        found = [(a, b) for a, b in at.reshape(-1, 2) if b - a > 6]
        kept = np.zeros_like(line)
        for a, b in found:
            if part == ("trunk" if a <= middle < b else "left arm" if b <= middle else "right arm"):
                kept[a:b] = True
        return kept

    def armpit(self):
        """The height below which the sleeves hang apart from the trunk."""
        front, middle = self.views[0], self.middle(0)
        rows = [r for r in range(self.top + 2, self.bottom - 7) if self.run(front[r], "left arm", middle).any()]
        return self.high - (rows[0] + 2 - self.top) * self.metre

    def middle(self, view):
        xs = np.where(self.views[view].any(0))[0]
        return (xs[0] + xs[-1]) // 2

    def sample(self, view, x, row):
        return tailor.sample(self.px[:, view * self.wide : (view + 1) * self.wide], np.stack([(x + 0.5) / self.wide, (row + 0.5) / len(self.px)], 1))


def outline(points, around):
    """The body's outline in one slice, as a radius per direction, in a box of ±1."""
    hull = points[ConvexHull(points).vertices]
    lo, hi = hull.min(0), hull.max(0)
    hull = (hull - (lo + hi) / 2) / ((hi - lo) / 2)
    ways = np.stack([np.cos(around), np.sin(around)], 1)
    a, b = hull, np.roll(hull, -1, 0)
    out = np.zeros(len(around))
    for p, q in zip(a, b):
        e = q - p
        det = ways[:, 0] * -e[1] + ways[:, 1] * e[0]
        det = np.where(np.abs(det) < 1e-9, 1e-9, det)
        t = (p[0] * -e[1] + p[1] * e[0]) / det
        s = (ways[:, 0] * p[1] - ways[:, 1] * p[0]) / det
        out = np.where((s >= -1e-6) & (s <= 1 + 1e-6) & (t > out), t, out)
    return out


def leg_tube(sheet, body, how, rows=420, columns=360):
    """A tube round the left leg with the widths and depths of the sheet."""
    heights = np.linspace(how.get("bottom", sheet.low) + 1e-3, how.get("top", sheet.high) - 1e-3, rows)
    around = np.linspace(0, 2 * np.pi, columns + 1)
    leg = body.points[(body.points[:, 0] > 0.012) & (body.points[:, 1] < 0.80)]
    shapes, middle, size = [], [], []
    for y in heights:
        near = leg[np.abs(leg[:, 1] - max(y, 0.012)) < 0.010][:, [0, 2]]
        lo, hi = near.min(0), near.max(0)
        shapes.append(outline(near, around))
        middle.append((lo + hi) / 2)
        size.append((hi - lo) / 2)
    shapes = gaussian_filter(np.array(shapes), (4, 3), mode=("nearest", "wrap"))
    middle, size = np.array(middle), np.array(size)
    front, side = sheet.extent(0, "all", heights), sheet.extent(1, "all", heights)
    wide = (front[:, 1] - front[:, 0]) / 2 * sheet.metre
    deep = (side[:, 1] - side[:, 0]) / 2 * sheet.metre
    # Where the drawing lies on the leg: its slices round the leg's, on the whole.
    x = (front.mean(1) - sheet.wide / 2) * sheet.metre
    z = -(side.mean(1) - sheet.wide / 2) * sheet.metre
    x += np.median(middle[:, 0] - x)
    z += np.median(middle[:, 1] - z)
    # Never inside the leg: each edge at least a wall's thickness off it.
    wall = how.get("wall", 0.004)
    drawn_lo = np.stack([x - wide, z - deep], 1)
    drawn_hi = np.stack([x + wide, z + deep], 1)
    lo = np.minimum(drawn_lo, middle - size - wall)
    hi = np.maximum(drawn_hi, middle + size + wall)
    lo, hi = gaussian_filter1d(lo, 3, axis=0), gaussian_filter1d(hi, 3, axis=0)
    (x, z), (wide, deep) = ((lo + hi) / 2).T, ((hi - lo) / 2).T
    p = np.zeros((rows, columns + 1, 3))
    p[..., 0] = x[:, None] + shapes * np.cos(around) * wide[:, None]
    p[..., 1] = heights[:, None]
    p[..., 2] = z[:, None] + shapes * np.sin(around) * deep[:, None]
    grid = np.arange(rows * (columns + 1)).reshape(rows, columns + 1)
    a, b, c, d = grid[:-1, :-1], grid[1:, :-1], grid[1:, 1:], grid[:-1, 1:]
    tris = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    uv = np.stack([np.broadcast_to(np.linspace(0, 1, columns + 1), (rows, columns + 1)),
                   np.broadcast_to(np.linspace(0.97, 0.0, rows)[:, None], (rows, columns + 1))], -1)
    p, uv = p.reshape(-1, 3), uv.reshape(-1, 2)
    if how.get("sole"):
        # The bottom slice closed by a fan.
        rim = grid[0]
        p = np.concatenate([p, [p[rim].mean(0)]])
        uv = np.concatenate([uv, [[0.5, 0.985]]])
        tris = np.concatenate([tris, np.stack([rim[:-1], rim[1:], np.full(columns, len(p) - 1)], 1)])
    return p, tris, uv


def worn_form(how):
    """A garment there is already, on the reference body, as the form to draw on:
    `tailored/<id>`, or one of the older ones Actors fitted to it."""
    home = REPO / "assets/metahuman"
    if not how["form"].startswith("tailored/"):
        home = home / "peoples/human-m/garments"
    doc, blob = tailor.load_glb(home / f"{how['form']}.glb")
    parts = [q for mesh in doc["meshes"] for q in mesh["primitives"]]  # a skirt of its own shares the points
    q = parts[0]
    read = lambda k: np.array(tailor.read_accessor(doc, blob, q["attributes"][k]), float)  # noqa: E731
    p, uv = read("POSITION"), read("TEXCOORD_0")
    tris = np.concatenate([np.array(tailor.read_accessor(doc, blob, q["indices"]), np.int64) for q in parts]).reshape(-1, 3)
    # Finer, for the relief and the colours between its points.
    for _ in range(how.get("finer", 3)):
        p, tris, uv = split(p, tris, uv)
    if "sleeveless" in how:
        p, tris, uv = cut_off(p, tris, uv, past_shoulder(p, how["sleeveless"]))
        # The under side of the sleeve hangs below the armpit, off the flank.
        aside = np.min([np.abs(p[:, 0]) - 0.2, 1.3 - p[:, 1], p[:, 1] - 1.05], 0)
        p, tris, uv = cut_off(p, tris, uv, aside)
    if "longer" in how:
        # What hangs below `from` reaches down to `to`.
        top, hem = how["longer"]
        below = p[:, 1] < top
        p[below, 1] = top - (top - p[below, 1]) * (top - hem) / (top - p[:, 1].min())
    if "neckline" in how:
        p, tris, uv = cut_off(p, tris, uv, in_neck(p, how["neckline"]))
    points, corners = tailor.weld_normals(p, tris)
    n = tailor.vertex_normals(points, corners)
    return (points + n * how.get("wall", 0.004))[tailor.weld_back(p)], tris, uv


def in_neck(p, neckline):
    """Above 0 where a neckline leaves the neck free: round in front, rising to
    the shoulders, higher behind."""
    front, side, back = neckline
    rise = np.maximum((np.abs(p[:, 0]) / 0.075) ** 2 * (side - front), np.clip((0.05 - p[:, 2]) / 0.1, 0, 1) * (back - front))
    return p[:, 1] - front - rise


def trunk_form(how, body):
    """A vest's form: the trunk's own skin above the waist (`trunk`), smoothed and
    far enough out to lie over the garment `form` names, whose skirt it keeps
    below the waist. It has no slits or folds of what it is worn over."""
    under, corners, uv = worn_form({**how, "neckline": [9, 9, 9], "wall": 0.0})
    waist = how["trunk"]
    # The upper chest belongs to the head's skin: both sewn together at their edge.
    p, tris = body.points.copy(), body.tris
    near, i = tailor.cKDTree(p[: body.body_points]).query(p[body.body_points :])
    p[body.body_points :][near < 0.004] = p[i[near < 0.004]]
    p, tris = tailor.weld_normals(p, tris)
    p, tris, _ = cut_off(p, tris, p, np.max([waist - 0.03 - p[:, 1], p[:, 1] - 1.56, past_shoulder(p, 0.03)], 0))
    p, tris = tailor.compact(p, tris)
    p = tailor.smoothed(p, tris, np.clip((p[:, 1] - waist + 0.03) / 0.02, 0, 1), 200)
    n = tailor.vertex_normals(p, tris)
    # Out over the highest of the cloth beneath round each point, evenly.
    d, i = tailor.cKDTree(under).query(p, k=60, workers=-1)
    way = under[i] - p[:, None]
    high = (way * n[:, None]).sum(2)
    aside = np.linalg.norm(way - high[..., None] * n[:, None], axis=2)
    high = np.where((aside < 0.02) & (np.abs(high) < 0.1), high, 0).max(1)
    p = p + n * (tailor.spread_even(high, tris, 12) + how["wall"])[:, None]
    p = tailor.smoothed(tailor.cinched(p, body, *how["belt"]), tris, np.ones(len(p)), 20)
    p, tris, _ = cut_off(p, tris, p, np.maximum(in_neck(p, how["neckline"]), past_shoulder(p, how["sleeveless"])))
    p, tris = tailor.compact(p, tris)
    again, tris, flat = tailor.unwrapped(p, tris, MAP, 8)
    p = p[again]
    for _ in range(how.get("finer", 3) - 1):
        p, tris, flat = split(p, tris, flat)
    under, corners, uv = cut_off(under, corners, uv, under[:, 1] - waist + 0.001)
    joined, sides = tailor.weld_normals(under, corners)
    under = (joined + tailor.vertex_normals(joined, sides) * how.get("skirt_wall", 0.014))[tailor.weld_back(under)]
    under = tailor.cinched(under, body, *how["belt"])
    points = np.concatenate([p, under])
    uv = np.concatenate([flat * [0.6, 1], uv * [0.4, 1] + [0.6, 0]])
    return points, np.concatenate([tris, corners + len(p)]), uv


def split(p, tris, uv):
    e = np.sort(np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]]), 1)
    e, back = np.unique(e, axis=0, return_inverse=True)
    m = back.reshape(3, -1).T + len(p)
    a, b, c = tris.T
    ab, bc, ca = m.T
    t = np.concatenate([np.stack(k, 1) for k in ((a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca))])
    return np.concatenate([p, p[e].mean(1)]), t, np.concatenate([uv, uv[e].mean(1)])


def laid_on(sheet, p, n, parts):
    """The sheet's colours at points of the form with normals `n`.

    `parts`: (which points, what the front and back views call that part).
    """
    out = np.zeros((len(p), 3), np.float32)
    for mask, part in parts:
        q, m = p[mask], n[mask]
        if not len(q):
            continue
        y = np.clip(q[:, 1], sheet.low, sheet.high)
        bins = np.linspace(sheet.low, sheet.high, 200)
        k = np.clip(np.digitize(y, bins), 0, 199)
        # The form's own extent per height, so that edges fall on edges.
        lo, hi = np.full((200, 2), np.nan), np.full((200, 2), np.nan)
        for i in np.unique(k):
            s = q[k == i][:, [0, 2]]
            lo[i], hi[i] = s.min(0), s.max(0)
        for c in range(2):
            ok = ~np.isnan(lo[:, c])
            lo[:, c] = gaussian_filter1d(np.interp(bins, bins[ok], lo[ok, c]), 1)
            hi[:, c] = gaussian_filter1d(np.interp(bins, bins[ok], hi[ok, c]), 1)
        at = lambda e, c: np.interp(y, bins, e[:, c])  # noqa: E731
        across = np.clip((q[:, 0] - at(lo, 0)) / (at(hi, 0) - at(lo, 0)), 0, 1)
        depth = np.clip((q[:, 2] - at(lo, 1)) / (at(hi, 1) - at(lo, 1)), 0, 1)
        row = np.clip(sheet.row(y), sheet.top + 2, sheet.bottom - 2)
        total = np.zeros(len(q), np.float32)
        colour = np.zeros((len(q), 3), np.float32)
        other = {"left": "right", "right": "left", "left arm": "right arm", "right arm": "left arm"}.get(part, part)
        # The front shows the wearer's left on the right; the back the other way.
        for view, name, u, w in (
            (0, part, across, np.clip(m[:, 2], 0, 1)),
            (2, other, 1 - across, np.clip(-m[:, 2], 0, 1)),
            (1, "all", 1 - depth, np.abs(m[:, 0])),
        ):
            if part == "trunk":
                # From the side the sleeve hangs before it.
                w = np.zeros_like(w) if view == 1 else np.maximum(w, 0.05)
            edge = sheet.extent(view, name, bins)
            a, b = np.interp(y, bins, edge[:, 0]) + 3, np.interp(y, bins, edge[:, 1]) - 3
            w = w**5
            colour += sheet.sample(view, a + (b - a) * u, row) * w[:, None]
            total += w
        out[mask] = colour / np.maximum(total, 1e-6)[:, None]
    return out


def even_light(rgb, on, how):
    """The drawing without its shading from top to bottom and side to side."""
    grey = rgb @ np.array([0.3, 0.59, 0.11], np.float32)
    weight = gaussian_filter(on.astype(np.float32), 90) + 1e-4
    broad = gaussian_filter(np.where(on, grey, 0), 90) / weight
    want = np.median(grey[on])
    return rgb * np.clip(want / np.maximum(broad, 1), 0.6, 1.7)[..., None] ** how.get("even", 0.6)


def relief(rgb, on, strength):
    """A normal map from the drawing: dark lines are grooves, light edges ridges."""
    grey = np.where(on, rgb @ np.array([0.3, 0.59, 0.11], np.float32), 0) / 255
    height = gaussian_filter(grey, 1.2) - gaussian_filter(grey, 14)
    dy, dx = np.gradient(np.where(on, height, 0))
    n = unit(np.stack([-dx * strength, dy * strength, np.ones_like(dx)], -1))
    return (n + 1) * 127.5


def build(name, recipe, work, body):
    how = recipe["drawn"]
    if "drape" in how:
        # What it lies on, each up to a height (a hood ends in a collar under it).
        under = [worn_form({"form": form, "wall": 0.0, "finer": 2})[0] for form in how["drape"]]
        under = np.concatenate([p[p[:, 1] < top] for p, top in zip(under, how["drape"].values())])
        p, tris, uv, length = drape.cape(under, how)
        albedo = np.clip(drape.colours(tailor.sheet_file(work, name), how, length, MAP), 0, 255)
        return finish(name, how, work, p, tris, uv, albedo, np.ones((MAP, MAP), bool))
    low, high = how["span"]
    sheet = Sheet(tailor.sheet_file(work, name), low, high, how.get("smooth", 2.0))
    if "trunk" in how:
        p, tris, uv = trunk_form(how, body)
    elif "form" in how:
        p, tris, uv = worn_form(how)
    else:
        p, tris, uv = leg_tube(sheet, body, how)
    welded = tailor.weld_normals(p, tris)
    n = tailor.vertex_normals(*welded)[tailor.weld_back(p)]
    face, share = tailor.texel_map(uv, tris, MAP)
    on = face >= 0
    t, w = tris[face[on]], share[on][..., None]
    at, up = (p[t] * w).sum(1), unit((n[t] * w).sum(1))
    if how.get("sleeves"):
        arm = on_arm(at, 0.0) & (at[:, 1] < sheet.armpit())
        trunk = ~arm & (at[:, 1] < sheet.armpit())
        parts = [
            (arm & (at[:, 0] >= 0), "right arm"),
            (arm & (at[:, 0] < 0), "left arm"),
            (trunk, "trunk"),
            (~arm & ~trunk, "all"),
        ]
    elif "form" in how:
        crotch = how.get("crotch", -1.0)  # below it, two legs
        legs = at[:, 1] < crotch
        parts = [(legs & (at[:, 0] >= 0), "right"), (legs & (at[:, 0] < 0), "left"), (~legs, "all")]
    else:
        parts = [(np.ones(len(at), bool), "all")]
    albedo = np.zeros((MAP, MAP, 3), np.float32)
    albedo[on] = laid_on(sheet, at, up, parts)
    near = tailor.distance_transform_edt(~on, return_distances=False, return_indices=True)
    albedo = np.clip(even_light(albedo, on, how)[near[0], near[1]], 0, 255)
    if "mean" in how:
        # The sheet's leather in the shade of the pieces it is worn with.
        want = np.array([int(how["mean"][k : k + 2], 16) for k in (1, 3, 5)])
        albedo = np.clip(albedo * want / albedo[on].mean(0), 0, 255)
    finish(name, how, work, p, tris, uv, albedo, on)


def finish(name, how, work, p, tris, uv, albedo, on):
    """Relief and gloss from the colours, and the model written."""
    n = tailor.vertex_normals(*tailor.weld_normals(p, tris))[tailor.weld_back(p)]
    normal = relief(albedo, np.ones_like(on), how.get("relief", 9.0))
    orm = np.zeros_like(albedo)
    grey = albedo.mean(2)
    fine = grey - gaussian_filter(grey, 20)
    orm[..., 0] = 255
    orm[..., 1] = np.clip(how["rough"] * 255 - fine * 0.8, 40, 250)
    # Steel is metal where it is grey; its straps are not.
    spread = gaussian_filter(np.ptp(albedo, axis=2), 1.5)
    orm[..., 2] = np.clip((34 - spread) * 18, 0, 255) if how.get("metal") else 0
    images = [(tailor.picture(m, quality=93, subsampling=0), "image/jpeg") for m in (albedo, normal, orm)]
    tailor.write_glb(work / f"{name}.glb", p, n, uv, tris, images, name)
    print(f"{name}: {len(tris)} triangles, {np.round(p.min(0), 3).tolist()} to {np.round(p.max(0), 3).tolist()}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="+")
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    recipes = json.loads((HERE / "recipes.json").read_text())["garments"]
    body = tailor.Body()
    for name in args.ids:
        build(name, recipes[name], args.work, body)


if __name__ == "__main__":
    main()

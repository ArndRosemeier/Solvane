"""A cape's form: cloth laid round the shoulders over a garment there is.

Round the neck's axis the outermost of what it lies on is measured at every
height, and the cape follows it from the neck down, never coming back in: cloth
hangs. Neck, front opening and hem are lines of their own, so they are clean.
Its colours come from its sheet: the plain cloth, the woven border along hem
and neck, and the clasp, each from the place `recipes.json` names (parts of
the picture, 0 to 1).
"""

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, gaussian_filter1d, maximum_filter, median_filter

AROUND, DOWN = 480, 130
FRONT = np.pi / 2  # the way +Z


def off_front(around):
    """How far round from the front, 0 to pi."""
    return np.abs((around - FRONT + np.pi) % (2 * np.pi) - np.pi)


def outermost(points, axis, heights, columns):
    """The outermost radius of the points per height and direction (0: none there)."""
    way = np.arctan2(points[:, 2] - axis, points[:, 0]) % (2 * np.pi)
    k = np.minimum((way / (2 * np.pi) * columns).astype(int), columns - 1)
    step = heights[0] - heights[1]
    j = np.round((heights[0] - points[:, 1]) / step).astype(int)
    ok = (j >= 0) & (j < len(heights))
    out = np.zeros((len(heights), columns))
    np.maximum.at(out, (j[ok], k[ok]), np.hypot(points[ok, 0], points[ok, 2] - axis))
    return out


def under(points, axis, heights, columns):
    """`outermost`, growing downward."""
    out = outermost(points, axis, heights, columns)
    out = maximum_filter(out, (3, 5), mode=("nearest", "wrap"))
    return np.maximum.accumulate(out, 0)


def cape(points, how):
    """The cape's grid: points, triangles, uv, and where each uv row lies along it."""
    axis = how.get("axis", -0.025)
    heights = np.linspace(1.68, 1.16, 261)
    r = under(points, axis, heights, 240)
    r = gaussian_filter(r, (3, 5), mode=("nearest", "wrap")) + how["wall"]
    r = np.maximum.accumulate(r, 0)
    around = np.linspace(0, 2 * np.pi, AROUND + 1)
    front, side = off_front(around), np.abs(np.cos(around))
    neck, low, open_to = how["neck"], how["hem"], np.radians(how["opening"])
    p = np.zeros((DOWN, AROUND + 1, 3))
    length = np.zeros(AROUND + 1)
    # Soft folds that deepen toward the hem, the same every time.
    fold = 0.55 * np.sin(13 * around + 0.6) + 0.45 * np.sin(21 * around + 2.1) + 0.3 * np.sin(8 * around + 4.0)
    for c, a in enumerate(around):
        at = (a / (2 * np.pi) * 240 - 0.5) % 240
        k = int(at)
        line = r[:, k] * (1 - at + k) + r[:, (k + 1) % 240] * (at - k)
        # From the neck, or where the front is open from its edge, to the hem.
        top = heights[np.argmax(line >= neck)]
        ease = np.clip(front[c] / open_to, 0, 1)
        top = min(top, how["clasp"] + (top - how["clasp"]) * ease**0.8)
        hem = low[0] + (low[1] - low[0]) * side[c] ** 2.5
        inside = (heights < top) & (heights > hem)
        y = np.concatenate([[top], heights[inside], [hem]])
        x = np.interp(-y, -heights, line)
        x[0] = max(x[0], neck)
        run = np.concatenate([[0], np.cumsum(np.hypot(np.diff(x), np.diff(y)))])
        s = np.linspace(0, run[-1], DOWN)
        length[c] = run[-1]
        x, y = np.interp(s, run, x), np.interp(s, run, y)
        x = gaussian_filter1d(x, 3, mode="nearest") + how["folds"] * (fold[c] + 1) * (s / run[-1]) ** 1.5
        p[:, c] = np.stack([np.cos(a) * x, y, axis + np.sin(a) * x], 1)
    p[:, -1] = p[:, 0]
    # Turned in at both edges, so the cloth has a thickness.
    inward = np.stack([np.cos(around), np.zeros_like(around), np.sin(around)], 1)
    lip = [p[-1] - inward * 0.006 + [0, 0.002, 0], p[-1] - inward * 0.009 + [0, 0.02, 0]]
    first = [p[0] - inward * 0.003 - [0, 0.012, 0], p[0] - inward * 0.002 - [0, 0.003, 0]]
    p = np.concatenate([first, p, lip])
    rows = len(p)
    v = np.concatenate([[0, 0.01], np.linspace(0.02, 0.97, DOWN), [0.98, 0.99]])
    uv = np.stack(np.broadcast_arrays(np.linspace(0, 1, AROUND + 1), v[:, None]), -1)
    grid = np.arange(rows * (AROUND + 1)).reshape(rows, AROUND + 1)
    a, b, c, d = grid[:-1, :-1], grid[1:, :-1], grid[1:, 1:], grid[:-1, 1:]
    tris = np.concatenate([np.stack([a, c, b], -1).reshape(-1, 3), np.stack([a, d, c], -1).reshape(-1, 3)])
    q = p.reshape(-1, 3)[tris]
    out = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0])
    middle = q.mean(1) - [0, 0, axis]
    if (out[:, 0] * middle[:, 0] + out[:, 2] * middle[:, 2]).sum() < 0:
        tris = tris[:, ::-1]
    return p.reshape(-1, 3), tris, uv.reshape(-1, 2), length


def skirt(points, top, low, metre, how):
    """One sheet round the outside of a skirt's points, from `top` down to `low`.
    `metre`: how long one is in the points' space."""
    around, down = how.get("around", 96), how.get("down", 36)
    axis = np.median(points[:, 2])
    sewn = how.get("sewn", False)  # onto the edge above, not tucked under a belt
    heights = np.linspace(top + (0 if sewn else 0.012) * metre, low, down)
    r = outermost(points, axis, heights, around)
    # Where no point fell, what lies round it.
    for _ in range(12):
        r = np.where(r > 0, r, maximum_filter(r, (1, 3), mode=("nearest", "wrap")))
    r = np.minimum(r, median_filter(r, (1, 15), mode="wrap") + 0.012 * metre)  # no spikes
    r = np.maximum(r, gaussian_filter(r, (1.5, 2.0), mode=("nearest", "wrap")))
    r = gaussian_filter(r, (1.0, 0.7), mode=("nearest", "wrap"))
    # Its top is tucked under the belt (unless sewn on); its hem is turned in.
    r[0] -= (0 if sewn else 0.006) * metre
    r = np.concatenate([r, r[-1:] - 0.008 * metre])
    heights = np.concatenate([heights, [low + 0.012 * metre]])
    way = (np.arange(around) + 0.5) / around * 2 * np.pi
    p = np.stack([np.cos(way) * r, np.repeat(heights[:, None], around, 1), axis + np.sin(way) * r], -1).reshape(-1, 3)
    grid = np.arange(len(p)).reshape(-1, around)
    a, b = grid[:-1], grid[1:]
    c, d = np.roll(b, -1, 1), np.roll(a, -1, 1)
    tris = np.concatenate([np.stack([a, c, b], -1).reshape(-1, 3), np.stack([a, d, c], -1).reshape(-1, 3)])
    return p, tris


def cut(px, box):
    h, w = px.shape[:2]
    x0, y0, x1, y1 = box
    return px[int(y0 * h) : int(y1 * h), int(x0 * w) : int(x1 * w)]


def there_and_back(picture, x, y):
    """Colours at pixel places in a picture that goes on mirrored past its edges."""
    h, w = picture.shape[:2]
    fold = lambda t, n: (n - 1) - np.abs(t % (2 * (n - 1)) - (n - 1))  # noqa: E731
    return picture[np.round(fold(y, h)).astype(int), np.round(fold(x, w)).astype(int)]


def colours(sheet_file, how, length, size):
    """The cape's colour map, `size` square, laid out as `cape`'s uv."""
    px = np.asarray(Image.open(sheet_file).convert("RGB")).astype(np.float32)
    plain, border, clasp = (cut(px, how[k]) for k in ("plain", "border", "button"))
    per_metre = how["pixels"]  # of the sheet, per metre of cloth
    # The plain cloth without the drawing's own light and shade.
    broad = np.stack([gaussian_filter(plain[..., c], 40, mode="nearest") for c in range(3)], -1)
    plain = np.clip(plain / broad * plain.mean((0, 1)), 0, 255)
    u, v = np.meshgrid((np.arange(size) + 0.5) / size, (np.arange(size) + 0.5) / size)
    long = np.interp(u, np.linspace(0, 1, len(length)), length)
    s = np.clip((v - 0.02) / 0.95, 0, 1) * long  # metres from the neck
    # Along the hem in metres, a radius of 0.26 m on the whole.
    x = u * 2 * np.pi * 0.26
    out = there_and_back(plain, x * per_metre, s * per_metre)
    band = how["band"]
    tall = border.shape[0]
    for from_edge, wide, back in ((long - s, band[0], False), (s, band[1], True)):
        on = from_edge < wide
        t = np.clip(from_edge[on] / wide, 0, 1)
        y = t * (tall - 1) if back else (1 - t) * (tall - 1)
        out[on] = there_and_back(border, x[on] * tall / wide * 0.75, y)
    # Both edges of the front meet in a border of their own below the clasp.
    away = off_front(u * 2 * np.pi)
    # Metres sideways at this height of the front.
    aside = away * how["front_r"]
    seam = aside < band[1]
    t = np.clip(aside[seam] / band[1], 0, 1)
    out[seam] = there_and_back(border, s[seam] * tall / band[1] * 0.75, (1 - t) * (tall - 1))
    out[aside < 0.0018] *= 0.35
    # The clasp, over the top of the seam.
    big = how["clasp_r"]
    side = np.where((u * 2 * np.pi - FRONT) > 0, -aside, aside)
    a, b = side / big, (length.min() - big * 0.8 - (long - s)) / big
    on = np.hypot(a, b) < 1
    h, w = clasp.shape[:2]
    out[on] = clasp[np.clip((b[on] + 1) / 2 * h, 0, h - 1).astype(int), np.clip((a[on] + 1) / 2 * w, 0, w - 1).astype(int)]
    rim = (np.hypot(a, b) >= 1) & (np.hypot(a, b) < 1.12)
    out[rim] *= 0.5
    return out

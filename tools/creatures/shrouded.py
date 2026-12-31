"""Makes one of the dead of Bellkeeper's Rest: a body sewn into linen, tied four times, on its back.

    python3 tools/creatures/shrouded.py

It lies along z with its feet at +z, as nests with `gets_up` want it (docs/dungeons/nests.md).
Writes the prop game/assets/props/bell/prop_shrouded.glb and, with a body (thing_body.py),
game/assets/creatures/creature_shrouded.glb. Needs numpy and Pillow, no Blender.
"""
import io

import numpy as np
from PIL import Image

import thing_body

LONG, ROUND = 110, 56
TEXTURE = (512, 1024)
# Along the body from the crown to the toes: how far, how wide each way and how high (m).
FORM = [(0, .02, .05), (.02, .1, .17), (.07, .125, .245), (.115, .115, .22), (.15, .1, .165), (.19, .17, .2), (.25, .245, .255),
        (.36, .235, .285), (.45, .2, .25), (.53, .205, .215), (.64, .165, .19), (.73, .145, .195), (.84, .11, .145), (.9, .1, .15),
        (.95, .105, .23), (.985, .09, .25), (1, .03, .12)]
HIGH_M = 1.82
TIES = (.15, .47, .7, .875)


def noise(rng, shape, cells):
    small = rng.random((cells[0], cells[1]))
    big = Image.fromarray((small * 255).astype("uint8")).resize((shape[1], shape[0]), Image.BICUBIC)
    return np.asarray(big, float) / 255 - 0.5


def folds(u, a):
    """How far the linen stands off the body (m): drawn into pleats by each tie, slack between."""
    out = 0.0
    for i, t in enumerate(TIES):
        near = np.exp(-np.abs(u - t) / 0.055)
        out += near * (0.011 * np.sin(a * 11 + i * 1.7) + 0.006 * np.sin(a * 19 + i)) - 0.02 * np.exp(-((u - t) / 0.012) ** 2)
    slack = np.sin(u * 60 + 2.2 * np.sin(a * 2)) * 0.004 + np.sin(u * 23 + a * 3) * 0.006
    return out + slack


def body():
    at, wide, high = np.array(FORM).T
    u = np.linspace(0, 1, LONG)
    w = np.interp(u, at, wide)
    h = np.interp(u, at, high)
    for v in (w, h):
        v[1:-1] = (v[:-2] + 2 * v[1:-1] + v[2:]) / 4
    a = np.linspace(-0.5 * np.pi, 1.5 * np.pi, ROUND + 1)
    uu, aa = np.meshgrid(u, a, indexing="ij")
    ww, hh = np.repeat(w[:, None], ROUND + 1, 1), np.repeat(h[:, None], ROUND + 1, 1)
    c, s = np.cos(aa), np.sin(aa)
    off = folds(uu, aa) * np.clip(s + 0.7, 0, 1)
    x = np.sign(c) * np.abs(c) ** 0.85 * (ww + off)
    y = np.where(s > 0, np.abs(s) ** 0.8, -np.abs(s) ** 0.9) * (hh * 0.5 + off) + hh * 0.5
    # The arms, crossed under the linen.
    arms = np.exp(-(((uu - .33) / .035) ** 2) - ((x * 0.9) / 0.17) ** 2) + np.exp(-(((uu - .39) / .03) ** 2) - (x / 0.15) ** 2)
    y += arms * 0.028 * np.clip(s, 0, 1)
    # The nose holds the cloth up.
    y += 0.03 * np.exp(-((uu - .075) / .014) ** 2 - (x / .022) ** 2) * np.clip(s, 0, 1)
    y = np.maximum(y - 0.012, 0.0)
    x += 0.035 * np.exp(-(y / 0.03) ** 2) * np.sign(c) * (np.abs(c) > 0.2)
    return np.stack([x, y, (uu - 0.5) * HIGH_M], -1), uu, (aa - a[0]) / (2 * np.pi)


def normals(p, round_it=True):
    du = np.gradient(p, axis=0)
    dv = np.gradient(p, axis=1)
    if round_it:
        dv[:, 0] = dv[:, -1] = (p[:, 1] - p[:, -2]) / 2
    n = np.cross(du, dv)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    return n if n[p.shape[0] // 2, p.shape[1] // 2, 1] > 0 else -n


def pictures():
    rng = np.random.default_rng(604)
    w, h = TEXTURE
    v, u = np.meshgrid(np.linspace(0, 1, w), np.linspace(0, 1, h))
    weave = np.sin(np.arange(w) * np.pi / 1.5)[None, :] * 0.5 + np.sin(np.arange(h) * np.pi / 1.5)[:, None] * 0.5
    blot = noise(rng, (h, w), (14, 7)) + 0.5 * noise(rng, (h, w), (40, 20)) + 0.25 * noise(rng, (h, w), (150, 75))
    thread = noise(rng, (h, w), (h // 2, 40)) + noise(rng, (h, w), (90, w // 2))
    # Damp comes up from the stone: v is 0 and 1 underneath.
    low = np.abs(v - 0.5) * 2
    damp = np.clip((low - 0.45 + blot * 0.5) * 2.2, 0, 1)
    rust = np.clip(blot * 3 - 0.75, 0, 1)
    shade = 1 + 0.05 * weave + 0.12 * thread + 0.16 * blot
    base = np.array([198, 188, 162.0]) * (1 - damp[..., None]) + np.array([112, 104, 80.0]) * damp[..., None]
    base = base * (1 - 0.5 * rust[..., None]) + np.array([128, 92, 58.0]) * 0.5 * rust[..., None]
    high = 0.25 * weave + 0.7 * thread + 1.2 * blot
    # A seam up the middle, sewn with black thread.
    seam = np.abs(v - 0.5) * w
    stitch = (seam < 5) & ((np.arange(h)[:, None] % 22) < 9)
    shade = shade * np.where(seam < 2.2, 0.72, 1)
    base = np.where(stitch[..., None], np.array([52, 44, 36.0]), base)
    high += np.where(seam < 6, 0.8, 0)
    for t in TIES:
        band = np.abs(u - t) * h
        rope = band < 9
        twist = np.sin((v * w + band) * 0.55)
        base = np.where(rope[..., None], np.array([138, 112, 74.0]) * (1 + 0.25 * twist[..., None]), base)
        shade = np.where((band >= 9) & (band < 26), shade * (0.7 + 0.3 * (band - 9) / 17), shade)
        high = np.where(rope, 2.2 + 0.8 * twist, high)
    albedo = Image.fromarray(np.clip(base * shade[..., None], 0, 255).astype("uint8"))
    high = sum(np.roll(high, r, (0, 1)) for r in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1))) / 5
    dx, dy = np.gradient(high, axis=1) * 1.6, np.gradient(high, axis=0) * 1.6
    n = np.stack([-dx, -dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return albedo, Image.fromarray(((n * 0.5 + 0.5) * 255).astype("uint8"))


def write_grid(name, folder, p, n, u, v, pair, material, tool):
    """Writes a grid of points `p` with its two pictures (colour, relief) as the prop game/assets/props/<folder>/<name>.glb."""
    rows, cols = p.shape[0], p.shape[1]
    # Towards +v on the surface, for the relief.
    t = np.gradient(p, axis=1)
    t -= n * (t * n).sum(-1, keepdims=True)
    t /= np.maximum(np.linalg.norm(t, axis=-1, keepdims=True), 1e-9)
    b = np.gradient(p, axis=0)
    hand = np.sign((np.cross(n, t) * b).sum(-1, keepdims=True))
    hand[hand == 0] = 1
    i, k = np.meshgrid(np.arange(rows - 1), np.arange(cols - 1), indexing="ij")
    q = lambda di, dk: ((i + di) * cols + k + dk).ravel()
    faces = np.concatenate([np.stack([q(0, 0), q(1, 0), q(1, 1)], -1), np.stack([q(0, 0), q(1, 1), q(0, 1)], -1)])
    flat, nn = p.reshape(-1, 3), n.reshape(-1, 3)
    face = np.cross(flat[faces[:, 1]] - flat[faces[:, 0]], flat[faces[:, 2]] - flat[faces[:, 0]])
    if (face * nn[faces[:, 0]]).sum() < 0:
        faces = faces[:, ::-1]
    data, views, accessors = bytearray(), [], []

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(views) - 1

    def add(kind, array, code="<f4", component=5126, **more):
        accessors.append({"bufferView": view(array.astype(code).tobytes()), "componentType": component, "count": len(array.reshape(-1, {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[kind])), "type": kind, **more})
        return len(accessors) - 1

    part = {"attributes": {
        "POSITION": add("VEC3", flat, min=[float(x) for x in flat.min(0).astype("f4")], max=[float(x) for x in flat.max(0).astype("f4")]),
        "NORMAL": add("VEC3", nn), "TEXCOORD_0": add("VEC2", np.stack([v, u], -1).reshape(-1, 2)),
        "TANGENT": add("VEC4", np.concatenate([t, hand], -1).reshape(-1, 4))},
        "indices": add("SCALAR", faces.reshape(-1), "<u2", 5123), "material": 0}
    images = []
    for picture in pair:
        raw = io.BytesIO()
        picture.save(raw, "JPEG", quality=90)
        images.append({"bufferView": view(raw.getvalue()), "mimeType": "image/jpeg"})
    gltf = {"asset": {"version": "2.0", "generator": f"tools/creatures/{tool}"},
            "scene": 0, "scenes": [{"nodes": [0]}],
            "nodes": [{"name": name, "mesh": 0}], "meshes": [{"name": name, "primitives": [part]}],
            "materials": [{"name": material, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": 0.94},
                           "normalTexture": {"index": 1}}],
            "samplers": [{}], "images": images, "bufferViews": views, "accessors": accessors,
            "textures": [{"sampler": 0, "source": j} for j in range(2)]}
    prop = thing_body.GAME / f"props/{folder}/{name}.glb"
    prop.parent.mkdir(exist_ok=True)
    thing_body.write(prop, gltf, data)
    print(len(faces), "triangles,", prop.stat().st_size // 1024, "KB")


def main():
    p, u, v = body()
    write_grid("prop_shrouded", "bell", p, normals(p), u, v, pictures(), "linen", "shrouded.py")
    thing_body.main("bell/prop_shrouded", "creature_shrouded")


if __name__ == "__main__":
    main()

"""Makes the stone that the haulers of the Weir-Sluice Cistern carry on their backs: a dressed
block with broken corners and two turns of rope round it.

    python3 tools/props/hauled_block.py

It lies on its broad side, its middle at x = z = 0 and its foot at y = 0; whoever carries it
has its back to +z. Writes game/assets/props/weir/prop_hauled_block.glb. Needs numpy and Pillow.
"""
import io
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "creatures"))
import thing_body

HALF = np.array([.36, .17, .25])  # m
GRID, ALONG, ROUND = 26, 64, 9
ROPES, ROPE_M = (-.17, .16), .017
SIZE = 512
STONE_V = .86  # above this the picture is rope, below it stone


def noise(rng, cells):
    small = Image.fromarray((rng.random((cells, cells)) * 255).astype("uint8"))
    return np.asarray(small.resize((SIZE, SIZE), Image.BICUBIC), float) / 255 - .5


def broken(p):
    """The stone with a few planes cut off its corners and edges."""
    rng = np.random.default_rng(41)
    for _ in range(26):
        d = rng.normal(size=3)
        d /= np.linalg.norm(d)
        reach = np.abs(d * HALF).sum() * rng.uniform(.8, .93)
        p = p - np.maximum(p @ d - reach, 0)[:, None] * d
    return p


def grid(n, m, start):
    i, k = [x.ravel() for x in np.meshgrid(np.arange(n - 1), np.arange(m - 1), indexing="ij")]
    q = lambda di, dk: (i + di) * m + k + dk + start
    return np.concatenate([np.stack([q(0, 0), q(1, 0), q(1, 1)], -1), np.stack([q(0, 0), q(1, 1), q(0, 1)], -1)])


def side(axis, sign):
    a, b = [i for i in range(3) if i != axis]
    u, v = np.meshgrid(np.linspace(-1, 1, GRID), np.linspace(-1, 1, GRID), indexing="ij")
    p = np.zeros((GRID, GRID, 3))
    p[..., axis], p[..., a], p[..., b] = sign, u, v
    uv = np.stack([u * HALF[a] / .8 + .5, (v * HALF[b] / .8 + .5) * .75 + .02 + .04 * axis], -1)
    return broken(p.reshape(-1, 3) * HALF), uv.reshape(-1, 2), np.zeros((GRID * GRID, 3))


def rope(x0):
    """A loop round the block; also the middle of the rope beside each point."""
    t = np.linspace(0, 2 * np.pi, ALONG)
    c, s = np.cos(t), np.sin(t)
    r = (np.abs(c / (HALF[2] + .006)) ** 9 + np.abs(s / (HALF[1] + .006)) ** 9) ** (-1 / 9)
    mid = np.stack([x0 + .012 * np.sin(3 * t), r * s, r * c], -1)
    away = np.stack([0 * t, s, c], -1)
    a = np.linspace(0, 2 * np.pi, ROUND)
    p = mid[:, None] + ROPE_M * (np.cos(a)[None, :, None] * away[:, None] + np.sin(a)[None, :, None] * np.array([1., 0, 0]))
    far = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(mid, axis=0), axis=1))]) / .5
    v = STONE_V + .02 + a / (2 * np.pi) * (.97 - STONE_V)
    uv = np.stack(np.broadcast_arrays(far[:, None], v[None]), -1)
    return p.reshape(-1, 3), uv.reshape(-1, 2), np.repeat(mid, ROUND, 0)


def pictures():
    rng = np.random.default_rng(77)
    big, mid, fine = noise(rng, 5), noise(rng, 24), noise(rng, 170)
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    tool = np.sin(x * .55 + y * .33 + mid * 7) * np.clip(big + .55, 0, 1)
    pits = np.clip(noise(rng, 90) - .27, 0, 1) * 4
    high = 1.4 * mid + .9 * fine + .45 * tool - 2.2 * pits
    base = np.array([164, 152, 130.0]) * (1 + .22 * big + .16 * mid + .12 * fine + .05 * tool - .45 * pits)[..., None]
    lichen = np.clip(noise(rng, 11) * 3 + fine - .75, 0, 1)[..., None] * .5
    base = base * (1 - lichen) + np.array([120, 128, 96.0]) * lichen
    strand = np.sin((x + y * 1.5) * 2 * np.pi / 32)
    band = y / SIZE > STONE_V + .005
    base = np.where(band[..., None], np.array([139, 112, 74.0]) * (1 + .3 * strand + .25 * fine)[..., None], base)
    high = np.where(band, 1.6 * strand + .5 * fine, high)
    n = np.stack([-np.gradient(high, axis=1) * 1.5, -np.gradient(high, axis=0) * 1.5, np.ones_like(high)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return [Image.fromarray(np.clip(i, 0, 255).astype("uint8")) for i in (base, (n * .5 + .5) * 255)]


def surface(p, uv, f, core):
    """Faces that look away from `core`, with normals and tangents."""
    e1, e2 = p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]
    out = np.cross(e1, e2)
    f = np.where((out * (p[f].mean(1) - core[f].mean(1))).sum(1, keepdims=True) < 0, f[:, ::-1], f)
    f = f[np.linalg.norm(out, axis=1) > 1e-10]
    e1, e2 = p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]
    d1, d2 = uv[f[:, 1]] - uv[f[:, 0]], uv[f[:, 2]] - uv[f[:, 0]]
    turn = np.where(d1[:, 0] * d2[:, 1] < d2[:, 0] * d1[:, 1], -1., 1.)[:, None]
    n, t, b = np.zeros_like(p), np.zeros_like(p), np.zeros_like(p)
    for c in range(3):
        np.add.at(n, f[:, c], np.cross(e1, e2))
        np.add.at(t, f[:, c], (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * turn)
        np.add.at(b, f[:, c], (e2 * d1[:, :1] - e1 * d2[:, :1]) * turn)
    unit = lambda a: a / np.maximum(np.linalg.norm(a, axis=1, keepdims=True), 1e-9)
    n = unit(n)
    t = unit(t - n * (t * n).sum(1, keepdims=True))
    return f, n, np.concatenate([t, np.where((np.cross(n, t) * b).sum(1, keepdims=True) < 0, -1., 1.)], 1)


def main():
    parts = [(side(axis, sign), GRID, GRID) for axis in range(3) for sign in (-1, 1)] + [(rope(x), ALONG, ROUND) for x in ROPES]
    f, start = [], 0
    for _, n, m in parts:
        f.append(grid(n, m, start))
        start += n * m
    p, uv, core = [np.concatenate([part[0][i] for part in parts]) for i in range(3)]
    f, n, t = surface(p, uv, np.concatenate(f), core)
    p = p - [0, p[:, 1].min(), 0]
    data, views, accessors = bytearray(), [], []

    def view(raw):
        data.extend(b"\0" * (-len(data) % 4))
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(raw)})
        data.extend(raw)
        return len(views) - 1

    def add(kind, array, code="<f4", component=5126, **more):
        accessors.append({"bufferView": view(array.astype(code).tobytes()), "componentType": component,
                          "count": len(array), "type": kind, **more})
        return len(accessors) - 1

    ends = {k: [float(x) for x in getattr(p, k)(0).astype("f4")] for k in ("min", "max")}
    part = {"attributes": {"POSITION": add("VEC3", p, **ends), "NORMAL": add("VEC3", n), "TEXCOORD_0": add("VEC2", uv), "TANGENT": add("VEC4", t)},
            "indices": add("SCALAR", f.reshape(-1), "<u2", 5123), "material": 0}
    images = []
    for picture in pictures():
        raw = io.BytesIO()
        picture.save(raw, "JPEG", quality=90)
        images.append({"bufferView": view(raw.getvalue()), "mimeType": "image/jpeg"})
    name = "prop_hauled_block"
    gltf = {"asset": {"version": "2.0", "generator": "tools/props/hauled_block.py"}, "scene": 0, "scenes": [{"nodes": [0]}],
            "nodes": [{"name": name, "mesh": 0}], "meshes": [{"name": name, "primitives": [part]}],
            "materials": [{"name": "block", "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": .93},
                           "normalTexture": {"index": 1}}],
            "samplers": [{}], "images": images, "bufferViews": views, "accessors": accessors,
            "textures": [{"sampler": 0, "source": j} for j in range(2)]}
    prop = thing_body.GAME / f"props/weir/{name}.glb"
    prop.parent.mkdir(exist_ok=True)
    thing_body.write(prop, gltf, data)
    print(len(f), "triangles,", prop.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()

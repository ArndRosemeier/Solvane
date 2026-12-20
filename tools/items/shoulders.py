"""Form a pair of tier-two shoulder styles from each Actors-fitted shell.

Run `python3 tools/items/shoulders.py` from Solvane to bake, or add --check
to verify current exports. Requires NumPy and Pillow. No Blender or game build.
"""
import argparse
import copy
import io
import json
from pathlib import Path
import sys

import numpy as np
from PIL import Image

from ship_weapons import ROOT, write_glb

sys.path.insert(0, str(ROOT / 'tools' / 'beards'))
from gltf_io import load_glb, read_accessor

PEOPLES = ROOT / 'assets' / 'metahuman' / 'peoples'
# The default player (actors-player.glb) wears its own fitted copies.
PLAYER = ROOT / 'assets' / 'metahuman'
SOURCE = 'med-pauldrons'
STYLES = {'leather': 'med-falcon-pauldrons', 'plate': 'med-bastion-pauldrons'}
SIZE = 256


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def unwrap(vertices, faces):
    """Mean value coordinates on a disc. Weld the old atlas seam only
    for the parameterisation. Keep the original skin and triangle indices."""
    pts, index = np.unique(vertices, axis=0, return_inverse=True)
    index = index.reshape(-1)
    triangles = index[faces]
    edges = {(a, b) for face in triangles for a, b in zip(face, np.roll(face, -1))}
    rim = {a: b for a, b in edges if (b, a) not in edges}
    # Start on the neck seam and follow the rim towards the chest.
    first = min(rim, key=lambda v: pts[v, 0] + abs(pts[v, 2] + .016))
    order = []
    vertex = first
    while vertex in rim:
        order.append(vertex)
        vertex = rim.pop(vertex)
    assert not rim and vertex == first
    length = np.linalg.norm(np.diff(pts[order + [first]], axis=0), axis=1)
    angle = np.roll(np.cumsum(length), 1) * (2 * np.pi / length.sum())
    coords = np.zeros((len(pts), 2))
    coords[order] = np.stack((np.sin(angle), -np.cos(angle)), axis=1)
    weights = np.zeros((len(pts), len(pts)))
    for a, b, c in triangles:
        for i, j, k in [(a, b, c), (b, c, a), (c, a, b)]:
            x, y = pts[j] - pts[i], pts[k] - pts[i]
            cos = unit(x) @ unit(y)
            tangent = np.sqrt((1 - cos) / (1 + cos))
            weights[i, j] += tangent / np.linalg.norm(x)
            weights[i, k] += tangent / np.linalg.norm(y)
    system = np.diag(weights.sum(axis=1)) - weights
    system[order] = np.eye(len(pts))[order]
    return np.linalg.solve(system, coords)[index]


def bodies():
    """Every body with its own fitted garments: the 20 people bases and the
    default player. The game refuses to start if any of them lacks a style."""
    bases = [b for b in sorted(PEOPLES.iterdir()) if b.is_dir()]
    assert len(bases) == 20
    return bases + [PLAYER]


def reference():
    """The exported topology and UVs are common to every body. Use the
    same pattern and mirrored design on both shoulders regardless of size."""
    doc, blob = load_glb(PEOPLES / 'human-m' / 'garments' / f'{SOURCE}.glb')
    p, uv, indices = [read_accessor(doc, blob, i) for i in (0, 2, 5)]
    faces = indices.reshape(-1, 3)
    pattern = np.zeros_like(uv)
    for side in (-1, 1):
        ids = np.flatnonzero(p[:, 0] * side > 0)
        tri = faces[np.isin(faces[:, 0], ids)]
        local = np.searchsorted(ids, tri)
        assert np.array_equal(ids[local], tri)
        if side < 0:
            local = local[:, ::-1]
        pattern[ids] = unwrap(p[ids] * [side, 1, 1], local)
    return pattern, uv, indices


def cross(p, faces):
    a, b, c = p[faces].transpose(1, 0, 2)
    return np.cross(b - a, c - a)


def sculpt(p, faces, pattern, metal):
    """Lift only the crown. The collar, upper-arm rim, coverage, weights,
    and diagonal seams remain where Actors placed them on this body."""
    x, y = pattern.T
    r = np.hypot(x, y)
    fade = np.clip((.77 - r) / .36, 0, 1) * np.clip((y + .13) / .30, 0, 1)
    if metal:
        # A steep, shield-shaped prow rising above a flared breast.
        ridge = np.maximum(0, 1 - np.abs(x) * 2 - np.abs(y - .18) * 1.8)
        height = (.25 + .75 * ridge) * fade
    else:
        # Three swept pinions with individual raised spines.
        spine = np.maximum(0, 1 - abs(x) * 5)
        vane = np.maximum(0, 1 - abs(abs(x) - .38 + .15 * y) * 6)
        height = (.11 + .56 * spine + .36 * vane) * fade * np.clip(.92 + y, 0, 1)
    lift = (height * np.ptp(p[:, 1]) * .21)[:, None]
    outward = unit(np.stack((np.sign(p[:, 0]), .87 - y, .65 * x), axis=1))
    shaped = p + lift * outward
    before, after = cross(p, faces), cross(shaped, faces)
    assert np.min(np.sum(unit(before) * unit(after), axis=1)) > .45
    normal = np.zeros_like(shaped)
    for corner in faces.T:
        np.add.at(normal, corner, after)
    return shaped, unit(normal)


def finish(metal):
    """Relief, dye value and roughness share one pattern. The shader can
    tint the piece at any tier without losing the chased or stamped detail."""
    axis = (np.arange(SIZE) + .5 - SIZE / 2) / (SIZE * .47)
    x, y = np.meshgrid(axis, axis)
    radius = np.hypot(x, y)
    angle = np.arctan2(y, x)

    def stripe(distance, half_width=.012):
        return np.clip(.5 + (half_width - np.abs(distance)) * SIZE / 2, 0, 1)

    def line(ax, ay, bx, by):
        dx, dy = bx - ax, by - ay
        t = np.clip(((abs(x) - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy), 0, 1)
        return np.hypot(abs(x) - ax - t * dx, y - ay - t * dy)

    if metal:
        # A sunburst of chased rays and alternating dark enamel recesses.
        yr = y - .12
        r = np.hypot(x, yr)
        a = np.arctan2(yr, x)
        ray = r * (1 + .38 * np.abs(np.sin(4 * a)))
        emblem = stripe(ray - .51, .025) + stripe(ray - .58, .009)
        boss = np.abs(x) + .8 * np.abs(yr)
        rays = stripe(np.sin(a * 12), .21) * (boss > .32) * (ray < .49)
        emblem += stripe(boss - .288, .028) + stripe(boss - .20) + rays
        star = np.abs(x * yr) + .035 * boss
        emblem += stripe(star, .006) * (boss < .17) + stripe(r - .052, .016)
        field = .31 + .21 * np.cos(4*a)**2 + .14 * (ray < .51) - .37 * (boss < .20)
        field -= .25 * stripe(boss - .24, .019)
        relief = .95 * np.clip(1 - boss / .22, 0, 1) + .16 * (ray < .51)
        trim = stripe(radius - .81, .02) + stripe(radius - .76)
        trim += stripe(np.sin(angle * 18), .28) * stripe(radius - .865, .033)
    else:
        # A diving falcon tooled into overlapping hide. The flight feathers
        # fan back from one mirrored outline and narrow towards the tips.
        q = np.abs(x) * (1 + .32 * y)
        shaft = np.abs((q + .16) % .32 - .16)
        scale = (y + .48 * q + .85 * shaft) % .34
        cuts = stripe(scale - .03, .014) + .7 * stripe(scale - .075, .006)
        cuts += .6 * stripe(shaft, .009)
        field = .18 + .25 * scale / .34 + .12 * (1 - shaft / .16)
        relief = scale * .58 + .14 * (1 - shaft / .16)
        wings = np.zeros_like(field)
        for i in range(4):
            stem = line(.05, .18 - .09 * i, .57 - .13 * i, -.14 - .082 * i)
            wings = np.maximum(wings, stripe(stem, .035 + .032 * y))
        tail = line(0, .45, .083, .10)
        wings += stripe(tail, .015) + stripe(line(0, .21, .63, -.14), .019)
        wings += stripe(line(.0, .10, .0, -.26), .024)
        inside = (y > -.38 + .42 * abs(x)) & (y < .54 - .97 * abs(x))
        field = np.where(inside, .105, field)
        emblem = .4 * cuts * (1 - inside) + 1.5 * wings
        trim = stripe(radius - .83, .025)
        trim += stripe(radius - .91, .014) * stripe(np.cos(angle * 52), .82)
    field = np.where(radius < .74, field, .34)
    trim += stripe(radius - .97, .024)
    detail = np.clip(trim + np.where(radius < .74, emblem, 0), 0, 1)
    stud = np.hypot(radius - .815, np.sin(angle * 8) / 8)
    dome = np.sqrt(np.clip(1 - (stud / .039) ** 2, 0, 1))
    grain = np.random.default_rng(216).normal(size=x.shape) * (.009 if metal else .024)
    value = np.clip(field + .57 * detail + .5 * dome + grain, .12, 1.)
    height = np.where(radius < .74, relief, 0) + .26 * detail + .62 * dome + grain
    dy, dx = np.gradient(height)
    normals = unit(np.stack((-dx * 3, dy * 3, np.ones_like(dx)), axis=2))
    rough = (.42 if metal else .78) - .18 * detail - .24 * dome + grain
    orm = np.stack((np.ones_like(x), rough, np.ones_like(x) if metal else dome), axis=2)
    maps = [np.repeat(value[:, :, None] ** (1 / 2.2), 3, axis=2), .5 + .5 * normals, orm]
    return [png(m) for m in maps], round(float(value[radius <= 1].mean()), 6)


def png(pixels):
    out = io.BytesIO()
    Image.fromarray(np.rint(np.clip(pixels, 0, 1) * 255).astype('uint8')).save(out, 'PNG')
    return out.getvalue()


def bake(doc, blob, name, metal, ref, maps):
    doc = copy.deepcopy(doc)
    prim = doc['meshes'][0]['primitives'][0]
    attrs = prim['attributes']
    read = lambda index: read_accessor(doc, blob, index)
    pattern, uv, indices = ref
    assert np.array_equal(read(attrs['TEXCOORD_0']), uv)
    assert np.array_equal(read(prim['indices']), indices)
    p = read(attrs['POSITION'])
    shaped, normal = sculpt(p, indices.reshape(-1, 3), pattern, metal)
    # The source has a single normal image in its last view. Keep the original
    # joints, weights, bind matrices, and index buffers byte-for-byte identical.
    views = doc['bufferViews']
    assert len(doc['images']) == 1 and doc['images'][0]['bufferView'] == len(views) - 1
    binary = bytearray(blob[:views.pop()['byteOffset']])
    for key, array in [('POSITION', shaped), ('NORMAL', normal), ('TEXCOORD_0', .5 + .47 * pattern)]:
        acc = doc['accessors'][attrs[key]]
        view = views[acc['bufferView']]
        data = np.asarray(array, dtype='<f4')
        assert np.isfinite(data).all() and data.nbytes == view['byteLength']
        start = view['byteOffset']
        binary[start:start + data.nbytes] = data.tobytes()
        acc.update(min=data.min(axis=0).tolist(), max=data.max(axis=0).tolist())
    doc['textures'], doc['images'] = [], []
    doc.pop('extensionsUsed', None)
    for i, pixels in enumerate(maps):
        doc['images'].append(dict(mimeType='image/png', bufferView=len(views)))
        doc['textures'].append(dict(sampler=0, source=i))
        views.append(dict(buffer=0, byteOffset=len(binary), byteLength=len(pixels)))
        binary.extend(pixels)
        binary.extend(bytes(-len(binary) % 4))
    doc['buffers'][0]['byteLength'] = len(binary)
    doc['nodes'][-1]['name'] = name
    doc['materials'] = [dict(name=name, doubleSided=True, normalTexture=dict(index=1),
                             pbrMetallicRoughness=dict(baseColorTexture=dict(index=0),
                                                       metallicRoughnessTexture=dict(index=2)))]
    return write_glb(doc, binary)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    bases = bodies()
    ref = reference()
    for weight, name in STYLES.items():
        metal = weight == 'plate'
        maps, mean = finish(metal)
        for base in bases:
            source = base / 'garments' / SOURCE
            doc, blob = load_glb(source.with_suffix('.glb'))
            glb = bake(doc, blob, name, metal, ref, maps)
            meta = json.loads(source.with_suffix('.json').read_bytes())
            meta.update(id=name)
            meta['tint'].update(meanLum=mean, colour='#a7adb0' if metal else '#925132')
            sidecar = json.dumps(meta, separators=(',', ':')).encode() + b'\n'
            for ext, data in [('.glb', glb), ('.json', sidecar)]:
                target = source.with_name(name + ext)
                if args.check:
                    if target.read_bytes() != data:
                        raise ValueError(f'Stale {target}')
                else:
                    target.write_bytes(data)
        print(f'{name} {"checked" if args.check else "baked"} for {len(bases)} bodies')


if __name__ == '__main__':
    main()

"""Grow folded leaves along the original rigged blades."""
import numpy as np
from scipy.interpolate import CubicSpline
from scipy.spatial import cKDTree

from atlas import png, smooth
from exports import Writer, read_accessor
from geometry import unit


def leaf_maps():
    # Four stages of growth. Keep tints relative to the player's dye.
    t, x = (np.indices((512, 512)) + .5) / 512
    kind = (4 * x).astype(int)
    u = (4 * x % 1) * 2 - 1
    r = abs(u)
    phase = (7 + kind) * t - r * (1.45 - .45 * t) + .13 * np.sin(12 * t + kind) + .14 * u
    distance = abs((phase + .5) % 1 - .5)
    mid = np.exp(-(r / (.042 - .023 * t))**2)
    veins = np.exp(-(distance / .046)**2) * (1 - .7 * r)
    ribs = .5 * np.cos(phase * 2 * np.pi) + .25 * np.sin(phase * 17 + r * 12)
    edge = .93 + .04 * np.sin(phase * 6.28) - .08 * smooth((t - .76) / .23)
    rim = smooth((r - edge + .10) / .1)
    alpha = smooth((edge - r) / .043) * smooth(np.minimum(t, 1 - t) / .018)
    age = np.array([-.65, -.28, .12, .48])[kind] + .58 * t
    value = 146 + 56 * smooth(t * 1.65) + age * 42 + 13 * ribs + 58 * mid + 37 * veins + 17 * rim
    tint = age * 36 + 30 * rim + 26 * mid
    albedo = png(value + tint, value, value - .72 * tint, 255 * alpha)
    dy, dx = np.gradient(1.3 * mid + .44 * veins + .57 * ribs)
    normal = unit(np.stack([-dx, dy, np.ones_like(dx)], -1))
    return albedo, png(*(127.5 + 127.5 * normal).transpose(2, 0, 1)), png(255, 176 - 22 * mid - 12 * ribs, 0)


def blades(original):
    count = len(original)
    rng = np.random.default_rng(39)
    rows = np.linspace(0, 1, 9)
    t = rows[None, :, None]
    pairs = CubicSpline(np.linspace(0, 1, 5), original, axis=1)(rows)
    centre = pairs.mean(2)
    across = pairs[:, :, 1] - pairs[:, :, 0]
    root = centre[:, :1]
    # Draw the sides back towards the nape, then let the tips droop.
    side = smooth((abs(root[:, :, 0]) - .025) / .05)
    centre[:, :, 0] -= .42 * (centre[:, :, 0] - root[:, :, 0]) * side
    centre[:, :, 1] -= side * (.026 * rows**2)
    centre[:, :, 2] -= side * (.021 * rows)
    tangent = unit(np.gradient(centre, axis=1))
    up = unit(np.cross(across, tangent))
    width = unit(np.cross(tangent, up))
    twist = rng.uniform(-.72, .72, (count, 1, 1)) * t**1.5
    width = width * np.cos(twist) + up * np.sin(twist)
    up = np.cross(width, tangent)
    arch = np.sin(np.pi * t)
    centre += width * rng.uniform(-.013, .013, (count, 1, 1)) * arch
    centre += up * (rng.uniform(-.014, .012, (count, 1, 1)) * t**3 + .005 * arch)
    radius = np.linalg.norm(across[:, 4:5], axis=2, keepdims=True) * .5
    radius = radius * rng.uniform(.72, 1.14, (count, 1, 1))
    span = radius * (.055 + .45 * (1 - t)**2 + .86 * arch**.83)
    fold = up * (.27 * span)
    pos = np.stack([centre - span * width, centre + fold, centre + span * width], axis=2)
    normal = unit(np.cross(np.gradient(pos, axis=2), np.gradient(pos, axis=1)))
    assert np.allclose(np.linalg.norm(normal, axis=-1), 1)
    variant = rng.integers(0, 4, (count, 1, 1))
    uv = np.stack(np.broadcast_arrays((variant + [0, .5, 1]) / 4, t), axis=-1)
    start = np.arange(count * len(rows) * 3).reshape(count, len(rows), 3)[:, :-1, :-1]
    faces = start[..., None] + [0, 1, 3, 1, 4, 3]
    return pos, normal, uv, faces.ravel()


def foliage(doc, data, head, head_bytes):
    mesh, = doc['meshes']
    p, = mesh['primitives']
    skin, = doc['skins']
    material, = doc['materials']
    assert not doc.get('animations')
    attrs = p['attributes']

    def read(i):
        return read_accessor(doc, data, i)

    original = read(attrs['POSITION']).reshape(-1, 5, 2, 3)
    pos, normal, uv, faces = blades(original)
    count, rows, columns, _ = pos.shape
    assert faces.max() < 65535
    # Bind the whole blade at its stem. Independent tip weights from the
    # export can pull a tip 36 cm away when a face slider moves.
    fields = dict(POSITION=pos, NORMAL=normal, TEXCOORD_0=uv)
    for name in ['JOINTS_0', 'WEIGHTS_0']:
        stem = read(attrs[name]).reshape(count, 5, 2, 4)[:, 0, 0]
        fields[name] = np.repeat(stem, rows * columns, axis=0)
    assert np.allclose(fields['WEIGHTS_0'].sum(-1), 1, atol=.001)

    def scan(i):
        return read_accessor(head, head_bytes, i)

    skull = head['meshes'][0]
    surface = next(p for p in skull['primitives'] if head['materials'][p['material']]['name'] == 'head')
    ids = np.unique(scan(surface['indices']))
    tree = cKDTree(scan(surface['attributes']['POSITION'])[ids])
    distance, neighbours = tree.query(original[:, 0].mean(1), k=4)
    weights = 1 / (.0005 + distance)
    weights /= weights.sum(1, keepdims=True)
    offsets = dict(zip(skull['extras']['targetNames'], surface['targets']))
    index = skin['inverseBindMatrices']
    matrices = read(index)
    binding = doc['accessors'][index]
    doc.update(accessors=[binding], bufferViews=[], images=[], textures=[])
    out = Writer(doc, b'')
    binding['bufferView'] = out.view(matrices.tobytes())
    skin['inverseBindMatrices'] = 0
    for name, array in fields.items():
        attrs[name] = out.accessor(array.reshape(-1, array.shape[-1]))
    p['indices'] = out.accessor(faces)
    for name, target in zip(mesh['extras']['targetNames'], p['targets'], strict=True):
        delta = scan(offsets[name]['POSITION'])[ids[neighbours]]
        movement = np.einsum('ij,ijk->ik', weights, delta)
        assert np.max(abs(movement)) < .03
        target['POSITION'] = out.accessor(np.repeat(movement, rows * columns, axis=0), morph=True)
    for i, blob in enumerate(leaf_maps()):
        doc['images'].append(dict(mimeType='image/png', bufferView=out.view(blob)))
        doc['textures'].append(dict(sampler=0, source=i))
    material['normalTexture'] = dict(index=1)
    material['pbrMetallicRoughness'].update(roughnessFactor=1, metallicRoughnessTexture=dict(index=2))
    return out.finish()

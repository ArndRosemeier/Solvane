#!/usr/bin/env python3
"""Rebake just the two orc tusks on the original MetaHuman exports.

Run python3 -B tools/orc_tusks.py at the Solvane root with the hair bake
dependencies installed. Pass --source-ref for a fresh, unmodified export.
"""
import argparse
from pathlib import Path
import subprocess
import sys
import tempfile

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools/hair'))
from build import Writer, load_glb, read_accessor
from atlas import png, smooth


def unit(v):
    return v / np.maximum(1e-10, np.linalg.norm(v, axis=-1, keepdims=True))


def enamel():
    # Warm, light-starved dentine at the gum. Longitudinal grain and very
    # fine growth bands in the enamel. Both ends of the U seam match.
    v, u = (np.indices((128, 128)) + .5) / 128
    u = u * 2 * np.pi + .04 * np.sin(v * 12)
    root = smooth((v - .12) / .48)
    striae = np.sin(16*u) + .62*np.sin(23*u + 3*v) + .46*np.sin(42*u - 5*v)
    lines = 6*striae + 3*np.sin(146*v + np.sin(5*u))
    tone = 121 + 93*root + lines + 18*smooth((v - .78) / .19)
    return png(tone, tone - 29 + root*16, tone - 53 + root*23)


def sculpt(side, seat, scale):
    # The existing topology has ten rings with a split UV seam. Curve
    # forward out of the lip, then back as the tooth narrows. Millimetres.
    x = np.array([-.8, -.3, 0, .6, 1.4, 2.6, 4, 5.7, 7.3, 8.5])
    y = np.array([-11, -6, -2, .5, 3.8, 7.7, 11.6, 15.4, 18.8, 21.3])
    z = np.array([-17, -8, 0, 7, 11, 13.5, 14.8, 15.3, 15.1, 14.6])
    r = np.array([5.6, 6.1, 6.9, 7.1, 6.6, 5.9, 4.8, 3.5, 1.95, .12])
    if side < 0:
        y[-3:] -= [.2, .5, 1.1]
        z[-2:] += [.13, .34]
    path = np.c_[side*x, y, z] * scale
    tangent = unit(np.gradient(path, axis=0))
    forward = unit(np.cross([1, 0, 0], tangent))
    across = np.cross(tangent, forward)
    a = np.arange(10) * np.pi / 5
    contour = (across[:, None] * np.cos(a)[:, None] +
               .83 * forward[:, None] * np.sin(a)[:, None])
    surface = seat + path[:, None] + contour * (r*scale)[:, None, None]
    along = np.gradient(surface, axis=0)
    around = np.roll(surface, -1, axis=1) - np.roll(surface, 1, axis=1)
    normal = unit(np.cross(along, around))
    return [np.concatenate((v, v[:, :1]), axis=1).reshape(-1, 3)
            for v in (surface, normal)]


def bake(src, body):
    doc, data = load_glb(src)
    mesh = doc['meshes'][0]
    prim = mesh['primitives'][-1]

    def read(index):
        return read_accessor(doc, data, index)

    def part(name):
        return next(p for p in mesh['primitives']
                    if doc['materials'][p['material']].get('name') == name)

    ids = np.unique(read(prim['indices']))
    assert not doc['materials'][prim['material']].get('name'), 'expected the original orc export'
    assert np.array_equal(ids, np.arange(50240, 50460))
    assert np.allclose(read(prim['attributes']['TEXCOORD_0'])[ids, 0],
                       np.tile(np.arange(11)/10, 20))
    writer = Writer(doc, data)
    indices = prim['attributes']
    pos = read(indices['POSITION'])
    norm = read(indices['NORMAL'])
    face = np.unique(read(part('head')['indices']))
    # MetaHuman lower lip landmark. Locate each seat independently, a few
    # mm below the mouth slit. Bury the base ring inside the jaw.
    y0 = pos[34362, 1]
    for side, half in zip((-1, 1), np.split(ids, 2)):
        x = side * .023
        patch = face[(abs(pos[face, 0] - x) < .0035) &
                     (abs(pos[face, 1] - y0 + .008) < .0035)]
        assert len(patch) >= 5
        lip = patch[np.argsort(pos[patch, 2])[-5:]]
        seat = np.array([x, y0, np.mean(pos[lip, 2])])
        pos[half], norm[half] = sculpt(side, seat, .001 if body == 'm' else .00088)
        assert pos[half[:11], 2].max() < seat[2] - .005
        assert pos[half[-11:], 2].min() > seat[2] + .010
    assert np.allclose(np.linalg.norm(norm[ids], axis=1), 1)
    for name, array in [('POSITION', pos), ('NORMAL', norm)]:
        accessor = doc['accessors'][indices[name]]
        view = doc['bufferViews'][accessor['bufferView']]
        assert view['byteStride'] == 12 and accessor['componentType'] == 5126
        start = view['byteOffset'] + accessor.get('byteOffset', 0) + int(ids[0]) * 12
        writer.bin[start:start+len(ids)*12] = array[ids].tobytes()
        accessor.update(min=array.min(0).tolist(), max=array.max(0).tolist())

    # Each tusk follows the lower jaw as one tooth. A smile pulls the lip
    # sideways without moving the mandible, so measure opening on the teeth.
    teeth = np.unique(read(part('teeth')['indices']))
    names = mesh['extras']['targetNames']
    opened = read(prim['targets'][names.index('mouthOpen')]['POSITION'])
    jaw = teeth[opened[teeth, 1] < -.005]
    assert len(jaw) > 3
    neutral = pos[jaw].astype(float)
    pivot = neutral.mean(0)
    for name, target in zip(names, prim['targets'], strict=True):
        if name.startswith('face:'):
            continue  # preserve the creator's individual shape-key adjustments
        delta = read(target['POSITION'])[jaw]
        if np.max(np.abs(delta)) < 1e-5:
            continue
        # Least-squares rigid fit to the actual mandibular tooth row.
        # Both tusks maintain their original spacing and curvature.
        posed = neutral + delta
        center = posed.mean(0)
        u, _, vt = np.linalg.svd((neutral - pivot).T @ (posed - center))
        rotation = u @ vt
        assert np.linalg.det(rotation) > .999
        moved = np.zeros_like(pos)
        moved[ids] = (pos[ids] - pivot) @ rotation + center - pos[ids]
        target['POSITION'] = writer.accessor(moved, morph=True)
        moved[ids] = norm[ids] @ rotation - norm[ids]
        target['NORMAL'] = writer.accessor(moved, morph=True)

    material = doc['materials'][prim['material']]
    material.clear()
    material.update(name='tusks', pbrMetallicRoughness=dict(
        metallicFactor=0, roughnessFactor=.48,
        baseColorTexture=dict(index=len(doc['textures']))))
    doc['textures'].append(dict(source=len(doc['images']), sampler=0))
    doc['images'].append(dict(mimeType='image/png', bufferView=writer.view(enamel())))
    return writer.finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-ref', default='4e9e6f5a0a01ae11e4929dd5a8bf828e611ba444')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        for body in 'mf':
            path = Path(f'assets/metahuman/peoples/orc-{body}/character.glb')
            src = Path(temp) / 'source.glb'
            src.write_bytes(subprocess.check_output(
                ['git', 'show', f'{args.source_ref}:{path.as_posix()}'], cwd=ROOT))
            (ROOT / path).write_bytes(bake(src, body))


if __name__ == '__main__':
    main()

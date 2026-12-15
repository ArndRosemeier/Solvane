#!/usr/bin/env python3
"""Bake original Solvane card exports into self-contained layered hair GLBs."""
import argparse
import copy
from functools import lru_cache

import numpy as np

from atlas import atlas
from geometry import locks, ribbons, shell, sideburns
from exports import ROOT, Writer, load_export, load_glb, read_accessor


@lru_cache(maxsize=1)
def ears():
    # The 20 heads share landmark indices, including the pointed ears.
    # Mark the pinnae on the neutral topology once. Sampling nearby hair
    # alone would grow a second surface inside the ear and over the helix.
    j, b = load_glb(ROOT / 'assets/metahuman/peoples/human-m/character.glb')
    prim = next(p for p in j['meshes'][0]['primitives']
                if j['materials'][p['material']]['name'] == 'head')
    x, y, z = read_accessor(j, b, prim['attributes']['POSITION']).T
    return ((abs(x) > .066) & (y < 1.717) & (y > 1.636) & (z > -.034) & (z < .009))


@lru_cache(maxsize=1)
def base(path):
    j, b = load_glb(path)
    mesh = j['meshes'][0]
    def material(name):
        return next(p for p in mesh['primitives'] if j['materials'][p['material']]['name'] == name)
    head = material('head')
    ids, faces = np.unique(read_accessor(j, b, head['indices']), return_inverse=True)
    eye = np.unique(read_accessor(j, b, material('eyeL')['indices']))
    attrs = {key: read_accessor(j, b, i) for key, i in head['attributes'].items()}
    p = attrs['POSITION']
    scale = (p[ids, 1].max() - p[eye, 1].mean()) / .11
    attrs.update({name: read_accessor(j, b, t['POSITION'])
                  for name, t in zip(mesh['extras']['targetNames'], head['targets'])})
    return (p[ids], attrs['NORMAL'][ids], faces.reshape(-1, 3), scale, ears()[ids]), ids, attrs, j['skins'][0]['joints']


def bake(path, original, textures):
    j, b = original
    mesh = j['meshes'][0]
    cards, cap = mesh['primitives']
    def read(i):
        return read_accessor(j, b, i)
    attrs = cards['attributes']
    pos = read(attrs['POSITION'])
    uv = read(attrs['TEXCOORD_0'])
    faces = read(cards['indices']).reshape(-1, 3)
    roots = np.unique(read(cap['indices']))
    faces, ids, groups, local = ribbons(pos, uv, faces)
    assert not np.intersect1d(ids, roots).size
    head, head_ids, channels, joints = base(path.parents[1] / 'character.glb')
    assert joints == j['skins'][0]['joints']
    style = path.stem[5:]
    trim = style in ('S_Casual', 'S_Clean', 'S_SlickBack', 'S_Messy', 'S_SideSweptFringe')
    if trim:
        sideburns(pos, ids, groups, head)
    skin, normal, tex, triangles, ref = shell(head, (pos[roots], uv[roots, 0]), pos[ids], style)
    hp = head_ids[ref]
    tubes, tn, tt, ti, cp = locks(pos, ids, groups, local, style)
    assert 0 < len(skin) < 65535 - len(tubes)

    # Keep the original rig, weights and sparse card morphs byte-identical.
    views = j['bufferViews']
    assert [i['bufferView'] for i in j['images']] == list(range(len(views)-4, len(views)))
    out = Writer(j, b[:views[-4]['byteOffset']])
    def replace(i, values):
        a = j['accessors'][i]
        view = views[a['bufferView']]
        start = view['byteOffset']
        buf = values.tobytes()
        assert len(buf) <= view['byteLength'] and start % 4 == 0
        out.bin[start:start+len(buf)] = buf
        view['byteLength'] = len(buf)
        a.update(count=len(values), min=values.min(0).reshape(-1).tolist(),
                 max=values.max(0).reshape(-1).tolist())
    if trim:
        replace(attrs['POSITION'], pos)
    replace(attrs['TEXCOORD_0'], uv)
    replace(cards['indices'], faces.ravel())
    ramp = views[-3]
    ramp = b[ramp['byteOffset']:ramp['byteOffset'] + ramp['byteLength']]
    del views[-4:]
    colour, strands, orm, opaque = textures
    for data in (colour, ramp, strands, orm):
        out.view(data)
    j['images'].append(dict(mimeType='image/png', bufferView=out.view(opaque)))
    j['textures'].append(dict(source=4, sampler=0))
    core = copy.deepcopy(j['materials'][0])
    core.update(name='hair_core', alphaMode='OPAQUE')
    core['pbrMetallicRoughness']['baseColorTexture']['index'] = 4
    j['materials'].append(core)

    def transfer(name, src):
        # Head vertices follow the exact fitted skin. Each ring follows its
        # guide's skinning and all face shape keys, without runtime fitting.
        return out.accessor(np.vstack((channels[name][hp], read(src)[cp])), name not in attrs)
    attributes = dict(POSITION=out.accessor(np.vstack((skin, tubes))),
                      NORMAL=out.accessor(np.vstack((normal, tn))),
                      TEXCOORD_0=out.accessor(np.vstack((tex, tt))),
                      JOINTS_0=transfer('JOINTS_0', attrs['JOINTS_0']),
                      WEIGHTS_0=transfer('WEIGHTS_0', attrs['WEIGHTS_0']))
    targets = [dict(POSITION=transfer(name, src['POSITION']))
               for name, src in zip(mesh['extras']['targetNames'], cards['targets'], strict=True)]
    indices = out.accessor(np.vstack((triangles, ti + len(skin))).ravel())
    mesh['primitives'].append(dict(attributes=attributes, indices=indices, material=2, targets=targets))
    print(path.parents[1].name, style, len(skin), len(tubes), flush=True)
    return out.finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-ref', default='4e9e6f5a0a01ae11e4929dd5a8bf828e611ba444', help='Commit with original card exports')
    parser.add_argument('--match', default='*/hair/Hair_*.glb', help='Glob below peoples/')
    args = parser.parse_args()
    textures = atlas()
    paths = sorted((ROOT / 'assets/metahuman/peoples').glob(args.match))
    if not paths:
        parser.error('No hair matched')
    for path in paths:
        path.write_bytes(bake(path, load_export(args.source_ref, path), textures))


if __name__ == '__main__':
    main()

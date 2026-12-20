"""Check shoulder skinning on every baked character animation key (requires SciPy).

Run after shoulders.py --check. Compares shaped shells to their source before
the runtime dresser. This catches flipped faces in motion, not body clipping.
"""
import numpy as np
from scipy.spatial.transform import Rotation

from shoulders import PLAYER, SOURCE, STYLES, bodies, load_glb, read_accessor, unit


def rig(doc, blob):
    skin = doc['skins'][0]
    names = [doc['nodes'][i]['name'] for i in skin['joints']]
    inverse = read_accessor(doc, blob, skin['inverseBindMatrices'])
    return names, inverse.reshape(-1, 4, 4).transpose(0, 2, 1)


def frames(doc, blob, anim, inverse):
    """Actors exports share one sample grid per clip, with parent-first nodes."""
    nodes = doc['nodes']
    channels = {}
    times = read_accessor(doc, blob, anim['samplers'][0]['input'])
    for ch in anim['channels']:
        target = ch['target']
        sampler = anim['samplers'][ch['sampler']]
        assert np.array_equal(read_accessor(doc, blob, sampler['input']), times)
        channels[target['node'], target['path']] = read_accessor(doc, blob, sampler['output'])

    out = np.broadcast_to(np.eye(4), (len(times), len(nodes), 4, 4)).copy()
    for i, node in enumerate(nodes):
        rot = channels.get((i, 'rotation'), node.get('rotation', [0, 0, 0, 1]))
        scale = channels.get((i, 'scale'), node.get('scale', [1, 1, 1]))
        out[:, i, :3, :3] = Rotation.from_quat(rot).as_matrix() * np.asarray(scale)[..., None, :]
        out[:, i, :3, 3] = channels.get((i, 'translation'), node.get('translation', [0, 0, 0]))
    for i, node in enumerate(nodes):
        for j in node.get('children', []):
            assert i < j
            out[:, j] = out[:, i] @ out[:, j]
    return out[:, doc['skins'][0]['joints']] @ inverse


def shell(base, name, skeleton):
    doc, blob = load_glb(base / 'garments' / f'{name}.glb')
    names, inverse = rig(doc, blob)
    assert names == skeleton[0] and np.array_equal(inverse, skeleton[1])
    prim = doc['meshes'][0]['primitives'][0]
    p, j, w = [read_accessor(doc, blob, prim['attributes'][key])
               for key in ('POSITION', 'JOINTS_0', 'WEIGHTS_0')]
    tri = read_accessor(doc, blob, prim['indices']).reshape(-1, 3)
    assert np.allclose(w.sum(axis=1), 1)
    return np.column_stack((p, np.ones(len(p)))), j, w, tri


def normals(skin, points, tri):
    xyz = np.einsum('fnki,ni->fnk', skin, points)
    a, b, c = xyz[:, tri].transpose(2, 0, 1, 3)
    return unit(np.cross(b - a, c - a))


def check(base):
    character = 'actors-player.glb' if base == PLAYER else 'character.glb'
    doc, blob = load_glb(base / character)
    skeleton = rig(doc, blob)
    p, j, w, tri = shell(base, SOURCE, skeleton)
    variants = {}
    for name in STYLES.values():
        points, joints, weights, faces = shell(base, name, skeleton)
        assert np.array_equal(j, joints) and np.array_equal(w, weights) and np.array_equal(tri, faces)
        variants[name] = points

    count, minimum = 0, 1.
    assert {'idle', 'walk', 'jog'} <= {a['name'] for a in doc['animations']}
    for anim in doc['animations']:
        clip = frames(doc, blob, anim, skeleton[1])
        skin = np.einsum('fnjki,nj->fnki', clip[:, j, :3, :], w)
        reference = normals(skin, p, tri)
        for name, points in variants.items():
            dot = (reference * normals(skin, points, tri)).sum(axis=-1).min()
            assert dot > .45, (base.name, anim['name'], name, dot)
            count += len(clip)
            minimum = min(minimum, dot)
    return count, minimum


if __name__ == '__main__':
    results = [check(base) for base in bodies()]
    assert len(results) == 21
    counts, minima = zip(*results)
    print(f'{sum(counts)} poses across {len(results)} bodies, minimum face normal dot {min(minima):.3f}')

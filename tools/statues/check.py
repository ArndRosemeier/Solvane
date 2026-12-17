"""Opt-in Blender integration test. Exercise every shipped actor base."""
import sys
import tempfile
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from bake import PEOPLES, bake, load_glb
from gltf_io import read_accessor


def check(path):
    doc, buf = load_glb(path)
    assert not {'skins', 'animations', 'images', 'textures'} & doc.keys()
    mesh, = doc['meshes']
    prim, = mesh['primitives']
    attrs = prim['attributes']
    assert set(attrs) == {'POSITION', 'NORMAL', 'COLOR_0'}
    points, normals, colours = (read_accessor(doc, buf, attrs[k])
                               for k in ('POSITION', 'NORMAL', 'COLOR_0'))
    faces = read_accessor(doc, buf, prim['indices']).reshape(-1, 3)
    assert len(points) == len(normals) == len(colours) > 0
    assert len(faces) > 0 and faces.max() < len(points)
    assert np.isfinite(points).all()
    assert np.allclose([points[:, 1].min(), points[:, 1].max()], [0., 4.])
    assert np.allclose(np.linalg.norm(normals, axis=1), 1.)
    assert np.ptp(colours[:, :3]) > 0 and np.all(colours[:, 3] == 255)


def main():
    actors = sorted(p.parent for p in PEOPLES.glob('*/character.glb'))
    assert actors
    with tempfile.TemporaryDirectory() as out:
        for actor in actors:
            path = Path(out) / (actor.name + '.glb')
            spec = dict(height_m=4., garments=['med-tunic', 'med-hose'],
                        pose={'head': dict(degrees=[6, 12, 0])},
                        triangles={'*': 1200, 'skin_body': 3000})
            if actor.name == 'elf-f':
                spec.update(front='+Z', hair=['Hair_L_Straight'], morphs={'face:jaw.width': .35})
            bake(actor, spec, path)
            check(path)
    print(f'Checked {len(actors)} bases')


if __name__ == '__main__':
    main()

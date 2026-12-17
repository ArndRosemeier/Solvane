"""Rest-relative posing for Actors GLBs, in glTF coordinates (+Y up, +Z forward)."""
import math
import sys
from pathlib import Path

import numpy as np
from mathutils import Euler, Vector, Matrix

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS / 'hair'))
from exports import load_glb, read_accessor


def rotation(spec, points, joint):
    """Aim a bone using the actual bind landmarks of this particular actor."""
    if 'aim' not in spec:
        return Euler(tuple(map(math.radians, spec.get('degrees', (0, 0, 0)))), 'XYZ').to_matrix()
    src = Vector(points[spec['aim']] - points[joint])
    dst = Vector(spec['direction'])
    if min(src.length, dst.length) < 1e-6:
        raise ValueError(f'Zero-length aim at {joint}')
    turn = src.rotation_difference(dst)
    if 'up_joint' in spec:
        def basis(axis, up):
            x = axis.normalized()
            z = x.cross(up)
            if z.length < 1e-6:
                raise ValueError(f'Collinear up direction at {joint}')
            z.normalize()
            return Matrix((x, z.cross(x), z)).transposed()
        hint = Vector(points[spec['up_joint']] - points[joint])
        return basis(dst, Vector(spec['up'])) @ basis(src, hint).transposed()
    return turn.to_matrix()


class Pose:
    """One transform per named joint, shared by body, armour and hair."""
    def __init__(self, doc, buf, specs):
        skin = doc['skins'][0]
        names = {node: doc['nodes'][node]['name'] for node in skin['joints']}
        bind = read_accessor(doc, buf, skin['inverseBindMatrices'])
        rest = np.linalg.inv(bind.reshape(-1, 4, 4).transpose(0, 2, 1))
        self.points = {name: m[:3, 3] for name, m in zip(names.values(), rest)}
        unknown = set(specs) - set(self.points)
        if unknown:
            raise ValueError(f'Unknown joints: {sorted(unknown)}')
        self.transforms = {}
        parents = {child: i for i, n in enumerate(doc['nodes']) for child in n.get('children', [])}

        def transform(i):
            if i is None:
                return np.eye(4)
            if i in self.transforms:
                return self.transforms[i]
            parent = transform(parents.get(i))
            name = names.get(i)
            if name not in specs:
                return parent
            spec = specs[name]
            pivot = self.points[name]
            rot = np.array(rotation(spec, self.points, name)) * spec.get('scale', 1.)
            # Aim uses model axes. Euler rotations follow the posed parent.
            m = parent.copy()
            if 'aim' in spec:
                m[:3, :3] = rot * np.linalg.norm(parent[:3, 0])
            else:
                m[:3, :3] = parent[:3, :3] @ rot
            m[:3, 3] += (parent[:3, :3] - m[:3, :3]) @ pivot
            self.transforms[i] = m
            return m
        self.bones = {name: transform(i) for i, name in names.items()}

    def matrices(self, doc):
        return np.stack([self.bones[doc['nodes'][i]['name']] for i in doc['skins'][0]['joints']])

    def joint(self, name):
        return (self.bones[name] @ np.append(self.points[name], 1))[:3]


def surfaces(source, pose, morphs, hidden, omit):
    """Compact each indexed surface first. The body GLB shares its accessors."""
    doc, buf = source
    matrices = pose.matrices(doc)
    for mesh in doc['meshes']:
        names = mesh.get('extras', {}).get('targetNames', [])
        for prim in mesh['primitives']:
            material = doc['materials'][prim['material']].get('name', f"material_{prim['material']}")
            if material in omit:
                continue
            def get(idx):
                return read_accessor(doc, buf, idx)
            faces = get(prim['indices']).reshape(-1, 3)
            if material == 'skin_body' and hidden:
                faces = faces[~np.isin(faces, list(hidden)).all(axis=1)]
            if not len(faces):
                continue
            ids, inverse = np.unique(faces.ravel(), return_inverse=True)
            attr = prim['attributes']
            vertices = get(attr['POSITION'])[ids].astype(float)
            for name, target in zip(names, prim.get('targets', [])):
                if name in morphs and 'POSITION' in target:
                    vertices += get(target['POSITION'])[ids] * morphs[name]
            joints = get(attr['JOINTS_0'])[ids]
            weights = get(attr['WEIGHTS_0'])[ids].astype(float)
            weights /= weights.sum(axis=1, keepdims=True)
            bones = np.einsum('ij,ijkl->ikl', weights, matrices[joints])
            posed = np.einsum('ijk,ik->ij', bones[:, :3, :3], vertices) + bones[:, :3, 3]
            if not np.isfinite(posed).all():
                raise ValueError(f'Invalid skin weights in {material}')
            yield material, posed, inverse.reshape(-1, 3)

"""Run with Blender in background mode. See README.md."""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from pose import Pose, load_glb, surfaces
from gltf_io import srgb_hex_to_linear
from stone import carve, occlusion, shade, write_glb

ROOT = Path(__file__).resolve().parents[2]
PEOPLES = ROOT / 'assets/metahuman/peoples'
OUTPUT = ROOT / 'game/assets/props/statues'


def assemble(actor, spec):
    body = load_glb(actor / 'character.glb')
    pose = Pose(*body, spec.get('pose', {}))
    hidden = set()
    parts = [body]
    for item in spec.get('garments', []):
        path = actor / 'garments' / (item + '.glb')
        hidden.update(json.loads(path.with_suffix('.json').read_text()).get('hidesBodyVertices', []))
        parts.append(load_glb(path))
    for name in spec.get('hair', []):
        parts.append(load_glb(actor / 'hair' / (name + '.glb')))
    return pose, parts, hidden


def bake(actor, spec, path):
    pose, parts, hidden = assemble(actor, spec)
    omit = {'teeth', 'lashes', 'scalp', 'beard_cards', 'hair'} | set(spec.get('omit', []))
    palette = spec.get('colours', {})
    limits = spec.get('triangles', {})
    morphs = spec.get('morphs', {})
    targets = {n for doc, _ in parts for m in doc['meshes']
               for n in m.get('extras', {}).get('targetNames', [])}
    if set(morphs) - targets:
        raise ValueError(f'Unknown morphs: {set(morphs) - targets}')
    points, faces, colours = [], [], []
    offset = 0
    for part in parts:
        for name, pos, tri in surfaces(part, pose, morphs, hidden, omit):
            limit = limits.get(name, limits.get('*', 900))
            if limit < 4:
                raise ValueError(f'Invalid reduction budget for {name}')
            pos, tri = carve(pos, tri, limit)
            if not len(tri):
                continue
            tint = srgb_hex_to_linear(palette.get(name, palette.get('*', '9c9993')))
            points.append(pos)
            faces.append(tri + offset)
            colours.append(np.tile(tint, (len(pos), 1)))
            offset += len(pos)
    if not faces:
        raise ValueError('Nothing left to carve')
    # The town façade faces -Z. Rotate by pi about Y, retaining winding.
    stretch = np.asarray(spec.get('proportions', [1., 1., 1.]))
    height = spec['height_m']
    if height <= 0 or stretch.shape != (3,) or not np.all(stretch > 0):
        raise ValueError('Height and proportions must be positive')
    front = spec.get('front', '-Z')
    if front not in ('+Z', '-Z'):
        raise ValueError('Expected front to be +Z or -Z')
    axes = stretch * [-1., 1., -1.] if front == '-Z' else stretch
    points = np.vstack(points) * axes
    ids, faces, normals = shade(points, np.vstack(faces))
    points = points[ids]
    base = np.array([0., points[:, 1].min(), 0.])
    scale = height / np.ptp(points[:, 1])
    points = (points - base) * scale
    colours = np.vstack(colours)[ids] * occlusion(points, faces, normals, height)
    if not np.isfinite(points).all() or not np.isfinite(colours).all():
        raise ValueError('Non-finite statue')
    print(path, actor.name, len(faces), 'triangles', points.min(0).round(2), points.max(0).round(2))
    for name in spec.get('landmarks', []):
        print(name, ((pose.joint(name) * axes - base) * scale).round(2))
    write_glb(path, points, normals, colours, faces)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('recipe', type=Path)
    parser.add_argument('--out', type=Path, default=OUTPUT)
    parser.add_argument('--people', type=Path, default=PEOPLES)
    args = parser.parse_args(sys.argv[sys.argv.index('--') + 1:])
    recipe = json.loads(args.recipe.read_text())
    for name, variant in recipe.pop('statues').items():
        spec = recipe | variant
        bake(args.people / spec['actor'], spec, args.out / (name + '.glb'))


if __name__ == '__main__':
    main()

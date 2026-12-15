#!/usr/bin/env python3
"""Regenerate both Sylvan looks with python3 -B tools/sylvan/bake.py.

Needs numpy, scipy, Pillow and the original export in local Git history.
Read the unmodified exports every time, including the unpatterned versions
of skin scans 102 and 134. Never reprocess a previously baked mesh.
"""
import argparse
from io import BytesIO
from pathlib import Path
import sys

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/hair'))
from exports import Writer, load_export, read_accessor
from bark import bark_maps
from leaves import foliage

SOURCE = '91b7f8d85953bd09a82af13b2fa65e22bdfe2d18'
PEOPLES = Path('assets/metahuman/peoples')


def images(doc, data):
    for image in doc['images']:
        v = doc['bufferViews'][image['bufferView']]
        start = v['byteOffset']
        yield data[start:start + v['byteLength']]


def rgb(data):
    pixels = np.asarray(Image.open(BytesIO(data)).convert('RGB'))
    h, w, _ = pixels.shape
    return pixels.reshape(512, h // 512, 512, w // 512, 3).mean((1, 3))


def skin(doc, data, clean, female):
    maps = list(images(doc, data))
    prim = {doc['materials'][p['material']]['name']: p for p in doc['meshes'][0]['primitives']}

    def vertices(part, attr):
        return read_accessor(doc, data, prim[part]['attributes'][attr])

    eye = np.unique(read_accessor(doc, data, prim['eyeL']['indices']))
    eye_y = vertices('eyeL', 'POSITION')[eye, 1].mean()
    for part in ('head', 'skin_body'):
        material = doc['materials'][prim[part]['material']]
        pbr = material['pbrMetallicRoughness']
        orm, colour, normal = [doc['textures'][m['index']]['source'] for m in
                               (pbr['metallicRoughnessTexture'], pbr['baseColorTexture'],
                                material['normalTexture'])]
        assert maps[normal] == clean[normal], 'skin scan mismatch'
        tri = read_accessor(doc, data, prim[part]['indices']).reshape(-1, 3)
        maps[orm], maps[colour], maps[normal] = bark_maps(
            vertices(part, 'TEXCOORD_0')[tri] % 1, vertices(part, 'POSITION')[tri],
            eye_y, female, rgb(clean[colour]), rgb(maps[normal]), rgb(maps[orm]))
        for i in [orm, colour, normal]:
            doc['images'][i]['mimeType'] = 'image/png'

    # Keep all buffers for the skeleton, shape keys and topology byte-for-byte.
    views = doc['bufferViews']
    first = len(views) - len(maps)
    assert [im['bufferView'] for im in doc['images']] == list(range(first, len(views)))
    out = Writer(doc, data[:views[first]['byteOffset']])
    del views[first:]
    for image, blob in zip(doc['images'], maps):
        image['bufferView'] = out.view(blob)
    return out.finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-ref', default=SOURCE, help='Revision with the original Actors exports')
    revision = parser.parse_args().source_ref
    for body, scan in [('f', 'orc-f'), ('m', 'human-f')]:
        path = PEOPLES / f'sylvan-{body}'
        leaves = path / 'hair/leaves.glb'
        base = path / 'character.glb'
        head = load_export(revision, base)
        clean = list(images(*load_export(revision, PEOPLES / scan / 'character.glb')))
        canopy = foliage(*load_export(revision, leaves), *head)
        character = skin(*head, clean, body == 'f')
        for file, data in [(leaves, canopy), (base, character)]:
            (ROOT / file).write_bytes(data)
            print(file, len(data), flush=True)


if __name__ == '__main__':
    main()

"""Common GLB reader and writer for offline MetaHuman bakes."""
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/beards'))
from gltf_io import load_glb, read_accessor


def load_export(revision, path):
    """Read an unmodified export by absolute or repository-relative path."""
    relative = path.relative_to(ROOT) if path.is_absolute() else path
    blob = subprocess.check_output(['git', 'show', f'{revision}:{relative.as_posix()}'], cwd=ROOT)
    with tempfile.TemporaryDirectory() as folder:
        src = Path(folder) / 'source.glb'
        src.write_bytes(blob)
        return load_glb(src)


class Writer:
    def __init__(self, doc, data):
        self.j = doc
        self.bin = bytearray(data)

    def view(self, data):
        views = self.j['bufferViews']
        views.append(dict(buffer=0, byteOffset=len(self.bin), byteLength=len(data)))
        self.bin.extend(data)
        self.bin.extend(bytes(-len(self.bin) % 4))
        return len(views) - 1

    def accessor(self, data, morph=False):
        data = np.ascontiguousarray(data, dtype='<u2' if data.dtype.kind in 'iu' else '<f4')
        acc = dict(componentType=5123 if data.dtype.kind == 'u' else 5126,
                   count=len(data), type='SCALAR' if data.ndim == 1 else f'VEC{data.shape[1]}')
        if data.ndim == 2 and data.shape[1] == 3:
            acc.update(min=data.min(0).tolist(), max=data.max(0).tolist())
        if morph:
            active = np.flatnonzero(data.any(axis=1)).astype('<u2')
            if 0 < len(active) < len(data) * .8:
                acc['sparse'] = dict(count=len(active), indices=dict(componentType=5123,
                    bufferView=self.view(active.tobytes())), values=dict(bufferView=self.view(data[active].tobytes())))
        if 'sparse' not in acc:
            acc['bufferView'] = self.view(data.tobytes())
        self.j['accessors'].append(acc)
        return len(self.j['accessors']) - 1

    def finish(self):
        self.j['buffers'][0]['byteLength'] = len(self.bin)
        data = json.dumps(self.j, separators=(',', ':'), allow_nan=False).encode()
        data += b' ' * (-len(data) % 4)
        return (struct.pack('<4sIII4s', b'glTF', 2, 28 + len(data) + len(self.bin), len(data), b'JSON')
                + data + struct.pack('<I4s', len(self.bin), b'BIN\0') + self.bin)

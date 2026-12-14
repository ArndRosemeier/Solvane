"""Small release fixture. Pass the compiled Check.exe and optionally a Mono path."""
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

from pack import GROUPS, MANIFEST, package

with tempfile.TemporaryDirectory() as work:
    root = Path(work)
    for group in GROUPS:
        for name in group:
            f = root / name
            if not f.suffix:
                f = f / "file.dat"
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(b"game")
    test = root / "release"
    other = root / "repeat"
    for dest in (test, other):
        package(root, dest, "windows-1.0.1", limit=8)
    assert (test / MANIFEST).read_bytes() == (other / MANIFEST).read_bytes()
    with zipfile.ZipFile(test / "escape.zip", "w") as archive:
        archive.writestr("../escaped", b"x")
    subprocess.run([*sys.argv[2:], Path(sys.argv[1]).resolve(), test, root / "Player folder", "fixture"], check=True)
    assert not (root / "escaped").exists()

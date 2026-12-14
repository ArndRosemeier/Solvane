"""Build the player payload from a clean checkout and a portable solvane.exe."""
import hashlib
from pathlib import Path
import re
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = "solvane-manifest.txt"
# Keep the executable and rules separate so a code update reuses large downloads.
GROUPS = (
    ("solvane.exe", "game/coop.json", "data"),
    ("game/assets", "game/ui"),
    ("calibration/assets/textures",),
    ("assets",),
)


def package(root, output, tag, limit=192 * 1024**2):
    if not re.fullmatch(r"windows-[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError("Expected windows-MAJOR.MINOR.BUILD")
    output.mkdir(parents=True, exist_ok=False)
    manifest = ["Solvane-1 " + tag]
    files = []
    size = 0

    def flush():
        nonlocal size
        if not files:
            raise ValueError("Empty package")
        tmp = output / "writing"
        with zipfile.ZipFile(tmp, "w") as archive:
            for path in files:
                # A stable timestamp keeps hashes independent of checkout time.
                entry = zipfile.ZipInfo(path.relative_to(root).as_posix())
                entry.create_system = 0
                archive.writestr(entry, path.read_bytes(), zipfile.ZIP_DEFLATED, 2)
        with tmp.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        manifest.append(f"{digest} {tmp.stat().st_size} {size}")
        tmp.rename(output / (digest + ".svpack"))
        files.clear()
        size = 0

    for group in GROUPS:
        for name in group:
            item = root / name
            paths = [item] if item.is_file() else sorted(p for p in item.rglob("*") if p.is_file())
            if not paths:
                raise ValueError(f"No files at {name}")
            for path in paths:
                length = path.stat().st_size
                if files and size + length > limit:
                    flush()
                size += length
                files.append(path)
        flush()
    (output / MANIFEST).write_bytes(("\n".join(manifest) + "\n").encode("ascii"))
    print(f"{len(manifest) - 1} packages, {sum(p.stat().st_size for p in output.iterdir()):,} bytes")


if __name__ == "__main__":
    package(ROOT, Path(sys.argv[1]), sys.argv[2])

"""Package a static web root. The Windows launcher lives on GitHub Releases."""
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

site = Path(__file__).resolve().parent
sys.path.insert(0, str(site.parent / "tools"))
from build_manual import script
from download.pack import SITE


def package(output):
    with ZipFile(output, "w", ZIP_DEFLATED) as archive:
        for name in SITE:
            if name == "manual-data.js":
                archive.writestr(name, script(packaged=True))
                continue
            item = site / name
            paths = [item] if item.is_file() else sorted(p for p in item.rglob("*") if p.is_file())
            if not paths:
                raise ValueError(f"No files at {name}")
            for path in paths:
                archive.write(path, path.relative_to(site))


if __name__ == "__main__":
    package(sys.argv[1])

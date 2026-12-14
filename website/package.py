"""Package a static web root. The Windows launcher lives on GitHub Releases."""
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

site = Path(__file__).resolve().parent


def package(output):
    files = [site / name for name in ("index.html", "mark.svg", "site.css", "site.js")]
    for folder in ("fonts", "media"):
        files.extend(sorted((site / folder).glob("*.*")))
    with ZipFile(output, "w", ZIP_DEFLATED) as archive:
        for path in files:
            archive.write(path, path.relative_to(site))


if __name__ == "__main__":
    package(sys.argv[1])

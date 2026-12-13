"""Package the source launcher and, optionally, a static web root."""
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

site = Path(__file__).resolve().parent
launcher = site / "download" / "Solvane-Alpha-Windows.zip"


def package():
    # Build the same Windows archive regardless of checkout line endings or dates.
    with ZipFile(launcher, "w") as archive:
        for name in ("Play Solvane.bat", "README.txt"):
            data = (launcher.parent / name).read_text(encoding="ascii")
            archive.writestr(ZipInfo(name), data.replace("\n", "\r\n"), ZIP_DEFLATED)

    if len(sys.argv) > 1:
        files = [site / name for name in ("index.html", "mark.svg", "site.css", "site.js")]
        files.append(launcher)
        for folder in ("fonts", "media"):
            files.extend(sorted((site / folder).glob("*.*")))
        with ZipFile(sys.argv[1], "w", ZIP_DEFLATED) as archive:
            for path in files:
                archive.write(path, path.relative_to(site))


if __name__ == "__main__":
    package()

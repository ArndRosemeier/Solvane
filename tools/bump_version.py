"""Where Solvane's version stands: the newest entry of CHANGELOG.md, and VERSION beside it.

Nobody runs this. `tools/merge.py` gives the version at the merge (one entry, 0.001 up) and calls
`release`; `tools/check.py` asks `fault`.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def newest(text: str) -> str | None:
    """The version of the newest entry; a branch's own `## next` has none yet."""
    found = re.search(r"^## (?!next\b)(\S+)", text, re.MULTILINE)
    return found and found[1]


def release(text: str) -> None:
    """Writes the changelog and the version it names."""
    version = newest(text)
    if version is None:
        raise ValueError("CHANGELOG.md has no version")
    (ROOT / "CHANGELOG.md").write_bytes(text.encode("utf-8"))
    (ROOT / "VERSION").write_bytes(f"{version}\n".encode("utf-8"))


def fault() -> str | None:
    """Why `VERSION` is not the newest entry of the changelog (0.962 went to main with an empty one)."""
    version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    named = newest((ROOT / "CHANGELOG.md").read_text(encoding="utf-8"))
    return None if version == named else f"VERSION says {version!r}, the newest entry of CHANGELOG.md {named!r}"

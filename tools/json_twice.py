#!/usr/bin/env python3
"""Finds a key that stands twice in one object of a data file, which JSON allows and the game reads as the
last of the two: the first is then lost without a word. It happens when two agents add a line each.

    python3 tools/json_twice.py        # part of tools/check.py and of the merge (a few seconds, no build)
"""

import json
import sys
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"


def twice(path: Path) -> list[str]:
    found = []

    def look(pairs):
        seen = set()
        for key, _ in pairs:
            if key in seen:
                found.append(key)
            seen.add(key)
        return dict(pairs)

    json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=look)
    return found


def main() -> int:
    bad = 0
    for path in sorted(DATA.rglob("*.json")):
        for key in twice(path):
            print(f'{path.relative_to(DATA.parent)}: "{key}" stands twice in one object; only the last one counts')
            bad += 1
    if not bad:
        print("no key stands twice in the data files")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

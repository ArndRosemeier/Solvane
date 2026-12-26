#!/usr/bin/env python3
"""Rewrite what one still walks through from what the slow tests print.

    cargo test ... walked_through -- --ignored --nocapture | tee out.txt
    python3 tools/walk_through_known.py out.txt [more.txt ...]

Each line `<scene>/<place>: <n> walked through ... of <thing>` counts. For a kind of scene
found in the files the table is made anew, so run all of its places: a thing keeps the most
spots it has in one place. A number may only go down: a thing that is new or has more spots
is refused (give it a body, or say `World::set_passable` where it gives way on purpose).
`--first` takes everything, for a kind of scene that has never been looked at.
"""

import json
import re
import sys
from pathlib import Path

TABLE = Path(__file__).resolve().parent.parent / "game/src/faults/walked_through.json"
LINE = re.compile(r"^(?:test \S+ \.\.\. )?([^/]+)/.*?: (\d+) walked through .* of (.+)$")


def main() -> int:
    first = "--first" in sys.argv
    files = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not files:
        print(__doc__)
        return 2
    known = json.loads(TABLE.read_text())
    seen: dict[str, dict[str, int]] = {}
    for name in files:
        for line in Path(name).read_text().splitlines():
            if m := LINE.match(line):
                things = seen.setdefault(m[1], {})
                things[m[3]] = max(things.get(m[3], 0), int(m[2]))
    refused = 0
    for scene, things in seen.items():
        for thing, spots in things.items():
            most = known.get(scene, {}).get(thing, 0)
            if spots > most and not first:
                print(f"{scene}: {spots} spots of {thing}, {most} known")
                refused += 1
    if refused:
        return 1
    known.update({scene: dict(sorted(things.items())) for scene, things in seen.items()})
    TABLE.write_text(json.dumps(dict(sorted(known.items())), indent=2) + "\n")
    for scene, things in sorted(known.items()):
        print(f"{scene}: {len(things)} things")
    return 0


if __name__ == "__main__":
    sys.exit(main())

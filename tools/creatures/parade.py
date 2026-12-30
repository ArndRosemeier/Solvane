#!/usr/bin/env python3
"""Stands bestiary creatures in rows for a look in the game: rewrites `data/encounters/suncoast_patch.json` so the
Suncoast patch's hand camps are rows of the given creatures (7 a row, 5 m apart, facing south), at
the four spots the patch's own camps use. For a shot only: never commit the rewritten file.

    python tools/creatures/parade.py cliff_harpy feral_dog ...      (up to 28)
    SOLVANE_CAMP=parade_1:0,24,4  ->  the first row from the south, 24 m off, 4 m up

Each creature stands at the middle of its level band."""
from __future__ import annotations

import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPOTS = [[-158.0, 6.0], [-120.0, 34.0], [-92.0, 62.0], [-150.0, -5.0]]


def main(kinds: list[str]) -> None:
    files = [ROOT / "data/bestiary.json", *sorted((ROOT / "data/bestiary").glob("*.json"))]
    best = {c["id"]: c for f in files for c in json.loads(f.read_text(encoding="utf-8"))["creatures"]}
    unknown = [k for k in kinds if k not in best]
    if unknown or not 0 < len(kinds) <= 28:
        raise SystemExit(f"give 1..28 bestiary creatures; unknown: {unknown}")
    path = ROOT / "data/encounters/suncoast_patch.json"
    enc = json.loads(path.read_text(encoding="utf-8"))
    camps = []
    for i in range(0, len(kinds), 7):
        row = kinds[i:i + 7]
        camps.append({
            "id": f"parade_{i // 7 + 1}", "name": "Parade", "at": SPOTS[i // 7],
            "mobs": [{"creature": k, "level": sum(best[k]["levels"]) // 2,
                      "at": [(j - (len(row) - 1) / 2) * 5.0, 0.0], "yaw_deg": 0.0} for j, k in enumerate(row)],
        })
    enc["camps"] = camps
    path.write_text(json.dumps(enc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("\n".join(f"{c['id']}: {', '.join(m['creature'] for m in c['mobs'])}" for c in camps))


if __name__ == "__main__":
    main(sys.argv[1:])

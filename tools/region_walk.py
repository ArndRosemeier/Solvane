"""Walks through regions of the open land and says what they bring.

    python3 tools/region_walk.py <region> [--density low|normal|high] [--class <class>] [--people <people>] [--level <n>]
    python3 tools/region_walk.py all [the same switches]     one line for each region, about ten minutes

Builds the game (release) if it has to and runs `solvane --region-walk`, which walks through the
world of the standalone server, without a window. How to read the page: docs/overland/WALKS.md.
"""
import json
import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
GAME = ["cargo", "run", "--release", "-q", "-p", "solvane_game", "--bin", "solvane", "--"]
# Each run builds a world of its own (about 2 GB).
AT_ONCE = 4


def every_region(switches: list[str]) -> int:
    regions = [r["id"] for r in json.loads((REPO / "data/world/veridia/map.json").read_text(encoding="utf-8"))["regions"]]
    lanes = min(AT_ONCE, os.cpu_count() or 1)
    runs = [
        subprocess.Popen(GAME + ["--region-walk", ",".join(regions[k::lanes]), "--line", *switches], cwd=REPO, stdout=subprocess.PIPE, text=True)
        for k in range(lanes)
    ]
    # The lines come in the order they were asked for, below the head of the table.
    lines: dict[str, str] = {}
    head: list[str] = []
    failed = 0
    for k, run in enumerate(runs):
        out = run.communicate()[0].splitlines()
        failed |= run.returncode
        start = next((i for i, line in enumerate(out) if line.startswith("region ")), len(out))
        head = head or out[start:start + 2]
        lines.update(zip(regions[k::lanes], (line for line in out[start + 2:] if not line.startswith("("))))
    print("\n".join(head + [lines.get(r, f"{r}: no answer") for r in regions]))
    return failed


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    if sys.argv[1] == "all":
        built = subprocess.run(["cargo", "build", "--release", "-q", "-p", "solvane_game", "--bin", "solvane"], cwd=REPO)
        return built.returncode or every_region(sys.argv[2:])
    return subprocess.run(GAME + ["--region-walk", *sys.argv[1:]], cwd=REPO).returncode


if __name__ == "__main__":
    sys.exit(main())

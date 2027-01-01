#!/usr/bin/env python3
"""Every class's damage against one ordinary enemy of its own level, beside what Arnd wants.

    cargo build --release -p solvane_sim --bin combat-sim
    python3 -B tools/class_damage.py [--runs 60] [class ...]

The simulator plays each class's `rotation`, and some of them hoard power while others spend it
freely. So each class is played three times, with its "only while power is above" conditions as
they are, at a third and gone, and the best counts. Summoned pets count in full, charms not at
all: a lasting charm is worth about 7% to the Bard (counted half) and 5% to the Druid (a quarter).
1.0 is the median of the fourteen at each level. Takes about a minute.
"""
import argparse, json, pathlib, re, shutil, statistics, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parent.parent
LEVELS = (5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60)
THRIFT = (1, 0.3, 0)
# Arnd, 2027-01-01 (systems/COMBAT.md, "How much each class hurts").
WANTED = {
    "wizard": 1.25, "rogue": 1.25, "magician": 1.15, "monk": 1.1, "ranger": 1.1,
    "necromancer": 1.05, "druid": 1.0, "shaman": 1.0, "warrior": 0.85, "enchanter": 0.85,
    "bard": 0.8, "shadowknight": 0.75, "paladin": 0.7, "cleric": 0.7,
}


def loosen(node, share):
    """Scales every "only while power is above" condition."""
    if isinstance(node, dict):
        if node.get("if") == "self_resource_pct_above":
            node["pct"] = round(node["pct"] * share, 3)
        for v in node.values():
            loosen(v, share)
    elif isinstance(node, list):
        for v in node:
            loosen(v, share)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("classes", nargs="*")
    args.add_argument("--runs", default="60")
    args = args.parse_args()
    sim = ROOT / "target/release/combat-sim"
    with tempfile.TemporaryDirectory() as tmp:
        for share in THRIFT:
            copy = pathlib.Path(tmp) / str(share)
            shutil.copytree(ROOT / "data", copy)
            for path in (copy / "classes").glob("*.json"):
                c = json.loads(path.read_text(encoding="utf8"))
                loosen(c["rotation"], share)
                path.write_text(json.dumps(c), encoding="utf8")

        def dps(job):
            cls, level, share = job
            out = subprocess.run(
                [sim, "--class", cls, "--level", str(level), "--runs", args.runs,
                 "--data", f"{tmp}/{share}"], capture_output=True, text=True, check=True).stdout
            return float(re.search(r"DPS ([\d.]+)", out)[1])

        jobs = [(c, l, s) for c in WANTED for l in LEVELS for s in THRIFT]
        with ThreadPoolExecutor() as pool:
            found = dict(zip(jobs, pool.map(dps, jobs)))
    best = {(c, l): max(found[c, l, s] for s in THRIFT) for c in WANTED for l in LEVELS}
    middle = {l: statistics.median(best[c, l] for c in WANTED) for l in LEVELS}
    print(f"{'':13}{'wanted':>7}{'is':>6}  damage per second at level " + " ".join(map(str, LEVELS)))
    for c in args.classes or WANTED:
        share = statistics.mean(best[c, l] / middle[l] for l in LEVELS[1:])
        print(f"{c:13}{WANTED[c]:7.2f}{share:6.2f}  " + " ".join(f"{best[c, l]:4.0f}" for l in LEVELS))


if __name__ == "__main__":
    main()

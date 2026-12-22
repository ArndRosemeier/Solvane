#!/usr/bin/env python3
"""Sums up what the look sweep found (`SOLVANE_DEMO=look`, game/src/look_sweep.rs).

    python3 tools/look_sweep.py look-sweep [more folders ...] [--top 40]

One thing seen from several places counts once. Things alike (same size,
or same two colours) are told together, with a few of the spots they are at.
"""

import argparse
import json
from collections import defaultdict
from pathlib import Path


def alike(kind, f):
    if kind == "behind":
        return (f["color"], f["of"].split(" around")[0] if f["of"].startswith("LOD") else f["of"])
    if kind == "hanging":
        return ("x".join(f"{v:.1f}" for v in sorted(f["size"])), f["triangles"])
    return tuple(sorted(f["colors"]))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folders", nargs="+", type=Path)
    ap.add_argument("--top", type=int, default=40)
    args = ap.parse_args()
    places = [json.loads(line) for d in args.folders for line in (d / "found.jsonl").read_text().splitlines()]
    for p in places:
        flags = "" if p["ready"] else "  NEVER LOADED"
        if abs(p["feet"][1] - p["ground"]) > 0.5:
            flags += f"  feet {p['feet'][1] - p['ground']:+.1f} m off the ground"
        if p.get("eyes", 60) < 12:
            flags += f"  only {p['eyes']} eyes: nothing seen from behind means nothing"
        if p["notes"]:
            flags += "  " + " | ".join(p["notes"])
        print(f"{p['place']:<48} {p['flickering']:>5} flicker {p['hanging']:>5} hang {p.get('behind', 0):>5} behind{flags}")
    for kind, key in (("flickering", "spots"), ("hanging", "islands"), ("behind", "backs")):
        seen, groups = set(), defaultdict(list)
        for p in places:
            for f in p.get(key, []):
                # The same thing, seen from the next place.
                spot = tuple(round(v) for v in f["at"]) + alike(kind, f)
                if spot not in seen:
                    seen.add(spot)
                    groups[alike(kind, f)].append((p["place"], f))
        weight = {"flickering": lambda f: f["area"], "hanging": lambda f: max(f["size"]), "behind": lambda f: f["share"]}[kind]
        order = sorted(groups.items(), key=lambda g: -sum(weight(f) for _, f in g[1]))
        print(f"\n{kind}: {len(seen)} in {len(groups)} kinds")
        for what, found in order[: args.top]:
            found.sort(key=lambda x: -weight(x[1]))
            place, f = found[0]
            where = sorted({p for p, _ in found})
            print(f"\n  {len(found)} x {' '.join(map(str, what))}  in {', '.join(where[:5])}{' ...' if len(where) > 5 else ''}")
            for place, f in found[:3]:
                at = " ".join(f"{v:.1f}" for v in f["at"])
                if kind == "flickering":
                    print(f"      {f['area']:.2f} m2, gap {f['gap'] * 1000:.1f} mm at {at} facing {f['facing']}: {' / '.join(f['of'])}")
                elif kind == "behind":
                    eye = " ".join(f"{v:.1f}" for v in f["eye"])
                    print(f"      {f['share'] * 100:.1f} % of the view at {at} from {eye}, seen by {f['eyes']} eyes: {f['of']}")
                else:
                    near = "nothing near" if f["nearest"] is None else f"{f['nearest']:.2f} m off"
                    drop = "no ground" if f["drop"] is None else f"{f['drop']:.2f} m up"
                    print(f"      {f['size']} {near}, {drop} at {at}: {' + '.join(f['of'])}")


if __name__ == "__main__":
    main()

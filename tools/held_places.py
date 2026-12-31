#!/usr/bin/env python3
"""Which places of a region could change hands (docs/overland/holders.md).

    python3 tools/held_places.py                    every region, one line each
    python3 tools/held_places.py <region id>        its places, and who could hold them

It reads the data files alone (a second). Who really fits a spot, by its level and
slope, only the plan knows: it says so when the game loads, and
`cargo test -p solvane_game --test world_life places_that_change -- --ignored --nocapture`
prints the result.
"""
import json
import sys
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"
WORLD = DATA / "world" / "veridia"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def folder(path):
    return {p.stem: read(p) for p in sorted(path.glob("*.json"))}


def inside(at, ring):
    x, z = at
    hit = False
    for (ax, az), (bx, bz) in zip(ring, ring[1:] + ring[:1]):
        if (az > z) != (bz > z) and x < (bx - ax) * (z - az) / (bz - az) + ax:
            hit = not hit
    return hit


class Land:
    def __init__(self):
        self.map = read(WORLD / "map.json")
        self.lives = folder(WORLD / "regions")
        self.story = read(WORLD / "story_life.json")["pockets"]
        self.pockets = read(WORLD / "pockets.json")["pockets"]
        self.recipes = folder(DATA / "areas" / "camps")
        self.habitats = folder(DATA / "areas" / "habitats")
        beasts = read(DATA / "bestiary.json")["creatures"]
        for more in folder(DATA / "bestiary").values():
            beasts += more.get("creatures", [])
        self.beasts = {b["id"]: b for b in beasts}
        self.rares = {(r["region"], r["recipe"]) for r in read(WORLD / "rares.json")["rares"]}

    def region_of(self, at):
        # (The first that holds it. A blended border is good enough here.)
        return next((r["id"] for r in self.map["regions"] if any(inside(at, o) for o in r["outline"])), None)

    def could_hold(self, region):
        """Recipes without a site or a road whose people all live in this region, at its levels."""
        low, high = region["levels"]
        for rid, recipe in self.recipes.items():
            if recipe.get("site") or recipe.get("patrol", {}).get("road"):
                continue
            kinds = [self.beasts.get(m["creature"]) for m in recipe["mobs"]]
            if all(k and region["id"] in k["where"] and k["levels"][0] <= high and k["levels"][1] >= low for k in kinds):
                yield rid

    def hours(self, recipe):
        return "/".join(self.habitats.get(recipe, {}).get("active", ["always"]))

    def alike(self, region):
        """Pocket kinds of the region with two or more recipes that like to live there."""
        fit = list(self.could_hold(region))
        for kind in self.lives.get(region["id"], {}).get("pockets", {}):
            likes = {r: self.habitats[r]["homes"].get(kind, 0) for r in fit if r in self.habitats}
            yield kind, sorted((r for r in likes if likes[r] >= 0.3), key=lambda r: -likes[r])

    def places(self, region):
        """Every named place in the open and who lives there now, always the same."""
        rid = region["id"]
        at = {}
        for a in self.lives.get(rid, {}).get("at_places", []):
            at.setdefault(a["place"], []).append(a["recipe"])
        for p in self.map["places"]:
            if p["region"] == rid and p["kind"] in ("landmark", "camp", "hand_area", "star_circle"):
                yield p["id"], p["name"], p["kind"], at.get(p["id"], [])
        for p in self.pockets:
            if self.region_of(p["at"]) == rid:
                yield p["id"], p["name"], "story pocket", [x["recipe"] for x in self.story.get(p["id"], [])]


def show(land, region):
    rid = region["id"]
    life = land.lives.get(rid, {})
    print(f"{region['name']} ({rid}), levels {region['levels'][0]} to {region['levels'][1]}")
    print("\nChanges hands already:")
    for h in life.get("holders", []):
        who = ", ".join(w.get("recipe", "its own people") for w in h["who"])
        print(f"  {h.get('place') or h['kind'] + ' (at most ' + str(h['most']) + ')'}: {who}")
    if not life.get("holders"):
        print("  nothing")
    print("\nNamed places, with those who are always there now:")
    for pid, name, kind, who in land.places(region):
        named = " (a named rare may need them: the plan says so when it finds no other home)" if any((rid, w) in land.rares for w in who) else ""
        print(f"  {pid}: {name}, {kind}; {', '.join(sorted(set(who))) or 'nobody'}{named}")
    print("\nKinds of small places, with those who like them:")
    for kind, who in land.alike(region):
        print(f"  {kind}: {', '.join(f'{r} ({land.hours(r)})' for r in who) or 'nobody'}")
    print("\nCould live in this region (recipe, hours):")
    print("  " + ", ".join(f"{r} ({land.hours(r)})" for r in land.could_hold(region)))


def main(args):
    land = Land()
    regions = {r["id"]: r for r in land.map["regions"]}
    if args:
        if args[0] not in regions:
            sys.exit(f"no region {args[0]}; there are {', '.join(regions)}")
        return show(land, regions[args[0]])
    print("held: entries in `holders`; empty: named places where nobody lives; same: where it is always the same people;")
    print("kinds: small places that two or more groups of the region like\n")
    for rid, r in regions.items():
        places = list(land.places(r))
        empty = [p[0] for p in places if not p[3]]
        kinds = [k for k, who in land.alike(r) if len(who) >= 2]
        held = len(land.lives.get(rid, {}).get("holders", []))
        print(f"{rid}: held {held}; empty {len(empty)}; same {len(places) - len(empty)}; kinds {', '.join(kinds) or 'none'}")


if __name__ == "__main__":
    main(sys.argv[1:])

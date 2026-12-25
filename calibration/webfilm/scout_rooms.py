"""Writes scout_rooms.json: the two largest chambers of every dungeon from four sides, and the war fronts."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[2]


def key(eye, look, fov=62):
    return dict(eye=[round(v, 1) for v in eye], look=[round(v, 1) for v in look], fov=fov)


scenes = []
for path in sorted((root / "data/dungeons").glob("*.json")):
    dungeon = json.loads(path.read_text())
    pieces = dungeon["pieces"]
    rooms = pieces["rooms"] if isinstance(pieces, dict) else pieces
    rooms = [r for r in rooms if len(r.get("size", [])) == 3 and "at" in r and "to" not in r]
    rooms.sort(key=lambda r: r["size"][0] * r["size"][2], reverse=True)
    for room in rooms[:2]:
        x, height, z = room["size"]
        up = min(height * .4, 4.5)
        scenes.append(dict(name=dungeon["id"] + "-" + room["id"], at=dungeon["id"] + "/" + room["id"], hour=13,
                           still=True, under_land=True, settle=1, keys=[
                               key([0, up, -z * .72], [0, up * .8, z * .4]), key([x * .72, up, 0], [-x * .4, up * .8, 0]),
                               key([0, up, z * .72], [0, up * .8, -z * .4]), key([-x * .72, up, 0], [x * .4, up * .8, 0])]))

places = {p["id"]: p for p in json.loads((root / "data/world/veridia/map.json").read_text())["places"]}
for war in json.loads((root / "data/world/veridia/fronts.json").read_text())["wars"]:
    for stretch in war["stretches"][-2:]:
        (ax, az), (bx, bz) = (places[c]["at"] for c in stretch["camps"])
        length = ((bx - ax) ** 2 + (bz - az) ** 2) ** .5
        side = [(bz - az) / length, -(bx - ax) / length]
        scenes.append(dict(name="front-" + stretch["id"], at=[(ax + bx) / 2, (az + bz) / 2], hour=16.8, weather="clear", still=True,
                           settle=14, keys=[key([s * side[0] * r, h, s * side[1] * r], [0, 1.5, 0], 50)
                                            for s, r, h in ((1, 14, 2.2), (-1, 14, 2.2), (1, 34, 9))]))
(Path(__file__).parent / "scout_rooms.json").write_text(json.dumps(dict(scenes=scenes), indent=1))
print(len(scenes), "scenes", sum(len(s["keys"]) for s in scenes), "stills")

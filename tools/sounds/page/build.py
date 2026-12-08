#!/usr/bin/env python3
"""Build the listening page for the game's sound effects.

  python3 tools/sounds/page/build.py <out dir>

Writes <out dir>/index.html, sounds.json and snd/: one MP3 per set with its
variants one after the other (0.25 s of silence between), and one MP3 per
loop. The page plays them the way the game would (the set's volume and pitch
range from data/sounds.json) and lets a listener mark the bad ones.
Needs ffmpeg and numpy. Publish the folder as an artifact.
"""
import json
import os
import shutil
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
SOUNDS = os.path.join(ROOT, "assets", "sounds")
RATE = 44100
GAP_S = 0.25

FOLDERS = [
    ("combat", "Combat", "Swings, blows by weapon and by what they land on, blocks, parries, falls"),
    ("voice", "Voices", "The players' efforts and cries, and every creature family"),
    ("spell", "Spells", "Casting, impact and tick per damage type; statuses; channel loops"),
    ("step", "Footsteps", "Per ground, the armour that moves with a step, jumps and landings"),
    ("ui", "HUD", "Clicks, loot by rarity, coins, quests, errors"),
    ("animal", "Animals", "Farm stock, cats, songbirds, owls, frogs, crickets"),
    ("bed", "Beds", "The plain air of each place, under everything else: nothing in one may stand out (ambience/bed_<place>)"),
    ("ambience", "Places", "Things that sound where they stand (fires, forge, bell), work in town, drips"),
    ("portal", "Portals", "Calling a doorway, its hum, stepping through, travel nodes"),
]
# The bus each folder plays on in the game, for the page's "game levels".
# (Animals and the sounds of places are life round the player: ambience.)
BUS = {"ui": "ui", "ambience": "ambience", "bed": "ambience", "animal": "ambience"}


def decode(path, channels):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", str(channels), "-ar", str(RATE), "-"],
        check=True, capture_output=True,
    ).stdout
    return np.frombuffer(raw, dtype=np.float32).reshape(-1, channels)


def encode(x, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", str(x.shape[1]), "-ar", str(RATE), "-i", "-",
         "-c:a", "libmp3lame", "-q:a", "3", "-map_metadata", "-1", path],
        check=True, input=x.astype(np.float32).tobytes(),
    )


def uses(book):
    """Where each set is named in the book: {set: [path, ...]}."""
    out = {}

    def walk(node, path):
        if isinstance(node, dict):
            for k, v in node.items():
                walk(v, path + [k])
        elif isinstance(node, list):
            for v in node:
                walk(v, path)
        elif isinstance(node, str) and node in book["sets"]:
            out.setdefault(node, [])
            where = " ".join(p for p in path if p not in ("set", "loop", "spots", "calls", "tags"))
            if where not in out[node]:
                out[node].append(where)

    for k, v in book.items():
        if k not in ("sets", "note"):
            walk(v, [k])
    return out


def main():
    out = sys.argv[1]
    book = json.load(open(os.path.join(ROOT, "data", "sounds.json")))
    manifest = json.load(open(os.path.join(SOUNDS, "manifest.json")))
    files = manifest["files"]
    used = uses(book)
    if os.path.isdir(os.path.join(out, "snd")):
        shutil.rmtree(os.path.join(out, "snd"))
    os.makedirs(out, exist_ok=True)
    records = []
    for set_id, d in sorted(book["sets"].items()):
        folder = "bed" if set_id.startswith("ambience/bed_") else set_id.split("/")[0]
        rec = dict(id=set_id, folder=folder, volume=d["volume"], pitch=d.get("pitch", [0.96, 1.04]),
                   looped=bool(d.get("looped")), uses=used.get(set_id, []), sounds=[])
        if rec["looped"]:
            for i in range(1, d["n"] + 1):
                name = "%s_%d.ogg" % (set_id, i)
                m = files[name]
                x = decode(os.path.join(SOUNDS, name), 2)
                if np.abs(x[:, 0] - x[:, 1]).max() < 1e-4:
                    x = x[:, :1]
                encode(x, os.path.join(out, "snd", "%s_%d.mp3" % (set_id, i)))
                rec["sounds"].append(dict(name=name, file="snd/%s_%d.mp3" % (set_id, i), seconds=m["seconds"],
                                          rms=m["rms_db"], prompt=m["prompt"]))
        else:
            parts, at = [], 0.0
            for i in range(1, d["n"] + 1):
                name = "%s_%d.ogg" % (set_id, i)
                m = files[name]
                x = decode(os.path.join(SOUNDS, name), 1)
                rec["sounds"].append(dict(name=name, at=round(at, 4), seconds=round(len(x) / RATE, 4),
                                          rms=m["rms_db"], prompt=m["prompt"]))
                parts += [x, np.zeros((int(GAP_S * RATE), 1), dtype=np.float32)]
                at += len(x) / RATE + GAP_S
            rec["file"] = "snd/%s.mp3" % set_id
            encode(np.concatenate(parts), os.path.join(out, rec["file"]))
        records.append(rec)
    with open(os.path.join(out, "sounds.json"), "w") as f:
        # One array with a record per line.
        f.write("[\n" + ",\n".join(json.dumps(r, separators=(",", ":")) for r in records) + "\n]\n")
    page = open(os.path.join(HERE, "index.html")).read()
    page = page.replace("/*FOLDERS*/[]", json.dumps([dict(id=a, title=b, about=c) for a, b, c in FOLDERS]))
    page = page.replace("/*MIX*/{}", json.dumps(dict(mix=book["mix"], bus=BUS, model=manifest["model"])))
    with open(os.path.join(out, "index.html"), "w") as f:
        f.write(page)
    n = sum(len(r["sounds"]) for r in records)
    size = sum(os.path.getsize(os.path.join(dp, fn)) for dp, _, fns in os.walk(out) for fn in fns)
    print("%d sets, %d sounds, %d files, %.1f MB" % (len(records), n, sum(len(fns) for _, _, fns in os.walk(out)), size / 1e6))


if __name__ == "__main__":
    main()

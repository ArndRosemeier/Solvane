#!/usr/bin/env python3
"""Keep walks, trots and runs in their place: some library clips carry the animal along (its root
joint goes ahead) and start again from the back, which in the game, where the program moves the
animal, looks like a jump back at every round. This holds the root joint of the clips named under
`"stay"` in `animals.json` where the animal's idle clip has it, in the converted files themselves and
in their coats (`coats.json`).

    python tools/animals/stay.py        after convert.mjs, before coats.py

Run from the Solvane folder. A second run changes nothing. The slow test
`no_walk_or_run_carries_its_body_away` (game) fails when a clip the game plays still travels."""
from __future__ import annotations

import json
import sys

import numpy as np

from coats import ASSETS, HERE, read_glb, write_glb


def track(doc: dict, clip: dict, joint: int) -> dict | None:
    """The accessor of the joint's places in this clip."""
    for ch in clip["channels"]:
        if ch["target"].get("node") == joint and ch["target"]["path"] == "translation":
            return doc["accessors"][clip["samplers"][ch["sampler"]]["output"]]
    return None


def keys(doc: dict, binary: bytearray, acc: dict) -> np.ndarray:
    view = doc["bufferViews"][acc["bufferView"]]
    if acc["componentType"] != 5126 or view.get("byteStride", 12) != 12:
        raise SystemExit("the keys are not plain floats: convert the animal first")
    at = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    return np.frombuffer(binary, np.float32, acc["count"] * 3, at).reshape(-1, 3)


def hold(name: str, clips: list[str]) -> None:
    path = ASSETS / f"{name}.glb"
    doc, binary = read_glb(path)
    root = next(i for i, n in enumerate(doc["nodes"]) if n.get("name", "").lower() in ("root", "rigroot"))
    by_name = {a["name"]: a for a in doc["animations"]}
    idle = track(doc, by_name["Idle"], root)
    place = keys(doc, binary, idle)[0].copy() if idle else doc["nodes"][root].get("translation", [0, 0, 0])
    changed = False
    for clip in clips:
        acc = track(doc, by_name[clip], root)
        if acc is None:
            raise SystemExit(f"{name}: {clip} does not move its root")
        at = keys(doc, binary, acc)
        if (at != place).any():
            print(f"{name}: {clip} went {np.linalg.norm(at[-1] - at[0]):.2f} m a round")
            at[:] = place
            changed = True
    if changed:
        write_glb(path, doc, binary)


def main() -> int:
    animals = json.loads((HERE / "animals.json").read_text())["animals"]
    coats = json.loads((HERE / "coats.json").read_text())["coats"]
    for name, entry in animals.items():
        for file in [name] + [c for c, e in coats.items() if e["from"] == f"{name}.glb"]:
            if entry.get("stay") and (ASSETS / f"{file}.glb").exists():
                hold(file, entry["stay"])
    return 0


if __name__ == "__main__":
    sys.exit(main())

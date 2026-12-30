#!/usr/bin/env python3
"""Give a generated cave a dungeon file of its own, so that somebody can rework it.

    python3 tools/own_cave.py silk_salt              # one starter hollow or delve
    python3 tools/own_cave.py silk_salt boiler_sink  # several: the land is loaded once

The starter hollows and the delves come out of a generator, from a line in data/world/veridia/hollows.json
or delves.json. This writes what the generator makes of it, as it stands in the world today:

    data/dungeons/<id>.json     its shape (and the plan of a delve: doors, stairs, chests, hazards)
    data/encounters/<id>.json   its people, with the ids their camps always had

and moves its line to the list "own" of the book. The place is the same as before, room for room, and its
id is the same, so quests, wonders, maps and saves find it. What to do then: docs/HOLLOWS.md.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from itertools import chain
from pathlib import Path

from fast_tests import FAST_BUILD

ROOT = Path(__file__).resolve().parent.parent
BOOKS = [ROOT / f"data/world/veridia/{name}.json" for name in ("hollows", "delves")]
WIDE = 150  # a list or an object that fits in this many characters stands on one line


def ask(where: str, ids: list[str]) -> list[str]:
    """Two lines for each cave: its shape and its camps, off the land or out of its own files."""
    cmd = ["cargo", "run", "--locked", "-q", "-p", "solvane_game", "--example", "own_cave",
           *chain.from_iterable(("--config", c) for c in FAST_BUILD), "--", where, *ids]
    lines = subprocess.run(cmd, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()
    return [line for line in lines if line.startswith(("{", "["))]


def lean(v):
    """Without what a file need not say: nothing, no, an empty list, the usual role. 270.0 is 270."""
    if isinstance(v, dict):
        usual = [None, False, "", []]
        return {k: lean(x) for k, x in v.items()
                if (k, x) == ("pillars", []) or not any(x is u or x == u != 0 for u in usual) and (k, x) != ("role", "folk")}
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return [lean(x) for x in v] if isinstance(v, list) else v


def text(v, deep: int = 0) -> str:
    """JSON for people: what is short stands on one line."""
    flat = json.dumps(v, ensure_ascii=False)
    if len(flat) + deep <= WIDE and deep or not isinstance(v, (dict, list)) or not v:
        return flat
    pad = " " * (deep + 1)
    if isinstance(v, dict):
        rows = [f"{pad}{json.dumps(k)}: {text(x, deep + 1)}" for k, x in v.items()]
        return "{\n" + ",\n".join(rows) + "\n" + " " * deep + "}"
    if all(isinstance(x, (int, float)) for x in v):
        return flat
    return "[\n" + ",\n".join(pad + text(x, deep + 1) for x in v) + "\n" + " " * deep + "]"


def leave(book: str, id: str) -> str | None:
    """The book with the line of `id` moved to its list "own", or None when it is not in it. All else keeps its layout."""
    at = book.index("[", book.index('"sites"')) + 1
    while True:
        at = re.compile(r"[\s,]*").match(book, at).end()
        if book[at] == "]":
            return None
        site, end = json.JSONDecoder().raw_decode(book, at)
        if site["id"] == id:
            break
        at = end
    tail = re.compile(r",\s*").match(book, end)
    rest = book[:at] + book[tail.end():] if tail else re.sub(r",\s*$", "", book[:at]) + book[end:]
    own = json.loads(rest)["own"] + [{"id": id, "at": site["at"]}]
    rows = ",\n".join("    " + json.dumps(o) for o in own)
    return re.sub(r'"own": \[.*?\n?\s*\](?=,\n\s*"sites")', lambda _: f'"own": [\n{rows}\n  ]', rest, count=1, flags=re.S)


def main(ids: list[str]) -> int:
    if not ids or any(i.startswith("-") for i in ids):
        print(__doc__)
        return 2
    books = {b: b.read_text(encoding="utf-8") for b in BOOKS}
    for id in ids:
        for b in BOOKS:
            changed = leave(books[b], id)
            if changed:
                books[b] = changed
                break
        else:
            print(f"own_cave: {id} is in neither book, or has a file of its own already")
            return 1
        for folder in ("dungeons", "encounters"):
            if (ROOT / f"data/{folder}/{id}.json").exists():
                print(f"own_cave: data/{folder}/{id}.json is there already")
                return 1
    before = ask("land", ids)
    for id, (shape, camps) in zip(ids, zip(before[::2], before[1::2])):
        (ROOT / f"data/dungeons/{id}.json").write_text(text(lean(json.loads(shape))) + "\n", encoding="utf-8")
        (ROOT / f"data/encounters/{id}.json").write_text(text({"camps": lean(json.loads(camps))}) + "\n", encoding="utf-8")
    for b, book in books.items():
        b.write_text(book, encoding="utf-8")
    # The game reads from the files what the generator made, to the last digit.
    after = ask("file", ids)
    odd = [id for i, id in enumerate(ids) if before[2 * i:2 * i + 2] != after[2 * i:2 * i + 2]]
    for id in odd:
        print(f"own_cave: {id} does not read back as it was made. Take the change back (git) and tell whoever keeps the tool")
    for id in sorted(set(ids) - set(odd)):
        print(f"own_cave: {id} has data/dungeons/{id}.json and data/encounters/{id}.json now, and is the same as before")
    return 1 if odd else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

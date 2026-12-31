"""Run with python3 -B tools/test_dungeon_queue.py: the queue of dungeons, with a stand-in for GitHub."""

import datetime as dt
import json
import unittest
from unittest.mock import patch

import dungeon_queue as q

TASKS = [{"id": i, "place": p, "name": i, "levels": [1, 2], "situation": ""} for i, p in (("a", "x"), ("b", "x"), ("c", "y"))]
START = dt.datetime.now(dt.timezone.utc) - dt.timedelta(days=3)


def said(*lines, ours="OWNER"):
    """Comments, each a line or (hours after the start, line)."""
    out = []
    for n, line in enumerate(lines):
        hours, text = line if isinstance(line, tuple) else (0, line)
        out.append({"id": n, "body": text + q.FOOT, "author_association": ours, "created_at": (START + dt.timedelta(hours=hours)).isoformat()})
    return out


def states(*lines, **kw):
    return {k: v["is"] for k, v in q.fold(TASKS, said(*lines, **kw))[1].items()}


class Queue(unittest.TestCase):
    def test_the_earlier_claim_has_it(self):
        _, s = q.fold(TASKS, said("queue: open all", "queue: claim a · one", "queue: claim a · two"))
        self.assertEqual(s["a"]["by"], "one")

    def test_two_parts_of_one_place_can_be_taken_side_by_side(self):
        self.assertEqual(states("queue: open all", "queue: claim a · one", "queue: claim b · two"), {"a": "taken", "b": "taken", "c": "free"})
        self.assertEqual(states("queue: open all", "queue: claim a · one", "queue: done a · PR 1", "queue: claim a · two")["a"], "done")

    def test_a_quiet_claim_can_be_taken_over_and_news_keeps_it(self):
        _, s = q.fold(TASKS, said("queue: open 1", "queue: claim a · one", (25, "queue: claim a · two")))
        self.assertEqual(s["a"]["by"], "two")
        _, s = q.fold(TASKS, said("queue: open 1", "queue: claim a · one", (20, "queue: news a · rooms are dug"), (25, "queue: claim a · two")))
        self.assertEqual(s["a"]["by"], "one")

    def test_a_closed_queue_and_strangers_change_nothing(self):
        self.assertEqual(states("queue: claim a · one")["a"], "free")
        self.assertEqual(states("queue: open 1", "queue: claim c · one")["c"], "free")
        self.assertEqual(states("queue: open all", "queue: claim a · one", ours="NONE")["a"], "free")

    def test_the_one_who_comes_second_takes_the_next(self):
        now = dt.datetime.now(dt.timezone.utc).isoformat()
        log = said("queue: open all")
        rival = {"id": 5, "body": "queue: claim a · rival", "author_association": "OWNER", "created_at": now}

        def api(path, method="GET", **fields):
            if method == "GET":
                return 200, list(log)
            if method == "DELETE":
                log[:] = [c for c in log if c["id"] != int(path.rsplit("/", 1)[1])]
                return 204, {}
            if rival not in log:
                log.append(rival)
            log.append({"id": 10 + len(log), "body": fields["body"], "author_association": "OWNER", "created_at": now})
            return 201, log[-1]

        with patch.object(q, "api", api):
            self.assertEqual(q.claim({"issue": 1, "tasks": TASKS}, "me")["id"], "b")
        self.assertEqual(len(log), 3)

    def test_the_list_is_in_order_and_names_every_dungeon(self):
        tasks = q.load()["tasks"]
        self.assertEqual(len({t["id"] for t in tasks}), len(tasks))
        self.assertEqual(len({t["situation"] for t in tasks}), len(tasks))
        levels = [t["levels"] for t in tasks[1:]]  # the first is the worked example
        self.assertEqual(levels, sorted(levels))
        data = q.ROOT / "data"
        read = lambda f: json.loads((data / f).read_text(encoding="utf-8"))
        known = {read(f"bestiary/{f.name}")["dungeon"]["id"] for f in (data / "bestiary").glob("*.json")} | {f.stem for f in (data / "dungeons").glob("*.json")}
        known |= {s["id"] for f in ("hollows", "delves") for s in read(f"world/veridia/{f}.json")["sites"]}
        part_of = {"thornwall_estate": "thornwall", "thornwall_undercroft": "thornwall", "duskhollow_undercroft": "duskhollow_keep", "saint_veyn_wards": "blighted_abbey_of_saint_veyn"}
        known = {part_of.get(i, i) for i in known}
        self.assertEqual(known, {t["place"] for t in tasks})

    def test_the_regions_are_in_order_and_all_there(self):
        tasks = q.load("regions")["tasks"]
        self.assertEqual(len({t["situation"] for t in tasks}), len(tasks))
        levels = [t["levels"] for t in tasks[1:]]  # the first is Cinderwick, where everybody starts
        self.assertEqual(levels, sorted(levels))
        self.assertEqual({t["id"] for t in tasks}, {f.stem for f in (q.ROOT / "data/world/veridia/regions").glob("*.json")})


if __name__ == "__main__":
    unittest.main()

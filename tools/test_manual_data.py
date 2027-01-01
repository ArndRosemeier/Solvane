"""Run with python3 -B tools/test_manual_data.py from the Solvane root."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from .manual_data import _status, manual_data
else:
    from manual_data import _status, manual_data


ROOT = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


class ManualDataTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.book = manual_data(ROOT)

    def test_triggered_effects_keep_order_and_repeated_kinds(self):
        hit = {"damage": {"type": "fire"}}
        proc = {"trigger": "on_struck", "effects": hit}
        status = {"id": "test", "procs": [proc]}
        self.assertEqual(_status(status), "When struck · Fire damage")
        proc["effects"] = [hit, {"heal": {}}, hit]
        self.assertEqual(_status(status), "When struck · Fire damage, Heal, Fire damage")

    def test_reference_matches_all_classes_and_abilities(self):
        classes = {row["id"]: row for row in self.book["classes"]}
        files = list((ROOT / "data/classes").glob("*.json"))
        self.assertTrue(files)
        self.assertEqual(len(classes), len(files))
        for path in files:
            source = read(path)
            spells = classes[source["id"]]["abilities"]
            ids = [a["id"] for a in spells]
            core = {a["id"] for a in source["abilities"]}
            self.assertEqual(len(ids), len(set(ids)))
            self.assertLessEqual(core, set(ids))
            self.assertLessEqual(set(ids), core | {u["id"] for u in source.get("utilities", [])})
            levels = [a["level"] for a in spells]
            self.assertEqual(levels, sorted(levels))
            for ability in spells:
                self.assertTrue(ability["effects"], ability["id"])
                self.assertTrue(ability["cost"], ability["id"])
                self.assertLessEqual(ability["level"], self.book["level_cap"])

    def test_companions_and_new_characters_have_real_towns(self):
        world = ROOT / "data/world/veridia"
        starts = read(world / "starts.json")
        places = {p["id"]: p["name"] for p in read(world / "map.json")["places"]}
        classes = {c["id"] for c in self.book["classes"]}
        for race in self.book["races"]:
            self.assertIn(race["id"], starts["peoples"])
            self.assertEqual(race["start"], places["cinderwick"])
            self.assertEqual(race["spot"], "market")
            self.assertTrue(set(race["classes"]) <= classes)
        elf = next(r for r in self.book["races"] if r["id"] == "elf")
        self.assertEqual(elf["homelands"], [places["sylvaris"]])
        for calling in self.book["classes"]:
            master, = [t for t in calling["teachers"] if t["town"] == places["cinderwick"]]
            self.assertTrue(master["post"])
        raw = {p["name"]: p for p in read(world / "companions.json")}
        people = {p["id"]: p for p in read(world / "quests.json")["people"]}
        self.assertEqual(len(raw), len(self.book["companions"]))
        for recruit in self.book["companions"]:
            row = raw[recruit["name"]]
            self.assertIn(recruit["class"], classes)
            if "outpost" in row:
                self.assertFalse(recruit["trainer"])
                self.assertEqual(recruit["location"], places[row["outpost"]])
            else:
                mentor = people[row["trainer"]]
                self.assertEqual(recruit["trainer"], mentor["name"])
                self.assertEqual(recruit["location"], places[mentor["town"]])

    def test_new_build_tracks_rebalanced_content(self):
        # A tiny temporary checkout avoids mutating real assets or pinning
        # any test to the exact balance of a given release.
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "VERSION").write_text("test\n", encoding="utf-8")
            for name in (
                "character", "progression", "session", "death", "races", "ui", "augments", "loot",
                "looks/peoples", "services", "world/veridia/hollows", "world/veridia/delves",
                "world/veridia/starter_rings", "world/veridia/knowledge", "economy",
                "world/veridia/starts", "world/veridia/map", "world/veridia/quests",
                "world/veridia/companions", "combat", "mobs", "classes/warrior", "world", "veterans", "utility_tags",
            ):
                target = Path("data") / (name + ".json")
                row = read(ROOT / target)
                if name == "session":
                    row["party"]["companion_return_s"] = 777
                elif name == "world":
                    row["bind"]["home_stone"]["rest_s"] = 1234
                elif name == "ui":
                    row["controls"]["keyboard_mouse"]["talk"] = ["Speak", "V"]
                elif name == "combat":
                    row["difficulty"]["test"] = {"recovery": 0.123}
                elif name == "veterans":
                    row["chance"] = 0.0456
                elif name == "classes/warrior":
                    row["abilities"] = [{
                        "id": "test", "name": "Test", "level": 9,
                        "costs": [{"resource": "mana", "amount": 333}],
                        "effects": {"damage": {"type": "fire"}, "interrupt": True},
                        "cooldown": 17,
                    }]
                    row["utilities"] = [
                        {"id": key, "name": key, "level": 7, "kind": "buff",
                         "status": {"id": key, "tags": [tag]}}
                        for key, tag in [("new", "buff"), ("test", "buff"), ("future", "unimplemented")]
                    ]
                (root / target).parent.mkdir(parents=True, exist_ok=True)
                (root / target).write_text(json.dumps(row), encoding="utf-8")
            (root / "data/dungeons").mkdir()
            for kind in ("hollows", "delves"):
                for own in read(ROOT / f"data/world/veridia/{kind}.json")["own"]:
                    name = f"data/dungeons/{own['id']}.json"
                    (root / name).write_text((ROOT / name).read_text(encoding="utf-8"), encoding="utf-8")
            book = manual_data(root)
            self.assertEqual(book["version"], "test")
            self.assertEqual(book["keys"]["talk"], ["Speak", "V"])
            self.assertEqual(book["party"]["companion_return_s"], 777)
            self.assertEqual(book["home_stone"]["rest_s"], 1234)
            self.assertEqual(book["difficulty"][-1]["recovery"], 0.123)
            self.assertEqual(book["veterans"]["chance"], 0.0456)
            self.assertEqual(book["difficulty"][-1]["hp"], 1)
            self.assertEqual([a["id"] for a in book["classes"][0]["abilities"]], ["new", "test"])
            spell, = (a for a in book["classes"][0]["abilities"] if a["id"] == "test")
            self.assertEqual(spell["cooldown"], 17)
            self.assertNotIn("333", spell["cost"])
            self.assertEqual(spell["effects"], ["Fire damage", "Interrupt"])

    def test_treasure_guide_lists_the_eligible_finds(self):
        names = {a["name"] for a in read(ROOT / "data/loot.json")["aspects"]
                 if not a.get("signature")}
        self.assertEqual({a["name"] for a in self.book["treasure"]}, names)
        self.assertTrue(all(a["description"].strip() for a in self.book["treasure"]))

    def test_player_descriptions_exclude_working_notes(self):
        def check(value):
            if isinstance(value, dict):
                for key, child in value.items():
                    if key in ("text", "description") and isinstance(child, str):
                        self.assertNotRegex(child, r"(?i)simulator|\.json|\.rs\b|§|Arnd |GAPS |NAM-\d|modelled|power\.mob")
                    check(child)
            elif isinstance(value, list):
                for item in value:
                    check(item)

        for path in (ROOT / "data/classes").glob("*.json"):
            check(read(path))
        check(read(ROOT / "data/races.json"))
        check(read(ROOT / "data/combat.json")["difficulty"])

    def test_design_notes_do_not_leak_into_the_manual(self):
        text = json.dumps(self.book, allow_nan=False)
        self.assertNotRegex(text, r'\.json|NAM-\d+|GAPS |Arnd |"note":')


if __name__ == "__main__":
    unittest.main()

"""Read the player manual directly from the same data/ tree as Solvane.

Only expose player-facing fields. In particular, do not export design notes,
quest scripts or map coordinates. This is a reference, not a simulator.
"""
import json
from pathlib import Path
import re


def _caves(read, book: str):
    """The small caves of a book, those with a dungeon file of their own among them."""
    book = read(book)
    yield from book["sites"]
    for own in book["own"]:
        file = read("dungeons/" + own["id"])
        cave = file.get("hollow") or file.get("delve")
        if cave:
            yield {**cave, "id": file["id"], "name": file["name"], "town": file["place"]}


def _fields(row, *keys):
    return {key: row[key] for key in keys}


def _label(key):
    return key.replace("_", " ").capitalize()


def _resource(cost):
    parts = []
    if cost.get("amount"):
        parts.append(f"{cost['amount']:g}")
    if cost.get("pct_of_max"):
        parts.append(f"{cost['pct_of_max'] * 100:g}% max")
    resource = cost["resource"].replace("_", " ")
    return " + ".join(parts) + " " + ("HP" if resource == "hp" else resource)


def _price(cost):
    # Avoid a second implementation of Combat::cost_at in a static site.
    # Flat mana costs change with level and may include introductory discounts.
    # A share of the class's own pool (pct_of_base) grows with level too.
    if cost["resource"] == "mana" and (cost.get("amount") or cost.get("pct_of_base")):
        return "Mana · scales with level"
    return _resource(cost)


def _modifier(mod):
    stat = mod["stat"]
    if isinstance(stat, dict):
        name = "Resistance" if "resist" in stat else stat["attr"].upper()
    else:
        name = re.sub(r"(?i)\bhp\b", "HP", _label(stat.removesuffix("_pct")))
    return name + (" ↑" if mod["value"] > 0 else " ↓")


def _status(status):
    """Pick compact tags for a timed or maintained effect, including pulses."""
    labels = []
    if "cc" in status:
        labels.append(_label(status["cc"]))
    if "absorb" in status:
        labels.append("Absorb shield")
    if "no_spells" in status.get("tags", []):
        labels.append("No spells")
    # What the game holds hiding to: game/src/host_spells.rs `hiding`.
    tags = {status["id"], *status.get("tags", [])}
    if tags & {"stealth", "hidden", "camouflage"}:
        labels.append("Hidden until you run or act")
    elif "invisible" in tags:
        labels.append("Hidden at any speed until you act")
    elif "invisible_undead" in tags:
        labels.append("Hidden from the undead until you act")
    labels.extend(_modifier(mod) for mod in status.get("mods", []))
    if "periodic" in status:
        pulse = status["periodic"]
        kind = pulse["kind"]
        if kind == "damage":
            labels.append(_label(pulse["type"]) + " over time")
        elif kind == "heal":
            labels.append("Healing over time")
        elif kind == "resource":
            labels.append(_label(pulse["resource"]).replace("Hp", "HP") +
                          (" drain" if pulse["per_tick_pct"] < 0 else " recovery"))
        elif kind == "pulse" and not labels:
            labels.append("Pulse · " + ", ".join(_effects(pulse["effects"])))
    for proc in status.get("procs", []):
        trigger = "When struck" if proc["trigger"] == "on_struck" else _label(proc["trigger"])
        labels.append(trigger + " · " + ", ".join(_effects(proc["effects"])))
    label = ", ".join(dict.fromkeys(labels)) or _label(status["id"])
    if status.get("duration"):
        label += f" · {status['duration']:g} s"
    return label


def _effects(effects):
    """Readable effect tags, without estimating level- or gear-scaled outcomes."""
    if isinstance(effects, list):
        for part in effects:
            yield from _effects(part)
        return
    for kind, value in effects.items():
        if value is False or value is None:
            continue
        if kind == "damage":
            yield _label(value["type"]) + " damage"
            if value.get("lifesteal"):
                yield "Life steal"
        elif kind == "summon":
            yield "Summon " + value.replace("_", " ")
        elif kind == "statuses":
            yield from map(_status, value)
        elif kind == "threat":
            if value.get("taunt"):
                yield "Taunt"
            elif value.get("wipe"):
                yield "Chance to clear threat" if "wipe_chance" in value else "Clear threat"
            elif value.get("drop_pct"):
                yield "Reduce threat"
            else:
                yield "Increase threat"
        elif kind == "resources":
            for gain in value:
                yield "Restore " + _resource(gain)
        elif kind == "movement":
            for move, amount in value.items():
                if move == "self_move":
                    move = "advance" if amount > 0 else "retreat"
                yield _label(move)
        elif kind == "portal":
            yield "Portal · " + _label(value["network"])
        elif kind == "end_statuses":
            for status in value:
                yield "Ends " + status.replace("_", " ")
        else:
            yield {"switch": "Toggle", "quiet": "Pacify"}.get(kind, _label(kind))


def _requirement(rule):
    kind = rule["if"]
    if kind == "any":
        return " or ".join(map(_requirement, rule["of"]))
    if kind == "recent":
        return f"{rule['event']} within {rule['within']:g} s"
    if kind == "target_cast_ends_within":
        return f"target’s cast ends within {rule['s']:g} s"
    if kind.endswith("_hp_below"):
        who = "your" if kind.startswith("self") else "target’s"
        return f"{who} HP below {rule['pct'] * 100:g}%"
    if "tag" in rule:
        who = "you" if kind.startswith("self") else "target"
        verb = "with" if kind.endswith("_has") else "without"
        return f"{who} {verb} {rule['tag'].replace('_', ' ')}"
    return {"pet_present": "active pet", "pet_absent": "no active pet",
            "target_looks_away": "target facing away"}.get(kind, kind.replace("_", " "))


def _ability(row):
    # Serde defaults in rules/src/data.rs (Ability, TargetKind). Mana and
    # percentage costs are reference prices. The sheet resolves live costs.
    target = row.get("target", "enemy")
    if target == "self" and {"if": "pet_present"} in row.get("requires", []):
        target = "pet"
    costs = row.get("costs", [])
    tags = list(_effects(row["effects"]))
    if "aoe" in row:
        tags.append(f"Area · {row['aoe']['radius']:g} m")
    return {
        **_fields(row, "id", "name", "level"),
        "target": target,
        "description": row.get("description", ""),
        "type": "Spell" if row.get("spell") else "Skill",
        "moving": row.get("cast_while_moving", False),
        "requires": list(map(_requirement, row.get("requires", []))),
        "range": row.get("range") or None,
        "cast": row.get("cast", 0),
        "cooldown": row.get("cooldown", 0),
        "cost": ", ".join(map(_price, costs)) or "Free",
        "effects": tags,
    }


def _powers(row, working_tags):
    # This offline reference builds without Rust. Share the supported tags with
    # utility_spells.rs and test the ordered cards against Rules::powers_by_level.
    seen = {a["id"] for a in row["abilities"]}
    yield from map(_ability, row["abilities"])
    spell = any(pool["resource"] == "mana" for pool in row["pools"])
    for u in row.get("utilities", []):
        if u["id"] in seen:
            continue
        status = u.get("status")
        ally = False
        train = ((status or {}).get("pastime") or {}).get("kind") == "train"
        if u["kind"] == "travel" and u.get("uses") == "bind":
            effects = {"bind_travel": True}
            ally = u.get("party", False)
        elif status and (u["kind"] == "summon_food" or
                         (u["kind"] == "buff" and working_tags.issuperset(status.get("tags", [])))):
            effects = {"switch": status.get("toggle", False), "statuses": [status]}
        else:
            continue
        yield _ability({**u, "spell": spell, "target": "ally" if ally else "self",
                        "range": 30 if ally else 0, "requires": [] if train else [{"if": "out_of_combat"}],
                        "effects": effects})


def _class(row, working_tags):
    return {
        **_fields(row, "id", "name", "armor"),
        "weapon": row["weapon"]["style"],
        "pools": [pool["resource"] for pool in row["pools"]],
        "traits": [{"id": t["status"]["id"], **_fields(t, "level", "name", "text")}
                   for t in row.get("passives", [])],
        "abilities": sorted(_powers(row, working_tags), key=lambda a: a["level"]),
    }


def _race(row, creation, start, places):
    return {
        **_fields(row, "id", "name", "attributes", "size", "vision"),
        **_fields(creation, "classes"),
        "homelands": [places[town] for town in creation["homeland"]],
        "start": places[start["place"]],
        "spot": start["spot"],
    }


def _companion(row, trainers, places):
    # Mirrors companions.rs. A recruit posted away from the trainer waits
    # at the outpost market. Their trainer may be in a different town.
    trainer = trainers[row["trainer"]]
    return {
        **_fields(row, "name", "level", "class", "people"),
        "location": places[row.get("outpost", trainer["town"])],
        "trainer": "" if "outpost" in row else trainer["name"],
    }


def manual_data(root: Path) -> dict:
    """Project a repository checkout's canonical rules into a JSON-ready manual."""
    data = root / "data"

    def read(name):
        return json.loads((data / (name + ".json")).read_text(encoding="utf-8"))

    working_tags = set(read("utility_tags"))
    character = read("character")
    progression = read("progression")
    session = read("session")
    combat = read("combat")
    cc = combat["cc"]
    death = read("death")
    world = "world/veridia/"
    starts = read(world + "starts")
    places = {p["id"]: p["name"] for p in read(world + "map")["places"]}
    quests = read(world + "quests")
    trainers = {p["id"]: p for p in quests["people"]}
    lessons = {(q["requires"]["class"], q["teaches"]): q for q in quests["quests"] if q.get("teaches")}
    book = {
        "version": (root / "VERSION").read_text(encoding="utf-8").strip(),
        "start_level": character["start"]["level"],
        "level_cap": progression["level_cap"],
        "pet_upkeep": combat["pet_upkeep"],
        "minion_level_pct": read("mobs")["pet_rules"]["minion_level_pct"],
        "races": [
            _race(r, character["races"][r["id"]], starts["peoples"][starts.get("default_from") or r["id"]], places)
            for r in read("races")
        ],
        "classes": [
            _class(read("classes/" + file.stem), working_tags)
            for file in sorted((data / "classes").glob("*.json"))
        ],
        "difficulty": [
            {
                "id": key, "name": _label(key), "recovery": mode["recovery"],
                "hp": mode.get("mob", {}).get("hp", 1),
                "damage": mode.get("mob", {}).get("damage", 1),
            }
            for key, mode in combat["difficulty"].items()
        ],
        "control": {
            "interval": cc["control_check"],
            "permanent": cc["permanent_charm_pct"],
            "hits": cc["charm_threat_hits"],
            "examples": [b for b in cc["control_bands"] if b["delta"] in (3, 5)],
        },
        "companions": [
            _companion(row, trainers, places) for row in read(world + "companions")
        ],
        "party": _fields(session["party"], "max_players", "companion_level_gap", "companion_return_s"),
        "xp": _fields(session["xp"], "range", "group_total", "con_from"),
        "death": {
            "echo_penalty": death["echo_penalty"],
            "xp_debt": _fields(death["xp_debt"], "from_level", "per_death", "cap", "absorb"),
            "recovery": {
                key: {k: v for k, v in method.items() if k != "note"}
                for key, method in death["recovery"].items()
            },
        },
    }
    looks = read("looks/peoples")
    services = read("services")
    for race in book["races"]:
        race["lore"] = looks["peoples"][race["id"]]["lore"]
    for c in book["classes"]:
        c["role"] = looks["classes"][c["id"]]["role"]
        hall, = [h for h, row in services["halls"].items() if c["id"] in row["classes"]]
        c["hall"] = services["halls"][hall]["name"]
        for card in c["abilities"]:
            q = lessons.get((c["id"], card["id"]))
            if q:
                t = trainers[q["giver"]]
                card["lesson"] = f'Complete “{q["title"]}” for {t["name"]} in {places[t["town"]]}.'
        c["teachers"] = [
            {"name": t["name"], "town": places[t["town"]],
             "post": "" if t["post"].startswith("venue:") else t["post"].split(":")[0]}
            for t in trainers.values() if t.get("hall") == hall and t.get("serves") == "trainer"
        ]
    book["sites"] = [
        {**_fields(site, "id", "name"), "town": places[site["town"]], "theme": site["theme"],
         "levels": site.get("levels") or [site["level"]]}
        for kind in ("hollows", "delves") for site in _caves(read, world + kind)
    ]
    book["bands"] = read(world + "starter_rings")["bands"]
    book["veterans"] = _fields(read("veterans"), "chance", "size")
    book["sight"] = read(world + "knowledge")["chart"]["sight_m"]
    book["treasure"] = [
        {"name": a["name"], "description": a["description"],
         "gear": a.get("kinds") or a.get("only") or a.get("slots") or []}
        for a in read("loot")["aspects"] if not a.get("signature")
    ]
    book["bank"] = {k: v for k, v in read("economy")["bank"].items() if k.endswith("slots")}
    book["home_stone"] = _fields(read("world")["bind"]["home_stone"], "open_s", "rest_s")
    book["autosave"] = session["save"]["autosave_seconds"]
    book["meal"] = services["meal"]["status"]["duration"]
    controls = read("ui")["controls"]
    book["keys"] = {k: v for k, v in controls["keyboard_mouse"].items() if k != "gate"}
    book["bars"] = _fields(controls["hotbars"], "bars", "slots")
    aug = read("augments")
    book["respec"] = _fields(aug["respec"], "refund_s", "apply_s")
    book["augments"] = [{k: row[k] for k in ("id", "name", "fits", "text", "price") if k in row}
                        for row in aug["augments"]]
    return book

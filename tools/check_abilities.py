"""Check the production ability call sites before the fast tests.

These source checks complement the executable combination tests.
Use an Effects record for new content. Changing a caller here is an
architecture change and needs a behavioural test.
"""
from collections import Counter
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
# Private Fight operations and their immediate callers. Basic swings have
# their own clock. Lifesteal and periodic healing have already been priced.
CALLERS = {
    "use_ability": ["decide"],
    "land_area": ["finish"],
    "land_ability": ["finish", "finish"],
    "land_part": ["land_area", "land_area", "land_area", "land_ability"],
    "finish": ["use_ability", "finish_cast"],
    "start_cooldown": ["finish", "finish_cast"],
    "apply_effects": ["land_part", "finish", "fire_procs", "tick_statuses"],
    "apply_status": ["apply_effects", "apply_passive_statuses"],
    "apply_movement": ["apply_effects"],
    "hit": ["apply_effects", "auto_attack"],
    "heal": ["apply_effects", "take_damage", "tick_statuses"],
}


def production(path):
    # The inline test modules can call Fight directly to set up scenarios.
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"(?m)//[^\n]*", "", text)
    return re.sub(r"(?ms)^#\[cfg\(test\)\]\s*mod \w+\s*\{.*?^\}", "", text)


def caller(text, match):
    functions = re.findall(r"\bfn\s+(\w+)\b", text[:match.start()])
    return functions[-1] if functions else "<module>"


def check():
    fight = production(ROOT / "rules/src/fight.rs")
    for method, expected in CALLERS.items():
        calls = re.finditer(rf"(?:\.|\b(?:Self|Fight)::)\s*{method}\s*\(", fight)
        actual = [caller(fight, m) for m in calls]
        if Counter(actual) != Counter(expected):
            raise SystemExit(f"Fight::{method} called by {actual}, expected {expected}. "
                             "Route active abilities through Fight::use_ability and Effects.")

    # New content belongs in data. Detect common hard-coded comparisons
    # and match arms in the dispatch and presentation code.
    ids = {a["id"] for path in (ROOT / "data/classes").glob("*.json")
           for a in json.loads(path.read_text(encoding="utf-8"))["abilities"]}
    for name in ["rules/src/fight.rs", "game/src/host.rs", "game/src/host_abilities.rs",
                 "game/src/host_spells.rs", "game/src/host_portal.rs", "game/src/host_death.rs",
                 "game/src/fx.rs", "game/src/rifts.rs", "game/src/sounds.rs"]:
        text = production(ROOT / name)
        for match in re.finditer(r'"([a-z0-9_]+)"\s*(?==>|\|)|(?:==|!=)\s*"([a-z0-9_]+)"', text):
            key = match[1] or match[2]
            if key in ids:
                raise SystemExit(f"{name}::{caller(text, match)} names ability {key!r}. "
                                 "Use effect data or an authored presentation override.")
    # Only non-combat world damage and explicit GM commands can omit a
    # source. A field supplies its owner to the same Fight target policy.
    harm_sites = {
        ("game/src/host_swim.rs", "breath_tick", "harm"),
        ("game/src/host_fall.rs", "fall_hurts", "harm"),
        ("game/src/host_lava.rs", "lava_tick", "harm"),
        ("game/src/host_cheat.rs", "cheat_wound", "harm"),
        # The ability sweep's bench (SOLVANE_DEMO=abilities): wounds before a
        # heal, a fall before a resurrection, a worn-down dummy.
        ("game/src/host_training.rs", "bench_wound", "harm"),
        ("game/src/host_training.rs", "bench_wound_unit", "harm"),
        ("game/src/host_training.rs", "bench_fell", "harm"),
        ("game/src/host_mechanisms.rs", "hazard_tick", "harm_from"),
    }
    players = []
    for path in (ROOT / "game/src").rglob("*.rs"):
        text = production(path)
        for m in re.finditer(r"(?:\.|\bFight::)\s*(harm|harm_from)\s*\(", text):
            site = (path.relative_to(ROOT).as_posix(), caller(text, m), m[1])
            if site not in harm_sites:
                raise SystemExit(f"Unexpected direct harm at {site}. Use ability effects or "
                                 "register a hazard with its source.")
        for m in re.finditer(r"(?:\.|\bFight::)\s*use_ability\s*\(", text):
            players.append((path.relative_to(ROOT).as_posix(), caller(text, m)))
    # The bench's training dummy chants (a mob ability, for interrupts to break).
    players = [p for p in players if p != ("game/src/host_training.rs", "bench_chant")]
    if players != [("game/src/host_abilities.rs", "try_use_ability")]:
        raise SystemExit(f"Game entry points to Fight::use_ability: {players}. "
                         "Send an intent to Host::use_player_ability instead.")
    print("Ability entry points and effect callers checked.")


if __name__ == "__main__":
    check()

# Nests, egg sacs and graves

For creatures without a mind: something that enemies come out of, and that one can destroy. A place's file `data/encounters/<map>.json` names them; there is nothing to program.

```json
"nests": [{
  "id": "root_sac_1", "name": "Spiders", "source": "egg_sac", "level": 3,
  "at": [12.0, -31.5, 40.0], "yaw_deg": 30, "from": "normal", "wakes_m": 6,
  "broods": [
    [{ "creature": "cave_spiderling", "level": 3, "at": [1, 0] }, { "creature": "cave_spiderling", "level": 3, "at": [-1, 0] }],
    [{ "creature": "cave_spiderling", "level": 3 }]
  ]
}]
```

- **`source`** is the thing itself: `nest`, `egg_sac`, `bone_heap` or `ash_sleeper` (somebody under ash) (`data/mobs.json`, `sources`). It is a target like any enemy, does nothing, and pays no experience and no loot.
- **`from`** is the lowest monster density at which it is there: `low` (the default), `normal` or `high`. So density changes how many there are, never what comes out of one.
- **`wakes_m`**, 1.5 to 20: somebody this near wakes it, if nothing is in between. Whoever sneaks gets nearer. A noise in earshot (`Host::raise_alarm`, for example blows on a door) wakes it too.
- **`broods`**: who comes out, those of one list together, one to three. The next list follows after 12 s while somebody is about, but never more than three are out at once.
- **`rises`: true** for the dead: whoever of them falls gets up once more after 6 s with half its health, as long as the bones are whole. So one breaks the bones first, or fights twice.

- **`gets_up`: true** for somebody who lies there: one brood of one. That one gets up in the place of the thing (its own fall, played backwards, 1.6 s in which it is held), and nothing is left behind. Lay the thing with its feet along `yaw_deg` and set the one who gets up about 0.85 m that way, where the feet are. Struck down where it lies, it never gets up. Example: `ash_sleeper` in the Ash Vault.

Destroyed before anybody came near, it stays empty: that is what a ranged attack or a quiet approach gains. Everybody who came out of it is an ordinary enemy with ordinary experience and loot.

The dead return with everybody else's: not while a player is inside, and not until five minutes after the last one left. Whoever came out and lives goes back inside when nobody is near.

**Another thing** (a hive, a coffin): `python3 tools/creatures/thing_body.py <prop> creature_<name>` makes its body from a prop of the game. Then give it a line in `sources` of `data/mobs.json` and in `data/looks/creatures.json`.

The numbers are in `data/ai.json` under `nests`.

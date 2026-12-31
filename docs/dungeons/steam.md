# Vents: melt, steam, dust and current

A `vent` in a dungeon's `fittings` blows on a beat of its own. It is announced for a quarter of its period, blows for a little less than another, and burns every half second whoever stands in it. Damage goes the one way every hazard goes: `Host::hazard_tick` → `Fight::harm_from`.

```json
{"kind": "vent", "id": "sink_valve_east", "of": "steam", "at": [-2059, 14, 3782.8], "radius": 2.2,
 "period": 9, "damage": 6, "foes": 11, "refuge": [-2055.2, 14, 3782.8]}
```

| Field | What it does |
| --- | --- |
| `of` | `melt` (the crack in the floor, and what a vent is without the word), `steam` (a brass valve in a grating: it hisses and lets out a wisp, then a column), `dust` (a puffball as big as a barrel: it swells, then bursts into a golden cloud and grows again) or `current` (in water, see below) |
| `damage` | to a player, a companion or a pet, every half second. About five blows land on whoever stays |
| `foes` | to an enemy who is **in a fight**. Left out: enemies are spared, as at every older vent |
| `refuge` | a dry place beside it, for the check that there is one |

- **Dust blinds.** Everybody the cloud touches, friend and foe, has the status under `vents.dust` of `data/ai.json` for 6 s. So give it little `damage` (2) and as little to `foes`: the point is who fights in it. The ball itself is solid.
- An enemy who is not in a fight is never hurt, so no camp cooks itself. Even so, lay no camp, nest or round across a vent: standing in steam and not minding looks wrong. The test `nobody_lives_in_the_steam` says so.
- Whoever noticed a player and dies in the steam is that player's kill, with experience and loot.
- Nobody walks round a vent, neither enemies nor companions. That is what makes it worth fighting beside.
- Use a period of 8 seconds or more: a hiss of two seconds is long enough to step out of a circle of 2.2 m.
- `ground` of an ability (`rules/src/fight/ground.rs`) is something else: a patch that somebody laid, on whose side it is, and that goes with them. A vent belongs to nobody.

## Current in water

```json
{"kind": "vent", "id": "dynamo_hall_current", "of": "current", "at": [-1370, 12.3, 2906], "radius": 13.5,
 "period": 13, "damage": 15, "foes": 40, "refuge": [-1370, 13.06, 2894.2]}
```

- `at` is the bottom of a pool of the same file, at least 0.2 m under its `level`. The current reaches as far up as the water does, so whoever stands on a quay, a step or a crate is safe within the circle too. Loading fails without water there.
- Cable ends that hang into the water spit for a quarter of the period, then lightning runs over it. The game finds the water and hangs the cables by itself (`game/src/dungeon/delves/current.rs`). Sounds `current_spit`, `current_run`.
- One circle for a whole basin is right here: the way out is up, not aside. Leave dry stone within 8 m of every point of it, and a dry way round for whoever does not want to wade.
- The dead may stand in it: `nobody_lives_in_the_steam` leaves it out. For the living the rule above holds.
- First used in [The Drowned Dynamo](drowned_dynamo.md).

Code: `Fitting::Vent` (`areas/src/dungeon/fittings.rs`), `game/src/dungeon/delves/{fissure,steam,puff,current}.rs`; sounds `steam_hiss` and `steam_blow`. First used in [Boiler Sink](boiler_sink.md), dust in [Lanterncap Wood](underways_lanterncap.md).

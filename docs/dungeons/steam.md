# Vents: melt, steam, dust, censers, current, gusts and circling stones

A `vent` in a dungeon's `fittings` blows on a beat of its own. It is announced for a quarter of its period, blows for a little less than another, and burns every half second whoever stands in it. Damage goes the one way every hazard goes: `Host::hazard_tick` → `Fight::harm_from`.

```json
{"kind": "vent", "id": "sink_valve_east", "of": "steam", "at": [-2059, 14, 3782.8], "radius": 2.2,
 "period": 9, "damage": 6, "foes": 11, "refuge": [-2055.2, 14, 3782.8]}
```

| Field | What it does |
| --- | --- |
| `of` | `melt` (the crack in the floor, and what a vent is without the word), `steam` (a brass valve in a grating: it hisses and lets out a wisp, then a column), `dust` (a puffball as big as a barrel: it swells, then bursts into a golden cloud and grows again), `censer` (a brass censer on three legs: its lid rattles and smoulders, then a violet-grey cloud of blight rolls down and lies on the floor as far as it harms) `current` (in water, see below) or `swoop` (a drake that sweeps over the spot, [a page of its own](swoops.md)) |
| `damage` | to a player, a companion or a pet, every half second. About five blows land on whoever stays |
| `foes` | to an enemy who is **in a fight**. Left out: enemies are spared, as at every older vent |
| `refuge` | a dry place beside it, for the check that there is one |

- **Dust blinds.** Everybody the cloud touches, friend and foe, has the status under `vents.dust` of `data/ai.json` for 6 s. So give it little `damage` (2) and as little to `foes`: the point is who fights in it. The ball itself is solid.
- An enemy who is not in a fight is never hurt, so no camp cooks itself. Even so, lay no camp, nest or round across a vent: standing in steam and not minding looks wrong. The test `nobody_lives_in_the_steam` says so.
- Whoever noticed a player and dies in the steam is that player's kill, with experience and loot.
- Nobody walks round a vent, neither enemies nor companions. That is what makes it worth fighting beside.
- Use a period of 8 seconds or more: a hiss of two seconds is long enough to step out of a circle of 2.2 m.
- `ground` of an ability (`rules/src/fight/ground.rs`) is something else: a patch that somebody laid, on whose side it is, and that goes with them. A vent belongs to nobody.

## Gusts of wind

```json
{"kind": "vent", "id": "shelf_gust_school", "of": "gust", "at": [-1278, 406, -3001], "radius": 6.5,
 "period": 13, "to": [-4.3, -1.5], "refuge": [-1266, 406, -2994]}
```

A gust hurts nobody. It carries whoever stands in it along `to` (metres a second east and south, 1 to 5 together). Grass grows where it blows, and nowhere else on that floor. The grass lies down in a wave for a quarter of the period, then the gust blows for a little less than another.

- One walks against it slowly, or steps off the grass. It carries players only: enemies know the place, and companions hold on. Who swims, climbs or is dead stays where they are.
- `damage` and `foes` are refused. The danger is where one is carried to, so look at that place first: a fall hurts from 8 m, 3 % of the health a metre, and 40 m kill.
- Give the first one of a place a harmless direction, so that the lesson is free. Never carry anybody over a drop that kills.
- Leave a way past the grass. At the Griffin Shelf it runs along the back wall.

Code: `HazardZone::carries` (`areas/src/dungeon/delves.rs`), `game/src/host_gust.rs`, `game/src/dungeon/delves/gust.rs`; sounds `gust_rises` and `gust_blows`. First used in [the Griffin Shelf](griffin_shelf.md).

## Circling stones

```json
{"kind": "orbit", "id": "spire_stones_high", "at": [-1150, 48, 1900], "radius": 8.9, "period": 12,
 "stones": 2, "damage": 70, "foes": 110}
```

Lumps of masonry, 1.6 m thick, fly round `at` one behind the other, a metre over that floor, each with a wake of light. One comes by every `period / stones` seconds, always at the same place at the same moment, for all players.

- Whoever is in the way is struck once and shoved along and off the course: outwards if they stand outside it. A guest sees the same stones in the same places.
- `damage` left out: the stones only fly. Use that for the first ring of a place, where one can look at them in peace. `foes` as at a vent: only an enemy who is in a fight is struck.
- Loading asks for a speed of 1 to 7.5 m/s and at least 4 s between two stones, so that there is time to walk behind one.
- Leave a strip that they do not reach: a stone and a body need 1.2 m on either side of the course. On a ledge that is the wall side.
- Lay no camp and no round within that ring. `nobody_lives_in_the_steam` checks it and spares the middle.

Code: `areas/src/dungeon/orbit.rs` (where a stone is, whom it strikes), `game/src/host_orbit.rs`, `game/src/dungeon/delves/orbit.rs`; sound `stone_passes`. First used in [the Sheared Spire](sheared-spire.md).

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

Under the open sky the same vents stand in a region's file, and `gas` out of a crack besides: [WEATHER.md](../overland/WEATHER.md#vents).

Code: `Fitting::Vent` (`areas/src/dungeon/fittings.rs`), `game/src/dungeon/delves/{fissure,steam,puff,censer,current}.rs`; sounds `steam_hiss` and `steam_blow`. First used in [Boiler Sink](boiler_sink.md), dust in [Lanterncap Wood](underways_lanterncap.md), censers in [the wards of Saint Veyn](saint-veyn.md).

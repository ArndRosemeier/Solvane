# Censers: the dead live off the smoke

A bronze censer on three legs burns day and night. Round smoke lies about it on the floor, five and a half metres out. The dead who stand in it hit a quarter harder and take a fifth less, and whoever of them falls in it gets up once more. Outside it they are what they are. Knock the censer over and the smoke is gone for good, and its coals burn for eight seconds for whoever did it.

A player who reads nothing learns it in the first fight: it got up again, and it had stood in the smoke.

## Put one down

A censer is a [nest](nests.md) that nothing comes out of. In `data/encounters/<place>.json`:

```json
"nests": [
  {"id": "censer_porch", "name": "Smoking censer", "source": "censer", "level": 20, "at": [3266.5, 42, 2020.4], "yaw_deg": 0, "wakes_m": 5, "broods": []}
]
```

That is all. It is a target like any other, does nothing and pays nothing, and stands again when the dead of its place return. An empty `broods` is allowed only for a source with `smoke`.

- Leave 1.2 m free round it, and 3 m to the side it falls to (its own +x).
- Smoke counts for every enemy with the tag `undead`: families `skeleton` and the like. It counts for a boss as well, but no boss gets up.
- Leave a way to fight outside the smoke, or a second way in that comes out beside the censer.
- Put the first one in the first room, with one enemy.
- Two circles that overlap count once.

## What a boss can do with it

The smoke gives the tag `censer_smoke`. An ability with `"requires": [{"if": "self_has", "tag": "censer_smoke"}]` works only while its owner stands in it. The Reliquary Warden heals himself that way: tip the censers, draw him out, or break the cast.

## The numbers

`data/mobs.json`, `sources`, `censer`, under `smoke`: `radius_m` (2 to 12), `stronger` (a status), `falls` (the words of the log), `spills` (a patch of ground, like that of an ability). How long somebody lies before they get up, and with how much health, is `rises_s` and `rises_health` in `data/ai.json`, the same as for bone heaps.

Code: `game/src/host_censers.rs`; the smoke on the floor is `SmokePools` in `game/src/nests_shown.rs`. Body: `tools/creatures/censer_order.py`. Guard: `the_dead_live_off_the_smoke_until_somebody_knocks_the_censer_over`. Example: [the Ash-Censer Reliquary](ash_censer_reliquary.md).

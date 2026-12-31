# Swoops: a drake sweeps over a bridge

A winged beast sits on a crag. Every quarter of a minute it leaves its perch and flies along a line, low over one spot of the way, and breathes frost on it. Its shadow comes first and grows for three and a half seconds. Then the frost lies on the spot for three seconds, and the beast lands where it sat.

A player who reads nothing learns it in one crossing: a shadow with wings ran over the snow, and then it was cold. The rime stays on the ground, so the spot is known. And who looks up sees who does it. **Attack it on its perch and it flies no more.** Once it is dead, the bridge is quiet.

## Put one down

A swoop is a [vent](steam.md) that has a rider. In the `fittings` of `data/dungeons/<place>.json`:

```json
{"kind": "vent", "id": "sky_sweep_first_bridge", "of": "swoop", "at": [2242.6, 207, -7407.8], "radius": 5.5, "period": 15,
 "damage": 170, "to": [-12.9, 12.5], "by": "sky_first_crag", "refuge": [2232, 206, -7397.5]}
```

- **`by`** is the camp whose first one flies. Put it within sight of the spot, 20 to 40 m away, on a camp of its own: a camp mate would be pulled into every fight.
- **`to`** is where its line ends, from `at` (12 to 40 m, x and z). It comes from the other side, more than twice as far out. Let it fly along the bridge or straight across it, over open air. Nothing may stand higher than 5 m under its line.
- **`period`** is 14 s at least: it is away from its perch for nine and a half.
- **`damage`** is for each half second of the three. A twentieth of a visitor's health a time on a bridge, a fiftieth where they learn it.
- **`refuge`** is a dry place beside the spot, as for every vent.
- The creature's look needs a clip for `aloft` in `data/looks/creatures.json`.

Give a place its first swoop where one can stand and look at it, a weak one, on a wide floor. After that comes the one on the narrow bridge.

## What it does for a fight

- It sweeps for nobody else: enemies on the spot are not hurt.
- It flies only when nothing holds it: not in a fight, not asleep, stunned or dead. A sweep that is broken off ends at once and the beast hurries home.
- One can shoot at it from below while it sits. It comes down to whoever does.

## How it works

`HazardKind::Swoop` and `HazardZone::flies` (`areas/src/dungeon/delves.rs`), read in `fittings.rs`. `game/src/host_sweeps.rs` says who flies when (`Host::sweep_of`), and the host keeps the beast on its perch the whole time: only the body flies (`game/src/bodies/sweeps.rs`), so guests of a party see the same. Shadow, rime and breath: `game/src/dungeon/delves/swoop.rs`. Sounds: `ambience/swoop_cry` and `ambience/swoop_breath`. Pictures: `GNOLL_TIME=<seconds>` with `GNOLL_MOBS=<camp>` on `calibration/gnollcrag` shows it on its line.

Guards: `the_frost_comes_from_whoever_sits_on_the_crag_and_never_once_it_fights`, `it_leaves_its_perch_crosses_the_spot_low_as_the_frost_begins_and_lands_without_a_jump`. Example: [the Sky-Roost of Vaelryx](sky_roost_of_vaelryx.md).

# Deep mud

A `mire` in a dungeon's `fittings` is a stretch of deep mud on a level floor.

```json
{"kind": "mire", "id": "sink_mud_north", "at": [1473.5, -30, 2143.6], "radius": 5}
```

- **What it does.** Whoever wades in it (a player, a companion, a pet) has the status under `vents.mud` of `data/ai.json`: 55 % slower, until 1.2 s after they are out. It does no harm by itself. Enemies are spared: they live there. So the danger is who lives in it.
- **What one sees.** Black mud with scum, 20 cm over the floor, in which bubbles swell and burst. Pale reeds stand round its rim, on firm ground only: not in a wall, not where the next stretch begins. "Reeds mean firm ground" is true everywhere, so never put reeds into mud by hand.
- **Radius** 1.5 to 14 m. It ends by itself at a wall and at a step of the floor. Leave a dry way of 2.5 m or more past it, and lay the first one of a place where nothing pulls or chases.
- **Who goes well with it.** The trade `lurer` pulls people in from the middle, `mud_dweller` holds on to a leg. The nest source `mud_blister` ([nests.md](nests.md)) is a blister of gas in the mud: with `gets_up` the thing that breathes under it comes up in its place.

Code: `HazardZone::mire` (`areas/src/dungeon/delves.rs`), `game/src/host_mire.rs`, `game/src/dungeon/delves/mire.rs`. First used in [the Drowning Sink](the_drowning_sink.md).

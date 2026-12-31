# Weather, night and vents in the open land

What a region's builder can use, and how. Built by work order E of [GROUNDWORK.md](GROUNDWORK.md).

## Weather

`data/world/<continent>/weather.json` says when it is foggy, rains and storms, from the world's clock and the
place alone. The rules ask the same file as the sky: `Host::weather_at(pos)` (fog and rain from 0 to 1, and
whether it falls as snow), `Host::sky_at(pos)` for the words below. A guest works out the same by itself; only
a weather forced from the cheat menu is sent. Under rock and under a dome it is always fair.

- **A bank of fog**: `"fog_bank": 0.85` on the region. The `mist` steps of its climate then stand that thick.
  Near Cinderwick that is about six hours of the world's clock in every 36, by day and by night, and it takes
  the last third of the step before to roll in.
  It is drawn as banks about 100 m across with torn tops and clear lanes between them, which go with the wind and change
  on their way (`game/src/weather/fog_bank.rs`, Engine `FogBanks`). A higher number makes more, higher and thicker banks,
  never an even veil: into a bank one sees 40 to 90 m, down a lane far more. It lies in the low ground, hills stand out.
- **A dust storm**: `"dust_storms": 0.9` on a dry region (climate `arid`). The two steps of that climate marked
  `"dust": true` then blow brown dust as thick as a bank of fog, with a strong wind in it: about nine minutes of
  real time, twice in 48 hours of the world's clock. To the rules it is fog: it shortens sight, and whoever has
  `fog` in `active` comes with it. It stands in banks and lanes as fog does,
  and goes by faster. `SOLVANE_WEATHER=dust`, or "Dust" in the cheat menu, forces one.
  `"storm_color": "#86957f"` beside it gives what blows another colour than earth (the green star-ash of the
  Veil-Scarred Basin). Keep it dull and dark: the sun in it adds the glow.
- **Snow**: `"snow": true` on the region. What falls there is snow.
- **What it does** (`data/ai.json` `weather`): thick fog leaves 0.6 of everybody's sight, a storm 0.75, heavy
  snowfall 0.8, the worse one counts. A storm leaves 0.6 of what one hears. Below ground nothing changes.
- **Tracks**: `Host::washed_hours_ago(pos, within)` says how long ago rain washed over a spot.

## Who comes when

`active` (a habitat, a line of `life` or `at_places` in a region's file, a story pocket, a starter ring) takes
`always`, `day`, `night`, `dawn`, `dusk`, `low_water`, `high_water` and `fog`, `rain`, `storm`, `clear`, `snow`. One entry is enough; an
entry of several words needs all of them: `["night", "fog"]` is by night and in any fog, `["night fog"]` only in
the fog of a night. A line's own `active` replaces the habitat's in this region.

`low_water` is 9 to 13 and 21 to 1 o'clock, `high_water` 3 to 7 and 15 to 19 (`solvane_base::tide`). They count everywhere; the sea itself
moves only round the place of `tide.daily` in `data/events.json` (`at`, `drops_m`, and `reach_m`: whole within the first, nothing past the second).
A habitat with `sea_m` holds only so near to the sea's edge, one with `giant_m` only so near to a giant tree.

Nobody appears within 60 m of a player when their time begins, and nobody goes in front of a player's eyes:
only 150 m off, or 45 m behind their back.

## Vents

`vents` in the region's file. Same clock, harm and look as a dungeon's ([steam.md](../dungeons/steam.md)):

```json
{"id": "penny_hiss", "place": "penny_springs", "offset_m": [-22, -9], "of": "steam",
 "radius": 1.8, "period": 16, "damage": 5, "foes": 9}
```

- `of`: `steam` (out of a knee-high cone of sinter, seen from 150 m), `gas` (yellow, out of a crack; it lies low and as
  wide as it harms), `melt`, `dust` (a puffball), `gust` (needs `to`, no damage).
- `period` 8 s or more: a quarter of it hisses as a warning, then it blows for about another quarter.
- `foes`: it hurts enemies in a fight too, so a player can lead them onto it.
- The land round a cone or a crack is bare and wet by itself (`CampGrounds::with_vents`).
- Not built: a wave that washes over a causeway. Whoever needs one adds a kind to `VentOf`.
- Keep off roads (3 m), camps (6 m), water and slopes over 0.35. The slow test
  `every_open_vent_lies_beside_the_ways_and_the_camps` (`game/tests/world_life.rs`) names what does not.

## Night

- A player's lit lantern is noticed at 1.35 times the distance under the open sky (`ai.json` `light.lit_mult_open`).
- Players notice whoever has a light in the dark from 90 m at the least (`perception.json` `bodies.lit_m`, sharper or
  duller by their Cunning, less in fog): everybody within 25 m of the middle of a camp with a fire (any `site` but the
  drowned village), and whoever carries a group's lantern (road guards, and any camp whose recipe says `"lantern": true`).

## Pictures

[How to take them](../../calibration/open_weather/README.md), and the reference pictures.

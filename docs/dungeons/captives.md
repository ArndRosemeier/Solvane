# Prisoners

Somebody the enemies keep: at work in a quarry, in a pen, on a rope. They are there to be seen first and to be helped without a word: nobody talks to them, no quest counts them. Kill those who guard them and they drop what they hold and run for the way out.

The first ones are in the [Quarry of Ur-Korrath](quarry_of_ur_korrath.md).

```json
"captives": [
  {"id": "qk_stone_gang", "name": "Breaking the last stone",
   "guards": ["qk_splitters"], "yaw_deg": 180, "heard_by": "qk_pit",
   "mobs": [{"creature": "quarry_thrall", "level": 18}, {"creature": "quarry_thrall", "level": 18, "at": [2.6, 0.3]}],
   "way": [[3968, 72, -1549], [3944, 72, -1532], [3917, 75, -1526]]}
]
```

`captives` stands beside `camps` and `crews` in `data/encounters/<map>.json`.

| Field | What it is |
| --- | --- |
| `guards` | the camps that keep them; a crew's pair is `<crew>_<pair>`. All of them have to be dead |
| `yaw_deg` | the way they face at their work |
| `mobs` | who they are; `at` is metres to their right and behind them as they face their work |
| `way` | from their place to the way out, each point a straight walk from the one before. At the last they are gone |
| `heard_by` | the crew of which the nearest free pair hears them run and comes to look (may be left out) |

- **Who may be one:** a creature with `"captive": true` in the bestiary, and only in `captives`. Nobody can attack it or be attacked by it (`Fight::foes`), so it cannot die by accident, area spells included.
- **What they do:** the act `work`. In `data/looks/humanoids.json` a kind names the clip for it (`"works": "2h attack"`). A clip of blows needs something in front of them to hit.
- **The price of helping:** `heard_by`. The pair that comes is one pair, not the alarm.
- **When they are back:** with their guards. Nothing of this is saved.
- `open_probe <dungeon>` (an example of `solvane_areas`) walks every `way` and every round in a second and names each metre where nobody could.

Code: `game/src/encounters/captives.rs`, `game/src/host_captives.rs`.

## A post that warns a crew

`"warns": "<crew id>"` on an ordinary camp: when somebody there calls for help (a `"trade": "lookout"` above all), that crew's alarm goes off as if one of its own had come home with the news. It is for a watch high over a place, whose people live further down.

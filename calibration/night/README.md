# Night over the Suncoast Downs

The world clock (data/world.json `clock`, 72 real minutes a day) runs the sky: dusk comes about
10 minutes after a new game starts at 16:24, then 20 minutes of night under Vespera and the
Pale Crown (data/looks/light.json `moons`), then dawn. World bible 01 §2.1–2.3 and 05 §2.1–2.3.

## Concept views (`concept/`, from the description alone)

What they teach:
- The Pale Crown's debris is the hero of the night sky: a broad band of rock shards crossing much
  of the sky, the cracked core high, Vespera lower and warmer (pearl-gold).
- The land stays readable: pale road slabs and the tops of the walls catch the moonlight, grass
  tips go silver, everything else drops towards near-black.
- The sky is midnight navy with stars; clouds are dark with silver rims, not white.

## References (`reference/`, paint-overs of the game's own frames; prompts in `prompts.txt`)

| Picture | Repaints | Use |
| --- | --- | --- |
| `p-land.jpg` | `f-land.jpg`: 22:00, the start view west | Land brightness and colour |
| `p-crown.jpg` | `f-crown.jpg`: 22:00, looking ESE at the Crown rising | Debris, sky and clouds (the model moved the core) |

## Shots (`shots/`)

`before-after-22h.jpg` (left: the day's light at 22:00 before the night work; right: now),
`compare-land.jpg` and `compare-crown.jpg` (game | paint-over), `dusk-18h36.jpg` (blue hour),
`engine-debris-before/after.jpg` (Engine moons example, the debris ribbon before and after 0.155).

How to shoot: `SOLVANE_HOUR=22 SOLVANE_CLOCK=stop SOLVANE_VIEW=154,12 python <Engine>/tools/verify.py
solvane_game --manifest-path Cargo.toml --frames 150 --width 1376 --height 768 --shots 150`.
`SOLVANE_VIEW=turn,pitch` holds the camera turned and tilted; the report's `moon_0`, `moon_1`
values say where the moons stand (elevation, bearing from north).

## Measured (luma p50, gamma; sky / mid / near bands)

| | sky | mid | near | R/B mid |
| --- | --- | --- | --- | --- |
| before (day light at night) | 0.38 | 0.15 | 0.14 | 1.09 |
| now (22:00) | 0.21 | 0.09 | 0.09 | 0.72 |
| paint-over | 0.12 | 0.05 | 0.08 | 0.49 |

## Work list (what still differs)

1. The night sky is brighter than the land in proportion than the target (sky 0.21 vs 0.12):
   Engine's analytic night sky is bright and the grade cannot darken the sky alone.
2. Clouds at night: ours are faint and flat; the target's are dark with silver rims.
3. Debris shards still read whiter than rock; the target's have a dark side (sun terminator).
4. Blue hour: the bible's ember-copper rim on the western horizon is missing.
5. No lamps yet: lanterns, braziers and torches (the warm side of the night) come with towns.

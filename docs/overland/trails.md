# Trails

Somebody has gone by here, and whoever has the eyes for it can follow the prints to
something worth it ([principles](PRINCIPLES.md), principle 8). A trail is a few lines
in the region's file, under `trails`:

```json
"trails": [
  {
    "id": "cove_crate",
    "maker": "people", "who": "smugglers", "count": [2, 3],
    "prints": ["boot", "drag"], "signs": ["twig"],
    "cunning": "easy",
    "to": [[-2000, 3300], [-2100, 3420]],
    "leads": { "buried": "Smugglers' crate" }
  }
]
```

| Field | What it says |
| --- | --- |
| `id` | Its name in the region. Never change it once it is out. |
| `maker` | A creature that lives in the region (its `where` in `data/bestiary.json`), one of its named beasts, or `people`. |
| `who` | What the reader calls them. Needed for `people`; a creature goes by its own name. |
| `count` | How many went by, from..to (default one). |
| `prints` | One or more of `paw`, `claw`, `hoof`, `boot`, `drag`, `slither`. |
| `signs` | What else they leave: `hair`, `dung`, `twig`, `blood`. |
| `cunning` | `easy`, `sharp` or `rare`, or a number. |
| `to` | Where it may end (x, z). Each time it is made anew, the next one's turn: two or three ends keep it fresh. |
| `length_m` | 150 to 800, when it should not be the usual 300. |
| `leads` | One of `{"named": "<boss>"}`, `{"lair": "<camp recipe>"}`, `{"buried": "<what the finder calls it>"}`, `{"place": "<what is there>"}`. |

You give only the ends. The way there is worked out: each time from another side, round
whatever stands in the way, off the roads. A trail lies for 10 hours of the game's clock,
is gone for 6 (18 real minutes), then is made anew (`data/world/trails.json`).

## Cunning

A trail is the one hidden thing with a fixed threshold: whoever has less sees nothing.
The three steps are measured on the level of the land (`tracks` in `data/perception.json`).
Without gear, a human has:

| Level | Lowest (cleric, paladin) | Warrior | Highest (thief) | `easy` | `sharp` | `rare` |
| --- | --- | --- | --- | --- | --- | --- |
| 5 | 10 | 17 | 26 | 13 | 19 | 26 |
| 20 | 16 | 26 | 43 | 20 | 30 | 41 |
| 50 | 25 | 44 | 76 | 34 | 51 | 71 |

So on land of their own level most classes see `easy`, monks, rangers and thieves `sharp`,
thieves alone `rare`. A thief of level 10 reads what a warrior reads at 30. Tracking helps a
druid and a ranger on the trails of beasts (a ranger on people's too), and a shadowknight
on those of the dead.

## Checks

The game refuses to load a trail whose maker or named beast does not live in the region, or
that ends in the sea or in the innermost band of a start town's ring. Whether every end has
room for its way:

```
cargo test -p solvane_areas --test continent every_trail -- --ignored --nocapture
```

It reads the files as they are, so after the first build a changed end takes seconds.

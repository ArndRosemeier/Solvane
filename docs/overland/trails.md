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
| `light` | `patient` or `eager`: no prints but a green light that goes ahead by night (below). Leave `prints` out then. |
| `leads` | One of `{"named": "<boss>"}`, `{"lair": "<camp recipe>"}`, `{"buried": "<what the finder calls it>"}`, `{"place": "<what is there>"}`. |

You give only the ends. The way there is worked out: each time from another side, round
whatever stands in the way, off the roads. A trail lies for 10 hours of the game's clock,
is gone for 6 (18 real minutes), then is made anew (`data/world/trails.json`).

## What a player sees

- Only whoever has the cunning sees a trail, also in a group. Prints lie on the ground,
  sparser at its start and clearer towards its end, and the grass is pressed down along it.
  Beside it lie the `signs`, about one every 50 m.
- Over a print a line says who went there, how many, which way and how long ago ("Tracks of
  smugglers. Three of them, dragging something heavy, heading northeast. A few hours old.").
  It goes after a few steps and comes back for whoever stands still.
- Hard rain since the trail was made washes the prints away. The signs stay and can still be read.

## A light that goes ahead

With `"light"` a trail is a green light over the ground, out from half past eight in the evening for nine hours
(`light_from_h`, `light_lies_h` in `data/world/trails.json`), one night in one place and the next in another. Everybody sees it,
whatever their cunning. It keeps some metres ahead of whoever follows and leaves nothing on the ground.

- `patient`: stand still and it waits. Give it a good end: `buried`.
- `eager`: stand still and it comes back for you. Give it a bad one: `lair` or `named`. It goes out where it wanted you.

That is the whole difference, and nothing in the game says so. Keep to it everywhere, so that what a player learns in one
region holds in the next. Duskhollow Fen has two of each (`game/src/trails/lights.rs`).

## What waits at the end

- `buried`: a heap of turned earth at **every** end, for everybody to see and dig up, once in a
  world: a piece of gear for the level of the land, two where the trail is `rare`. The trail
  passes over what was dug up, and is gone when all was. So give it an end more than you
  think you need, and none beside a road. With `"fills_h": 72` something else is buried at every
  dug-up end each 72 hours of the game's clock (12 or more), once nobody is within 150 m.
- `named`: the beast comes when somebody is within 420 m of the end, and leaves with its trail
  once nobody is near. It must not stand in `rares.json` as well: take it out there.
- `lair`: a camp of that recipe, on the same terms.
- `place`: something that is there anyway. Nothing is added.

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
cargo test -p solvane_game --test world_life every_trail -- --ignored --nocapture
```

It reads the files as they are, so after the first build a changed end takes seconds. Where in a
region a trail may end, with the level of the land there:

```
TRAIL_REGION=cinderwick_the_brass_quays cargo test -p solvane_game --test world_life where_a_trail -- --ignored --nocapture
```

`SOLVANE_DEMO=trail` with `SOLVANE_TRAIL=<region>/<id>` goes along one and digs at its end
([how to run it](../TESTING.md)).

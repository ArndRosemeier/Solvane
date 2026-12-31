# Secrets

A secret is in the world for everybody to see. Whoever looks well finds it by themselves; Cunning only
decides from how far the character turns their head to it and its clue stands out a little. No search
button, no dice, no message. It works for whoever found it with their own eyes, noticed or not.

## A false wall

```json
{ "kind": "secret", "is": "wall", "id": "cellar_false_wall", "at": [12, 3, -40], "yaw": 180,
  "clues": ["footprints", "scratches"], "distance_m": 7,
  "open": "Lean on the wall", "says": "The bricks give, all of them at once.",
  "close": "Push the wall to", "used_by": ["den_watch"] }
```

Draw the hidden room and its passage as ordinary `pieces`, then put this in the file's `fittings`:

- **`at`** is a point on the floor in the hidden passage, at most 4 m from where it opens into the room.
  **`yaw`** looks out of the passage into the room. The wall finds the mouth of the passage by itself and
  stands flush there, in the paint of the dungeon's lining. No mouth in reach stops the game from loading.
  The passage must be at least 1.2 m narrower than the room.
- **`clues`**, at least one, and two of different kinds are better:

  | Clue | What one sees |
  | --- | --- |
  | `footprints` | muddy prints that walk up to the wall and end there, the last half under it |
  | `paws` | a cat's prints in the dust that end at the wall |
  | `scratches` | pale curved scrapes on the floor where the wall has swung |
  | `clean_joint` | an outline whose joints are free of dirt |
  | `light` | a hair of firelight through a slit. Only with a light or fire behind it |
  | `draught` | a cobweb that stirs although no wind blows |

- **`distance_m`** (7 when left out) is how far ordinary Cunning notices it, on a clear line of sight.
- **`open`** and **`says`** are the words for a click, and what is told when it turns. As with doors, no
  sentence twice in the game.
- **`close`** and **`used_by`** as with [doors](doors.md#doors-that-somebody-uses): enemies who know the wall
  go through it. A crew's id counts for all its pairs. Without `close` it stays open.

It opens to whoever leans on it (half a second against it), or clicks it. Once open it is open for
everybody in the party. Nothing gets through a shut one: no enemy, no pet, and nobody notices anyone through it.
Who has noticed what is kept with the character.

## Small finds, which need no room

```json
{ "kind": "secret", "is": "stone", "id": "cellar_stone", "at": [9, 3, -40], "yaw": -90,
  "open": "Pull the stone out", "name": "The Tally Keeper's Savings" },
{ "kind": "secret", "is": "bottom", "id": "captains_false_bottom", "of": "captains_chest",
  "open": "Lift the board", "name": "Letters Nobody Sent" },
{ "kind": "secret", "is": "writing", "id": "cell_writing", "at": [4, 3, -52], "yaw": 0,
  "open": "Read the scratches", "name": "Osk counts the crates twice" },
{ "kind": "secret", "is": "tripwire", "id": "den_wire", "at": [0, 3, -20], "yaw": 0,
  "open": "Cut the wire" }
```

| `is` | Where | What it gives | What gives it away |
| --- | --- | --- | --- |
| `stone` | `at` on the floor, at most 4 m before a wall; `yaw` looks out of that wall. It is let into the wall at the height of the belt | a cache like any chest, named `name` | ragged pale mortar round one stone, crumbs of it on the floor below |
| `bottom` | `of`: a `cache` of this file whose `look` is `sea_chest`, `crate` or `coffer` | a second cache, once the chest has been emptied | a finger hole with scratches round it |
| `writing` | as `stone`, at the height of the eyes | the words in `name`, at most 60 letters, really cut there | the letters |
| `tripwire` | `at` in the middle of a passage at most 8 m wide; `yaw` along the passage | an alarm: whoever walks through it is heard by the nearest camp | the wire and its tins |

- `distance_m` when left out: stone 5, bottom 2.5, writing 6, tripwire 5.
- Seeing a wire saves nobody from it. One jumps over it, or cuts it without a sound. Pets and companions never
  trip it, and whoever lives there knows it. Once cut or tripped it stays gone.
- Whoever reaches into an emptied chest once more finds its false bottom, noticed or not.

## What makes a good one

A new player should walk past the first one with its clue in plain view and find
it on the way back. Never put anything behind one that the way on needs. Make the reward fit whoever hid it.

Look at all five clues, an open wall and, 14 m before them, the small finds shut and open, in two minutes:
`SIGHT=secrets SIGHT_OF=<lining>,<lining>`
([how](../../calibration/sights/README.md)); the pictures they were drawn from are in
[`calibration/secrets/concept`](../../calibration/secrets/README.md).

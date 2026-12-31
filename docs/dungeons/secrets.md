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

**What makes a good one.** A new player should walk past the first one with its clue in plain view and find
it on the way back. Never put anything behind one that the way on needs. Make the reward fit whoever hid it.

Look at all five clues and an open wall in two minutes: `SIGHT=secrets SIGHT_OF=<lining>,<lining>`
([how](../../calibration/sights/README.md)); the pictures they were drawn from are in
[`calibration/secrets/concept`](../../calibration/secrets/README.md).

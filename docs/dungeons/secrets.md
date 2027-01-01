# Secrets

A false wall and a loose stone look no different from the wall they are in (Arnd, 2027-01-01: after half an
hour in the game everybody knew the clues, and Cunning had no place). Cunning decides from how far the
character notices them. Only then do their clues appear, the head turns there, and a click works. Whoever
leans on a false wall goes through it, whatever they have noticed. No search button, no dice, no message.

That is why nothing may mark the place for everybody: no lamp, no heap, no gap in the furniture that only
stands where something is hidden. What one sees before a secret must stand in other places too, where
nothing is hidden.

False bottoms, writings and wires are there for everybody to see. Noticing them only makes them stand out.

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
  stands there. No mouth in reach stops the game from loading. The passage must be at least 1.2 m narrower
  than the room.
- **The rock before it** is the land's own: until the wall is opened the land is drawn as if the passage had
  never been carved (`areas/src/dungeon/plug.rs`), so the room's wall runs on across its mouth. Then that rock
  goes and the wall behind it turns. It comes back to a wall that was shut again once nobody is near. The best
  place is a room's side with no tunnel of the same piece running on before it: a dead end asks to be leaned on.
- **`clues`**, at least one, and two of different kinds are better. Nobody sees them before they have noticed
  the wall:

  | Clue | What one sees then |
  | --- | --- |
  | `footprints` | muddy prints that walk up to the wall and end there, the last half under it |
  | `paws` | a cat's prints in the dust that end at the wall |
  | `scratches` | pale curved scrapes on the floor where the wall has swung |
  | `clean_joint` | a fine crack that runs round a door's shape |
  | `light` | a hair of firelight through a slit. Only with a light or fire behind it |
  | `draught` | a cobweb that stirs although no wind blows |

- **`distance_m`** (7 when left out): `unseen` in `data/perception.json` is the share of it from which ordinary
  Cunning notices the wall, on a clear line of sight. That makes 3.5 m, 1.75 m for low Cunning and 7 m for high.
  From inside the hidden passage it is the whole distance.
- **`open`** and **`says`** are the words for a click, and what is told when it turns. As with doors, no
  sentence twice in the game.
- **`close`** and **`used_by`** as with [doors](doors.md#doors-that-somebody-uses): enemies who know the wall
  go through it. A crew's id counts for all its pairs. Without `close` it stays open.
- **`opened_by`** (may be left out): an ordinary thing in the room that opens it, too. See below.

It opens to whoever leans on it (half a second against it), or who has noticed it and clicks it. Once open it is open for
everybody in the party. Nothing gets through a shut one: no enemy, no pet, and nobody notices anyone through it.
Who has noticed what is kept with the character.

## An ordinary thing that opens it

Arnd, 2027-01-01: "any mechanism that is only there when there is a secret door is a dead giveaway." So nothing is
built for it. In every dungeon anybody can try **every** torch, lantern and lamp, every barrel, shelf and statue
whose model is in `data/looks/dungeons/things.json`. It turns or gives a little, makes its sound and goes back. Here
and there one also opens a false wall, whoever tries it and whatever they have noticed:

```json
"opened_by": { "thing": "light", "at": [9.4, 3, -44] }
```

- **`thing`** is `light`, `barrel`, `shelf` or `statue`, and **`at`** is its foot, to within 0.9 m. Use one that
  stands there anyway, generated torches included, never one put there for the door.
- It stands in sight of the wall and at most 16 m from it, so that whoever tries it sees the wall go.
- About one wall in five has one. Never give every wall of a place one: then the torches are worth a round.
- To see what stands near each wall: `DUNGEON=<id> cargo test -p solvane_game --lib what_opens_a_wall -- --ignored
  --nocapture`. Without `DUNGEON` the same test holds every opener of the game against what really stands there. Run it
  after you moved a torch or a barrel, or dug in a room with an opener.
- A new model of lamp, barrel, shelf or statue gets its name into `things.json`. Every one of a model gives, or none.

## Small finds, which need no room

```json
{ "kind": "secret", "is": "stone", "id": "cellar_stone", "at": [9, 3, -40], "yaw": -90,
  "open": "Pull the stone out" },
{ "kind": "secret", "is": "bottom", "id": "captains_false_bottom", "of": "captains_chest",
  "open": "Lift the board" },
{ "kind": "secret", "is": "writing", "id": "cell_writing", "at": [4, 3, -52], "yaw": 0,
  "open": "Read the scratches", "name": "Osk counts the crates twice" },
{ "kind": "secret", "is": "tripwire", "id": "den_wire", "at": [0, 3, -20], "yaw": 0,
  "open": "Cut the wire" }
```

| `is` | Where | What it gives | What gives it away |
| --- | --- | --- | --- |
| `stone` | `at` on the floor, at most 4 m before a wall; `yaw` looks out of that wall. It is let into the wall at the height of the belt | a cache like any chest, with one piece of loot for the level of the place | nothing, until it is noticed: then a patch of older masonry with ragged pale mortar round one stone |
| `bottom` | `of`: a `cache` of this file whose `look` is `sea_chest`, `crate` or `coffer` | a second cache, once the chest has been emptied | a finger hole with scratches round it |
| `writing` | as `stone`, at the height of the eyes | the words in `name`, at most 60 letters, really cut there | the letters |
| `tripwire` | `at` in the middle of a passage at most 8 m wide; `yaw` along the passage | an alarm: whoever walks through it is heard by the nearest camp | the wire and its tins |

- `distance_m` when left out: stone 5 (and the same share of it as for a false wall), bottom 2.5, writing 6, tripwire 5.
- Seeing a wire saves nobody from it. One jumps over it, or cuts it without a sound. Pets and companions never
  trip it, and whoever lives there knows it. Once cut or tripped it stays gone.
- Whoever reaches into an emptied chest once more finds its false bottom, noticed or not.

## What makes a good one

Whoever finds one should feel that they, and not everybody, did. Never put anything behind one that the way on
needs.

Look at all six clues, an open wall and, 14 m before them, the small finds shut and open, in two minutes:
`SIGHT=secrets SIGHT_OF=<lining>,<lining>`
([how](../../calibration/sights/README.md)); the pictures they were drawn from are in
[`calibration/secrets/concept`](../../calibration/secrets/README.md).

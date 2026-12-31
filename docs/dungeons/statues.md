# Guards that stand like statues (`statue`)

A guard stands in a row of dead ones, stiff as they are. When somebody comes near it wakes, steps out of the row and fights.
Whoever looks closely can tell it from the others: its eye glows.

## In a dungeon's file

In `data/encounters/<place>.json`, on the mob:

```json
{ "creature": "lens_ward", "level": 10, "at": [0.0, 0.0], "yaw_deg": 114, "statue": 6.5 }
```

- `statue` is how near (m, 2 to 12) a visitor comes before it wakes. The first one of a place gets 6 to 7, so that it wakes
  before the player's eyes; later ones 4 to 5.
- The camp needs `y`, at most two of it wait, and it has no patrol. It cannot also hang ([hangs.md](hangs.md)).
- `from` puts one there only at a higher monster density: a new spot in the row, never a bigger fight.
- The creature's look in `data/looks/creatures.json` needs `awakening`: `perch` (the pose it stands in) and `wake` (the clip in which
  it comes to life). `wings` are only for what flies.

## In the open

A group of the open land can wait like stone as well: a line in its recipe (`data/areas/camps/<id>.json`), with no patrol, no site
and at most two mobs.

```json
"mobs": [{"creature": "stone_sitter", "count": [1, 1], "statue": 8.0}]
```

`fjord_sitter` in the Sundered Fjord is the example. The dead ones beside it are the same creature in the same pose, made a prop
by `python3 tools/creatures/still_figure.py <creature> <clip> <prop>`. In a cold region snow lies on props and never on a body, so
the living one is the one without snow, and nobody has to paint the difference.

## What makes it fair

- **Dead ones beside it, of the same model.** `sun/guard_statue.glb` (whole, dark eye), `sun/guard_broken.glb` and
  `sun/guard_plinth.glb` (an empty base) are props for the look file. A living one stands on the floor, so its dead
  neighbours do too; a base is for the one that has walked away.
- **One difference that can be seen from ten metres.** Here the eye. Say it once, near the first of them: in the Hollow Sun a warden
  scratched it into the wall.
- **The first is alone**, in open floor, with the way out behind the player.
- It takes 1.5 s to wake (`ai.json` `hangs.wakes_s`), with its sound, before it takes a step.

## What happens

- It wakes for a visitor within `statue`, for a shot and for harm of any kind. Sneaking brings one nearer.
- While two foes are busy with a visitor, the next ones stay stone. It is not called along by another camp.
- With nobody near for 6 s it walks back to its place, turns the way it stood and is stone again.
- Its name and its mark on the map show like those of any other foe that waits: with Cunning.

## In the code

`game/src/host_hangs.rs` decides, together with what hangs under a roof: both wait, let go and return. `game/src/bodies/awakening.rs`
draws. The same `awakening` without `statue` is a guard on its rounds that stands like a statue wherever it stops.

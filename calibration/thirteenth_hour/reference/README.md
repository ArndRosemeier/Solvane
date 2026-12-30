# Targets for the rooms of the palace

Each picture repaints one frame of the game, taken 2026-12-29 at version 1.041 with
`SIGHT=thirteenth_hour` ([how](../../sights/README.md)) at 1280 x 720: same camera, every large shape
kept. Model: `meta/muse-image-2`, 16:9, the frame as `--ref`. They say how much there is to see from
close by, not what the palace is (that is [the concept](../concept/README.md)).

| Picture | View (`SIGHT_VIEWS`, eye > look) |
| --- | --- |
| [kitchen_near](kitchen_near.webp) | `-4.23,1.25,93.25>-4.11,1.1,96` |
| [supper](supper.webp) | `0,113.56,2>-0.41,113.25,-3` |
| [kitchen_room](kitchen_room.webp) | `9.4,1.75,100.5>-5.9,1.9,79.8` |
| [garden](garden.webp) | `-74.7,1.75,10.5>-90,1.9,-10.2` |
| [library](library.webp) | `-64.3,37.75,-75.3>-76.9,37.9,-92.4` |
| [suite](suite.webp) | `129.7,16.75,74.7>117.1,16.9,57.6` |

Prompt: "Repaint this exact game frame, same camera, same composition, keep every large shape where it
is, as a finished AAA fantasy game screenshot of a Victorian palace built of glass. Realistic materials,
rich fine detail, no people, no text.", then what the room holds:

- kitchen_near: a cook's worktop with bread, painted china, a candelabrum and roses before etched amber doors
- supper: supper for two under white linen, cut crystal, silver and roses
- kitchen_room: a great kitchen with a chequered honey floor, a black range, dressers, hanging copper and herbs
- garden: a lush conservatory, planters, vines and fallen petals
- library: walnut bookcases with ladders, reading tables, carpets and globes
- suite: a canopied bed, a wardrobe, armchairs, a screen, trunks and carpets

## What they taught

- The floor carries a room this large: two tones of tile with gold in the joints, and carpets.
- Columns want a carved foot and head, and flutes between them. A plain shaft reads as a pipe.
- Cases have a back, a plinth and a cornice. Books stand in uneven rows with gaps.
- Glass walls need something solid at their foot, or the room has no edge.
- Copper hangs in crowded rows. Three of a thing look like a sample.

## Pictures in the game

The carpet and the six oil paintings (`game/assets/props/palace/pictures/`) are from the same model,
shrunk to 512 px.

- `carpet`: "Flat orthographic top-down picture of one whole rectangular antique carpet filling the frame
  exactly edge to edge, no floor visible, no fringe: deep wine red and midnight blue wool with ivory and old
  gold, a central medallion shaped like a clock face without numerals, scrolling acanthus and ferns, broad
  patterned border, worn pile, faded patches, visible weave, even flat light, no shadows"
- the paintings: "Victorian oil painting, thick visible brushwork, craquelure, aged varnish, rich dark palette
  with amber light, no frame, fills the whole picture, no text, no letters.", then
  - `palace`: "A palace built entirely of glass and brass floating above a harbour town at night, lit from
    within, a great clock tower in its middle"
  - `supper`: "A long supper table laid for thirteen in a glass hall, candles burning, all chairs empty, one
    chair pulled back"
  - `watch`: "Still life: a golden pocket watch with no hands, cream roses, a half peeled lemon and a crystal
    goblet on dark velvet"
  - `garden`: "A lone gardener with a lantern in a vast glass conservatory of giant ferns at dusk, seen from
    behind"
  - `storm`: "A thunderstorm held inside a huge glass globe on a brass stand, lightning lighting a dark study"
  - `stair`: "Endless glass staircases climbing into violet clouds, tiny figures with lamps on them"

## Ada's room

`ada_room_in.webp` repaints `ada_room_in_frame.webp`, our own frame of 2026-12-29 from the end
of the passage (`HOUR_VIEWS="entrance:0,-10.6,1.75>entrance:0,2,4"`, `HOUR_SKY=18.4`).

- Model: `meta/muse-image-2` (OpenRouter), `--ref` the frame, `--aspect 16:9`.
- Prompt: "Repaint this same frame, same camera, keep every shape and every thing where it is.
  Realistic, painterly fantasy RPG environment: the living room of an old lady on all six sides
  of a rounded room, late-Victorian Gothic, warm honey lamplight at dusk, walnut parquet with
  gold inlay, gold tracery in round windows, flagstones in the winter garden, worn velvet, real
  wood, plants with depth, soft contact shadows, small lived-in clutter. Adult, restrained. No
  text, no letters, no UI, no watermark."

What it asked for, and what became of it:

- a hearth of rough warm stone where ours was white and smooth: done (limestone set);
- planters of woven withies where ours were brass bowls: done;
- darker, clearer panes with small rounds of colour in the tracery: done;
- buttoned velvet on chairs and sofas: open, ours is plain cloth.

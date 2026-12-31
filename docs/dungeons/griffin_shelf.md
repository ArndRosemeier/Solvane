# The Griffin Shelf

**Egg and feather thieves have climbed the griffins' cliff, and the griffins throw them off again.** For characters of level 11 to 14, in the lip of the sea cliff north-west of Oakhaven. Its twist: the wind. Where dry grass grows on the open ledges, it lies down in a wave, and two or three seconds later a gust carries along whoever stands in it.

Reworked on 31 December 2026 by [the principles](PRINCIPLES.md). Shape, doors, wind and finds: `data/dungeons/griffin_shelf.json`. Who lives there: `data/encounters/griffin_shelf.json`, `data/bestiary/griffin_shelf.json`. Look: `data/looks/dungeons/griffin_shelf.json` and `game/src/dungeon/landmarks/griffin_shelf.rs`. Pictures: `calibration/griffin_shelf/`.

## The way through

| Room | What is there |
| --- | --- |
| The rangers' crawl and the wind hall | Two of Halfrope's people keep the door: a thief who wants your back, a lookout who whistles. |
| The lower shelf | Two fledglings and the first view down. |
| The way along the drop | The thieves' hand-line on iron pins, one span parted. The first gust blows here. It carries one back along the way, never over the edge. |
| The flying school | The empty ground between the two parties. Both cross it and fight. A gust blows over its seaward half and carries one over the lip, on to the landing 9 m below. The back wall is out of the wind. |
| The feather cave, by the tunnel at the back | Corin Halfrope, a rope hand, and the crates packed for Valenport. |
| The crown way, up from the cave | Rope hands carry eggs here. A barred door, with the rope that hauls up its bar right beside it. |
| The old nest, by the grassy way outside | A nest aunt, home of the griffins. A gust blows on the way up and carries one back. |
| The crown | Both ways meet. A fledgling, and Not Again with her three eggs. |

The hill behind the crown can be climbed from the land. Whoever comes that way meets Not Again first. That was so before and is left so.

## Two sides

Both attack on sight. Kill one thief and the griffins let you be, kill one griffin and the thieves do, as [everywhere](PRINCIPLES.md). *Dropped Four Times* asks for four thieves, so whoever does the quest walks among tame griffins afterwards, until they hurt one. Not Again keeps apart and forgives nobody.

Thieves: 2 at the door, Halfrope at home, pairs `plume` (to the ledge), `eggs` (crown way, from normal density) and `ropes` (school, high). Griffins fly alone: two of their own level at once beat nine of the 14 classes, one is a fair fight for all of them. One on the shelf, one at the crown, the aunt at home, and `wind` (school and ledge), `crest` (an aunt, up to the crown, normal) and `draught` (school, high).

## What is hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The landing | under the seaward lip of the school. The wind shows it to everybody sooner or later | one sees it from the lip |
| The carrying-house, with the sling that brought Not Again back up four times | inside the rock, open from the landing | the dark mouth in the wall |
| Its door into the wind hall, a way in behind the shelf | the hall's north-east wall | prints that end at the stones, a draught |
| Its door into the feather cave, behind Halfrope's back | the west wall of the cave | scrapes on the floor, a clean joint |
| The rangers' night room | the east wall of the flying school | prints, scrapes |
| Small finds | words in the carrying-house, a stone in the night room, the bottom of an egg crate, a string of egg bells across the thieves' tunnel | [secrets](secrets.md) |

## Changed on purpose

- The two updraughts, wind with a health bar, are gone. The wind is the place's own now.
- The crown way opened by a rope ladder on the far wall of the cave, 40 m from it. The rope hangs beside the door now. *The Other Half of the Rope* says so.
- Not Again and the plank with her name stay as they were.

## What the ledges look like

`open_air.bare_rock` (0.55 here) lets that much of a ledge's floor be the cliff's own rock, in patches between the earth. Heather, avens, saxifrage, crowberry, edelweiss and gentians grow in the cracks (`alpines`). No grass among them: dry grass means wind. A gust's grass stands only where the ledge has ground (`Warren::open_floor`), never on the air past its lip.

# The Heart of the Machine (Underways, level 22 to 26)

**In one sentence:** the great flood engine under Cinderwick still runs, and it defends itself.
**The danger:** a fight is heard. A hatch opens, a mender comes out and solders its friends together until somebody stops it.

Way in: northwest from the procession in the Buried City, down the dial.

## How it plays

- **Guards and leaks.** Bronze with teal light belongs to the machine: walking relief valves, Rustbloom, the
  Regent. Fire that walks is what leaks out of its pipes. There is nobody else, apart from three who moved in:
  the Borrowed Breath, Old Knocker and the Sump King.
- **Hatches** ([nests.md](nests.md), A hatch) are round doors in slabs of marble with a lamp over them. One that
  hears a fight turns its wheel for five seconds, then one mender comes out. The next comes when that one has
  fallen, as long as the fight lasts. The first hangs in the first hall, with the standing order beside the entrance.
- **Four answers:** break the hatch first (it is weak to blunt blows), draw the guard out of its hearing, kill
  the mender first, or interrupt the two and a half seconds it solders.
- **Steam** from gratings beside the great pistons hurts machines more than you ([steam.md](steam.md)).
- **The Pressure Regent** stands in the middle of the flood works with two hatches, and mends nothing itself.
  Whoever finds the overseer's window can break both hatches before it knows.
- The levers in the Heart decide something for all of the Underways. That stays as it was, and nobody fights there.

## Shape

| Room | What is there |
| --- | --- |
| Piston hall | three great pistons and two flywheels that keep one beat, a valve on its round, the first hatch |
| Equaliser | the Borrowed Breath under a great fan |
| Bleed valve | Rustbloom and one hatch: the menders have not quite given it up |
| Flood works | the Regent on its ring of brass, two hatches, two gratings of steam |
| Heart | the two boilers and the levers |
| Hammer, waste weir | Old Knocker, the Sump King. The way round, back up through the siphon |
| *Overseer's box* | hidden: behind a loose plate in the piston hall a crawl leads to a window high over the Regent |
| *Lost stores* | hidden: behind painted rivets at the waste weir, everything that was ordered twice |
| *Maker's cell* | hidden: between the two boilers of the Heart |

## Where it lives

Rooms and fittings: `data/dungeons/underways.json` (wing "Heart of the Machine", ids `heart_*`). Foes and hatches:
`data/encounters/underways.json` (`uw_hatch_*`), `data/bestiary/underways.json`, trade `mender` in `data/mob_trades.json`.
Furniture and what moves: `game/src/dungeon/landmarks/heart_works.rs`. Models: `tools/creatures/heart_machines.py`.

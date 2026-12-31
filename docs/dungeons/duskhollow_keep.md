# Duskhollow Keep

Level 15 to 26, on a hill in Duskhollow Fen. Reworked on 2026-12-31 by the [principles](PRINCIPLES.md). Nobody has played it yet.

**Who lives here:** a dead baron and the household that still waits on him. **The twist:** the servants go through the walls. An oak panel rattles, somebody hurries along behind it, and four seconds later it flies open. The ways behind the panels stay open from then on, for the player as well.

## The way

The keep above ground, its stair, the vigil and the Ossuary are masonry (`game/src/dungeon/keep`). The rock round them, and everything below stairs, is `data/dungeons/duskhollow_undercroft.json`. The masonry stands in that rock: change both together (`eastern_descent_meets_a_dry_carved_floor`). Heights are metres over the yard.

| Where | Floor | What is there |
| --- | --- | --- |
| Gate, yard, banquet hall, library, bell tower | 0 and up | as before. In the hall an oak lobby stands against the west wall: the first panel, with one maid behind it |
| The landing of the eastern stair | -14.85 | new: the stair rests here, and a passage leads west to the kitchen |
| The great kitchen, `great_kitchen` | -14.85 | two ranges with a fire, and Marta Hollin, the cook. She calls "Service!", and a footman comes out of the wall |
| The servants' hall, `servants_hall` | -14.85 | one long table; home of the household |
| The scullery | -14.85 | where Wat Hollin washed up |
| The wine cellar, `wine_cellar` | -18.5 | casks in two aisles, a blood-wraith between them |
| The vigil and the Ossuary | -21.5 | as before, with a panel in the vigil's east wall |

## What is hidden

- **Wat's window** (`wats_shutter`, scullery): the way the only survivor took, out to the open hill. It is a short way out, and whoever finds the cut in the hillside comes in by it.
- **The lady's rest** (`cellar_rack` in the cellar, `ladys_panel` in the vigil): Baroness Maud had a room made without a door. From it one gets into the vigil behind the watch of the stair.
- The way behind the kitchen's panel leads to her as well, so whoever fights the cook and then looks where the footman came from finds the secret without a clue.
- The butler's stone in the servants' hall, and what Wat scratched beside the sink.

## Who is there

- **Footman** (`vane_footman`, trade `brawler`) and **maid** (`vane_maid`, trade `cutpurse`): people in the livery of the house, family `skeleton`, so every weapon hurts them.
- One [crew](crews.md), `dv_household`, out of the servants' hall: a pair carries dishes between hall, kitchen and stair, and from normal density another fetches wine.
- **Marta Hollin** and **Maud, Baroness Vane** are named and give gear.

## Shared part made here

**`wall_panel`** ([nests](nests.md#a-wall-panel)): a pair of oak leaves that anybody can put in the mouth of a passage.

## What stands in the rooms

The hearth, the bells, the laid table and the casks are one set piece, `game/src/dungeon/landmarks/household.rs` (`entrance_style: "household"`). The plates lie on the four trestle tables of the look file: move the tables and `ACROSS` and the four `z` there go with them.

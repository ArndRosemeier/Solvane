# The den of the ale thieves (Forgotten Cellars)

The worked example of [the principles](PRINCIPLES.md), built 2026-12-31 from [the example page](smuggler-den-example.md).
Situation in one sentence: *thieves who save the goods before they save each other.*

**How to get there.** Cinderwick, down the market grate, and follow the casks southeast to the cooperage under the inn.
Its west door is theirs. Pax Bell at the inn has the errand "A Cooper's Wages" (level 5).

## The place

All pieces are called `den_*` in `data/dungeons/underways.json`; the depth is 11 m under the cooperage.

| Room | What it is |
| --- | --- |
| `den_steps` | the stairs down from the cooperage door, with bottles on a string |
| `den_store` | the cask store: great tuns on cradles, chalk hoops, a cask that holds no ale |
| `den_common` | where they live: table, stove, bedrolls, the hoist shaft in the ceiling |
| `den_shop` | Dilly's workshop: a half made barrel over a fire basket, shaving horse, staves |
| `den_back` | the back store, behind the false wall |
| `den_nook` | the old cooper's room, behind loose bricks in the workshop |

Four ways in: the cooperage door (key on a cask-hand's belt), the hoist shaft in the cooperage floor (11 m, about a tenth of one's health; one drops in and
cannot climb back), the false wall where the wet prints end, and the cart gate to the Rustworks (barred from inside; blows
open it, and everybody hears them).

## Who lives there

Crew `ale_thieves` in `data/encounters/underways.json`, creatures in `data/bestiary/underways.json`: Dilly Hoop and a cutpurse
at home, and one pair out at low density, two at normal, four at high. All of them eat at home from 19 to 21:30. On a lasting
alarm they carry Dilly's pay chest out by the cart gate. Only the pair `casks` crosses the way to the inn; a test keeps it so.

Fights (`cargo run --release -p solvane_sim -- --dungeon underways`): each pair is won by every class alone at its level in at
least 80 % of the fights. Dilly with a cask-hand was too much for one player, so her company is a cutpurse.

## What differs from the example

- The cask-hands are the shared trade `shield_bearer`; mixer, lookout and cutpurse are shared trades too.
- Left out, because no shared part exists for them: Dilly's deal, the knock, the talk behind the door, the barrel that breathes.
- The chalk hoops are there to be seen; nothing counts them.

## Lessons

- A new room must stand in the `pieces` of its wing. Without that it has bare rock, no level band and another roof.
- A barrel roof is low along its two long walls: `chamber_spot` measures 2 m up, so keep furniture inside 0.85 of the half width.
- A round's points lie on the middle line of the passages. Two points on either side of a room's mouth cut through the wall.
- A hoist shaft that joins two storeys is a chamber with a flat roof of its own (`form`).

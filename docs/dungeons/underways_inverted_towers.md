# The Inverted Towers (Underways, level 15 to 19)

**In one sentence:** stone watchmen guard three towers that hang upside down on chains over a lake.
**The danger:** they shove. Whoever goes over the edge lands in the water sixteen metres down, and has to
find the way back up.

A tower that touches no ground pays no ground tax. The architect's plan was stamped the wrong way up, and
the masons built what was approved. The spires point down, the windows stand on their points.

Ways in: the cooling chute from the east side of the Underways, the bracket stair from the Cartographer's Turn, or up
the bell stair from the Buried City.

## How it plays

- **The landing teaches it.** A watchman stands there like a statue, one hand up, opposite one that is dead.
  In his chest hangs a lantern, and it lights when somebody comes near ([statues.md](statues.md)). He wakes
  on firm ground: here his shove costs nothing. Behind him the first walk begins.
- **The watchman** (trade `watchman`): *Move Along*, both hands, seven metres back; step aside or have a wall
  behind you. *Loose Coping*, a stone from afar. *Lantern in the Face* slows you before the shove. Half
  broken he goes stiff as a statue and takes less, unless somebody interrupts him.
- **The walks** are slabs on chains, five metres wide, with half a kerb. Watchmen stand on them or walk their
  rounds, one at a time. Fight with your back to a tower, or lure them to one.
- **The lake** hurts nobody. The ledge round it leads to two stairs: the drain stair at the south end, up to
  the landing, and the bell stair in the northwest, up to the north landing. The Copper Draft keeps the northeast corner, off both ways, with what the last
  lodger was carrying. Watchmen
  who fell stand on the shore. Two of them still work.
- **The Warden of Chains** on top of the first tower has drawn eleven of the pins that hold the place up.
  *Final Notice* throws nine metres, inside a walled court. *Falling Arch* is a ring round it.

## Shape

| Where | What is there |
| --- | --- |
| Landing | the first watchman, the notice, the sign |
| First tower, below | the architect's plan; ways to the lodgings, the third tower and the far walk |
| First tower, on top | the chain court: the Warden and the great pins |
| Second tower | below the Lodger's rooms with something on the bedpost, above the Lodger |
| Third tower | the turning stair between the two floors, with a watchman on his rounds |
| West stair and high chain | from the lodgings up to the market side |
| Lake shore | what fell. Two stairs up |
| North landing, tide turn, belfry | down to the Buried City |

**Hidden.** The masons' way: a block in the north landing swings back, a stair climbs to their room with the
strike fund, and from there a walk leads to a blank wall. Behind it is the court: one comes to the Warden
from behind, past the third tower and its guards. On the north shore wet prints end at a wall: somebody was
pushed off nine years ago, moved in, and has paid no rent since. A loose stone and two lines cut in the wall besides.

Density: a night porter in the first tower, a second guard on the upper walk and on the drain stair. Never a
bigger fight.

## Where it lives

Rooms, water, walks (`"kind": "hung"`) and finds (`towers_`) in `data/dungeons/underways.json`; guards in
`data/encounters/underways.json`; trade in `data/mob_trades.json`; stonework, chains and walks in
`game/src/dungeon/landmarks/towers.rs`. The towers are the pillars of the room `drop`: move a pillar, and
facing, windows, spire and chains go with it. Creatures: AssetGenerator, `creature_stone_watchman` and
`creature_chain_warden`; the dead ones are poses of the first (`tools/creatures/dead_watchmen.py`). Pictures
aimed at: `calibration/underways/towers/concept/`.

**The land is shared.** The Under-Vaults of Cinderwick begin at x -1366, and a dungeon with a way in from a
town may not reach over another's land. `cargo run --release -p solvane_areas --example bounds -- underways`
says in a second whether it does.

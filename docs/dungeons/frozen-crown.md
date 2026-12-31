# The Hall of the Frost-Thane and the Sky-Roost of Vaelryx

[Neon's plan for the Hall](hall-of-the-frost-thane-plan-neon.md) · [Neon's plan for the Roost](sky-roost-of-vaelryx-plan-neon.md) · [Vertical routes](verticality.md) · [Hall data](../../data/dungeons/hall_of_the_frost_thane.json) · [Roost data](../../data/dungeons/sky_roost_of_vaelryx.json) · [Concepts and paint-overs](../../calibration/frozen_crown/reference/README.md)

Two sides of the same old war, and built to be told apart at a glance. The Hall is square, black and hewn, lit by fire: everything in it is made, and made for people five metres tall. The Roost is round, blue and wind-cut, lit by crystal and by the sky: nothing in it is made except what its guests brought.

## The Hall of the Frost-Thane (48–58)

Made anew: who lives there now, the empty throne, the Long Stare below it and the way in from the shore are in [its own page](hall_of_the_frost_thane.md).

The gate is at 4633, -6410, on the slope above the Last Fire. Behind it the Gate of Skulls (y 90) offers three ways on, and all of them meet again:

| Way | Rooms | What it asks |
| --- | --- | --- |
| Up, the wall walk | three bastions under the open sky (y 106), then the Great Mead-Hall (y 102) | A patrol walks the wall. Skadi drinks at the far end of the hall |
| Down, through the works | barracks (y 88), the Rune-Anvil foundry and its vault (y 84), then up to the Oath Table | The forge floor heats twice every twenty seconds or so; stand off the glowing iron. Hrungnir carries the vault's key |
| Between, the thralls' way | kennels (y 86), then the undercroft below the benches (y 96) | Narrow, low and quiet; it comes up under the tables |

The Oath Table (y 96) joins the ways again before the throne (y 104). Lifting the bar there opens the thralls' stair, a short way back to the undercroft and the gate.

## The Sky-Roost of Vaelryx (52–60)

The wind-cut is at 2360, -7155, a few steps from the Last Table. One way leads up through a shed skin and the honour guard's hall to the Aerie (y 205), out over the sea. From there two bridges of rock hang between crags under the open sky, with a sheltered egg cave between them. They end at **Two Drafts** (y 217), where the warm wind meets the cold one:

- **the warm way** leads down to the hoard and Aurelion (y 211). Its chain drops a stair straight back to the honour guard's hall;
- **the cold way** leads up to the Gallery of Fallen Titans and Kaelithra (y 222);
- **straight on**, a stair climbs to the Winter Eye (y 226) and out to the crater of the Crown-Rim, where Vaelryx lies (y 230).

The three dragons can be fought in any order.

## Building more of this

- **Rooms under the open sky** (`open_air` in a dungeon file, `areas/src/dungeon/open_air.rs`). `ledges` name the pieces whose floor is the land itself: the land is brought to their floor, `margin_m` beyond their edge, then falls at `fall` and rises at `wall`. `gulf_m` and `gulf_width_m` cut the land away on both sides of a way, which makes a bridge of it; `rim_m` raises a crater's edge. `exits` name the tunnels that come out onto a ledge.
- **Set pieces.** `game/src/dungeon/landmarks/blocks.rs` has hewn blocks, basalt columns, heaps, timbers and chains; `thane.rs` and `roost.rs` lay out the rooms with them. `dunes` in `roost.rs` lays loose stuff over a floor and up a wall as one surface, and `skirt` puts rubble and drifts at the foot of any room's wall while it keeps doorways and chests clear.
- **Big props** can hang (`up_m`) and lean (`pitch_deg`) in a looks file's `places`.
- `cargo run --release -p solvane_areas --example warren_check <id>` lists what is wrong with a plan before anything is drawn: thin rock between two pieces, doors off their floor, ways too steep.
- **Look at a boss in its room** without the game: `WARREN_ID=<id> GNOLL_MOBS=<camp>,... GNOLL_VIEW=here GNOLL_EYE=x,y,z GNOLL_LOOK=x,y,z` on `calibration/gnollcrag` puts the creatures of these camps (or of every camp whose id starts so, `hall_`) where they live; `GNOLL_ACT=cast` or `aloft` shows them at it. `GNOLL_FIGHT=<camp>` lets its first creature fight there by the game's own rules (`calibration/gnollcrag/src/fight.rs`). One view takes 3 to 5 GB and about a minute and a half without a graphics card. Hang nothing lower than the tallest giant that lives there (Skadi: 8 m, 10 m with the staff).
- Slow tests: `frost_thane_walks`, `sky_roost_walks`, `walk_authored_wings`, `cave_walkers_go_out_and_back_on_the_carved_floor`, and `dungeon::faults` with `DUNGEON=<id>`.

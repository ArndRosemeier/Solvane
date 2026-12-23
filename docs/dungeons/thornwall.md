# Thornwall Estate

A walled garden estate gone to ruin on the terrace between the King's Causeway and the Valen, west of the Wayfarer's Rest. It is a haunted major for levels 12 to 20 ([#481](https://github.com/ArndRosemeier/Solvane/issues/481), bible ch. 03 §11). Arnd approved the site, both Wonders, the levels and the overlap with the Keep on 2026-12-14.

**Built for one party, often a single player.** Solvane is not an MMO. A camp holds one or two mobs and stands at least 20 m from the next. Patrols keep to their own lane, so a player pulling one camp is not caught by the next from behind.

## The plan

- **The lane and the gate.** `thornwall_lane` leaves the causeway and ends at the gate (`[1304, -324]`). The map place `thornwall_estate` is at `[1265, -388]`.
- **The estate frame** (`areas/src/continent/thornwall.rs`, `Estate`):
  - +v leads in from the gate and +u is to the left (west). The frame's yaw is -149° and the floor is at 18.05 m.
  - The lower terrace lies at v < 63: gate lodge, cypress avenue, stable yard, coach house and kitchen garden.
  - The upper terrace lies at v > 67, `RISE` (1.8 m) higher: the fountain forecourt, the haunted court, the servants' range, the family plot, the chapel, the house, the fallen east wing and the orangery.
  - A stair links the two terraces.
- **Walls and ruins** are Engine masonry (`game/src/dungeon/thornwall/stone.rs`) in grey limestone with moss, lichen and stains.
  - Every standing panel gathers ivy and drops blocks at its foot.
  - The cypress avenue, wild hedges and box beds are in `garden.rs`. The red linen markers along the foot of the terrace share the abbey’s animated ties.
- **Walk-in buildings** include the gate lodge, stables, coach house, chapel and three-storey manor. The forecourt path turns towards the manor door at `MANOR_DOOR` ([12, 100]).
  - The ground-floor hall leads to a stair against the east wall. Cross the gallery to climb the west stair to the private chambers.
  - `houses::layout` gives Engine the same interior for the visible rooms, physics, routing and combat sight. `houses::Floors` knows every storey and stair: mob heights (`MapTowns::raised_floor`, `camp_floor`) and one walk map per upper storey of the manor (`SiteRules::upper`, with the stair wells and the hole fenced off). Mobs keep to their own floor.
  - Every building is an Engine ruin (`Style::ruin`, `houses::ruin`): plaster fallen to the stone, boards gone, litter and dirt; the coach house least, the manor most. The manor's roof fell in over the front of the great hall (`RoofFall` a 9, b -3.75, through both upper floors); the wreck lies on the hall floor and daylight falls through all three storeys. Keep the hole clear of the stairs (a ±21) and the chambers' partitions (b 1.5).
  - No grass or flowers grow on the floors of the roofed buildings (`thornwall::under_roof`, used by `land.rs`).
  - Run `cargo test -p solvane_game --lib the_estate_can_be_entered_and_left_on_foot -- --ignored` to walk the five entries, both stair flights and the orangery in both directions.
- **Props** are AssetGenerator models in `game/assets/props/thornwall/`: urns, headstones, crosses, the dry fountain with the bronze Lady, and the orangery.
  - The specs and sources are in AssetGenerator (`tools/props/thornwall.py`, plus `assets/sources/prop_thornwall_*` for the fountain and orangery).
  - The yard's carts, crates, barrels and firewood are shared camp props.
  - All of these are placed by `ornaments.rs`.
- **Camps** are in `data/encounters.json` under `maps.thornwall_estate`, in estate-local coordinates. `Camp::place_in_site` rotates each formation, facing, shelter and patrol with the lane.
  - The Red-Briar highwaymen hold the lower terrace. Captain Rook, the last Thornwall heir, holds the coach house.
  - River mist-wraiths, ivory skeletons and a weeping banshee haunt the upper terrace.
  - The manor is haunted on every floor: ivory skeletons in the great hall and under the fallen roof, a tome-bound spectre by the gallery's shelves, a weeping banshee in the chambers. A camp in a building gives `y`, the height of its floor over the gate (hall 2.0, gallery 6.2, chambers 10.4); `every_manor_storey_is_haunted_and_its_mobs_stand_on_a_whole_floor` checks them.
- **Wonders** are `thornwall_singing_fountain` and `thornwall_orangery_at_dusk` in `data/wonders.json`, under `built_sites`. Both are placed through `wonders::BuiltFrame`.

## Under the house

The underground is a warren of its own, `data/dungeons/thornwall_undercroft.json`, whose `place` is the estate. Its rooms are given in the estate frame (floor at 19.437 m).

- **Ways in.** The grate in the kitchen garden (`[-26, 47]`) is open from the start. The dry well by the fountain (`[14, 84]`) opens from its rungs below and is the way back.
- **The Wine Cellars** (15–17): the great tuns under the grate's one shaft of daylight, and the butler's bottle store.
- **The Boat Cellar and the Cells** (16–18): the smugglers' quay on black water with its river gate, and two tiers of cells round a chained post. One cell has a candle and the names of those who were kept there (`thornwall/tally`).
- **The Root Cellar** (17–19): where the briar broke through the larder wall, and the foot of the well.
- **The Crypt Below the Chapel** (18–20): the family crypt with Maribel's own open tomb, the ossuary, the mourners' stair, and the heart of the briar under the orangery.
- **Stone.** `thornwall_cellars` (old brick over flags) and `briar_crypt` (pale ashlar) are used nowhere else.
- **Art** is in `game/src/dungeon/landmarks/briar/`, one file per room. `Room::arch` lays single stones along the rock as it was carved, `Room::recess` builds the cells, tomb niches and bays, `Room::briar` grows a stem with thorns and, where it lives, a thread of red light that beats after the heart (`briar.wgsl`).
- **Camps** are in `data/encounters.json` under `maps.thornwall_undercroft`, one or two creatures each. Lady Maribel waits before the heart, the Gardener stands in the orangery (`thornwall_orangery`, in the estate's camps).
- **Quests** come from Hester Fenn at Wayfarer's Rest: *Tam, Who Is Nine*, *Out of Season* and *Nobody Cut the Year*.
- **The servants' range** on the upper terrace is burnt out but furnished (`game/src/dungeon/thornwall/stone/range.rs`): the hall with the table laid for the last dinner, its hearth and the house bells, and the room where the servants slept.
- **Stairs must end on their room's own floor.** A passage that is still climbing where it meets a room leaves a ledge there. `DUNGEON=thornwall_undercroft` with the slow `walk_authored_wings` finds it.
- Concepts and paint-overs: [calibration/thornwall/undercroft](../../calibration/thornwall/undercroft/README.md).

## How to shoot it

1. Start outside the gate: `SOLVANE_DEMO=0 SOLVANE_SHOT=landscape SOLVANE_CLOCK=stop SOLVANE_AT=1319.4,-298.3`.
2. Move the camera with `SOLVANE_TOUR` cameras given in estate coordinates.
3. Shoot at 960x540. A run of ten views takes about 12 minutes on the cloud machine, which needs its swap file on.

The concept views and the paint-overs of the game frames, with their work list, are in [calibration/thornwall](../../calibration/thornwall/reference/README.md). The slow survey test is `game/tests/thornwall_survey.rs`.

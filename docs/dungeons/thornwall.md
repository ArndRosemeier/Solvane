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
  - `houses::layout` gives Engine the same interior for the visible rooms, physics, ground-floor routing and combat sight. Upper storeys use player physics. The estate navigation map still has a single surface per cell.
  - Run `cargo test -p solvane_game --lib the_estate_can_be_entered_and_left_on_foot -- --ignored` to walk the five entries, both stair flights and the orangery in both directions.
- **Props** are AssetGenerator models in `game/assets/props/thornwall/`: urns, headstones, crosses, the dry fountain with the bronze Lady, and the orangery.
  - The specs and sources are in AssetGenerator (`tools/props/thornwall.py`, plus `assets/sources/prop_thornwall_*` for the fountain and orangery).
  - The yard's carts, crates, barrels and firewood are shared camp props.
  - All of these are placed by `ornaments.rs`.
- **Camps** are in `data/encounters.json` under `maps.thornwall_estate`, in estate-local coordinates. `Camp::place_in_site` rotates each formation, facing, shelter and patrol with the lane.
  - The Red-Briar highwaymen hold the lower terrace. Captain Rook, the last Thornwall heir, holds the coach house.
  - River mist-wraiths, ivory skeletons and a weeping banshee haunt the upper terrace.
- **Wonders** are `thornwall_singing_fountain` and `thornwall_orangery_at_dusk` in `data/wonders.json`, under `built_sites`. Both are placed through `wonders::BuiltFrame`.

## Still to build

- The interior of the roofless servants' range.
- The cellars and the prison under the coach house, with the kitchen grate that leads down.
- The fountain shortcut back to the lower terrace.
- The crypt below the chapel with Lady Maribel.
- The Gardener in the orangery.
- Ghost recolours (`ag.py variant --recolour`).

## How to shoot it

1. Start outside the gate: `SOLVANE_DEMO=0 SOLVANE_SHOT=landscape SOLVANE_CLOCK=stop SOLVANE_AT=1319.4,-298.3`.
2. Move the camera with `SOLVANE_TOUR` cameras given in estate coordinates.
3. Shoot at 960x540. A run of ten views takes about 12 minutes on the cloud machine, which needs its swap file on.

The concept views and the paint-overs of the game frames, with their work list, are in [calibration/thornwall](../../calibration/thornwall/reference/README.md). The slow survey test is `game/tests/thornwall_survey.rs`.

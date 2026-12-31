# Thornwall Estate

A walled garden estate gone to ruin on the terrace between the King's Causeway and the Valen, west of the Wayfarer's Rest. It is a haunted major for levels 12 to 20 ([#481](https://github.com/ArndRosemeier/Solvane/issues/481), bible ch. 03 §11). Arnd approved the site, both Wonders, the levels and the overlap with the Keep on 2026-12-14.

**Built for one party, often a single player.** Solvane is not an MMO. A group holds one or two enemies. Pairs walk their rounds through each other's ground, so whoever waits a moment meets one pair and not three.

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
- **Who lives here:** the Red-Briars hold the yards, the dead hold the house, and they fight over the terrace stair between them. The hour decides who is out: bandits walk by day (6 to 20), the household by night.
  - **Rook's company** (crew `thornwall_coach_house`): Captain Rook and his hedge-witch in front of the coach house, and pairs that walk the drive, the stable range, the kitchen garden and, up the stair, the fountain court. After dark they keep to the yard.
  - **The servants' hall** (crew `thornwall_servants_hall`): a footman and a governess in the burnt range, and pairs that come down the stair at night to lock the gate. By day they stay in the range and in the west end of the great hall, so that the forecourt is quiet but the house is full. At night it is the other way round.
  - The monster density adds pairs, never a bigger fight.
  - **New foes with trades:** bruiser (brawler), lamplighter (firebrand) and lookout for the bandits; footman (shield-bearer), governess (hexer) and chaplain (grave-caller) for the house. All of the household's pairs have bodies, so any weapon hurts them; the wraiths, the spectre and the banshees keep to places of their own.
  - **The two sides** meet on two pieces of ground, below and above the stair (`clashes`). The gate watch and the cabbage thief stay out of it because quests need them.
  - **Coordinates.** Ordinary camps in `data/encounters/thornwall_estate.json` are in estate-local metres, and `Camp::place_in_site` turns formation, facing, shelter and patrol with the lane. What `crews` and `clashes` name is in world metres, as in every other place. `everybody_of_the_estate_can_walk_their_round` (slow, 1 minute) walks every leg.
  - The manor is haunted on every floor. A camp in a building gives `y`, the height of its floor over the gate (hall 2.0, gallery 6.2, chambers 10.4); `every_manor_storey_is_haunted_and_its_mobs_stand_on_a_whole_floor` checks them.
- **Wonders** are `thornwall_singing_fountain` and `thornwall_orangery_at_dusk` in `data/wonders.json`, under `built_sites`. Both are placed through `wonders::BuiltFrame`.
- **The last evening** is played in the great hall each night from 20 to 6, again and again: six of the family and their guests eat, drink the toast and fall asleep over the plates, and the Lady drinks last. One place is laid and empty (Rook's).
  - The table, the people and what they do second by second are data: `data/looks/last_evening.json`, a round of 48 s on the world's clock, so every seat of a party sees the same moment. Places are in the estate's own metres (`u`, height, `v`).
  - The code is `game/src/dungeon/last_evening.rs`, a `Folk` of nameless people. It dresses them 110 m off and forgets them at 150 m. They are a sight and no fight: nobody can target them.
  - The Lady looks at whoever stands in the hall.
  - A chair faces away in the clip `bench sit`: in the data, ahead of a guest is minus z.

## Under the house

The underground is a warren of its own, `data/dungeons/thornwall_undercroft.json`, whose `place` is the estate. Its rooms are given in the estate frame (floor at 19.437 m).

- **Ways in.** The grate in the kitchen garden (`[-26, 47]`) is open from the start. The dry well by the fountain (`[14, 84]`) opens from its rungs below and is the way back.
- **Rook's hatch**, the way nobody tells of. Behind the coach house (`[48.6, 60.7]`, between its back wall and the garden wall) an open hatch drops into the captain's own cellar with one bruiser to mind it. Its far wall is false (`tw_rooks_wall`): footprints lead up to it and it lets a draught through. Behind it a short way ends on the gallery of the cells, over the one with the candle; on it are Rook's words to a prisoner he came too late for.
- **Who lives here:** the dead of the house, and their Turnkey has the keys. He is never in one place. He walks a round of some 300 m, from the cells through the root cellar and the wine cellar and back along the drive passage, alone, with a lantern that lights the brick before him and a ring of keys one hears from 70 m (`creature/the_turnkey` in `data/sounds.json`). When he sees somebody he shakes the ring for 2.5 s, and then his watch comes, one pair at a time.
  - **The Turnkey's watch** is the crew `thornwall_watch` in `data/encounters/thornwall_undercroft.json`. Its home is the lower cells. Pairs: `cellars` (footman and postilion, always), `roots` (from normal density), `gallery` (from high).
  - **New foes with trades:** under-gaoler (brawler), postilion (horn-blower), drowned lighterman (archer) and hauler (brawler) on the quay. Ghosts that only magic hurts are left to the bottle store, the crypt and the end.
- **The gate to the crypt** (`tw_crypt_gate`, in the wide way behind the root cellar) is locked. The key is on the Turnkey's belt.
- **Old Peter's way** goes round it. In the cells, one bay south of the candle, loose bricks close a tunnel that four prisoners dug under the root cellar. It comes up behind the gate. One of them is still digging.
- **The still room** behind the empty rack of the bottle store is where the Lady mixed the last toast: seven glasses filled, one not, which fits the empty place at the table in the great hall.
- Small finds: a loose brick in the way to the bottle store (`tw_pells_stone`), Rook's tripwire on the ramp to the landing (`tw_ramp_wire`).
- The gallery of the cells is 5 m wide (`ledges`), so that a pair passes between the rail and the bars.
- **The Wine Cellars** (15–17): the great tuns under the grate's one shaft of daylight, and the butler's bottle store.
- **The Boat Cellar and the Cells** (16–18): the smugglers' quay on black water with its river gate, and two tiers of cells round a chained post. One cell has a candle and the names of those who were kept there (`thornwall/tally`).
- **The Root Cellar** (17–19): where the briar broke through the larder wall, and the foot of the well.
- **The Crypt Below the Chapel** (18–20): the family crypt with Maribel's own open tomb, the ossuary, the mourners' stair, and the heart of the briar under the orangery.
- **Stone.** `thornwall_cellars` (old brick over flags) and `briar_crypt` (pale ashlar) are used nowhere else.
- **Art** is in `game/src/dungeon/landmarks/briar/`, one file per room. `Room::arch` lays single stones along the rock as it was carved, `Room::recess` builds the cells, tomb niches and bays, `Room::briar` grows a stem with thorns and, where it lives, a thread of red light that beats after the heart (`briar.wgsl`).
- **Camps** are in `data/encounters/thornwall_undercroft.json`, one or two creatures each. Lady Maribel waits before the heart, the Gardener stands in the orangery (`thornwall_orangery`, in the estate's camps).
- **Quests** come from Hester Fenn at Wayfarer's Rest: *Tam, Who Is Nine*, *Out of Season* and *Nobody Cut the Year*.
- **The servants' range** on the upper terrace is burnt out but furnished (`game/src/dungeon/thornwall/stone/range.rs`): the hall with the table laid for the last dinner, its hearth and the house bells, and the room where the servants slept.
- **Stairs must end on their room's own floor.** A passage that is still climbing where it meets a room leaves a ledge there. `DUNGEON=thornwall_undercroft` with the slow `walk_authored_wings` finds it.
- Concepts and paint-overs: [calibration/thornwall/undercroft](../../calibration/thornwall/undercroft/README.md).

## How to shoot it

1. Start outside the gate: `SOLVANE_DEMO=0 SOLVANE_SHOT=landscape SOLVANE_CLOCK=stop SOLVANE_AT=1319.4,-298.3`.
2. Move the camera with `SOLVANE_TOUR` cameras given in estate coordinates.
3. Shoot at 960x540. A run of ten views takes about 12 minutes on the cloud machine, which needs its swap file on.

The last evening alone, in the real hall, takes a minute with the example `folk`: `FOLK_EVENING=<second of the round> FOLK_HALL=1 FOLK_STEP_S=2 FOLK_FROM='14,5,104' FOLK_TO='6,3,110'` (switches: [calibration/townsfolk](../../calibration/townsfolk/README.md)).

The concept views and the paint-overs of the game frames, with their work list, are in [calibration/thornwall](../../calibration/thornwall/reference/README.md). The slow survey test is `game/tests/thornwall_survey.rs`.

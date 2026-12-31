# The Root-Maw Abyss

[Layout study](verticality.md) · [Neon’s wider proposal](root-maw-abyss-plan-neon.md) · [Dungeon data](../../data/dungeons/root_maw_abyss.json)

**House Drath poisons the great roots, and the things that live in the roots fight back.** Level 25 to 38, for one player or a few.

**The twist:** the house hunts in pairs that one sees only as a shimmer in the air, until they strike
([veiled pairs](crews.md#pairs-that-go-veiled-veiled)). And the two sides are at war ([sides and clashes](../SPINE.md#dungeons)):
whoever harms only one of them is left in peace by the other.

## Who lives here

| Side | Where | What they do |
| --- | --- | --- |
| House Drath | The binding post south of the crown (`maw_drath_blind`), the tap in the scar, the conch, the weavers' store (`maw_silt`) and Arch-Weaver Vexis at the loom | Two crews with a home each. Assassins walk veiled: from the binding post round to the knot and out on the crown, from the store down the snares and up the thread. Binders curse and stay at home |
| The creatures of the roots | The crown, the sap gallery, the great root's foot and everything below | Bark-wardens hold the bridges, crystal-spiders hang under the roof, myconids grow from closed caps, mind-leeches drift over the water |
| Neither | Isk Dimmet in a gallery off the snares | Sells to everybody |

They meet in the middle of the crown and below the drain. The closed caps (`young_cap`) let one myconid out each when somebody comes
near; cut down while they are shut, nobody comes. Those on the shore of the black pool open when the Leviathan draws its
**deep breath**: break the cast, or cut them down first.

## What is hidden

| What | Where | The clue |
| --- | --- | --- |
| The singers' stair: from the great knot to a hall with the last verse, a well, and out behind the weavers' store. A way round everybody, level 26 to 32 | South of the knot, on the short way to the binding post | A draught, footprints |
| The other end of it | East wall of the weavers' store | A draught, a clean joint |
| The last warden's hollow, shut from the inside | East of the silver niche | Light, a clean joint |
| The poison store of the house | North of the conch | Scratches, a clean joint |
| The camp of the lamp bearers, who came down before you | West of the drowned lamps | Light, footprints |

## Quests

Nemi in Vael-Root wants the three verses of the singers' song (31). Sireth in Morrow pays for assassins and for Vexis (34). Arel in
Vael-Root sends one down to the Leviathan (38).

## Walking it

Enter from the Chasm of Falling Roots on the Emerald Reach. Both entrances and the three boss rooms appear in the dungeon teleport list.

| Approach | World X, Z | Route |
| --- | --- | --- |
| Root-Maw · The Crown | 8765, 1435 | Enter at level 25. At the knot, wait for the lone warden or take the longer south path past the binding post of House Drath. |
| Root-Maw · Spore Drain | 8940, 1495 | Enter the level 31–36 wing from the east. Take the thread north towards the root or follow the lumen passage down to the feeding fan. |

At the far end of the crown, wind down around the silver niche. Walk **back** through the amber hollow, twelve metres below the warden. Follow the sap past the scar to Thorn-Warden Briarsong. The next descent emerges on the vault floor. Look up for the blue gills. The same crossing is now forty metres overhead.

The lashings by the scar hold a shorter way down to the foot of the root shut. They are cut from above, on the side of the scar. The long path through Briarsong’s gallery remains available in either direction. The north passage reaches the conch, Arch-Weaver Vexis and a second descent via the brood. The lowest circuit loops around the Mycelial Leviathan’s pool at elevation 58.

![Schematic of the two approaches, the three heights in the root vault and the lower loops](root-maw.svg)

## Building another crossing

The centre lines in the dungeon file describe the **air** to carve. A `crossings` entry of kind `hollow_root` (the original `root_spans` key still loads) supplies the **floors** across the void. Give it two level endpoints in metres, a walk width and the vertical separation of the two decks. Extend both ends into supported ground. Give each route a tunnel in its own wing. Keep the enclosing chamber in the wing that owns the lower floor.

- `areas/src/dungeon/crossing.rs` tests the footprint and whether a sightline crosses a deck. `Warren::floor_below` picks the higher of terrain and the first reachable deck. The raised route takes precedence over the shared vault for wing labels.
- `game/src/dungeon/landmarks/roots.rs` builds root meshes and rail and floor collision in one local frame on the dressing worker. The room settings in `data/looks/dungeons/root_maw_abyss.json` choose fungi and bound roots. Combat, loot, keys, caches, discovery and the cheat list use the existing game systems.
- Run the game tests filtered to `root_maw` with `--include-ignored`, plus `walk_authored_wings` for the terrain survey. The latter checks all approaches and walks the centre lines with the dungeon dressing in place.

## Views

[Above](../../calibration/root_maw/shots/crown.png) · [Inside](../../calibration/root_maw/shots/hollow.png) · [Below](../../calibration/root_maw/shots/below.png) · [Art target and comparison](../../calibration/root_maw/reference/README.md)

Run `cargo run --locked -p solvane_game --example root_maw` with Engine verification frames 5, 11 and 17. This is a cutaway with the game’s carved rock and dressing. It omits surface biome paint, the party and live encounters.

This pass tests the two approaches and the three readings of the same root. It uses existing creature rigs with regional looks. The separate Sovereign arcade, a visible change to the tree at Vael-Root and custom creature sculpts remain proposals.

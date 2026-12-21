# The Root-Maw Abyss

[Layout study](verticality.md) · [Neon’s wider proposal](root-maw-abyss-plan-neon.md) · [Dungeon data](../../data/dungeons/root_maw_abyss.json)

## Walking it

Enter from the Chasm of Falling Roots on the Emerald Reach. Both entrances and the three boss rooms appear in the dungeon teleport list.

| Approach | World X, Z | Route |
| --- | --- | --- |
| Root-Maw · The Crown | 8765, 1435 | Enter at level 25. At the knot, wait for the lone warden or take the longer south path behind the Drath sentries. |
| Root-Maw · Spore Drain | 8940, 1495 | Enter the level 31–36 wing from the east. Take the thread north towards the root or follow the lumen passage down to the feeding fan. |

At the far end of the crown, wind down around the silver niche. Walk **back** through the amber hollow, twelve metres below the warden. Follow the sap past the scar to Thorn-Warden Briarsong. The next descent emerges on the vault floor. Look up for the blue gills. The same crossing is now forty metres overhead.

Follow the western wall to the lashings at the foot of the root. Release them to open a shorter return to the scar. The long path through Briarsong’s gallery remains available in either direction. The north passage reaches the conch, Arch-Weaver Vexis and a second descent via the brood. The lowest circuit loops around the Mycelial Leviathan’s pool at elevation 58.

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

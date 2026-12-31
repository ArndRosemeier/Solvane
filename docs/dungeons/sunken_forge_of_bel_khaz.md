# The Sunken Forge of Bel-Khaz

Level 18 to 30, the Ore Trace 1,020 m south and 320 m east of Khaz-Dûrn. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).
How the hoist, the furnaces and the lava were built: [bel-khaz-implementation.md](bel-khaz-implementation.md).

**Who lives here:** goblins who loot a dwarven forge, and the dead smiths who fight them for every hall.
**The danger:** the old flues are closed by slag that still glows. What lives in the fire sits behind it and breaks out when it hears steps.
**The neutral one:** Dagna Stonelist, in the refuge off the cold rail, writes down the names of the dead. She sells bread.

**The way:** great shaft (goblins) → crusher gallery → wheel house → cold rail → valve room (Foreman Rust-Spanner, who has the sluice key) →
mold walk (from here on the smiths) → Furnaces One and Two → assay → Halgrum → Furnaces Three and Four → casting shelves → the anvil.

**The two sides** fight each other on the long gallery and at the rail in front of it. Kill one of a side and the other leaves you alone; kill both and both hunt you.

**Doors**
- The assay gate opens by the water wheel right beside it. Until now its lever was 60 m away.
- The assayer's lock needs a key. One of the two pourers at home in Furnace Three has it on the belt.
- The foreman's sluice key is as it was.

**Hidden**
1. **Who winds the hoist** (a clean joint and a draught in the cable shed; footprints in the ash of the valve room): two of the dead at the drum, and a stair past half the goblins.
2. **The twelve lamps** (light under a stone in the mold walk): eleven still burn. The twelfth is in its box.
3. **The goblins' crawl** (a sheet of tin painted like rock in the tool crib): the foreman's private share, and a way round the first smiths to Furnace One.
4. **The cooling pool** (a sweating wall in the wheel house): where the smiths washed their hands. Its overflow leads to the foot of the shaft and is the short way back.
5. **The customer's chair** (an open hand in the wall of the anvil's hall): who paid for the Loom-Key sat here, or was meant to.
6. Small ones: a brakeman's tobacco money, the winders' count on their wall.

**Enemies** (`data/encounters/`, `data/bestiary/sunken_forge_of_bel_khaz.json`): five [crews](crews.md). Goblins (`khaz_scrappers`, `khaz_sluicers`) have
a whistler who calls the shift, plate bearers with a boiler plate for a shield, and sappers; they run when their home is lost. Smiths (`khaz_prentices`,
`khaz_pourers`, `khaz_hammers`) have strikers and oath-keepers, who raise the fallen; they never run. Eight [flues](nests.md) (`slag_crust`), two of them only from normal density up.

**Set pieces:** `game/src/dungeon/landmarks/bel_khaz.rs`. Bodies: `tools/creatures/forge_folk.py`, `tools/creatures/slag_crust.py`.

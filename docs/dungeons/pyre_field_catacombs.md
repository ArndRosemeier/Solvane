# The Pyre-Field Catacombs

Level 26 to 30, under the burned chapel in the Pyre-Fields, 300 m west and 310 m south of Ashbury. Reworked on 2026-12-31 by
[the principles](PRINCIPLES.md). How the shelves, the lamps and the fallen floor were built: [east-delves.md](east-delves.md).

**Who lives here:** the dead of Birchbury, who bury each other over and over, and the sexton who keeps them at it.
**The danger:** whoever falls near a mourner in a blue hood, or near Sexton Grieve himself, gets up once more. Stop the prayer, kill the one who prays first, or fight where they are not.
**The neutral one:** Wim Latch, a linen thief, lives behind the shelves. He has been buried twice. He buys and sells.

**The way:** smoke stair → lych hall (a sleeper and a mourner, so everybody learns the rule in the first room) → long shelves → burned nave → stair → the dug floor.
At the sides: the linen room, the lamps, the washing room, the hounds' den, the sexton's cell. When Grieve is dead, the soot gate opens the short way home.

**Sexton Grieve** walks from his graves up to the south end of the nave and back. He raises whoever fell within 22 m ("Not Yet", 3 s, can be interrupted).

**Two sides:** soot-hounds have dug in from the fields. They want bones, and the dead are bones. They meet at the head of the nave. Kill only one side and the other leaves you alone; kill both and both hunt you.

**Hidden**
1. **Behind the bolts of linen** (a draught, scratches): a painted cloth instead of a wall, and a stair to the lamps.
2. **Behind the shelves** (light, footprints): Wim Latch, and his back way to the soot passage, past the nave.
3. **The dyers' cellar** (a clean joint, one blue tile): four vats that never dried, and a way into the graves from behind.
4. **The barrow way** (a wheel mark that runs into a wall of the sexton's cell): down to the graves.
5. **The last headstone** (a clean joint, light): it says GRIEVE. Behind it is his own grave and the last page of the register.
6. **The ward of the Not Yet**, off the soot passage, is no secret but locked: the hulk in the washing room carries the key.
7. Small ones: a collection plate in the nave, a sentence on the wall of the ward.

**Errands:** Oren Vale at Ashbury market, "The Second Column" (26) and "Buried Once" (30).

**Enemies** (`data/encounters/`, `data/bestiary/pyre_field_catacombs.json`): three [crews](crews.md) (`pyre_party`, `pyre_hounds`, `pyre_diggers`). Mourners are
grave-callers, pall-bearers hide behind a coffin lid, lamplighters throw what oil they have left. [Nests](nests.md) that get up: shrouds on the shelves' side, shapes in the ash of the
nave, hands in the earth of the graves; density changes how many.

**Set pieces:** `game/src/dungeon/landmarks/pyre_field.rs` (rooms), `graves.rs` (shelves, lamps, floor). Bodies: `tools/creatures/crypt_folk.py`. Concepts: `calibration/pyre_field/concept/`.

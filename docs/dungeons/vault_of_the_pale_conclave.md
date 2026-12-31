# The Vault of the Pale Conclave

Level 42 to 52, under the shallows off the Sundered Coast. The way in is the sheet of water in the broken seawall, 330 m east and 95 m north of the wreck of the Silver
Sovereign; the scholars' camp stands on the cliff above. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** the twelve mages who broke the moon, their students and the proctors who still keep the hours. All of them drowned, none of them went home.
**The danger:** the mirrors. A whole mirror is a door: come near and it trembles, and what looked out of it steps through. Break the glass from afar and nobody comes.
Every broken mirror is only a mirror. One stands broken beside the first door, so everybody sees both kinds before the first fight.

**The way:** seawall → vestibule → index, then either branch: the mirror hall and Seraphine (47), or the conservatory and the Titan (50). Both go down to the glass gallery on the
sea floor, and the brass line leads west to Malveron (52). A winch below opens the short way back.

**The three principals call their glasses.** Seraphine has three beside her chair and Malveron three on his ring walk. At each call an image steps out of one. Interrupt the
call, or break the glasses before the fight. The apprentice in the lens vault has a single one.

**Who does what:** proctors are brawlers, lectors [hexers](../../systems/BESTIARY.md#trades), the masked masters linemen (break the long casts). Alone, every class wins 14 of the
16 ordinary fights at least 8 times in 10; a rogue has trouble with a sphinx, a bard and a rogue with a master (simulated 2026-12-31).

**The proctors' round:** a lantern-bearer and a lector walk from their lodge to the index and back; with more foes set, a second pair goes as far as the conservatory. If one of
them gets away, the watch comes out of the lodge.

**Hidden**
1. **The proctors' short way** (footprints, a draught): from the lodge down to the reading dais behind the stacks. The other end is the shelf without books.
2. **Ysmere's study** (footprints up to a bare wall between the mirrors, light): the twelfth of them had her room behind the mirror hall. Her chart, what she left behind, and
3. **her own way down** (a warm wall, a draught) to the glass gallery, past Seraphine and the stair.
4. **The dry garden** (candle wax in a joint, a draught): the one room of the conservatory where the sea never came in.
5. **The shut door** (the way the twelfth chair looks, scratches, light): where Ysmere went through and pulled it shut.
6. Small ones: the false bottom of the proctors' chest, a stone in the scriptorium, two sentences on walls.

**Errands:** Ilse Quill at the Scholars' Cliff Camp, "Under a Second Sky" (38), "Eleven Returned It" and "The Unfinished Sentence" (52), which belongs to the main story.

**Enemies** (`data/encounters/`, `data/bestiary/vault_of_the_pale_conclave.json`): one [crew](crews.md) (`vault_proctors`). [Nests](nests.md) of the source `living_glass`: the glass
breaks (`glass_trembles`, `glass_bursts`) and the density setting changes how many stand whole. The mirrors that live are listed in `LIVING`
(`game/src/dungeon/landmarks/conclave/mirrors.rs`); a nest and its mirror must stay together.

**Set pieces:** `game/src/dungeon/landmarks/conclave/` (`studies.rs` for the hidden rooms). Bodies: `tools/creatures/living_glass.py`, `tools/creatures/conclave_folk.py`, and
the masked fellows from AssetGenerator (`creature_conclave_fellow`). Concepts: `calibration/pale_conclave/concept/`.

# Mirelle's Flooded Dig

Level 42 to 46, behind the sea wall 100 m west of the Scholars' Cliff Camp. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).
How the long trench, the fallen hall and the sea gate were built: [east-delves.md](east-delves.md).

**Who lives here:** diggers of fired clay that the scholars hired by the day and never got rid of, and the scholars the sea took.
**The danger:** the diggers come through the walls. One hears the pick first and sees the wall move. Step back, or bring the wall down before they do. It happens in the first room, always, so everybody learns it there.

**The way:** plank ramp → long trench → hall of fallen columns → spoil run → the Face, a pit in three steps → the foreman at its bottom, before the front of a temple that lies on its side.
At the sides: the finds shed, the breach where the spoil goes into the sea, the sea gate with its mosaic. From the sea gate the pump drift leads home: let off the brake and the pump gate opens to the trench.

**Foreman Two Hundred and Eleven** (46). "Double Shift" (3 s, can be interrupted) brings a digger through the nearest wall round the pit that still stands. Whoever broke those walls before the fight has him alone.
**Linnet Sayle** (45), head of the dig, stands in the water at the sea gate and tells everybody to stop. She is a ghost: only magic hurts her. She is on no way that one has to go.

**The shift** (crew `dig_shift`): pairs walk from the Face to the breach and back, and the one that carries spoil sees little. Density adds pairs, never bigger ones.

**Hidden**
1. **The volunteers' hole** (many boots before a wall of the fallen hall, light): where the scholars slept because the diggers never came there. Sayle's letter is in it.
2. **The listening way**, on from the hole: down behind the Face to **the fallen house**, a room that lies on its side with the floor for a wall and the lamp out of the other. It comes out behind the foreman.
3. **What nobody asked for** (scratches, footprints, off the pump drift): Digger Thirty-Eight keeps what it finds pretty.
4. Small ones: a clay plug in the finds shed, a count of days on the wall of the listening way.

**Errands:** Ilse Quill at the Scholars' Cliff Camp, "Told to Stop" (45, the foreman) and then "The Youngest Volunteer" (45, Linnet Sayle and her letter).

**Enemies:** `data/encounters/`, `data/bestiary/mirelles_flooded_dig.json`. Trades of their own (`data/mob_trades.json`): `pick_hand` strikes slowly and hard, `timberman` puts props round a hurt friend, `surveyor` marks and measures from afar.
The walls they come through are [nests](nests.md) of the kind `loose_wall`; four of them answer the foreman's call.

**Set pieces:** `game/src/dungeon/landmarks/dig.rs`. The house's stone is the lining `fallen_house`. Bodies: AssetGenerator `creature_clay_digger`, `creature_clay_foreman` (pick, shovel, maul and lantern have bones of their own). Load on the back: `tools/props/spoil_basket.py`. Picks one hears: `ambience/picks`.
Concepts: `calibration/mirelles_flooded_dig/concept/`.

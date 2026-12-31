# The Blighted Abbey of Saint Veyn

**In one sentence:** the monks of a plague abbey still nurse patients who died long ago, and they would like you in a bed.

**Who lives here:** acolytes in the yard and the garden, what the still boiled over in the herb store, a cleric who has not left his pew, a keeper of the plates in the ossuary, and below them the night staff of [the wards](#the-sleepless-wards).

[Milestone #386](https://github.com/ArndRosemeier/Solvane/issues/386) · [Four concept views](../../calibration/saint_veyn/concept/README.md) · [Chapter 03](../../world_bible/03_world_gazetteer_and_dungeons.md#4-the-blighted-abbey-of-saint-veyn)

[The yard](https://github.com/ArndRosemeier/Solvane/issues/471), [the glasshouses](https://github.com/ArndRosemeier/Solvane/issues/490), [the nave](https://github.com/ArndRosemeier/Solvane/issues/493) and [the crypt](https://github.com/ArndRosemeier/Solvane/issues/495) form a single walk from Blight Road. One player can open every route. Left-click a door or use the interaction key (default **F**). Use the same key to read a book, study a label or light a taper. Shared discoveries survive a wipe.

![Map of the four wings and the route back to Blight Road](saint-veyn-circuit.svg)

## Before leaving Ashbury

Look for **Oren Vale**, the Warden in the rust cloak at the market. Ask about the **ledger** to take *After the Seal* at level 22. At level 30 you can also ask about the **abbot** for *The Last Benediction*. Both leads are independent. **Dr. Tessa Wynne** in blue offers *The Seventh Niche* at level 27. Ask about **Lysa**.

A party member can open a door for everyone. Each investigator must visit the evidence. If someone already read a page, walk up to it to study it. A late arrival can still complete the investigation.

## A first visit

Just inside the gate, look for the burning taper just off the road. Use it to send a flame down the oil channel to the bowl. When the sun brightens, cross the mosaic. The centre line stays clear of props. The warning arrives as the flame dies and ash starts to cover the outer rings. [Pyre data](../../data/pyre.json) sets the safe time, warning, radius and damage. The host clock keeps running through a party wipe. Saving the world pauses the remaining time. Format 8 reads older worlds with the pyre cold.

For a dry crossing without lighting anything, turn left and follow the knotted linen through the arcade. A level 22 Ash-hound crosses the third opening and doubles back. Watch from the piers before approaching the ledger on the outer wall. One reader shares the discovery with the party. The hound currently uses the existing rabid wolf model and animation.

At the far end of the yard, enter the garden passage and slide the bolt as you near the road. Everyone can use the shortcut from then on, including after a wipe or reload. The cells beside the passage are sealed. The choir stands on the arcade side of the glasshouse so the garden passage cannot hide it from the entrance.

## The glasshouse and dispensary

One person can unlock the glasshouse after reading the quarantine ledger. The closed door lets you watch the beds safely from the court. Opening it exposes the aisle to Corvus. The apothecary can use his censer even when the nearby bed is quiet.

Watch the flower heads rise. When one bed vents, move out of its marked circle towards the other row or step back to the entrance. The two rows alternate, and both go quiet while Corvus is dead. The [mist settings](../../data/veyn_mist.json) feed the host and the [visible warning](../../game/src/dungeon/veyn/bloom.rs). The masonry blocks the mist on the herb-store side.

At the back, turn through the stone arch. Inspect the label on the still to recover the dispensary seal, then unbar the herb store from inside. These discoveries and shortcuts persist for the whole party. The player who read the ledger can leave without taking the key away. A solo player needs no companion to operate either door.

[Glasshouse concepts](../../calibration/saint_veyn/glasshouse/concept/README.md) and [paint-over](../../calibration/saint_veyn/glasshouse/reference/README.md)

## The Nave of Weeping Candles

Take the dispensary seal to the dark glass door at the end of the arcade. The party shares the seal, even if its finder disconnects. The iron screen beside it opens only from inside. Its bolt is just around the corner, before the pews. Open it early if you want a short run back.

Beyond the last pew, the Matron casts Plague Burst. Step out of reach as she casts or move into the marked light around a tincture stand to remove her plague. Amber warns the light is about to switch sides. It still works until it goes out. Kill either attendant and both stands stay lit until the full encounter returns. One visitor can do this alone. [The host](../../game/src/host_mechanisms.rs) controls both the cure and [the visual warning](../../game/src/dungeon/veyn/votive.rs) from [the same settings](../../data/veyn_votive.json).

Follow the turquoise footprints to the infirmary register. Its discharge entries point to niches under the altar. Defeating the Matron gives each eligible player a personal chance at the Girdle of Enduring Flesh.

[Nave concepts](../../calibration/saint_veyn/nave/concept/README.md) and [paint-over](../../calibration/saint_veyn/nave/reference/README.md)

## The Leper Catacombs and Reliquary

Go around the high altar and use the register to lift the grille. Descend past the handrails and step through the arch into the burial hall. Look for an indigo cuff hanging under the seventh plate. Read **VII** before you follow the pipe. Lysa Marr, a dyer of Ashbury, never made it home.

First pass the middle arch and climb the stair at the far end of the hall. Slide the bolt **from inside**. Now you can go back to the garden and the road without entering the boss room. If the party falls, take the garden passage and follow the outside of the herb store up to the open postern.

To face **Abbot Veyn the Undying**, go down again and take the middle arch. Use the brass ring as your guide. The inner disc and outer aisle take turns flaring. When shards rise under your feet, cross the ring to the flat turquoise side. The [prayer](../../data/veyn_prayer.json) gives you 3.5 seconds to move. The floor quiets when Veyn falls. His personal relics are *Saint Veyn's Purifying Lantern* and *Crozier of the Ashen Mercy*.

### Bring the evidence back

Report to Tessa. Each player then chooses how Ashbury remembers Lysa. **Publish** with Oren to put her name in the Wardens' public record, or offer the **sample** to Tessa so the Silver Beak can study the blight. The experiment consumes the proof. Accept a handoff and repeat the keyword to commit. Each choice changes the player's own standing. Neither choice is required to confront Veyn.

[Crypt concept views](../../calibration/saint_veyn/reliquary/concept/README.md) and [matched paint-over](../../calibration/saint_veyn/reliquary/reference/README.md)

## The Sleepless Wards

Levels 28 to 32. The arch between the two stairs of the ossuary leads down to them. They are carved rock, not masonry: `data/dungeons/saint_veyn_wards.json`, `data/encounters/saint_veyn_wards.json`, `data/looks/dungeons/saint_veyn_wards.json`, and the set pieces in `game/src/dungeon/landmarks/wards.rs`. The steps down to v = 79.4 are masonry (`ward_mouth` in `veyn/stone/crypt.rs`); the rock between the two flights was left standing for them (`Cloister::grade`).

| Room | What happens there |
| --- | --- |
| The linen hall | One lay brother folds sheets, one bed breathes. The rules of the ward hang on the wall and are true. |
| The long ward | Seventeen beds, a bell over each. A sheet that moves is a patient (`sickbed` in [nests](nests.md)), a sheet that does not is only a sheet. Two censers let out [clouds of blight](steam.md) down the middle; the north side stays clear. |
| The washhouse | Where the night staff sits between its rounds. |
| The night office | Mother Aldith (32) under the night bell, to which the cord of every bed is tied. |

**The rule of the place.** A patient whom you come near sits up, slowly, and then cries for the sister. If nobody quiets him within two and a half seconds, a pair of the night staff comes, one sister who heals and one lay brother who hits. So go round the beds that move, strike them from afar before they sit up, or break the cry. Mother Aldith's bell does the same with the beds in her own room.

**Secrets.** Behind the washhouse, where the wall smells of lavender: Saint Veyn's first sickroom, one clean bed and what she would not sell. At the west end of the ward a low wall on rollers: the road by which the dead were carried out. It ends in the bank below the abbey, outside the walls (about 3976, 1984 on the map), and whoever has found it once comes and goes by it without the yard, the seal or the register.

**For whoever changes it.** The trade of the patients is `bedridden` in `data/mob_trades.json`. The pallets and the bodies under the sheets come from `tools/creatures/sickbed.py`. Beds that breathe stand in the encounters file, those that do not in the look file; the bells and screens over them in `wards.rs` (`BEDS`): change the three together.

## Where the first circuit fits

The [Blight Road](../../data/world/veridia/map.json) runs through the Iron Quarantine Wall and Ashbury. Its **endpoint** is the abbey pin at `[3950, 1900]`. The [first survey](https://github.com/ArndRosemeier/Solvane/blob/ee634ebd/game/tests/veyn_survey.rs) found that centring a building on that pin overlapped the road at all eight test angles. Put the threshold there instead. The last leg arrives from the northwest at Engine yaw 45°. Face southeast into the yard.

The 34 m square begins at the threshold. The new 17 by 20 m extension runs from v = 34 to 54 and u = -12 to 5. The nave occupies u = 5 to 21, v = 34 to 64. Its far corner lies 67.36 m from the pin, inside the 69 m reservation. Keep a clear span wider than 6 m over the 4 m road and its shoulders. In local metres, positive u is left when looking in, positive v is forward. Put A at (0, 3) and B at (0, 31). The arcade turns at u = 14. The garden passage runs at u = −7. Place its gate at v = 7 so a first-time visitor cannot follow a long dead end. The bolt faces the glasshouse.

| Terrain transect | Distance | Largest rise or fall per sample |
| --- | ---: | ---: |
| Iron Quarantine Wall to Ashbury | 602.08 m | 5 cm |
| Ashbury to the gate | 919.24 m | 6 cm |
| Last 20 m of road through to A | 23 m | 2 cm |
| Yard across the mosaic | 28 m | 11 cm |
| Covered arcade | 56 m | 5 cm |
| Garden return | 42 m | 12 cm |

The cloud survey found dry ground under the building and all six transects. It checks every metre or less along the centre and both sides of each lane. The test uses the default character step height as a conservative alarm for abrupt changes. These are terrain measurements before collision, dressing or encounters.

**After construction.** The original ground ranged from 49.38 to 51.24 m. The [site survey](../../areas/src/continent/veyn.rs) now takes the threshold height of 49.63 m and the road's final bearing. It grades the court level, keeps a two-metre margin under the masonry and blends back into the bank over seven metres. The new survey found a maximum step of 3 cm on the approach and level ground on all three lanes.

The [site test](../../game/tests/veyn_survey.rs) uses the actual continent, dungeons, story pockets and habitat plan. Run only with slow-test approval.

```sh
cargo test -p solvane_game --test veyn_survey -- --ignored --nocapture
cargo test -p solvane_game --lib veyn -- --include-ignored --nocapture
cargo test -p solvane_game --lib pyre -- --include-ignored --nocapture
```

## Four wings, four discoveries

| Wing | What the player learns | Way out |
| --- | --- | --- |
| Quarantine Cloister and Ash-Pyre Yard · 22–26 | The fire clears the ash. The ledger records a delivery made after the gates were sealed. | Garden bolt back to the gate. |
| Glasshouses and Dispensary · 25–29 | A bloom gives away which bed will vent. Corvus (28) moves the safe ground with his censer. Read the missing delivery label on a still. | Unbar the herb store to the cloister. Use the shared seal at the nave side door. |
| Nave of Weeping Candles · 27–32 | Light reveals tracks to the infirmary. The Matron (31) sends attendants to snuff the safe pools. Offer tinctures in reach of a solo player. | Release the screen seen from the yard. The register opens the altar stair. |
| Leper Catacombs and Reliquary · 30–34 | The names in the ledger match the votive niches. Veyn (34) alternates a false sanctuary with a dangerous aisle. A break in the sun motif warns which one will fail. | Release the drainage postern from the crypt before the final fight. Return above ground without crossing a boss room. |

## How the descent works

The [survey](../../areas/src/continent/veyn.rs) gives both flights, their landings, the ossuary and the reliquary one floor profile. Terrain is excavated below the treads. [Architecture](../../game/src/dungeon/veyn/stone/crypt.rs) supplies masonry, collision, rooms and openings. The [site rules](../../game/src/dungeon/veyn.rs) use the same profile when placing fixtures and building the stepped walk map. Restore, camp and follower heights go through the same floor query. Shortcuts and the locked descent use the shared animated fittings.

## Checking the complete route

The manual CI workflow offers a `veyn` suite covering the road and terrain, live gates, controller and follower, return routes, party wipe and rejoin, save compatibility and Ashbury quest posts. The [muted controller walk](../TESTING.md) shares its 48 stops with the physical test. The test also retraces them in reverse. The walk disables aggro. Separate host tests exercise the prayer, rewards and individual decisions.

The [original court plan](saint-veyn.svg) and [early calibration views](../../calibration/saint_veyn/reference/README.md) document the first build.

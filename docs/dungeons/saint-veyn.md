# Saint Veyn · The road ends at the gate

[Milestone #386](https://github.com/ArndRosemeier/Solvane/issues/386) · [Four concept views](../../calibration/saint_veyn/concept/README.md) · [Chapter 03](../../world_bible/03_world_gazetteer_and_dungeons.md#4-the-blighted-abbey-of-saint-veyn)

**First playable circuit · [#471](https://github.com/ArndRosemeier/Solvane/issues/471).** Blight Road, the yard, both covered walks, the Ash-hound and the quarantine ledger are playable. The glasshouse is open in [#490](https://github.com/ArndRosemeier/Solvane/issues/490). The [Nave of Weeping Candles](https://github.com/ArndRosemeier/Solvane/issues/493) is the third playable wing. The grille behind the altar marks the future crypt entrance.

![Plan of the three routes from the road to the glasshouse](saint-veyn.svg)

## A first visit

At **A**, look for the burning taper just off the road. Use it to send a flame down the oil channel to the bowl. When the sun brightens, cross to **B**. The centre line stays clear of props. The warning arrives as the flame dies and ash starts to cover the outer rings. [Pyre data](../../data/pyre.json) sets the safe time, warning, radius and damage. The host clock keeps running through a party wipe. Saving the world pauses the remaining time. Format 8 reads older worlds with the pyre cold.

For a dry crossing without lighting anything, turn left and follow the knotted linen through the arcade. A level 22 Ash-hound crosses the third opening and doubles back. Watch from the piers before approaching the ledger on the outer wall. One reader shares the discovery with the party. The hound currently uses the existing rabid wolf model and animation.

At **B**, enter the garden passage and slide the bolt as you near the road. Everyone can use the shortcut from then on, including after a wipe or reload. The cells beside the passage are sealed. The choir stands on the arcade side of the glasshouse so the garden passage cannot hide it from the entrance.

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
| Nave of Weeping Candles · 27–32 | Light reveals tracks to the infirmary. The Matron (31) sends attendants to snuff the safe pools. Offer tinctures in reach of a solo player. | Release the screen seen from A. The stair behind the altar remains sealed. |
| Leper Catacombs and Reliquary · 30–34 | The names in the ledger match the votive niches. Veyn (34) alternates a false sanctuary with a dangerous aisle. A break in the sun motif warns which one will fail. | Release the drainage postern from the crypt before the final fight. Return above ground without crossing a boss room. |

**Planned quest branches.** Offer the ledger to the Quarantine Wardens. Carry a sample from the dispensary to Ashbury or preserve it as evidence in the crypt. Use the existing [faction IDs](../../data/factions.json) and [boss and relic entries](../../data/bestiary.json). Keep personal faction outcomes separate from shared gates and shared quest access. Avoid locking a returning guest out because the player who found the seal left.

## What the kit already does

| Need | Use this first |
| --- | --- |
| Pier, opening, vault and stair collision | Engine [Architecture](https://github.com/ArndRosemeier/Engine/blob/3c71e16339c26fd8442b506ea3d64bf69f67745e/engine/src/masonry/architecture.rs) supplies the mesh, solids and aperture. Extract the placement work in [Keep stone](../../game/src/dungeon/keep/stone.rs) when adding the second builder. Transform each part once for movement, sight and rendering. |
| Looking through a locked screen | [Host mechanisms](../../game/src/host_mechanisms.rs) provide barred returns, key sources and progress doors. Use a barred leaf for the screen that eventually opens. A permanent grate cannot be released. Keep an iron screen's sight opening visible while its collision blocks travel and interaction. |
| Interior visibility and rain | Use the [Keep room and opening setup](../../game/src/dungeon/keep.rs). Assign the vaulted arcade and cells separately. Leave the court outdoors. Use RainBreach only where rain blows through a real gap. |
| Carved space below masonry | [Keep crypt](../../game/src/dungeon/keep/crypt.rs) joins an authored stair to a Warren and resolves restore height. Check the first and last treads in both directions. |
| Glass and candlelight | Test existing [BLEND material imports](../../game/src/pockets.rs) in a single bay. Group the flames as emissive geometry and light small clusters as in the Keep library. Measure overdraw and sight through two panes before asking Engine for a new material. |

## Checking this wing

The manual CI workflow offers a `veyn` suite that also checks the previous save format. The [controller walk](../TESTING.md) uses the [same 31 stops](../../game/src/dungeon/veyn.rs) as the physical test. Only the test adds a reverse traversal. Use [the four reference views](../../calibration/saint_veyn/reference/README.md) to compare the sight lines and timing.

## Before opening the next wing

Join the grille behind the high altar to the crypt stair and keep the infirmary register readable after a wipe. Check the first and last stair treads in both directions and repeat the handoff with a guest after a wipe.

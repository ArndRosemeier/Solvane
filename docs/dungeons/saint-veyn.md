# Saint Veyn · The road ends at the gate

[Milestone #386](https://github.com/ArndRosemeier/Solvane/issues/386) · [Four concept views](../../calibration/saint_veyn/concept/README.md) · [Chapter 03](../../world_bible/03_world_gazetteer_and_dungeons.md#4-the-blighted-abbey-of-saint-veyn)

**Design and terrain study.** The glasshouse is the first place the player should want to reach. Beyond it, candles through an iron screen hint at how far the abbey continues. Keep the distant choir visible even when the passage is closed.

![Plan of the three routes from the road to the glasshouse](saint-veyn.svg)

## A first visit

At **A**, a cracked sun in the paving leads straight across the yard. A caretaker left a taper burning at the threshold. On the first visit a gust carries ash across the sun and curls around the flame. This should happen within sight of safety, before any enemy can engage. Leave two metres clear down the centre. Set the bowl to one side so a straight run never catches on it.

**Cross the yard.** Lighting the pyre from the threshold sends a flame down an oil channel. The sun clears from the inside out. A dying flame, then ash creeping back across the rays, warns before damage returns. A late arrival sees the same shape. A player can wait out the crossing or turn back. Keep the timing and damage in data when this goes into playtesting.

**Take the arcade.** Blue linen strips tied to iron rings mark the long walk under the vaults. Their shapes and the roof shadow must be legible without colour. A dog patrol crosses one opening. Watch from the piers or fight on dry ground. A quarantine ledger with the last delivery scratched out points to the dispensary. The arcade remains open with the pyre cold and carries no required interaction.

**At B**, enter the garden passage and slide the bolt as you near the road. The covered return is shorter than retracing the arcade. The party keeps this route even after a wipe. Seal the cells beside the passage so the near side cannot walk around the gate. The nave screen is a separate shortcut unlocked much later.

## Where the first circuit fits

The [Blight Road](../../data/world/veridia/map.json) runs through the Iron Quarantine Wall and Ashbury. Its **endpoint** is the abbey pin at `[3950, 1900]`. The [first survey](https://github.com/ArndRosemeier/Solvane/blob/ee634ebd/game/tests/veyn_survey.rs) found that centring a building on that pin overlapped the road at all eight test angles. Put the threshold there instead. The last leg arrives from the northwest at Engine yaw 45°. Face southeast into the yard.

The 34 m square begins at the threshold. Its back corners sit 38.01 m from the pin, inside the 40 m site radius. Keep a clear span wider than 6 m over the 4 m road and its shoulders. In local metres, positive u is left when looking in, positive v is forward. Put A at (0, 3) and B at (0, 31). The arcade turns at u = 14. The garden passage runs at u = −7. Place its gate at v = 7 so a first-time visitor cannot follow a long dead end. The bolt faces the glasshouse.

| Terrain transect | Distance | Largest rise or fall per sample |
| --- | ---: | ---: |
| Iron Quarantine Wall to Ashbury | 602.08 m | 5 cm |
| Ashbury to the gate | 919.24 m | 6 cm |
| Last 20 m of road through to A | 23 m | 2 cm |
| Yard across the mosaic | 28 m | 11 cm |
| Covered arcade | 56 m | 5 cm |
| Garden return | 42 m | 12 cm |

The cloud survey found dry ground under the building and all six transects. It checks every metre or less along the centre and both sides of each lane. The test uses the default character step height as a conservative alarm for abrupt changes. These are terrain measurements before collision, dressing or encounters.

**Build into the bank.** The threshold is at 49.63 m. Heights under the footprint range from 49.38 to 51.24 m. The mosaic centre is at 50.45 m and B is at 49.82 m. Try a shallow rise to the sun and a gentle fall toward the glasshouse. Seat the right-hand cells against the bank as a retaining wall. Recheck the outer corners and camera clearance before fitting the next wing. A 40 m radius only covers this circuit.

The [site test](../../game/tests/veyn_survey.rs) uses the actual continent, dungeons, story pockets and habitat plan. Run only with slow-test approval.

```sh
cargo test -p solvane_game --test veyn_survey -- --ignored --nocapture
```

## Four wings, four discoveries

| Wing | What the player learns | Way out |
| --- | --- | --- |
| Quarantine Cloister and Ash-Pyre Yard · 22–26 | The fire clears the ash. The ledger records a delivery made after the gates were sealed. | Garden bolt back to the gate. |
| Glasshouses and Dispensary · 25–29 | A bloom gives away which bed will vent. Corvus (28) moves the safe ground with his censer. Read the missing delivery label on a still. | Unbar the herb store to the cloister. A shared dispensary seal opens the nave side door. |
| Nave of Weeping Candles · 27–32 | Light reveals tracks to the infirmary. The Matron (31) sends attendants to snuff the safe pools. Offer tinctures in reach of a solo player. | Release the screen seen from A. Open the stair behind the altar. |
| Leper Catacombs and Reliquary · 30–34 | The names in the ledger match the votive niches. Veyn (34) alternates a false sanctuary with a dangerous aisle. A break in the sun motif warns which one will fail. | Release the drainage postern from the crypt before the final fight. Return above ground without crossing a boss room. |

Offer the ledger to the Quarantine Wardens. Carry a sample from the dispensary to Ashbury or preserve it as evidence in the crypt. Use the existing [faction IDs](../../data/factions.json) and [boss and relic entries](../../data/bestiary.json). Keep personal faction outcomes separate from shared gates and shared quest access. Avoid locking a returning guest out because the player who found the seal left.

## What the kit already does

| Need | Use this first |
| --- | --- |
| Pier, opening, vault and stair collision | Engine [Architecture](https://github.com/ArndRosemeier/Engine/blob/3c71e16339c26fd8442b506ea3d64bf69f67745e/engine/src/masonry/architecture.rs) supplies the mesh, solids and aperture. Extract the placement work in [Keep stone](../../game/src/dungeon/keep/stone.rs) when adding the second builder. Transform each part once for movement, sight and rendering. |
| Looking through a locked screen | [Host mechanisms](../../game/src/host_mechanisms.rs) provide barred returns, key sources and progress doors. Use a barred leaf for the screen that eventually opens. A permanent grate cannot be released. Keep an iron screen's sight opening visible while its collision blocks travel and interaction. |
| Interior visibility and rain | Use the [Keep room and opening setup](../../game/src/dungeon/keep.rs). Assign the vaulted arcade and cells separately. Leave the court outdoors. Use RainBreach only where rain blows through a real gap. |
| Carved space below masonry | [Keep crypt](../../game/src/dungeon/keep/crypt.rs) joins an authored stair to a Warren and resolves restore height. Check the first and last treads in both directions. |
| Glass and candlelight | Test existing [BLEND material imports](../../game/src/pockets.rs) in a single bay. Group the flames as emissive geometry and light small clusters as in the Keep library. Measure overdraw and sight through two panes before asking Engine for a new material. |

## Gaps to close in order

1. **Bring the yard to the road.** Ground marked `cut` [does not receive settlement pad levelling](../../areas/src/continent.rs). Carry a single surveyed base through terrain, paving, foliage exclusion, stair landings and host cover. Avoid a change to the whole region. The [map](../../data/world/veridia/map.json) still has the Ashen Marches outside alpha. Test explicit site loading independently of regional population.
2. **Make the fire matter.** [HazardZone](../../areas/src/dungeon/delves.rs) currently supports periodic thermal fissures. A pyre needs a temporary safe area controlled by interaction. Extend the existing host phase query so the hit check, hint, particles and guest view all read the same remaining time. Save the remaining duration. Use [the sluice](../../game/src/host_mechanisms.rs) as a persistence example. Avoid a second client clock.
3. **Prove the sight line.** The gate, foliage and ash must leave a clear view of the glasshouse. Check for light leaking from the choir and measure candle batches at both ends of the arcade. These are validation questions. No new Engine feature or shader is required to begin the blockout.

## Before opening the next wing

- Lay out one bay and the three paths. Walk from the road at normal speed and back, alone and with a follower. Check low and high cameras at both doorways and prove the garden bolt cannot be used through the gate.
- Let the fire die with one player on each side. Repeat after rejoining, reloading and a wipe. The long path must still work, the garden bolt must retain its state and no reward can be taken twice.
- Capture the four [concept angles](../../calibration/saint_veyn/concept/README.md) in game, paint over the same cameras, and compare. Record frame times during a continuous walk and the first view of the nave. Keep the milestone open through the full four-wing playthrough.

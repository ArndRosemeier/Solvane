# Mob camps: reference pictures

Paint-overs of the game's own frames (`calibration/camps/shots/`), made by Meta Muse
(`meta/muse-image` through OpenRouter, 2026-12-07) with the game frame as the input picture: same
camera, every shape kept. They are the targets for these exact frames.

| File | Frame |
| --- | --- |
| `po_cookfire_close.webp` | `shots/cookfire_pass1_close.png`: the Redjaw cookfire from 7.5 m, `SOLVANE_CAMP=redjaw_cookfire:110,7.5,2.3`, frame 420 of a verify run at 1024x576 |

How to shoot a camp: `SOLVANE_CAMP=<camp id>[:<bearing>,<metres>,<height>] python
<Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 420 --width 1024
--height 576` (no bot plays, the player waits 30 m behind the camera; `SOLVANE_HOUR=23` for
night). The report's `camp_people` says who does what and where.

Prompt:

> Repaint this exact game screenshot as a finished, high-end real-time game frame (third-person
> RPG) of a small gnoll scouting camp on temperate coastal chalk downland in late-afternoon sun
> (the Suncoast Downs of a grounded high-fantasy world). Keep the camera, the horizon, every hill,
> the aqueduct ruin and walls in the distance, and every object of the camp exactly where it is
> and at the same size: the cook fire with its spit, the two hide lean-tos, the logs round the
> fire, the spears stuck in the ground, the firewood pile, the drying frame at the right edge, the
> bone totem at the left edge, the skulls on stakes. Keep both gnolls exactly where they are, same
> size and pose: the bigger one sitting on its haunches by the fire on the right, the small pup
> sitting on the left. Do not add creatures, buildings or large new objects. Upgrade the surfaces,
> the light and the small dressing: the bare ground becomes trampled dusty earth with ash, scuffed
> paw prints, gnawed bones and scraps, ragged at the edge where trodden grass begins; the fire
> sits in a ring of blackened stones with a roasting haunch on the spit, glowing embers and thin
> smoke; the lean-tos are patched, stitched raw hides with fur edges on crooked lashed poles,
> bedding of furs under them; the logs are rough bark with axe cuts; bone charms and red rags on
> the totem; the gnolls are hyena-headed, with spotted dun fur, dark manes, rust-red stained
> muzzles, leather scraps and bone charms. Dense real grass with wildflowers round the camp, warm
> low sunlight with long soft shadows, firelight on the gnolls, soft haze in the distance. Keep
> the HUD as it is. Photoreal, grounded, natural colours.

## The difference (work list after pass 1)

The layout holds: the target keeps every piece where the game has it. What it adds:

1. **Hides**: the lean-tos' covers are whole pelts with pale fur edges hanging over the ridge
   pole; ours are flat brown sheets. Furs as bedding under them; ours has thin bedrolls.
2. **The spit** carries a haunch of meat; ours a dark lump.
3. **Firelight**: a warm pool on the earth and on the gnolls, sparks rising; ours lights the
   ground but the gnolls stay flat, no sparks.
4. **Ash and litter**: darker ash round the fire, bones, a skull and scraps on the bare earth;
   ours has a few bones at the edge.
5. **The edge of the trodden ground**: trampled short grass between earth and meadow; ours goes
   from earth to full grass within a metre.
6. **Gnolls**: darker manes and stronger spots at this distance (a texture matter, see the
   creature sheets).

1, 2 and 4 are Engine camp pieces (`settlement::camp`); 3 is light and particles in
`game/src/camps.rs`; 5 is `CampGrounds::worn`.

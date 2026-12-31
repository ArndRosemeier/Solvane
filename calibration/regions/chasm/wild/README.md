# The wild places of the Chasm of Falling Roots

Three sights off the road: the Long Ear, the Choir Stalls and the Lift That Was Cut
([docs/overland/the_chasm_of_falling_roots.md](../../../../docs/overland/the_chasm_of_falling_roots.md)).

## Concept views (`concept/`)

From the description alone, with `meta/muse-image-2` through OpenRouter, a game camera at eye height. For the composition, not as a plan.

| Picture | Asked for | What it teaches |
| --- | --- | --- |
| `long_ear.webp` | A secret listening post of underground elves in the wood: a huge tarnished bronze ear trumpet strapped to a root, a stool, tally marks, violet cloth, a teal lantern | The bell faces whoever comes, higher than a person; everything else is small and close to the mouthpiece; teal and violet are the only strong colours |
| `hollow_organ.webp` | A row of nine enormous hollow dead tree trunks of rising height, sawn off flat, slits low in each, faint light and mist | The heights rise evenly, so the row reads as pipes from afar; pale wood before dark trees; light low in the slits |
| `cut_lift.webp` | An abandoned timber winch lift on the lip of the chasm, its rope cut, its cage smashed | The boom reaches out over the drop; the cage lies between the winch and the edge; rags in red |

## The models

`prop_ear_horn`, `prop_organ_trunk`, `prop_winch_crane` and `prop_lift_cage`: fal Hunyuan3D from a picture, AssetGenerator
`assets/sources/<id>/`.

## Paint-overs (`reference/`)

`long_ear`, `hollow_organ` and `cut_lift` repaint the game's own frames of 2026-12-31 (9 o'clock, `calibration/continent`, `CONT_VIEW=shot_list`),
with `meta/muse-image-2` and the frame as `--ref`: "Repaint this same frame, same camera, keep every shape in its place. Realistic high quality
fantasy game art, almost nothing is smooth", and for each what lies about: moss round the straps and tally marks at the ear, grain, holes and light in
the slits of the trunks, planks, ropes, chains and drag marks round the cage.

What they taught: roots under the horn, more light in the slits, bark with grain on the trunks (`game/src/close_bark.rs`), a cage that lies askew.
What they still have that the game does not: coils of rope and chains on the ground, churned earth, tally marks in the bark.

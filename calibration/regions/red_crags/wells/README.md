# The wells of the Red Crags

What stands off the road round Grom-Vash: the wells the clans fight over, the Lids, the ring in the scrub, and what
walks the flats at noon. The region's sentence and all its parts: `docs/overland/grom_vash_the_red_crags.md`.

## Concept views (`concept/`)

Drawn before anything was built, from the description alone, with `meta/muse-image-2` through OpenRouter (2026-12-31).
Every prompt began with:

> Game environment concept art, third-person game camera at eye height, realistic but clearly game graphics, rich detail.
> Arid rust-red sandstone canyon country: flat-topped banded mesas, pale orange dust, dry scrub, spinifex, juniper,
> prickly pear. Low late sun.

| Picture | Asked for | What it teaches |
| --- | --- | --- |
| `clan_well.webp` | An ancient clan well: a wide low ring of worn red blocks round a dark shaft, a tripod with rope and leather bucket, a stone trough, eleven notches in the rim, an orc banner, bones | The well stands on trodden, bare ground and the scrub begins ten metres out; one banner says from afar whose it is |
| `lids.webp` | A straight line of low round shaft covers with squat domed lids of pale masonry, marching toward the basalt fortress on its mesa, one lid pushed aside and broken | The line is the sight, not the single lid: even gaps, dead straight, across ground where nothing else is straight. Pale stone on red ground |
| `scrub_ring.webp` | Thorn scrub in a near perfect ring twenty metres across, bare sunken sand inside, half-buried bones and a cart wheel | The ring must be closed and thicker than the scrub round it, the sand inside empty but for what was left of the last guests |
| `noon.webp` | A gigantic black-red scorpion walking the scrub flats, its tail higher than the junipers, warthogs running | Its size shows only beside something one knows: junipers, warthogs |
| `dew_nets.webp` | Three tall fog nets of dark cords on juniper poles, on a red shelf over the sea at early morning, a hollow log under each that drips into a jar | The net is large and sags; the wet ground and the green under it say what it is for; they stand in a row along the edge, against the sea |

## The models

`prop_clan_well`, `prop_shaft_lid`, `prop_shaft_open` and `prop_dew_net`: AssetGenerator, `tools/props/clan_wells.py`.

## Paint-overs (`reference/`)

`eleventh_cup`, `drum_well`, `widows_bucket`, `lids` and `scrub_ring` repaint the game's own frames of 2026-12-31 (hour 15.5, `calibration/continent`,
`CONT_VIEW=shot_list`), with `meta/muse-image-2` and the frame as `--ref`: "Repaint this same frame, same camera, keep every shape in its
place", asking for chipped well stones with rope grooves, cracked mud, tracks to the well, gravel in many sizes, twigs, bones, and rubble at the
foot of the buttes; for the Lids blown sand and a missing block, for the ring dead branches and hair in the thorns.

What they still have that the game does not: rubble at the foot of the buttes, a lighter and more worn rim on the well, tracks trodden to it, and sand banked
against the Lids. `dew_nets` (hour 7.5) adds wet dark ground and moss under the nets, and thin fog over the edge.

# Paint-over references for Suncoast Downs

Each picture repaints a frame of the `continent` scene's baseline tour (`../shots` on branch
`claude/region-looks-shots-v0`, 2026-12-10, before the region had a recipe), by Meta Muse
(`meta/muse-image` through OpenRouter) with the frame as `--ref`: `tour<N>-paintover.webp`
repaints tour stop N, `tour<N>-compare.jpg` puts frame and target side by side. The tour
wandered out of the region (Valenport, the Sundered Coast, the Amber Riverlands), so these are
targets for the look, not for those exact places. The work is shot from fixed cameras inside
the region instead (`CONT_VIEW=place`, cameras in `../shots/README.md`).

What they ask for, and what the recipe (`data/world/veridia/biomes/`) does about it:

1. A patchwork of golden barley fields edged by grey dry-stone walls and dark hedgerows: recipe
   `farmland` (fields near the roads, walls and hedges on their edges).
2. A pale chalky cart road with two wheel ruts and a grassy middle: `chalk_track`, `chalk_ruts`.
3. Cypress groves and lone cypresses: scatter `tree` cypress.
4. White chalk on steep banks and road cuts: `chalk_bank` cliffs and tops.

Open: the chalk cuts beside the road, the grassy middle of the track, flowers thicker on the
verges.

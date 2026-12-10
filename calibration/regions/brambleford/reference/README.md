# Paint-over references for Brambleford Vale

Each picture repaints a frame of the `continent` scene's baseline tour (`../shots` on branch
`claude/region-looks-shots-v0`, 2026-12-10, before the region had a recipe), by Meta Muse
(`meta/muse-image` through OpenRouter) with the frame as `--ref`: `tour<N>-paintover.webp`
repaints tour stop N, `tour<N>-compare.jpg` puts frame and target side by side. The tour
wandered out of the region (Valenport, the Sundered Coast, the Amber Riverlands), so these are
targets for the look, not for those exact places. The work is shot from fixed cameras inside
the region instead (`CONT_VIEW=place`, cameras in `../shots/README.md`).

What they ask for, and what the recipe (`data/world/veridia/biomes/`) does about it:

1. Small hedged pastures and hay meadows: recipe `farmland` (hay meadows, hedges, few walls).
2. Cider orchards in rows: `farmland.orchard`.
3. Packed earth lanes with grass verges: `earth_lane`, `lane_ruts`; towns lay their streets in
   the region's own road set.
4. Emerald clover ground and big oaks: `clover_meadow`, scatter `tree` oak.

Open: orchards hardly show from the roads yet, hay bales, willows by the streams, flowering
hedge banks along the lanes.

# Solvane Alpha website

Run `python website/package.py Solvane-Website.zip` from the repository root.
Extract that ZIP into a static web directory. Keep index.html and its sibling
folders together. The site works under a subdirectory with no build step on
the server. Serve .webp as image/webp, .ogg as audio/ogg, .svg as image/svg+xml
and .zip as application/zip. For local preview, use
`python -m http.server 8080 --directory website --bind 127.0.0.1`.

## Windows download

The download is a source launcher. The batch file clones main once and hands
off updates, builds and play to the game's start.bat. It installs no tools.
The site package contains the launcher ZIP only, so the server never needs
to serve raw scripts from the download folder. Rerun the packaging command
after changing either launcher file and commit the regenerated launcher ZIP.

## Art and audio

The opening illustration is original Solvane cover art generated with OpenAI
ImageGen. The other landscapes are world bible illustrations 01, 03, 04, 06
and 07. They depict the setting and planned locations. The separate gallery
uses in-game frames from calibration/regions (Pineward tour59 v4 and Red
Crags road2 haze), night (crown 22h), pockets (Harpy Ledges walk and
Highland Shrine), and the Gnollcrag camera tour described below.

The logo, class sigils, globe texture and orrery theme are from Solvane.
See [asset credits](../assets/README.md) and the font notices in fonts/.
Audio starts only on request. The static page respects reduced motion.

## Behind the game

The Engine chapter shows the eight starter hollows from Solvane 0.383.
These are schematic plans of real layouts, with the two mines first for
comparison. The star marks the entrance. To refresh the data in `site.js`,
use `Warren::hollows_flat` with `data/world/veridia/hollows.json`. Subtract
the entrance yard's X and Z from each chamber centre and tunnel point and
round to metres. The room symbols use the mean of the two horizontal radii.
Each diagram scales to fit, so distances across diagrams are not comparable.

The feature notes describe Engine revision `5c599c4e`. Check them against
`engine/src/proc_terrain.rs`, `voxel_terrain.rs`, `render/instance_cull.rs`,
`render/gi.rs`, `water/sim.rs` and `nav.rs` when updating the engine.

The development chapter follows Toolbox's `docs/WAY-OF-WORKING.md` and
rule 7 of `scaffold/AGENTS.md.template`. The Red Crags illustrate the
general scene workflow. Under `calibration/regions/red_crags/`, the AI
references are `concept/c1.webp` and `reference/road2-paintover.webp`,
copied as `crags-concept.webp` and `crags-target.webp` respectively.
Only the In engine slider compares actual game captures at the same
camera. Its left side uses `shots/road2-v1.png` encoded as
`crags-first.webp`. Its right side reuses the gallery's `crags.webp`
from `shots/road2-haze.png`.

## Gnollcrag camera tour

`media/gnollcrag.webp` is an in-game frame of the Veined Shrine, captured
at 1280 × 720 with the Solvane 74fee4d1 build and Engine 5c599c4e. The
game code and data match db4ae6b. The frame uses the game's lighting and
nameplates, with the landscape camera and no retouching. The WebP encoding
uses quality 91. For the same view in a muted verification run, use
`SOLVANE_DEMO=0`, `SOLVANE_SHOT=landscape`,
`SOLVANE_AT=654.5,353.0,-3139.6,90` and the following tour at
`ENGINE_FIXED_DT=0.1`. The chosen frame is number 48.

```
SOLVANE_TOUR=655.9,354.7,-3141,660.9,355.6,-3139.6;655.9,354.7,-3141,660.9,355.6,-3139.6;660.4,354.1,-3145.2,661,355.4,-3139.1;668,356.3,-3113,677,356,-3123;626.5,380.4,-3079,618.8,381.4,-3071;641,355,-3090,636,394,-3082
```

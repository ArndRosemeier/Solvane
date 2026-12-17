# Solvane Alpha website

Run `python website/package.py Solvane-Website.zip` from the repository root.
Extract that ZIP into a static web directory. Keep index.html and its sibling
folders together. The site works under a subdirectory with no build step on
the server. Serve .webp as image/webp, .ogg as audio/ogg, .svg as image/svg+xml
and .ttf as font/ttf. For local preview, use
`python -m http.server 8080 --directory website --bind 127.0.0.1`.

## Player manual

The site and Windows installer both ship `manual.html` with its local scripts, fonts and
art. The character list and Escape menu open it in the default browser. Search, filters
and links work offline. Bookmarks and reading settings use the browser’s local storage.

After changing game data, run `python3 -B tools/build_manual.py` and commit any change
to `website/manual-data.js`. The source edition omits the build number. Both package
builders regenerate it directly from `data/` with the release version, without changing
the checkout. Keep player-facing fields in `tools/manual_data.py`. Leave calculations
that need a live character to the game.

`tools/check.py` (the check before every merge) runs `python3 -B tools/test_manual_data.py` and `python3 -B tools/build_manual.py --check`.
For a browser check with Playwright and Chromium, run `python3 -B website/test_manual.py`.
Pass an extracted website directory as its argument to test a packaged edition.

## Windows download

All three download links point to the same executable on the latest GitHub
release. Windows 10/11 x64 already includes .NET Framework. No ZIP extraction,
administrator access or development tools are required. The old source checkout
and the player's saves are outside the launcher's installation directory.
See [player instructions](download/README.txt).

For a release, push a tag named `windows-<VERSION>.<build>` (for example
`windows-0.384.1`) on the reviewed commit. The Windows alpha workflow builds
the portable game with static CRT, compiles the WinForms launcher, packages
runtime files and tests installation with the game’s `--check-install`.
It creates a **draft**. Verify the run and publish that draft as latest to
enable downloads and updates. Ordinary branch pushes never release a build.
Reserve the latest release for the player channel.

The launcher's trust source is the repository's HTTPS release feed. Each
manifest names an immutable tag and the SHA-256, download size and expanded
size of each package. Never replace assets under a published tag. The local
cache reuses unchanged content across releases. The launcher checks the
staged game before switching its current version. An offline update check
offers to start the installed version. Keep release permissions restricted.
The build does not sign executables. Windows may show a publisher warning.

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

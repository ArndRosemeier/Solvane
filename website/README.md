# Solvane Alpha website

Run `python website/package.py Solvane-Website.zip` from the repository root.
Extract that ZIP into a static web directory. Keep index.html and its sibling
folders together. The site works under a subdirectory with no build step on
the server. Serve .webp as image/webp, .ogg as audio/ogg, .svg as image/svg+xml
and .ttf as font/ttf. For local preview, use
`python -m http.server 8080 --directory website --bind 127.0.0.1`.

The films (`website/video/`, H.264 without sound but for the trailer) are in that ZIP only. The
game's own packages carry the page without them: it shows each film's picture
(`media/scenes/<clip>.webp`) instead. How the films and pictures are made:
[`calibration/webfilm`](../calibration/webfilm/README.md). Serve .mp4 as video/mp4 with range requests.

Run `python3 -B website/test_gallery.py` with Playwright and Chromium to
check the homepage at eight viewport sizes, every place and class on the screens,
the films, gallery navigation, the image comparison and music playback. Pass an extracted website directory as the
argument to test a packaged copy.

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
`windows-0.384.1`) on the reviewed commit. The alpha release workflow builds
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

The release also holds `Solvane-Server.zip`: `start-server.bat` and
[`server_launcher/`](../server_launcher/README.md), the standalone server in a
window. It finds the installed game by the launcher's `current` record. The
same files are in the player build, beside `solvane-server.exe`.

## Mac download (experimental)

The small link under the Windows button points to `Play-Solvane-macOS.zip` on
the latest release: `Play Solvane.app`, a shell script launcher
(`download/mac/play-solvane.sh`) that does what the Windows launcher does
with the tools macOS ships (curl, shasum, unzip, osascript). It installs into
`~/Library/Application Support/SolvaneAlpha/Player` from
`solvane-manifest-macos.txt`. That list names the Mac build's own package
(the `solvane` and `solvane-server` binaries with the rules) and the game
data packages, which have the same names and contents as the Windows ones,
so a release holds the data once. Apple silicon only; nobody has run it on a
Mac yet.

The same workflow's `macos` job (on `macos-latest`, Apple silicon) builds the game for Apple
silicon, runs `--check-install`, tests the launcher against a local fixture
release (`python3 -B website/download/mac/test_launcher.py`, also on Linux),
packs with `pack.py dist-mac <tag> --macos`, builds the app with
`download/mac/make_app.sh` and, on a release tag, adds the files the draft
lacks once the Windows job has staged it. The app is signed ad hoc, not by an
Apple developer ID: macOS refuses it on the first try, then System Settings ›
Privacy & Security offers **Open Anyway**. Notarizing needs Apple's developer
programme. A run started by hand keeps the zip as the `macos-launcher` artifact.

## Art and audio

The opening illustration is original Solvane cover art generated with OpenAI
ImageGen. The other landscapes are world bible illustrations 01, 03, 04, 06
and 07. They depict the setting and planned locations. The In game tab uses
14 player captures from two batches, including the five in the opening strip.
Files in `media/views/` retain the original PNG dimensions, framing and game UI
as WebP at quality 91. The `-small.webp` thumbnails are 640 pixels wide at
quality 84. Each link points directly to its full-size counterpart. Give each
entry a unique ID, place, scene and description. Use the optional `wide` class
for a landscape spanning two columns.

The City studies tab contains twelve 1440 × 810 frames from
Solvane 0.581 with Engine 0.411. The camera uses the town loader, regional
lighting and terrain heights with simplified surrounding terrain and no HUD
or residents. Both Sylvaris views are aerial. The lead camera looks from (−15, 204, 83)
toward (8, 54, 162) in local metres at 10:13 with a 59° field of view.
The reverse looks from (−18, 187, 150) toward (6, 43, 73) at 10:39 with
a 64° field of view.
The Ironspine comparison uses
the same position, lens and framing in the afternoon and at dusk. The frames are
encoded as WebP at quality 91 without retouching. Five city study
previews use 640 × 360 copies at quality 85 (the `-small.webp` files). Keep the two gate views
aligned when replacing them.

The six city themes are the original Ogg files from `assets/music/`.
Each city link in the opening strip targets a gallery entry by ID.
An optional `data-track` names the music file without its extension.
The logo, class sigils, globe texture and orrery theme are from Solvane.
See [asset credits](../assets/README.md) and the font notices in fonts/.
Audio starts only on request. The static page respects reduced motion.

## Flight over the castle

The six-second pass uses the adult griffin’s Fly and Glide clips with a
bank and a tucked flight pose. Only the 12 × 12 transparent WebP atlas
ships. The page draws the 224-pixel frames at 24 fps on the sky canvas
and skips the download when reduced motion is enabled.

To refresh the animation, serve the repository root locally with
Three.js 0.186.0 available at `node_modules/three` and the game GLB at
`game/assets/creatures/creature_adult_griffin.glb`. Open
`website/tools/flight.html` in Chromium with WebGL enabled. After rendering,
use **Save flight atlas** and replace `website/media/griffin.webp`.
These build dependencies stay out of both the website ZIP and the launcher.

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
The In engine slider in this chapter compares game captures at the same
camera. Its left side uses `shots/road2-v1.png` encoded as
`crags-first.webp`. Its right side uses `crags.webp`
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

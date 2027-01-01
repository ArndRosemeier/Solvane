# Films and pictures for the web page

Scripts for `SOLVANE_DEMO=film` (`game/src/film.rs` explains the format).

```bash
cd game
SOLVANE_DEMO=film SOLVANE_FILM=../calibration/webfilm/scout.json SOLVANE_FILM_OUT=<folder> \
  SOLVANE_MUTE=1 ENGINE_FIXED_DT=0.0333333 ENGINE_WIDTH=2560 ENGINE_HEIGHT=1440 \
  ../target/release/solvane
```

- `scout.py` writes `scout.json`: a few stills of every place worth a look, to choose from.
- `sea.json`, `events.json`, `places.json`, `fight_*.json`, `classes/`: the films themselves.
- `web.py` cuts the finished films into the page's videos and stills, as `web.json` says.

## Before anyone sees a film of a creature

Stills do not show a jerk. `python3 motion.py <film.mp4>` (needs `numpy` and `opencv-python-headless`) follows small
points from picture to picture and names every moment a patch of them changes its step at once. Look at the pictures
round each one of 8 pixels or more: a body that is somewhere else for one picture is a fault in the game, a hard
blow, spray or a fish close by is not. The whales that rode on their own ripples (0.898) show as throws every 0.22 s.

## Inside Solvane

The sunrise-to-sunset shot at 0:25 uses `cinderwick_day.json`. Run the film
command above at 1920 × 1080 with a fixed step of 1/30 second. Take frames
`00008.png` through `00487.png` inclusive from `cinderwick-day` for 16 seconds
at 30 fps. Keep the two-second settle in the script. The accelerated clock
starts during it, so it sets the light on the first frame.

For the palace run the command above twice, once with `ada_walk.json`
and once with `ada_side.json`, with separate output folders. For both use
`SOLVANE_START=cinderwick SOLVANE_LOOK_FAR=600 SOLVANE_VIEW=0,-4` and
`ENGINE_FIXED_DT=0.016666667`. Target 1920 × 1080 physical pixels
(1536 × 864 logical at 125% scaling). The first take follows a paladin
through the arch, the window and over all six sides of Ada’s room.
The second films the same path with a level horizon. Cut away while the
camera changes position between the arch and the room.

Use `dragon_breath.json` with the film command above for two fights with Vaelryx.
The cold plume should leave the animated snout, reach the wizard and disperse.
For a real-time pass over the same moving shots, unset `ENGINE_FIXED_DT` and set
`SOLVANE_FILM_BENCH=1`. Record the resolution and GPU alongside the log's
frame total, elapsed seconds and mean fps. Still shots are for scouting only.

The Sun Vault is a standalone Engine example using the game's models.
Build with `cargo build -p solvane_game --example sun_vault --release`.
Run the example with `ENGINE_VERIFY` set to a fresh folder, `ENGINE_WIDTH=2560`,
`ENGINE_HEIGHT=1440`, `ENGINE_FIXED_DT=0.020833333`, `ENGINE_VERIFY_FRAMES=494`
and `ENGINE_VERIFY_SHOTS` set to the comma-separated frame numbers 1 through 494.
Play back at 30 fps. Use `VAULT_SIDE=1` for the second camera and `VAULT_SCAN=1`
for geometry checks before, during and after impact. Frame 103 breaks the seal.
Frame 425 counts the surviving bodies. Verify both values in that take's report.

Use `woodland.json` for the two forest walks, Sylvaris and Split-Tooth Ravine.
The film's gravity passage uses `cargo run -p thirteenth_hour --example arch_film --release`.
Set `ENGINE_VERIFY` to a new folder, `ENGINE_FIXED_DT=0.016666667`,
`ENGINE_VERIFY_FRAMES=1440`, and capture every other frame starting at 1.
The second walk begins at frame 601. The camera turns toward the horizon once
the walker is on the ceiling. Check the report for the ceiling arrival.

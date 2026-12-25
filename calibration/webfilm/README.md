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

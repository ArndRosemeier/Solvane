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

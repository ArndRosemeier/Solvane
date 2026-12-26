# Films and pictures for the web page, December 2026

The scene files and small tools used to film the page of 0.920 and to look at the takes. Kept so
that a film can be shot again; the page itself is built from the files one folder up.

- `scenes/`: one file for each run of `SOLVANE_DEMO=film`, trials included. A higher number is a later try.
  `classes/` holds the pictures of the callings and the fights, `dragons/` the dragons.
  `classes/fight-giant7.json` is the giant on level ground, `fight-giant6.json` the one on a slope.
- `tools/`: `step17.sh` makes one run, `chain.sh` several. `jerks.py`, `flicker.py` and `motion.py` look
  for faults in a take, `row.py` and `sheet10.py` lay pictures of it side by side, `cutpage.py`,
  `check_page.py` and `check_zip.py` cut and check the page's films.

The paths in the tools are those of the PC they ran on. The cut times are in `../web.json` on main.

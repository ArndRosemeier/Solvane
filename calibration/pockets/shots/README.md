# Calibration Shots — Veridia Micro-Recipes (`Pockets`)

Captured via `calibration/continent` (`CONT_VIEW=place CONT_TO=<id>`) at `960x540`, `25` frames, using the exact live-game `Continent::with_pockets`, `LandLoader::with_pockets`, and `PocketWorld` path.

## Shots & Inspection Notes

| Shot | Pocket | Coordinates (`[x, z]`) | Region | Inspection Findings |
| :--- | :--- | :--- | :--- | :--- |
| `crown_scar.png` | **The Crown-Scar** (`crown_scar`) | `[-1150.0, -1450.0]` | Pineward March highland border | Relocated outside `suncoast_patch` ease zone (`-650, -1100` -> `-1150, -1450`) and restrained shard emission (`0.45`) so crystal facets shade cleanly without clipping. Reflective dark-teal crater pond, 7 orbiting stone chunks, radially outward-felled pine trunks, rim snags, and warning post sit grounded in the scorched crater bowl. |
| `steaming_terraces.png` | **Ochre Springs** (`steaming_terraces`) | `[2650.0, -2250.0]` | Red Crags foothills | Removed `bank` paint weight (`w[5]`) from `Travertine` and set `suppress_grass`/`suppress_wild = 1.0`, eliminating GPU riverside reeds from the mineral pools and plank footbridge. Layered cream-travertine terraced lips with rust-ochre mineral spillover, milky-turquoise pools, emerald ferns, and Red Crags mesa backdrop read cleanly. |
| `updraft_monoliths.png` | **The Sheared Ring** (`updraft_monoliths`) | `[820.0, 420.0]` | Suncoast Downs / Amber ridge | Fixed CCW upward quad winding on the 3 concentric stepped limestone bench rings and seated the cast-iron waypost lantern flush atop the right entrance pier. Eight fluted Silver Concord columns sheared cleanly along one diagonal with subtle silver-cobalt fracture seams (`glow 1.4`) and suspended upper drums hovering cleanly overhead. |
| `pale_rot_grove.png` | **The Pale-Rot Hollow** (`pale_rot_grove`) | `[-420.0, -2620.0]` | Pineward March | Replaced boxy snag roots and rectangular lintels with tapered organic root buttresses and mossy root mounds sheltering the two tiny low-lux teal & spore-amber bioluminescent hollows; framed the abandoned wooden forester's cart neatly on the right rim with solid ponderosa forest surrounding the hollow. |

## Reproducing

```bash
CARGO_BUILD_JOBS=1 SOLVANE_MUTE=1 CONT_VIEW=place CONT_TO=<id> \
  python3 /home/antigravity/ArndRosemeier/Engine/tools/verify.py continent \
  --manifest-path Cargo.toml --width 960 --height 540 --frames 25
```

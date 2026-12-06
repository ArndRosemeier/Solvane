# Working in Solvane (for coding agents)

Follow the Toolbox agent instructions ([ArndRosemeier/Toolbox](https://github.com/ArndRosemeier/Toolbox),
`scaffold/AGENTS.md.template`): one seam per concern, reuse before creating new, a fixed set of
shaders with looks as data. This file adds what is particular to Solvane.

- **Versions:** `VERSION` goes up by 0.001 with every push to main, with a `CHANGELOG.md` entry.
  Other threads push too: fetch main and renumber before pushing.
- **Data, not prose:** game rules live in `data/` and the `rules` crate; the world bible
  (`world_bible/`) says what and why, the data files say how much.
- **Engine:** Solvane is pinned to a rev of [ArndRosemeier/Engine](https://github.com/ArndRosemeier/Engine)
  (`Cargo.toml`: the `engine` dependency and the `wgpu`/`wgpu-core` patches, bumped together).
  When Engine lacks something, add it to Engine as a general feature, not a Solvane workaround.

## Never design a 3D scene without a reference

Every 3D scene, area, POI recipe or calibration shot is built against a reference picture
**before** it is judged: the everyday views as well as the hero views.

1. Block the scene out in Engine and shoot it (`python <Engine>/tools/verify.py <scene>
   --manifest-path Cargo.toml`, see `calibration/README.md`).
2. Paint it over: give that frame to the image model (Meta Muse through OpenRouter, `--ref`)
   with "repaint this same frame, same camera, keep every shape", plus the art direction from
   `world_bible/05_visual_art_and_engine_direction.md`. The result is a target from the same
   camera, so it is reachable and can be measured against the frame.
3. Keep the references beside the scene: `calibration/<scene>/reference/` with a README that
   records the prompt, the model and which frame each picture repaints.
4. Shoot again after every pass and compare side by side with the reference. The difference is
   the work list; what Engine cannot draw becomes an Engine feature.
5. Generated land (areas): besides the hero view, paint over several random player-camera
   frames of the walking audit, so the bulk of the world has a target, not only the postcards.

A scene without a reference is not ready to be built, only blocked out.

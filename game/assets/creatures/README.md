# Creature models

Rigged, animated creatures the camps draw (`data/looks/creatures.json` says which bestiary
creature wears which file). They are this project's own: each is built by AssetGenerator
(`python tools/ag.py generate <id>`, spec `assets/specs/<id>.json`) from a source mesh in
AssetGenerator `assets/sources/<id>/`, which fal's Hunyuan3D v3 (image to 3D) made from a
modelling turnaround that Meta Muse drew from Solvane's concept sheets
(`world_bible/art/creatures/`). The recipe and pictures for each are in that sources folder
(`recipe.json`). No outside asset licence applies; fal's and OpenRouter's terms give the
outputs to the project.

| File | Bestiary creature | From |
| --- | --- | --- |
| `creature_redjaw_gnoll.glb`, `creature_redjaw_gnoll_ashpelt.glb` | redjaw_scout | AssetGenerator 2026-12-06 |
| `creature_redjaw_pup.glb` | redjaw_pup | AssetGenerator 2026-12-06 |
| `creature_redjaw_shaman.glb` | redjaw_bone_cackler | AssetGenerator 2026-12-06 |
| `creature_redjaw_elite_guard.glb` | redjaw_guard | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_cavern_rat.glb` | cavern_rat | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_cistern_ooze.glb` | cistern_ooze | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_gnoll_grizzak.glb` | boss fang_caller_grizzak | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_gnoll_snarltooth.glb` | boss master_brewer_snarltooth | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_gnoll_ironmaw.glb` | boss war_chief_ironmaw | AssetGenerator main cc872e2, built 2026-12-07 |
| `creature_adult_griffin.glb` | none: the griffin nesting on the title screen's observatory | AssetGenerator spec with Glide, Preen, Rouse clips, built 2026-12-08 |

To replace one: build it in AssetGenerator, copy the `.glb` here, and copy its walk and run
speeds from AssetGenerator's `assets/catalogue/creatures.json` into `creatures.json`.

# Creature models

Rigged, animated creatures the camps draw (`data/looks/creatures.json` says which bestiary
creature wears which file). They are this project's own: most are built by AssetGenerator
(`python tools/ag.py generate <id>`, spec `assets/specs/<id>.json`) from a source mesh in
AssetGenerator `assets/sources/<id>/`, which fal's Hunyuan3D v3 (image to 3D) made from a
modelling turnaround that Meta Muse drew from Solvane's concept sheets
(`world_bible/art/creatures/`). The recipe and pictures for each are in that sources folder
(`recipe.json`). No outside asset licence applies; fal's and OpenRouter's terms give the
outputs to the project.

Every creature made from a picture was built again on 2026-12-23 from its first, full-detail
model: the light mesh is closed, and colour, relief, roughness and the shade in its folds are
baked onto it (AssetGenerator's `docs/ASSETKIT.md`, "Bake it"). The dates below say when its
shape and motion were made. Where a creature falls, its Death clip ends with the body gone limp
on the ground (`"rest": true` in its spec; not the slimes, which melt).

Ghosts are ordinary models here. What makes them see-through, glowing at the edges and torn at the
hem is the `ghost` look of their model in `data/looks/creatures.json` (Engine's `BodyFx::ghost`),
with their mist and glowing eyes as `volumes` beside it.

| File | Bestiary creature | From |
| --- | --- | --- |
| `creature_walking_hive.glb` | walking_hive | AssetGenerator `creature_walking_hive`, built 2026-12-31: a hollow oak on four roots with a comb in its split front, from a picture by Meta Muse and Hunyuan3D v3 |
| `creature_lode_borer.glb`, `_young`, `_old` | lode_borer, lode_borer_young, old_greenback | AssetGenerator #333 (`creature_lode_borer*`), built 2026-12-31: one beast in three ages, copper to verdigris |
| `creature_heather_mound.glb` | heather_mound (a source: `data/mobs.json`) | `tools/creatures/heatherback.py`, built 2026-12-31: Heatherback asleep. The same bear awake is `assets/wildmesh3d/heatherback.glb`, the brown bear with heather on its back, a bronze torc and a clip `gets up` |
| `creature_loose_wall.glb` | loose_wall (a source: `data/mobs.json`) | `tools/creatures/loose_wall.py`, built 2026-12-31: 154 stones that fall as something breaks through |
| `creature_loose_earth.glb` | loose_earth (a source: `data/mobs.json`) | `tools/creatures/loose_earth.py`, built 2026-12-31: a mound of earth and stones with a bone hand and a pick |
| `creature_risen_miner.glb`, `creature_risen_hauler.glb`, `creature_risen_assayer.glb` | the buried shift of the Lost Assay | `tools/creatures/risen_miner.py`, built 2026-12-31 from `creature_risen_skeleton_bog.glb`: other tools, a cap, a basket, an apron |
| `creature_slag_wing.glb` | slag_wing, young_lava_drake | AssetGenerator #284, original OpenAI concept to Hunyuan3D v3, 25 joints and five clips. |
| `creature_frost_drake.glb` | frost_drake, crystal_wyrm | AssetGenerator #284, Slag-wing rig with a cold palette for scales, membranes and horn tips. |
| `creature_mirror_thrall.glb` | mirror_thrall | Original procedural mirror and five clips. See below. |
| `creature_door_mimic.glb` | door_mimic | AssetGenerator #330 (`creature_door_mimic`), built 2026-12-28; its normal and roughness maps halved to 512 |
| `creature_earth_elemental.glb` | earth_elemental (summon) | AssetGenerator, new model 2026-12-23 |
| `creature_kiln_spark.glb` | kiln_spark (was the fire elemental summon, which is now a body of its element: `data/looks/summons.json`) | AssetGenerator #269 (`creature_fire_elemental`), built 2026-12-12 |
| `creature_vault_gale.glb` | vault_gale (was the air elemental summon, which is now a body of its element: `data/looks/summons.json`) | AssetGenerator #269 (`creature_air_elemental`), built 2026-12-12 |
| `creature_meltwater_shade.glb` | meltwater_shade (was the water elemental summon, which is now a body of its element: `data/looks/summons.json`) | AssetGenerator #269 (`creature_water_elemental`), built 2026-12-12 |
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
| `creature_cliff_harpy.glb` | cliff_harpy, gorge_harpy (larger) | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_cliff_harpy_matriarch.glb` | harpy_matriarch | AssetGenerator variant of the cliff harpy, 2026-12-10 |
| `creature_briar_spriggan.glb` | briar_spriggan | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_forest_spider.glb`, `creature_forest_spider_red.glb` | forest_spider, red_forest_spider | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_young_griffin.glb` | young_griffin | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_adult_griffin.glb` | apex_griffin, crag_griffin | see above |
| `creature_highland_spirit.glb` | highland_spirit | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_spectral_wraith.glb` | mist_wraith | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_pale_crown_banshee.glb` | weeping_banshee | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_blood_wraith.glb` | blood_wraith | AssetGenerator, a hood over a skull and ribbed armour |
| `creature_murkwatcher.glb` | murkwatcher | AssetGenerator, new model 2026-12-23 |
| `creature_vat_slime.glb`, `creature_vat_slime_purple.glb` | vat_slime | AssetGenerator, new model 2026-12-23 |
| `creature_lumen_slime.glb`, `creature_murk_slime.glb` | lumen_slime, murk_slime | AssetGenerator kit generator (creature.quadruped), 2026-12-10; WebP textures made PNG by `tools/creatures/plain_textures.py` |
| `creature_feral_dog.glb`, `creature_cave_cricket.glb` | feral_dog, cave_cricket | AssetGenerator, new models 2026-12-23 |
| `creature_wharf_rat.glb`, `creature_wharf_rat_blacktail.glb` | wharf_rat, black_tail_rat | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_slate_gargoyle.glb`, `creature_slate_gargoyle_v2.glb` | stone_gargoyle | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_redjaw_gnoll_duskfang.glb` | redjaw_duskfang | AssetGenerator variant of the Redjaw gnoll, 2026-12-10 |
| `creature_redjaw_horn_blower.glb`, `creature_redjaw_raider.glb`, `creature_redjaw_hound_whip.glb` | the clan of the Gnollcrag Warrens | `tools/creatures/redjaw_trades.py`, built 2026-12-31 from the three Redjaw gnolls: a horn, a shield or a whip on the back |
| `creature_redjaw_scryer.glb` | redjaw_scryer | AssetGenerator, rebuilt 2026-12-12 (leg IK fix, AG PR 268) |
| `creature_canyon_scorpion.glb` | canyon_scorpion | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_canyon_scorpion_giant.glb` | giant_scorpion | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_canyon_drake_hatchling.glb` | canyon_drake_hatchling | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_stone_basilisk.glb` | stone_basilisk, badlands_basilisk | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_manticore.glb` | manticore | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_cyclops_brute.glb` | cyclops_brute | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_hill_giant.glb` | hill_giant | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_elder_dragon.glb` | vaelryx, kaelithra, aurelion_cinder_wing, azzaroth (tints and sizes in `creatures.json`) | AssetGenerator main 84aeb97 (PR 304, 305), built 2026-12-23. 40 bones; clips Breath and Breathe for its casts, Fly while its wings carry it somewhere (it fights standing). |
| `creature_frost_giant.glb` | the giants of the Hall of the Frost-Thane, war_smith_hrungnir | AssetGenerator main 84aeb97 (PR 304), built 2026-12-23. Clips Raise and Slam for casts. |
| `creature_king_torvald.glb` | king_torvald | AssetGenerator main 84aeb97 (PR 304), built 2026-12-23 |
| `creature_jarlkona_skadi.glb` | jarlkona_skadi | AssetGenerator main 84aeb97 (PR 304), built 2026-12-23 |
| `creature_risen_skeleton.glb` | ivory_skeleton, roadside_skeleton | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_risen_skeleton_bog.glb` | drain_skeleton, bog_stained_skeleton, roadside_skeleton | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_risen_skeleton_bleached.glb` | sun_bleached_skeleton | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_goblin_scavenger.glb` | goblin_scavenger, goblin_scrap_crew | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_forest_sprite.glb` | forest_sprite | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_snapping_turtle.glb` | snapping_turtle | AssetGenerator main 57f40bd (PR 256), built 2026-12-10 |
| `creature_grave_wisp.glb` | grave_wisp (carrier: heart-light; the veil is `volumes`) | AssetGenerator PR 258, built 2026-12-10 |
| `creature_dust_devil.glb` | dust_devil (carrier: whirling stones; the column is `volumes`) | AssetGenerator PR 258, built 2026-12-10 |
| `creature_veil_tollkeeper.glb` | veil_tollkeeper, veil_toll_warden | AssetGenerator, `specs/creature_veil_tollkeeper.json`, built 2026-12-25 (PR 321) |
| `creature_veil_master_smith.glb` | veil_master_smith | AssetGenerator, `specs/creature_veil_master_smith.json`, built 2026-12-25 (PR 321) |
| `creature_veil_chain_keeper.glb` | veil_chain_keeper, veil_link_whelp | AssetGenerator, `specs/creature_veil_chain_keeper.json`, built 2026-12-25 (PR 321) |
| `creature_veil_forge_hand.glb` | veil_forge_hand | AssetGenerator, `specs/creature_veil_forge_hand.json`, built 2026-12-25 (PR 321) |
| `creature_sun_guard.glb` | lens_ward | AssetGenerator spec written by `tools/props/sun_guard.py`, built 2026-12-31. Clips Perch (it stands like a statue) and Wake. The same figure without life: `props/sun/guard_statue.glb` |
| `creature_works_hand.glb`, `creature_works_riveter.glb`, `creature_works_press.glb`, `creature_works_mite.glb`, `creature_rivetjaw.glb`, `creature_alarm_bell.glb` | the machines of the Rustworks: boiler hand, riveter, Dent, loose gears, Rivetjaw, the alarm bell | `tools/creatures/works_machines.py`, built 2026-12-31: hard parts on the rigs of the sun guard, the earth elemental and the forest spider, plates painted by Meta Muse (`tools/creatures/works/`). The same figures without life: `props/works/hand_cold.glb`, `riveter_cold.glb` |

## Casting clips

The creatures that cast hold a pose while they do (`Cast`, a loop) and let go with the spell
(`Release`): the files listed under `casters` in `data/looks/creatures.json`, last built from
AssetGenerator main 5b4d360 (PR 307) on 2026-12-23. The three elementals are its
`creature_fire_elemental` (kiln_spark), `creature_air_elemental` (vault_gale) and
`creature_water_elemental` (meltwater_shade). The poses, one pair per kind of body, are in the specs'
`params.rig.clips`. A new caster needs both clips and a place in that list.

To replace one: build it in AssetGenerator, copy the `.glb` here, and copy its walk and run
speeds from AssetGenerator's `assets/catalogue/creatures.json` into `creatures.json`.

Kit creatures (`creature.quadruped`, `creature.mushroom` generators) export WebP textures, which Engine
cannot read: run `python tools/creatures/plain_textures.py <file>` on the copy. Their walk and run
speeds come from the stride lengths in the generator's clips (not in the catalogue).

## The unfinished reflection

Run `python tools/creatures/mirror_duelist.py` from the repository root with
NumPy installed. The generator bakes the scrolls, polished silver, sculpted
glass relief, articulated frame and attack gesture into a self-contained GLB.
The regular creature graph plays all five clips. The palm reaches its mark
40 percent into Attack. Keep that phase in sync with `hit_at`.

The original art in `tools/creatures/glass_duelist.jpg` was generated with
OpenAI image generation for Solvane. The brief was a living masked court
duelist in faceted aquamarine glass, one palm against the glass, amber eyes
and gilt filigree. Both the HUD portrait and the spell icon use this art.
The animated surface uses variable alpha coverage and the existing reflection
path. It has no secondary camera or dynamic probe. Check the relief, the silver
edge and the rear view in daylight and in a dark room using the pet demo.

## Relic expeditions

The source for `creature_tusk_mother_brakk.glb` lives in [tools/creatures/relics](../../../tools/creatures/relics/).
The scripts write an AssetGenerator `prop.assembly` spec with bones, blended skins, procedural
surfaces and animation keys. The regular creature graph plays the exported clips. The
game runs no part of the generators. The mammoth plants her feet in a staggered gait, curls
her trunk and drives her tusks upward on impact.

The other three (`creature_high_hierophant_ssketh.glb`, `creature_naga_priestess.glb`,
`creature_scale_kin_spear_guard.glb`) are AssetGenerator `mesh.source` creatures since 2026-12-23:
change their specs there and run `ag.py generate`.

Use a clean [AssetGenerator checkout](https://github.com/ArndRosemeier/AssetGenerator/tree/b4903f44e8db67d8103506707a85e3e0a1b12786)
at the linked revision. The source scripts need Python, NumPy and Pillow. For the Blender
step, set `BLENDER_PYTHON` to a Python 3.11 executable with `bpy==4.5.9`, `numpy<2` and
`manifold3d==4.0.0` installed. From the Solvane root run

```sh
python3 -B tools/creatures/relics/build.py --ag ../AssetGenerator
python3 -B tools/creatures/relics/build.py --ag ../AssetGenerator --generate
```

Both commands overwrite the creature's generated JSON in AssetGenerator's `assets/specs/`. Inspect the
body and animation sheets in its `assets/out/look/` before using `--generate`. That option
runs Blender's export and round-trip checks and copies the finished GLBs here. Keep the
speeds and `hit_at` in [creatures.json](../../../data/looks/creatures.json) in sync with
the stride length, clip duration and impact pose when changing the motions.

## Reef octopus

Rebuild `creature_reef_octopus.glb` with `python3 tools/creatures/reef_octopus.py` from the repository root with NumPy and SciPy installed. The generator creates the mesh, pigments, skin and clips from scratch. It uses 10 joints in each of eight arms plus a root and mantle. The animal faces +Z, rests on Y=0 and swims backwards in Jet. Idle, Walk and Jet play in the shallows. Attack and Die are available for future creatures. The ambient animal has no combat or loot entry.

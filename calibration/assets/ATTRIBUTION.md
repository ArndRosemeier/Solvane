# Calibration assets

- `character.glb`: copied from `ArndRosemeier/Engine` (`examples/model_viewer/assets/`), a
  character exported from [Actors](https://github.com/ArndRosemeier/Actors) (outfit "T-shirt and
  jeans", clips idle, walk, jog, sword attack, talk). Its parts are CC0 1.0 (MakeHuman base mesh,
  rig, skin, hair, garments; Quaternius Universal Animation Library clips). It stands in for the
  party until Solvane's own characters exist.

- `lorenzo.glb`, `celeste.glb`: **Epic Games MetaHuman content**, not CC0. Two MetaHuman presets
  (Lorenzo and Celeste) built in MetaHuman Creator in Unreal Engine 5.8, exported on Arnd's PC and
  converted with `calibration/tools/metahuman_convert.py` (Optimized MEDIUM build: face LOD0 of
  about 4,000 vertices, 55 joints, hair cards, baked skin, eye and teeth maps; the clips are
  `character.glb`'s, retargeted). They stay under Epic's MetaHuman / Unreal Engine licence
  (https://www.metahuman.com/license), which allows their use in projects of any engine. The raw
  exports are on the branches `claude/metahuman-lorenzo-raw` and `claude/metahuman-celeste-raw`,
  each with a README_ORIGIN.md. Being tested as a better human base for Actors.

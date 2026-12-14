# Hanging-Tree Crossroads (Duskhollow Fen)

The Dawnwarden witch-hunters' watch-camp where the Fen & Blight Road and the Blight Road meet
(bible 03). Recipe `data/areas/camps/hanging_tree_watch.json` (site stage `watch_camp`), layout
`game/src/encampment.rs` `watch_camp`: the camp stands in the widest gap between the roads
(`life_camps::yaw_off_roads`), its mouth to the crossroads. Props are AssetGenerator models
(`prop_hanging_oak`, `prop_wall_tent`, `prop_gibbet_cage`, `prop_watchtower`, `prop_sun_banner`,
`prop_stake_palisade`, `prop_signpost`, `prop_supply_crates`; game/assets/props/camps).

- `concept/hanging_tree.webp`: free concept from the bible text (Meta Muse, no input picture).
- `shots/frame-1-300.webp`: first in-game frame, `SOLVANE_HOUR=16
  SOLVANE_CAMP=duskhollow_fen_0:100,60,6,30`, frame 300 (cloud, lavapipe).
- `reference/paintover-1.webp`: Meta Muse `--ref` repaint of that frame (centre crop, HUD cut):
  "Repaint this same frame as the finished game art, same camera, keep every shape and its place
  ... Duskhollow Fen at a grey rainy afternoon: wet dark peat ground with many small black pools,
  reeds and sedge tussocks, puddles on the trodden ground round the camp, a plank boardwalk and
  gravel road through the mud, low drifting mist, bald cypress trees with hanging moss ..."

## Work list (frame vs paint-over)

1. Camp ground: dark wet trodden mud with puddles reflecting the braziers (the frame has a pale
   dry patch).
2. The oak: thick grey-green moss hanging from every limb, finer twigs in the crown.
3. Reeds, sedge and cattails thick round the camp and along the road; small black pools close by.
4. A plank boardwalk on the approach from the road.
5. Fen land round it: bald cypresses with hanging moss in the distance, mist, rain (region look and
   weather, not this camp).

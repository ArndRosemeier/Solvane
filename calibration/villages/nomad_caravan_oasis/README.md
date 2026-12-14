# Nomad Caravan Oasis (Iron Tusk caravan)

The Eastern Bloodsteppe's orc caravan stop (bible 03 §Eastern Bloodsteppe), built as a camp at its
map place: `data/areas/camps/iron_tusk_caravan.json`, stage `caravan` (`game/src/encampment.rs`).

- `concept/nomad_oasis.webp`: Meta Muse, description alone (prompt: an orc nomad caravan stop at a
  small palm-and-acacia oasis pool in a red sand steppe; hide yurts, caravan carts, pack beasts,
  cook fire, trading awning, war banners with tusks, a red stone well). Teaches: tents round a
  fire, carts in a line, banners high, clutter everywhere on trodden ground.
- `shots/frame-a-200.webp` (and `-410`): first pass, 0.395. Shot:
  `SOLVANE_CAMP=the_eastern_bloodsteppe_0:200,30,9 python <Engine>/tools/verify.py solvane_game
  --manifest-path Cargo.toml --frames 420 --shots 200,410 --width 1280 --height 720` (cloud: a 12 GB
  swapfile, mesa Vulkan).
- `reference/paintover-a-200.webp`: Meta Muse `--ref frame-a-200`, "repaint this exact frame ...
  into the finished art".

Work list from the paint-over: round hide yurts with painted panels and tusks (new AssetGenerator
prop), rugs and pelts on the ground, firewood stacks, a spit over the fire, covered carts with
bundles, tethered pack beasts, bones and pots strewn about, foot and hoof prints.

- `shots/frame-b-200.webp` (and `-410`): dressing pass, same shot. Yurts, covered carts, rugs, pelt
  frames, firewood and the cook spit (its stone pit is the camp fire) are AssetGenerator models of
  their own reference pictures (AssetGenerator PR 276; Arnd looked at them and kept them).
  Still open from the work list: tethered pack beasts, bones and pots, foot and hoof prints; LOD
  levels of the props are built (`_lod1`, `_lod2`) but the camp draws the full model only.


# Hair clump bake

Run from the Solvane root with Python 3.11+, NumPy, SciPy and Pillow. The
checked-in GLBs are ready to use. No generator runs at game startup.

```sh
python3 -B tools/hair/build.py --match 'human-m/hair/Hair_S_Casual.glb'
python3 -B tools/hair/build.py
```

This rewrites the selected files in place. The source cards come from Git
at `4e9e6f5a` so repeating the bake never stacks cores. Fetch that commit
first on a shallow checkout. For fresh Actors exports, commit the two-layer
exports and pass their revision with `--source-ref`. Use matching base heads.
The ear mask relies on the shared MetaHuman head vertex order.

* The generator finds continuous strips by position and UV, discards duplicate
  faces and lays each strip across a clump or a finer split tuft. The atlas
  has fully opaque interiors and feathered edges. The clumps use dye-neutral
  512 px colour and normal maps and a 256 px occlusion/roughness/metallic map.
* The painted scalp controls the hairline. A search along head normals fits
  the nape under nearby strands. The solid shell uses the head's joint weights
  and shape keys. Tapered lock cross sections follow the longest card guides
  and inherit the nearest guide vertex's weights and shape keys.
* At dress time the indexed scalp tint folds into the head. The opaque
  `hair_core` remains. Engine splits the `hair` cards into depth-writing
  coverage and blended wisps. Closed headwear hides both hair layers.

The slow check loads every exported hairstyle through Engine. The showroom
uses the same dress path as the creator. Inspect the part, temples, ear and
nape at all four angles. An intentional part or exposed ear should remain.

```sh
cargo test --locked -p solvane_game --lib all_hair_caps_fold -- --ignored --nocapture
HAIR_STYLES=S_Casual,S_Clean,L_Straight,M_Layered,S_SlickBack,S_Cornrows,M_TwistedBraids,S_UpdoBuns \
  xvfb-run -a python3 ../Engine/tools/verify.py hair_showroom --manifest-path Cargo.toml \
  --width 360 --height 360 --frames 160 --shots "$(seq -s, 5 5 160)" --out /tmp/solvane-hair
```

Each comma-separated style omits the `Hair_` prefix. Each takes 20 frames,
with a front, three-quarter, crown and side view at five-frame intervals.
The default uses TAA. Set `HAIR_MSAA=1` for 4× MSAA.

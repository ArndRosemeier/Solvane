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

## Strands

`python3 -B tools/hair/strands.py` draws `assets/hair/*.png`: single strands in the layout of the
hair files' shared atlas. While dressing, `game/src/portrait/strands.rs` puts them in place of the
smooth maps and lets the closed layers end in single strands instead of a cut edge.

## Sharing a cut across peoples

Run `python3 -B tools/hair/share.py` after baking the GLBs. It selects one
donor per cut, writes `data/looks/shared_hair.json` and creates the matching
`assets/metahuman/hair_fits/*.fit` files. The editor offers local pieces first,
then shared cuts. Seeded town residents keep their local pool. Crests, leaves
and facial hair stay local. Save files still contain just the hairstyle ID.

All 20 heads share a vertex order. A tetrahedral cage binds each card and
core vertex to four head landmarks with quantised weights and an offset.
The scalp uses exact head indices so the roots land on the skin. At dress
time the game checks counts and joints, evaluates the binding once in the
receiving rest pose and scales the original shape keys with head size.
The GPU needs no additional work to display a shared cut. Rebuild bindings
whenever the geometry, vertex order or native roster changes.

```sh
cargo test --locked -p solvane_game --lib every_shared_cut -- --ignored --nocapture
HAIR_STYLES=orc-m/S_Clean,orc-f/L_Straight,halfling-f/S_SlickBack,giantkin-m/M_BobStraight \
  xvfb-run -a python3 ../Engine/tools/verify.py hair_showroom --manifest-path Cargo.toml \
  --width 360 --height 360 --frames 80 --shots "$(seq -s, 5 5 80)" --out /tmp/solvane-fits
```

## Sylvan foliage and bark

Run `python3 -B tools/sylvan/bake.py` from the repository root with the same
dependencies. This replaces both Sylvan character and leaf GLBs. It reads
the original exports from commit `91b7f8d8`. Use `--source-ref` for a new
set of matching Actors exports. The two clean skin scans come from the
female orc and human exports with matching normal maps.

The bark generator samples the same 3D pattern on the head and body. Each
leaf inherits joints and face offsets at its stem, so moving a face slider
cannot stretch the tip independently. Check the crown, jaw and back of the
neck with a second dye and at both ends of the face sliders. In the creator,
a slot's default must always be selectable again after changing cuts.

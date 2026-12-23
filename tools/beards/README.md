# Solvane Sculpted Beard Generator (`tools/beards/`)

Deterministic pipeline that generates Solvane's 10 sculpted Dwarven, Aristocratic, and Classic PBR beard styles (42 GLBs) plus the 5 overhauled legacy wild/curly/rugged beard styles (`Beard_L_Full`, `Beard_M_Curly`, `Beard_S_Curly`, `Beard_S_Full`, `Beard_S_Uneven` — 15 GLBs, 57 total) with `<= 512x512` embedded PNG textures, exact per-people skeleton & `inverseBindMatrices`, multi-bone skinning across `head`/`FACIAL_C_Jaw`/`neck_02`/`neck_01`/`spine_05`, and all 33 facial morph targets transferred.

## Scripts

- [`textures.py`](textures.py): Pure-NumPy + stdlib `zlib` deterministic PBR atlas generator:
  - Shared beard hair atlas (`<= 512x512`, `variant="default"` and `variant="curly"`): `beard_albedo` (512x512 RGBA), `beard_normal` (512x512 RGB), `beard_orm` (256x256 RGB). Vertical strands along `+V` matching Engine's `SurfaceLook::hair()` anisotropic highlight axis. Left half (`u in [0, 0.5]`) provides 4 feathered `BLEND` fringe strips; right half (`u in [0.5, 1.0]`) provides `OPAQUE` sculpted lock & braid (default) or S-wave & tight coiled-tuft (curly) textures.
  - Dwarven clasp atlas (`<= 256x256`): `clasp_albedo` (256x256 RGB), `clasp_normal` (256x256 RGB), `clasp_orm` (128x128 RGB) — hammered aged bronze with raised bevel rims and recessed fretwork (`beard_clasp`, untinted metallic PBR).
- [`gltf_io.py`](gltf_io.py): MetaHuman `character.glb` reader, exact 12-landmark head surface grid builder, `data/looks/faces.json` `lips.fullness` envelope guard, upper-chest clearance guard, 4-bone skinning, sparse 33-morph transfer, and glTF 2.0 `.glb` writer.
- [`generate_beards.py`](generate_beards.py): Sculptor for all 10 new styles (42 GLBs) and all 5 overhauled legacy styles (15 GLBs) plus idempotent `look.json` updater.
- [`render_preview.py`](render_preview.py): Headless Blender Cycles 3-point studio portrait close-up renderer (`front`, `3/4 right`, `3/4 left`, `side profile`) mounting generated beards onto each people's actual `character.glb` with `faces.json` lip tuning, hair dye tinting, and optional `mouthOpen` morph check.

## Regenerating Assets

```bash
# Regenerate all 42 new beard GLBs into assets/metahuman/peoples/*/hair/ and update look.json labels:
python3 tools/beards/generate_beards.py --update-look

# Regenerate ONLY the 15 overhauled legacy beard GLBs (Beard_L_Full, Beard_M_Curly, Beard_S_Curly, Beard_S_Full, Beard_S_Uneven):
python3 tools/beards/generate_beards.py --set legacy

# Regenerate a single people or style into a staging directory:
python3 tools/beards/generate_beards.py --out /tmp/beard_stage --people dwarf-m human-m

# Render 4-angle Cycles studio close-up sheets (requires headless Blender Python):
/tmp/bpyenv/bin/python tools/beards/render_preview.py \
  --stage assets/metahuman/peoples \
  --out /tmp/beard_gallery/shots \
  --samples 24 --res 448
```

## Runtime Material Contract

- `"beard"` (`alphaMode: OPAQUE`): sculpted hair-lock & contoured cushion core with ORM map; tinted by hair dye and shaded with `SurfaceLook::hair()`.
- `"beard_cards"` (`alphaMode: BLEND`, `doubleSided: true`): feathered cheek, lip, tip, and braid-tassel fringe cards; tinted by hair dye with envelope normal smoothing in `game/src/portrait.rs`.
- `"beard_clasp"` (`alphaMode: OPAQUE`): bevelled dwarven bronze rings/cuffs on braided styles; excluded from hair-dye tinting and `SurfaceLook::hair()` by `character::is_hair_material`.

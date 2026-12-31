# Animals for the game (WildMesh3D -> Engine)

Engine's glTF loader reads plain glTF: no `EXT_meshopt_compression`,
`KHR_mesh_quantization` or `EXT_texture_webp`, and at most 128 joints per skin.
The WildMesh3D animals in Arnd's PrivateAssets (`wildmesh3d/<id>/<id>.glb`) use all
three and some have up to 676 joints. `convert.mjs` makes them plain:

- decodes meshopt, dequantizes the geometry, makes animation keys float;
- drops parts (`dropMaterials`, `dropNodes`: the horse's saddle, the bighorn's horns);
- takes the colour texture (and normal map) from another model with the same UV layout
  and material names (`textureFrom`: the red-deer hind wears the stag's red coat, not the
  spotted fallow one its model comes with); any mismatch is an error;
- gives parts a picture of their own (`partTextures`, from `textures/`): the brown bear's
  library file wraps the body's coat round its head and teeth;
- rounds the coarse ones (`smooth`: cow, calf, goat, donkey): every triangle cut in
  four along the curve its normals describe (`smooth.mjs`), and the texture's empty background
  (the bear's too) filled from the nearest paint (`pad.mjs`), so seams do not show black lines;
- merges a second skin into the first;
- binds rigid parts that hang on a joint node (the warthog's tusks) to that joint at full
  weight, in the body's mesh, since Engine moves a model's meshes only through its skin;
- keeps the joints that move skin and their parents, then folds the lightest leaves
  into their parents until at most 128 are left (the horse: 547 -> 128);
- keeps only the clips listed (the others cost file size and memory);
- plays single clips quicker than they were filmed (`faster`: the barrow horse rears in a second and a half);
- writes textures as JPEG (PNG where the material cuts out with alpha), at most
  `texture` px (1024).

```bash
cd tools/animals
npm ci
node convert.mjs <PrivateAssets>/wildmesh3d ../../assets/wildmesh3d          # all in animals.json
node convert.mjs <PrivateAssets>/wildmesh3d ../../assets/wildmesh3d cow goat # just these
cd ../.. && python tools/animals/stay.py                                      # walks that travel stay in place
```

Some clips of the library carry the animal along and start again from the back (the horse's
walk, the bear's walk and run). The game moves its animals itself, so such a clip jumps back at
every round. Name them under `"stay"` in `animals.json`; `stay.py` holds their root joint still.

PrivateAssets lives on Arnd's PCs (`C:\Projekte\PrivateAssets`). Add an animal by adding
an entry to `animals.json` (the clips it plays: look at them first), converting it
and naming it in `data/animals.json` (how the game animates it). The licence of the
output is in `assets/wildmesh3d/LICENSE.md`.

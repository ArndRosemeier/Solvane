# Actors garments for the Actors-exported MetaHuman player

Made by Actors `apps/viewer/scripts/mh-export.mjs` (exporter: `packages/three/src/metahumanExport.ts`), fitted to
`../actors-player.glb` (its spec: `../actors-player.spec.json`). Epic MetaHuman content (the body they are fitted to),
under Epic's MetaHuman licence terms.

actors-player.glb: one skinned mesh `body` (one primitive per material) on one skin of 84 joints (UE body names, fingers with metacarpals, twist joints, jaw, eyes; the face rig folded into the head, so the face is a still), clips idle, walk, jog baked on those joints, JPEG textures (PNG for colour maps with alpha: hair, lashes).

Per garment id (the Actors pack name used in Solvane `data/looks/items.json`):

- `<id>.glb`: the skeleton (the same 84 joints, names and rest pose as actors-player.glb, one skin) and one skinned
  mesh named `<id>`, in rest pose. Bind it to the player's joints by name (inverse bind matrices are in the file).
  Plain linear skinning. Textures JPEG (PNG where the colour map has alpha); generated fabric normal maps repeat 24x (KHR_texture_transform).
- `<id>.json`:
  - `layer`: drawing order, higher over lower (use it as a small depth bias or render order; Actors pushes outer
    layers a few mm toward the camera).
  - `tint`: `{ colour, meanLum, mask: null }`. Recolour like Actors does: keep the texture's brightness pattern and
    scale it so its mean (`meanLum`, linear luminance) becomes the tier colour's: rgb = tint * (texel / meanLum),
    with a soft knee above 1. `mask: null` = the whole garment takes the tint; `colour` = the look with no tint.
  - `hidesBodyVertices`: vertices of the mesh named `body` in actors-player.glb that this garment hides; drop a
    triangle when all three of its vertices are hidden by worn garments. The body's own vertices come first in that
    mesh (`bodyVertexCount` of them), then face, eyes, teeth, lashes and hair cards.
  - `joints`: the joints it is skinned to.

The set: Solvane's base outfit and every garment of the cloth, leather, chain and plate tiers (23 garments).
The tier-two shoulders `med-falcon-pauldrons` and `med-bastion-pauldrons` are not exported: `tools/items/shoulders.py`
shapes them from `med-pauldrons`, here and for every people base (`--check` tells whether they are current). The fast
test `every_garment_is_fitted_to_the_player_and_every_base` fails when a garment in `data/looks/items.json` lacks a file.

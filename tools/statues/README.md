# Carve a statue from an actor

Use a shipped Solvane actor as a sculpting model. Choose a pose and outfit, then
bake once in Blender. The game loads an ordinary static GLB. The actor,
animation rig and character textures stay out of the town renderer.

From the Solvane root with Blender 4.3 and NumPy, rebuild the two gate figures
with

```sh
blender -b --factory-startup --threads 2 --python-exit-code 1 --python tools/statues/bake.py -- tools/statues/founders.json
```

`tools/statues/valenport.json` is the recipe of Valenport's imperial figures. Without the
Blender program, Blender's Python module (`pip install bpy`) bakes too: `import bpy` first,
then run `bake.py` with the same arguments after `--` (its helpers need Blender's `mathutils`).

For a new carving, save a recipe like this as `reader.json`.

```json
{
  "actor": "elf-f",
  "height_m": 4,
  "garments": ["med-tunic", "med-hose", "medieval-boots"],
  "hair": ["Hair_L_Straight"],
  "morphs": {"face:jaw.width": 0.35},
  "pose": {
    "head": {"degrees": [6, 12, 0]},
    "upperarm_l": {"aim": "lowerarm_l", "direction": [0.2, -1, 0.3]},
    "upperarm_r": {"aim": "lowerarm_r", "direction": [-0.2, -1, 0.3]}
  },
  "colours": {"*": "99968f", "hair_core": "737071"},
  "triangles": {"*": 1200, "skin_body": 3000, "head": 3200},
  "statues": {"reader": {}}
}
```

Run the same command with `reader.json` in place of the founders recipe. Use
`--out scratch` after the recipe to preview outside the shipped asset folder.

## Recipe conventions

- Each entry in `statues` names a GLB stem. Fields on an entry replace the
  corresponding top-level fields in full. Only `actor` and `height_m` are
  required per figure.
- The actor names a folder under `assets/metahuman/peoples`. Use `--people DIR`
  for another set of compatible Actors exports. Pick file stems from that
  actor's `garments` and `hair` directories, including beards. Use compatible
  layers. The bake reads their body coverage and keeps opaque hair and beard
  cores. Loose strands, lashes, teeth and the scalp overlay are omitted.
  Use `omit` for additional material names.
- Use named GLB morph weights and joints from the actor's `character.glb`.
  Posing starts at bind. XYZ Euler `degrees` follow the posed parent.
  To direct a limb, aim its next joint along a vector in actor coordinates
  (+Y up, +Z forward). Use `up_joint` and `up` to fix twist. Joint `scale`
  affects the subtree. Global `proportions` stretch XYZ before scaling to height.
- `colours` are six-digit sRGB tints by material. `triangles` are reduction
  targets per primitive. The fallback key is `*`. Contact shading is baked
  across the assembled figure. Inspect the result closely, especially fingers,
  face, garment edges and anything touching a prop.
- The finished carving faces local -Z and sits on Y=0, measured in metres.
  For a conventional dungeon prop set `"front": "+Z"` instead.
  Use `landmarks` to print the final positions of named joints for hand-held
  props, crowns and other architecture. Place it with
  `Workshop::statue("reader.glb", feet)` before installing the stonework.
  Give the pedestal its own collision. Keep weapons and civic emblems in the
  landmark recipe so the same carving can serve several sites.

## Checks

Run the offline smoke test when changing the baker. It loads every shipped
base, bakes into a temporary directory, then reads each GLB back to check
bounds, colours, normals, indices and absence of live actor data.

```sh
blender -b --factory-startup --threads 2 --python-exit-code 1 --python tools/statues/check.py
```

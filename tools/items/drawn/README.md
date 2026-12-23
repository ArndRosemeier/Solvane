# Held items from drawings

How the weapons and shields in `game/assets/items` are made. A designer's sheet comes first, then
the form is raised from it, so every item has its own design and painted detail at 3000 triangles.

1. `designs.json`: one prompt per item, `<model>_t<metal>`: what it is, and whose smiths made it.
   The six metals share their sentence, so a whole tier reads as one people's work.
2. `draw.py [name ...]`: Meta Muse (OpenRouter, about $0.02 an item) draws the item flat from the
   front on a pink sheet, then the same picture as a mask of what is metal. The drawings in use are in
   the project files, `weapons-fx-polish/drawings` (115 MB, too much for this repository).
   Look at each: flat view, whole outline, nothing cut off, the edge on the side the prompt says.
3. `make.py [name ...]`: builds the `.glb`s (`shape.py` does the work, `recipes.json` says how long,
   how thick and where the hands go). It prints triangles, box and texels per metre.
4. Look at them in hands: `calibration/wardrobe` with `WARDROBE_HOLD=longsword_1h:3+kite_shield:3`.
5. `tools/icons/render_item_icons.py`: the bag icons, rendered from the models.

Lessons:

- Lengths and grips come from `recipes.json`, never from the drawing: the image model draws hafts too
  short and grips too thick. The haft or the blade is stretched, the head and the hilt are not.
- The sheet is pink because no material is; its light is taken off the outline again.
- Weapons that need depth the drawing cannot give (bows, crossbows, tonfas, fist wraps, shields) are
  put together from several drawings or bent over a form.

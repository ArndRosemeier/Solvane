# Signposts

Road signposts lettered with real place names and distances, in the style of the people who
live nearby (Engine `settlement::signpost`, Engine 0.401; Solvane `game/src/signs.rs`,
`data/signposts.json`). Every crossroads signpost the wayfinding plan makes
(`areas::pockets::plan_wayfinding`) and every pocket dressed with `"what": "signpost"` takes the
style of the people of the nearest settlement (`people` in `map.json`).

## Concept views (`concept/`)

One per people, drawn from the description alone (Meta Muse, `meta/muse-image-2`, no input
picture). The prompt was a shared style line ("Fantasy game concept art, third-person game
camera at eye height about 4 m from the sign, realistic just below the uncanny valley, rich
detailed weathered materials ... a crossroads signpost beside a dirt road with three or four
direction boards ... each board clearly lettered with an invented place name and a distance")
plus the people's line, built from the world bible's architecture of each people. What they
teach, and what the Engine styles took from them:

- human: tall square oak, cream painted arrow boards, cut black serif letters, iron straps.
- halfling: short and chunky, a tiny shingle roof, round green boards, round friendly letters,
  flowers at the foot.
- orc: a red standing stone, riveted iron plates, crude ochre-red letters, horned skull, rags,
  bones.
- goblin: a scrap copper pipe, driftwood boards, stencilled teal and orange, a gear and rope.
- drakeborn: a basalt obelisk on steps, bronze plates, noble engraved script, a brazier.
- elf: a slender pale column, leaf-shaped birch boards, silver calligraphy, a leaf finial.
- sylvan: a living tree, bark-slab boards, burnt letters, an amber lantern, roots and vines.
- dwarf: a squat basalt stele banded in bronze, bronze arrow plaques, deep-cut runic capitals.
- giantkin: a huge rough monolith, tusks, big carved letters, a cairn.
- umbral: a slate post, pale boards, glowing violet letters, a crystal.

## Engine frames and paint-overs (`engine/`, `reference/`)

`engine/<style>.webp` are frames of Engine's `examples/signposts` (`SIGNPOSTS_STYLE=<style>
python tools/verify.py signposts --frames 20`, in the Engine repo). `reference/po_<style>.webp`
repaint each of those frames (same camera, every shape kept; Meta Muse with `--ref`, prompt:
"Repaint this same frame ... a high-quality realistic fantasy game render, just below the
uncanny valley: <the style's description>. Rich surface detail everywhere ... nothing smooth;
a dirt road with ruts and pebbles, lush meadow grass with wildflowers ..."). The example stands
on a flat plane; the ground in the references is the game land's job, not the sign's.

Work list from the comparison (done in the first look pass): the oak post silvered instead of
red-brown, the elf boards warm birch so the silver letters read, metal boards with bright cut or
inlaid letters (dark letters vanished on dark bronze), paint chips showing pale silvered wood.
Still open: deeper grain and cracks on posts, moss and lichen at the foot, rags that move.

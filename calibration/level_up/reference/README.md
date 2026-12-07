# Level-up moment: reference

The level-up effect (`game/assets/fx/level_up.json`, played by `SpellFx::moment` on
`Event::LevelUp`) built against a paint-over of the game's own frame.

| File | What |
| --- | --- |
| `pass1-f235.webp` | Pass 1, frame 235 of `SOLVANE_DEMO=items SOLVANE_XP_RATE=70` (verify, 1376x768): the kill takes Lorenzo from 10 to 12. |
| `levelup-paintover.webp` | Meta Muse (`meta/muse-image`, OpenRouter, 2026-12-07) repainting pass 1 with `--ref`. |

Prompt: "Repaint this same frame, same camera, keep every shape, the HUD and the layout. A
fantasy game screenshot at the moment the hero reaches a new level: a soft column of warm
golden light rises around the armoured hero from a thin glowing circular rune seal on the
cobblestones at his feet, small golden motes drift upward, a gentle halo of light on his
armour. The hero stays clearly visible and readable, not washed out to white; the cobbles
around him are lit warm but not blown out. Rich, painterly realism just below the uncanny
valley, warm afternoon light."

Work list from pass 1 against it: the hero was washed out to white (holy body look and a 7x
light) and the cobbles blew out; the column should be narrow and tall with many sparks rising
high; the seal at the feet should be a detailed rune circle (rings, star, hexagon) about a
metre across; the XP bar belongs under the ability arc, not across its lower edge.

Pass 4 (`pass4-f255.webp`, 0.075): the light moved from the chest to above the head and the
body look dropped, so the hero stays dark and readable; the seal and the running ring read.
Still open against the target: the column reads a little dusty (a glow volume at low density)
where the paint-over has a clean bright shaft with sparks rising well above the head.

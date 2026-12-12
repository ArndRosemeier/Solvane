# Town-people pins (minimap and world map)

What a named person in a town is there for: merchant, trainer (guild master), banker, innkeeper,
grave keeper, guard (not used yet). `<name>.webp` is a pale glyph on a dark enamel disc in a brass
rim (96 px), so a person never looks like a town-use token (dark ink on parchment, a place).
`<name>_ink.webp` is the ink symbol alone (128 px). Quest givers keep Engine's gold quest mark
(`MapPin::Quest`). Which pin a person gets: `world_map::Role::of`.

Made from one sheet by the image model (openai/gpt-image-2.6-sunburst, OpenRouter, 3:2), cut by
`python tools/map/npc_icons.py <sheet.png>`. The sheet is in the project files
(worldmap/icons/people.png). Prompt:

> A sheet of 6 hand-drawn map symbols for an old fantasy atlas, drawn in dark sepia ink with fine
> hatching, like engravings on an antique map, on PLAIN PURE WHITE paper (no texture, no stains).
> Arranged in an exact grid of 3 columns and 2 rows with wide empty white space between them; each
> symbol about the same size, centred in its cell, simple bold silhouettes that read when very
> small, seen straight on. No text, no labels, no frames, no circles, no colour. Row 1: a tied
> leather coin purse with three coins beside it (merchant); a sword crossed with a wizard's staff
> (guild master, trainer); a balance scale with a coin on each pan (banker). Row 2: a large old
> door key with a ring (innkeeper, rooms); a lit hanging lantern above a small rounded gravestone
> (grave keeper); a kite shield with a single spear behind it (town guard). Crisp clean lines,
> consistent line weight.

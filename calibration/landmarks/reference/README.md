# Three views from Veridia

[Three-towns paint-over](three-towns.png) · Built-in OpenAI image generation, 12 December 2026.
The three panels reinterpret the same in-game frames in order. The original game captures stay local.
The source paintings in `game/assets/front/` are also displayed by `game/src/loading.rs`.
The landscape studies in each region's `concept/` and `reference/` cover the surroundings.

| Town | Tunnel painting and layout studies | What to look for |
| --- | --- | --- |
| [Valenport](../../regions/valenport/concept/) | `homeland_human.webp` | Read a pale, luminous spire above a mass of houses. Lower down, break the long walls with the lighthouse, working piers and sails. |
| [Grom-Vash](../../regions/red_crags/concept/) | `homeland_orc.webp` | Ascending tiers with an asymmetric crown, lit baskets, hanging standards and lower groups of tents framing the approach. |
| [Brambleford](../../regions/brambleford/concept/) | `homeland_halfling.webp` | Follow the brook to a turning wheel set against timber, then find round doors, turf roofs and willows on the bank. |

## Matching cameras

Use a muted verify with private saves, `SOLVANE_SHOT=landscape`, clear weather and stopped clock.
Give each row its own run with the player near the subject. For one view, capture at frame 180
or later so the tunnel has faded. The study inputs came from the first landmark pass, before
the ship placement revision, yard tents and riverbank planting.

| Panel | Start | Hour | SOLVANE_TOUR |
| --- | --- | --- | --- |
| Top | SOLVANE_AT=-2656,-656 | 16.5 | -2744,17,-705,-2483,38,-520 |
| Middle | SOLVANE_START=grom_vash:market | 16.8 | 3916.1,214,-2652.2,3980,222,-2667 |
| Bottom | SOLVANE_AT=862,-1442 | 8 | 858,56.9,-1459,839,57.4,-1437 |

Secondary views include the Valenport temple square at `-2430,10,-515,-2422,22,-472`,
the Grom-Vash landing at `3957.9,200.1,-2662,3981,204,-2667` and the opposite
bank looking along the mill race at `867,56,-1434,832,57,-1438`.

The original middle panel used `4015,210,-2568,4080,226,-2602`. In 0.346 that eye falls
inside a roof. The replacement looks towards the current ruler's hall from above the
street. Use `3954,201.3,-2674,3976,210,-2665` for a closer look up at the awning.

## What remains

The paintings compress large terrain changes. Valenport still occupies a low coastal shelf,
the fortress shares the plateau with town streets and the Vale is open farmland. The pier planner checks the channel
before placing the decks. Walk the port street and a pier with `SOLVANE_DEMO=harbour`. The
mill and bank homes use closed exteriors. The ships sit at anchor.

## Prompt

Create a single portrait format art direction sheet composed of three equal wide 16:9 horizontal landscape panels stacked top to bottom, no borders, text or labels. Each panel repaints the SAME FRAME as the corresponding supplied game render. Preserve each horizon, camera, scale, silhouette, geometry, road and opening. High-end painterly realism, ancient warm lived-in fantasy, legible paths, fine irregular material relief, worn stone joints, bark and weathered carpentry, believable scale, atmospheric aerial perspective, controlled highlights. Top panel is image 1, the sea port. Give the luminous white Gothic spire and warm gold highlights breathing room. Dress the piers with cargo, timber hoists and three moored wooden merchant ships with ivory sails. Middle panel is image 2, the mountain stronghold. Retain the tiered silhouette and dark rust standards. Surround its base with small reed and hide clan tents and copper awnings on empty ground, warm firelight and dusty ember red evening light. Bottom panel is image 3, the watermill. Keep the timber and stone mill EXACTLY where it is. Add a gentle cluster of grassy turf lodges with round wood doors on the far bank, weeping willows, shrubs, winding flower paths, the brook glinting under the wheel. The target is a beautiful but achievable paint-over of the gameplay, maintaining all three layouts, no humans.

## Valenport on foot

[Street, quay and sea gate](port-street.png) · Built-in OpenAI image generation, 12 December 2026.
Solvane 0.340 harbour walk frames 1450, 5800 and 9000 at 960×540. Start at `valenport:market`
with `SOLVANE_DEMO=harbour SOLVANE_HOUR=11 SOLVANE_CLOCK=stop SOLVANE_WEATHER=clear SOLVANE_SHOT=landscape`.
The original captures remain local. The three views guide the sailcloth and stonework, the planting
between pier and road and the roofline above the return to town. Keep the existing route and clearances.
The sky study is [The Pale Crown](../../../world_bible/art/01_pale_crown_horizon.jpg).

Prompt

> Create one vertical art direction sheet showing three equal wide 16:9 horizontal panels stacked edge-to-edge, no labels. Repaint each same frame in sequence from the attached images, preserve every large shape, terrain, camera, scale and horizon of each, player remains intact, remove game text. This is a grounded high fantasy third person action RPG. Imagine the finest richly detailed Mediterranean port of Valenport. Worn ivory limestone with salt-crusted reveals and cool blue shadows, soft luminous afternoon maritime haze and silver green cypresses. Top frame: market street to port gate, sails through arch. Teal merchant shades with a gold edge, aged wood brackets, hanging signs, stone trim, articulate the bare right curtain wall with buttress rhythm. Middle frame: open promenade, weathered paving, gold shafts on sails, maquis on large stepped limestone outcrops flanking the grassy approach on right, cypresses between buildings. Bottom frame: same port arch viewed from sea, turn plain squared towers into a stately portal with stepped horizontal courses, ornate bracketed battlements, faceted green patinated copper spires with gilt finials, a stone voussoir arch and gold navigational compass rose above the arch, brass lamps, deep red banners, low plaster of salt and shadow. Passages must remain clear. Realistic material texture, complex but tasteful with a strong focal silhouette. No fantasy beams, filters, artificial oversaturation, decorative borders or UI.

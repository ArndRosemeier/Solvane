# Town-use icons (minimap and world map)

What a player can use in a town: inn, smithy, bakery, temple, hall (town hall), market, stable,
workshop. `<name>.webp` is a parchment token in a brass rim (96 px, for the minimap and the map
when zoomed in); `<name>_ink.webp` is the ink symbol alone (128 px).

Made from one sheet by the image model (openai/gpt-image-2.6-sunburst, OpenRouter), cut by
`python tools/map/use_icons.py <sheet.png>`. The sheet is in the project files
(worldmap/icons/services.png). Prompt:

> A sheet of 8 hand-drawn map symbols for an old fantasy atlas, drawn in dark sepia ink with fine
> hatching, like engravings on an antique map, on PLAIN PURE WHITE paper (no texture, no stains).
> Arranged in an exact grid of 4 columns and 2 rows with wide empty white space between them; each
> symbol about the same size, simple bold silhouettes that read when very small, seen straight on.
> No text, no labels, no frames, no circles, no colour. Row 1: a foaming tankard of ale (inn); an
> anvil with a hammer resting on it (smithy); a round loaf of bread with two wheat ears (bakery); a
> small temple front with a sun disc above its pediment (temple). Row 2: a hanging banner on a pole
> over a columned hall front (town hall); a market stall with a striped awning and crates (market);
> a horseshoe (stable); a crossed hammer and saw (workshop). Crisp clean lines, consistent line
> weight.

# Texture sets

Each folder is one stone texture set in the layout Engine's texgen layers use, loaded with
`TextureLayer::load(folder, tile_metres)`:

- `albedo.png`: sRGB colour, broad light and shade taken out
- `normal.png`: tangent-space normal (+y up the image), relief height in alpha (0 deepest)
- `orm.png`: occlusion (r), roughness (g)
- `source.webp`: the generated photograph they were made from

All are 1024 x 1024 and tile. The calibration scenes use 3 m per tile.

## How they were made

1. The photograph: OpenRouter, image model `meta/muse-image`, seed 7, 1024x1024 asked
   (a 1600 x 1600 WebP came back). Prompts below.
2. The maps: `python tools/texture_maps.py <set>/source.webp <set>` with the defaults
   (`--size 1024 --relief-blur 40 --bump 6 --band 0.1`).

| Set | Prompt |
| --- | --- |
| `rubble` | Seamless tileable texture, orthographic straight-on photograph of an old medieval castle wall of rough grey limestone rubble blocks of mixed sizes laid in irregular courses with recessed weathered lime mortar joints, even overcast flat lighting with no shadows and no perspective, fills the whole frame edge to edge, high detail, PBR albedo texture |
| `flagstone` | Seamless tileable texture, orthographic top-down photograph of worn medieval flagstone paving, large irregular grey sandstone slabs with narrow dark joints with a little dirt and moss, even overcast flat lighting with no shadows and no perspective, fills the whole frame edge to edge, high detail, PBR albedo texture |

Height comes from brightness, so it is a guess: in `rubble` the pits in the stone come out
deeper than the mortar joints. A set that needs exact height wants a real height map.

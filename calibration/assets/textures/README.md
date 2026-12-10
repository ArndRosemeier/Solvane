# Texture sets

Each folder is one texture set in the layout Engine's texgen layers use, loaded with
`TextureLayer::load(folder, tile_metres)`:

- `albedo.png`: sRGB colour, broad light and shade taken out
- `normal.png`: tangent-space normal (+y up the image), relief height in alpha (0 deepest)
- `orm.png`: occlusion (r), roughness (g)
- `source.webp`: the generated photograph they were made from

All are 1024 x 1024 and tile. Plate 07 uses 3 m per tile, 5 m for `ashlar` (its courses are
small in the picture) and 2 m for `limestone`. The ground sets (`turf`, `verge`, `chalk_soil`,
`stubble`, `road_flags`, `chalk_bank`) are Engine ground layers, painted on the Suncoast's streamed
ground; their tile sizes are in the biome (`ground.paint`). `bark` is not used yet: Engine's trees take their
bark from one shared generated atlas, so a tree species with its own bark needs an Engine change.

## How they were made

1. The photograph: OpenRouter, image model `meta/muse-image`, seed 7, size 1024x1024 asked
   (a 1600 x 1600 WebP came back). Prompts below; `E` stands for the shared ending "even
   overcast flat lighting with no shadows and no perspective, fills the whole frame edge to
   edge, high detail, PBR albedo texture".
2. The maps: `python tools/texture_maps.py <set>/source.webp <set>` with the defaults
   (`--size 1024 --relief-blur 40 --bump 6 --band 0.1`). The tool makes the picture tile by
   laying a half-shifted copy over its edges and switching between the two along the path
   where they differ least (through joints and cracks), so even regular courses meet.

| Set | Prompt |
| --- | --- |
| `rubble` | Seamless tileable texture, orthographic straight-on photograph of an old medieval castle wall of rough grey limestone rubble blocks of mixed sizes laid in irregular courses with recessed weathered lime mortar joints, E |
| `flagstone` | Seamless tileable texture, orthographic top-down photograph of worn medieval flagstone paving, large irregular grey sandstone slabs with narrow dark joints with a little dirt and moss, E |
| `ashlar` | Seamless tileable texture, orthographic straight-on photograph of a medieval castle tower wall of weathered grey dressed limestone ashlar blocks in regular courses, chipped edges, thin recessed mortar joints, dark rain streaks and patches of lichen, E |
| `concord_ashlar` | Seamless tileable texture, orthographic straight-on photograph of an ancient Roman aqueduct pier wall of large pale cream limestone ashlar blocks in regular courses, blocks about twice as long as high, slightly rounded worn arrises, very thin tight joints with no mortar, faint warm tone variation between blocks, clean stone without moss or lichen, E (clean on purpose: Engine's `Growth` adds the moss, lichen and stains; the Suncoast patch tiles it at 4.5 m) |
| `concord_face` | Seamless tileable texture, orthographic straight-on photograph of the dressed face of one huge ancient Roman limestone block, pale warm cream limestone, worn smooth by two thousand years of weather, faint chisel tooling marks, a few small pits and fine hairline cracks, subtle warm grey and ochre tone variation, no joints, no edges, no moss, no lichen, even soft daylight, no shadows, high detail (the faces of Engine masonry blocks near by; the joints are geometry) |
| `limestone` | Seamless tileable texture, orthographic straight-on photograph of a weathered pale grey limestone surface, eroded and pitted carved stone with fine cracks, small holes and faint lichen, no joints, E |
| `mud` | Seamless tileable texture, orthographic top-down photograph of wet dark brown muddy earth, uneven churned mud with small embedded stones, shallow water-filled hollows and a few dead pine needles, no footprints, no tracks, E |
| `turf` | Seamless tileable texture, orthographic top-down photograph of short dense chalk downland meadow turf seen from directly above, fine green and sun-dried yellow-green grasses, clover leaves, tiny daisies, a few dry seed heads, no bare soil, E |
| `verge` | Seamless tileable texture, orthographic top-down photograph of a dry roadside verge on chalk downland seen from directly above, patchy tufts of green and straw-coloured grass between bare pale chalky soil, small white flints and pebbles, dry stems, E |
| `chalk_soil` | Seamless tileable texture, orthographic top-down photograph of bare pale chalky soil of a downland field seen from directly above, crumbly off-white and light brown earth with many small grey and white flints, a few dry straw bits, E |
| `stubble` | Seamless tileable texture, orthographic top-down photograph of the ground of a ripe barley field seen from directly above, dry pale brown soil covered with golden straw stalks and stubble, fallen grain ears, E |
| `trodden_earth` | Seamless tileable texture, orthographic top-down photograph of bare trodden earth of a village yard seen from directly above, hard packed muted grey-brown earth worn smooth and slightly uneven, darker damp patches, a few small embedded pebbles and flints, faint hoof scuffs, scattered bits of straw and grit, no grass, no wood, no objects, E (seed 13; town ground: doors, wells, stalls, earth roads) |
| `gravel` | Seamless tileable texture, orthographic top-down photograph of a pale gravel lane seen from directly above, loose crushed pale cream limestone gravel and small rounded pebbles of mixed sizes on compacted pale earth, a few larger stones, E (town ground: gravel lanes) |
| `cobbles` | Seamless tileable texture, orthographic top-down photograph of an old medieval town street paved with rounded grey and brown river cobblestones set close in packed earth, worn smooth tops, narrow dark earthy joints between the cobbles with a little moss, E (town ground: markets and paved streets) |
| `road_flags` | Seamless tileable texture, orthographic top-down photograph of an ancient road paved with worn pale cream limestone flagstones, irregular rounded slabs of mixed sizes, smooth polished tops, narrow joints filled with soil, small grass tufts and moss in the joints, E |
| `chalk_bank` | Seamless tileable texture, orthographic straight-on photograph of an eroded white chalk bank face, crumbly chalk with embedded grey flint nodules, small cracks, faint thin grass roots, E |
| `red_earth` | Seamless tileable texture, orthographic straight-down photograph of bare wind-scoured red-ochre steppe earth, dark rust-red compacted soil with fine cracks, small pebbles and grit, a few dry grass stems lying flat, E |
| `steppe_litter` | Seamless tileable texture, orthographic straight-down photograph of dry steppe ground under grass, a mat of dead golden and rust-red grass blades and straw litter over red-ochre earth, small bare patches of red soil, E |
| `pine_litter` | Seamless tileable texture, orthographic straight-down photograph of a ponderosa pine forest floor, a thick mat of long brown and rust-orange pine needles, a few pine cone scales, small twigs and bark flakes, dark soil between, E |
| `pine_moss` | Seamless tileable texture, orthographic straight-down photograph of a mountain forest floor of short green grass and soft green moss patches with scattered brown pine needles and small fern fronds, E |
| `granite` | Seamless tileable texture, orthographic straight-on photograph of a large weathered grey granite cliff face seen from ten metres, rounded exfoliating slabs and blocky joints, deep cracks, darker water streaks, patches of pale grey and yellow-green lichen, coarse speckled grain, E |
| `bedded_limestone` | Seamless tileable texture, orthographic straight-on photograph of a weathered grey limestone cliff face seen from five metres, thin horizontal bedding layers 10 to 40 centimetres thick stacked like pages, layers stepping in and out with sharp ledges and overhangs, a few vertical joint cracks, dark grey vertical water streaks running down, patches of pale lichen and a little moss in the cracks, E (Pineward cliffs and gorge walls, 2026-12-09; the Gnollcrag paint-over's limestone) |
| `granite_scree` | Seamless tileable texture, orthographic straight-down photograph of granite scree, angular grey granite blocks and gravel of mixed sizes, coarse sand between, a few pine needles, E |
| `river_stones` | Seamless tileable texture, orthographic straight-down photograph of a dry riverbank of rounded grey and tan granite cobbles and pebbles, coarse sand between, a little dried silt, E |
| `forest_track` | Seamless tileable texture, orthographic straight-down photograph of a packed brown dirt forest road, compacted dark brown earth with small grey granite pebbles and grit, a few scattered pine needles, scuffs and faint cracks, no plants, no direction, no footprints, E |
| `red_ruts` | Seamless tileable texture, orthographic straight-down photograph of the bottom of a wheel rut in a red desert cart track, darker deep rust-brown dust packed hard and smooth by cart wheels, fine powdery red silt, a few small red pebbles pressed in, faint fine cracks, no plants, no direction, no footprints, E |
| `forest_ruts` | Seamless tileable texture, orthographic straight-down photograph of the bottom of a wheel rut in a forest dirt road, dark damp brown earth packed hard and smooth by cart wheels, a little fine grey grit, a few crushed pine needles, faint moisture darkening, no puddles, no plants, no direction, no footprints, E |
| `bark` | Seamless tileable texture, orthographic straight-on photograph of old Scots pine tree bark, deep vertical fissures between thick reddish-brown and grey plates, E |
| `red_track` | Seamless tileable texture, orthographic straight-down photograph of a packed reddish-brown dirt cart track in a red sandstone desert, compacted rust-brown dust, darker trodden patches, scattered small angular red and ochre pebbles and grit, fine cracks and scuffs, no footprints, no plants, no direction, E |
| `red_sand`, `red_scrub`, `red_slickrock`, `red_talus`, `red_sandstone` | The Red Crags sets (2026-12-08), same model, seed and ending: pale tan-orange desert dust; the same with dry grass and saltbush litter; bare cracked red slickrock slab; fallen red sandstone blocks and grit; a rust-red sandstone cliff face with horizontal bedding and vertical joints (straight-on). Their exact prompts were not kept; the source pictures are beside the maps. |

| `earth_lane` | Seamless tileable texture, orthographic straight-down photograph of a packed brown earth country lane, compacted warm brown soil with small rounded pebbles and grit, a few fallen leaves and bits of straw, faint scuffs, no plants growing, no direction, no footprints, E (2026-12-10; albedo then toned down: colour 0.55, brightness 0.85, it read orange-red in the sun) |
| `chalk_track` | Seamless tileable texture, orthographic straight-down photograph of a pale chalky downland cart track, compacted off-white chalk and pale grey dust with many small white and grey flints, fine cracks, faint scuffs, a few dry grass stems, no plants growing, no direction, no footprints, E |
| `clover_meadow` | Seamless tileable texture, orthographic straight-down photograph of a lush green halfling-shire pasture seen from directly above, dense short emerald grass with many white clover leaves and small white clover flowers, a few buttercups and daisies, no bare soil, E |
| `lane_ruts` | Seamless tileable texture, orthographic straight-down photograph of the bottom of a wheel rut in a brown earth country lane, darker smooth brown earth packed hard by cart wheels, a little fine grit, faint moisture darkening, no puddles, no plants, no direction, no footprints, E |
| `chalk_ruts` | Seamless tileable texture, orthographic straight-down photograph of the bottom of a wheel rut in a chalk cart track, smooth packed white chalk pressed hard by cart wheels, fine pale powder, a few small grey flints pressed in, faint fine cracks, no plants, no direction, no footprints, E |
| `hay_meadow` | Seamless tileable texture, orthographic straight-down photograph of a freshly mown hay meadow seen from directly above, short pale green regrowth stubble with lines of drying yellow-green cut hay lying on it, a few clover leaves, no bare soil, E |

A first `mud` picture showed modern boot treads; "no footprints, no tracks" fixed that. The
puddles in `mud` keep some baked sky reflection in the albedo.

Height comes from brightness, so it is a guess: in `rubble` the pits in the stone come out
deeper than the mortar joints. A set that needs exact height wants a real height map.
| `water_meadow` | Seamless tileable texture, orthographic straight-down photograph of a lush river water meadow seen from directly above, dense deep emerald green grass, rich and saturated, with scattered small yellow buttercups and a few meadow sweet leaves, damp and fresh, no bare soil, E (2026-12-10, the Amber Riverlands; albedo then brightened 1.25) |
| `silt_bank` | Seamless tileable texture, orthographic straight-down photograph of a damp river bank of grey-brown silt and fine mud seen from directly above, smooth drying silt with small cracks, a few rounded grey pebbles pressed in, scattered dead reed stems and a little green algae, no footprints, no puddles, E (2026-12-10, the Amber Riverlands) |
| `peat_moss` | Seamless tileable texture, orthographic straight-down photograph of a wet peat bog surface seen from directly above, dense dark green and olive sphagnum moss, tufts of fine brown and green sedge grass, a few small cranberry leaves, dark brown peat showing in places, damp, no water, E (2026-12-10, Duskhollow Fen) |
| `bog_pool` | Seamless tileable texture, orthographic straight-down photograph of shallow black bog water pools in dark brown peat seen from directly above, still dark water patches between soft wet peat and floating dead brown sedge, a few green duckweed specks and reed stems lying in the water, E (2026-12-10, Duskhollow Fen) |
| `peat_bank` | Seamless tileable texture, orthographic straight-on photograph of a cut peat bank face, dark brown fibrous peat in thin horizontal layers with roots and old plant fibres, darker wet streaks, a fringe of moss at the top, E (2026-12-10, Duskhollow Fen) |
| `garrigue` | Seamless tileable texture, orthographic top-down photograph of Mediterranean garrigue ground seen from directly above, sun-dried golden and straw grasses in sparse tufts, small grey-green thyme and rosemary cushions, patches of pale cream limestone soil with small white stones, a few dry seed heads, E (Valenport's hinterland floor) |
| `terra_rossa` | Seamless tileable texture, orthographic top-down photograph of tilled terra rossa soil of a Mediterranean olive grove seen from directly above, crumbly rust-red and ochre earth with many small white limestone stones and pebbles, a few dry grass stalks and fallen olive leaves, E (Valenport's olive groves) |
| `scorched_earth` | Seamless tileable texture, orthographic straight-down photograph of dark meteor-blasted crater earth, charred dark charcoal soil mixed with fractured dark grey basalt pebbles, fine grit and tiny scorched wood splinters, flat overcast lighting, E (2026-12-10, Veridia pockets: Crown-Scar & Redjaw warnings) |
| `wildfire_ash` | Seamless tileable texture, orthographic straight-down photograph of forest wildfire burn floor, dark charcoal ash with patches of pale grey wood ash, charred pine needles, small blackened twigs and bare dark soil showing through, E (2026-12-10, Veridia pockets: Cinder Swath & burned cart) |
| `travertine` | Seamless tileable texture, orthographic straight-down photograph of natural geothermal travertine limestone crust, rippled warm cream and ivory calcium carbonate stone streaked with warm rust-ochre iron mineral veins and small porous pits, E (2026-12-10, Veridia pockets: Ochre Springs) |
| `moss_hollow` | Seamless tileable texture, orthographic straight-down photograph of a damp shaded pine forest hollow floor, dark wet humus soil carpeted with patchy pale grey-green lichen and muted forest moss, fine white fungal mycelium threads and rotting pine needles, E (2026-12-10, Veridia pockets: Pale-Rot Hollow) |
| `alkali_crust` | Seamless tileable texture, orthographic straight-down photograph of a sun-baked desert alkali salt pan, pale cream-grey polygonal mud cracks with powdery salt crust edges and scattered tiny dark glossy obsidian pebbles, E (2026-12-10, Veridia pockets: Star-Glass Thicket) |
| `ash_litter` | Seamless tileable texture, orthographic top-down photograph of a blighted forest floor seen from directly above, dead brown grass and fallen birch leaves dusted with pale grey ash like dirty snow, patches of dark soil showing through, small twigs and bits of white birch bark, E (the Ashen Marches' floor) |
| `ash_floor` | Seamless tileable top-down photograph of a forest floor after a fire, flat overcast light: dead grass, fallen birch leaves and twigs thickly dusted with pale light-grey wood ash, ash drifts, charcoal bits and curled white birch bark; mostly pale cool grey, E (the Ashen Marches' floor since its paint-overs; Muse, meta/muse-image) |

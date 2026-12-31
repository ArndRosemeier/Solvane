# The Soot-Glass Caldera (levels 20 to 34)

**What one tells others about it: go there at night.** Whatever is dangerous here is hot, and whatever is hot glows after dark. By day the same things lie black on black
glass. In every other region the night is the worse half; here it shows one everything, and it is also when the most of them are up.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Soot drakes, alone | `soot_drakes` | By day black on black, from dusk on the fire inside shows: seen from 80 m. They hunt the goats |
| Clinkers | `cold_clinkers`, `lit_clinkers` | By day a slow heap of black stone. After dark, and in the ash storm, the embers in it catch: then it is a fire elemental, still slow, seen from 95 m |
| Glass pickers | `glass_pickers`, `glass_pit_crew` | Goblins with a lantern, one or with a sorter who is no fighter. They work at night because then the hot glass shows. Their diggers leave open pits |
| Mirror basilisks, alone | `mirror_basilisks` | By day only, slow: they need light to look by |
| Late prospectors | `late_prospectors` | The dead who did not come down from the crater in time. They walk up every night, one or two, with the fire still in their ribs |
| Soot goats | `soot_goats` in `wildlife.json` | What everybody else lives off |
| Ash storms | `dust_storms` in `weather.json` | Nobody sees far; the clinkers light up and the late prospectors take it for their fire |
| Cracks that spit | `vents` (`melt`) | Five, from a small slow one at the edge of the flats to the large one on the eastern glass. They hurt enemies far more than players |
| Places that change hands | `holders` | The burning lens, an old keepers' hut, two boulder fields, an outcrop: drakes, goblins at a heap of glass, a basilisk by day, the dead or a lit clinker by night |
| Something big | `great`, on a third of the days | The Soot Mother's Daughter flies round the mountain; Slag-Foot, a clinker as high as a house, goes down to the sea to cool its feet; by night a whole expedition walks up |
| Named ones | `rares.json`, `bosses` in `bestiary.json` | Squint among the pickers, Old Nine-Minutes among the late prospectors, Mirrorback at the end of its trail |

**Trails:** a sack of glass with a hole in it (easy, buried lenses), a drake's belly (easy, its lair), Mirrorback's look (sharp, a named basilisk), down in a hurry (sharp, a buried
pack), the keeper's walk (rare, what the keepers did not sell).

**Sights** (`pockets.json`, both on the black flats west of the volcano; models: AssetGenerator's `prop_glass_goblin_*`, `prop_burning_lens`, `prop_glass_barrow`; pictures they
were made after: `calibration/sootglass/concept`):

- **The Glass Company** at x 960, z 7325: seven goblins who had just sat down to supper.
- **The Burning Lens** at x 1050, z 7475, on a rise: what it does at noon, and in the afternoon.

## How it is made

- **The land.** A third of the region could be walked, because the biome made crags of everything above 65 m and the caldera's floor lies at 75 m. `crags_m` now begins at 165 m and `rugged.share` is
  0.32. The ridge `outer_lip` ran right through the volcano; it is broken now, and only its eastern end stands. That opened the black flats in the west, 600 by 500 m. 45% can be walked freely.
- `"alpha": true` in `map.json`: small places and treasure.
- Levels follow five anchors: 21 on the flats, 24 where the Glass Road comes in, 27 at the Way-Spire, 30 on the eastern glass, 33 under the mountain.
- What glows is named in `perception.json`, `glowing`, with the metres; its look has the light (`volumes` in `looks/creatures.json`).
- Ash-hounds are the Ashen Marches' alone now. The old recipes `ash_hound_pack`, `lava_drakes` and `scrap_crews` had no region left and are gone.
- The Glass Road belongs to the Vanguard of Solkara, as before.

## Measured

`tools/region_walk.py the_soot_glass_caldera`, normal monster density:

| | Before (1.370) | After |
| --- | --- | --- |
| Walks that break no principle | 7 of 20 | 18 of 20 (low 14, high 13) |
| Most enemies at once | 5 | 2, once 3 |
| Enemies at night first seen from | 16 m | 39 to 42 m |
| New groups a day later | 24 to 50% | 23 to 60% |
| Ordinary fights every class wins alone (`combat-sim --region`) | 6 of 10 | 16 of 16 |
| Trails | none | 5 |

At low density one walks up to four minutes alone across the flats.

## Nobody has played it yet

- Whether the night really feels safer than the day, which is the whole idea.
- Whether a drake by day is a surprise or only a black drake.
- The Daughter, Slag-Foot and the expedition, near and far.

## Ground and air

The ground is `obsidian_flow` (black glass, roughness 0.24 on the plates) in wide patches over `cinder_field`, with next to no grass: `tufts` 0.02, since 0 means "the map's `look.wild` everywhere". The haze is 11 (it was 30, and drowned the black in orange). Both carry the idea of the region: whoever glows is mirrored in the ground at night, and whoever does not glow is hard to see by day. Keep pockets here at a `paint_strength` of 0.3 or less, else they lie on the glass as patches of light sand.

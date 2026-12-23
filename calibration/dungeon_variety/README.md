# No two dungeons alike (issue #901)

Arnd, 2026-12-23: "A lot of dungeons right now look very similar (delves too), most have the same
walls and floor and roughly similar kinds of rooms. Please improve that."

`concept/` holds one picture for each of 18 places, drawn from words alone (`meta/muse-image-2`,
seed 7) before anything was built. They are inspiration, not a spec. Each prompt is
"video game screenshot, third person camera height, eye level view inside a fantasy dungeon, realistic, a few warm lamps, readable floor, no people, no text, " and then:

| Picture | Prompt |
| --- | --- |
| `ash_reliquary` | ash-covered crypt chapel: tall narrow pointed vault of charcoal slate, slender pointed niches, rounded apse at the end with an altar, drifts of pale ash, candles |
| `bel_khaz` | dwarven sunken forge hall: huge square cut black basalt hall, stepped corbelled ceiling, massive square piers, sharp dressed edges, trapezoid doorways, orange forge glow |
| `bellkeeper` | bell founder's crypt: octagonal pale stone rooms rising into a bell shaped vault, a huge cracked bronze bell on the floor, pointed passages |
| `boiler_sink` | scrap miners' den: trapezoid timbered tunnels in dark red clinker, low rooms with heavy timber lintels, slag heaps, broken boilers |
| `copper_lode` | narrow copper mine stopes: very tall thin crack-like rooms leaning walls following a green malachite vein, timber props wedged across, ladders |
| `dynamo` | drowned dynamo: round riveted iron tunnel and a big iron boiler hall with barrel roof, rust, limescale, pipes, ankle deep water |
| `emberweb` | volcanic rift: knife-narrow tall cleft in maroon clinker rock, dim ember glow low down, black spider webs stretched across, wide only in the middle |
| `korrath` | cave of tall hexagonal basalt columns like organ pipes, broken off at different heights, stepped floor, red dust, narrow light from above |
| `lost_assay` | corbelled stone tomb: low square chamber of dry stacked slabs stepping inwards to a capstone, trapezoid passage with huge lintel, lamp on the floor |
| `salt_loom` | bell shaped salt pits: rooms like the inside of a bell with a narrow neck of light above, pale salt walls, thick spider silk curtains |
| `salt_mine` | room and pillar rock salt mine: low flat ceiling, thick square pillars of banded pink salt in rows, straight square tunnels, white salt floor |
| `sunken_lens` | sunken sun temple in the desert: octagonal orange sandstone hall with a stone dome and ribs, beam of light, sand drifts on the floor, a huge glass lens |
| `under_vaults` | smugglers' counting vault under a brass harbour city: long low red brick barrel vault on square brick piers, brick arches, wet stone setts, chains and crates along the walls |
| `underways_drain` | city drain junction: octagonal grey ashlar chamber with a shallow dome, four round-arched drains leading off, a water channel in the floor |
| `underways_quay` | an underground harbour of black oak pilings and planks on the walls, flat timber ceiling, black water, nets and mooring posts |
| `underways_spore` | fungus cavern under a city: low round burrowed rooms of violet loam and pale mycelium, big glowing caps, soft uneven round passages |
| `underways_works` | an underground clockwork mill: square halls of black riveted iron and dark stone, flat iron-beamed ceiling, big gears along the wall, straight square passages |
| `weir_cistern` | round domed cistern of amber sandstone ashlar with a walkable ring ledge high round the wall and a dark pool below, round arched drains |

What they teach:

- The section of a room tells places apart before its stone does: a bell, a gable, a cleft, a flat
  roof on piers, a dome with ribs, a barrel vault.
- One colour of stone for each place, seen at once on entering, and a second one only for lamps.
- Mines have low flat roofs and props, tombs step inwards, machine halls are square.
- Doorways follow the passages: pointed, square, leaning, round.

How to say it in data: [`docs/dungeons/forms.md`](../../docs/dungeons/forms.md). Look at any place with
`calibration/gnollcrag`: `WARREN_ID=<id> GNOLL_ROOMS=1 GNOLL_VIEW=tour:room_1,room_2 GNOLL_LANTERN=1`.

# Wonders: concepts, references, shots

Wonders are glow-jellies, living veins and wisps over water (`data/wonders.json`, `systems/WONDERS.md`).
Engine draws them with `living_lights` and `minerals` (0.273, example `glow_cave`).

## concept/ (step 0: from the description alone)

Meta Muse, no input picture. The prompts are in `concept/prompts.txt`. More concepts (crystal
grotto, fungal hall, mural chamber, ravine delve, star-ash pool) are in project files
`dungeons/wonder/`.

What they teach:
- The creatures are the light. Everything else falls into deep shadow, and each light lights
  the wet rock around it.
- Jellies hang high and spread out over the room, with long trailing threads.
- The veins branch like lightning in two colours, with geodes broken open at the foot of the
  wall.
- Wisps are small and warm, low over black water that doubles them.

## reference/ (paint-overs, same camera)

| File | Repaints | Model |
| --- | --- | --- |
| `po_engine_jellies.webp` | `shots/engine_jellies_pass1.webp` (glow_cave, `GLOW_VIEW=jellies`) | meta/muse-image, `--ref` |
| `po_engine_wide.webp` | `shots/engine_wide_pass1.webp` (glow_cave, `GLOW_VIEW=wide`) | meta/muse-image, `--ref` |
| `po_game_jellies.webp` | `shots/game_grotto_pass1.webp` (Gnollcrag ooze grotto, game camera) | meta/muse-image, `--ref` |

The prompt was "Repaint this same frame, same camera, keep every shape" plus the art
direction: a dark grotto lit by its own creatures, braziers giving small warm pools only,
deep cool shadow, saturated bioluminescence, painterly realism.

The work list from the references:
- Engine example (done in pass 2): blue glow-worm dots on the roof, more saturated jellies,
  coloured veins, darker walls, a wet floor.
- Game grotto: the jellies are on target in colour, but some should hang lower, where the
  player's camera sees them (done: 4.0 and 2.9 m). The cave itself must be dark, not an
  orange glare. That is the cave's own light, and it shows the same with the wonders switched
  off (`game_grotto_no_wonders.webp`). It belongs to the Gnollcrag light work.

## Shots

`SOLVANE_DEMO=items SOLVANE_AT=<x,y,z,yaw> python <Engine>/tools/verify.py solvane_game
--manifest-path Cargo.toml --frames 120 --width 960 --height 540`, about 8 minutes on the cloud.
- Ooze grotto (Drifting Lights): `654.5,353.0,-3139.6,90`
- Watch shrine (Veined Shrine): `628.1,378.7,-3080.8,315`
- Cistern vault (Cistern of Stars): `676.2,353.9,-3109.5,180`

The spots are from after the re-carve in 0.255. After another re-carve, find new ones by
walking out from each site's centre (`wonders::prepare` gives `Site::centre`) to the open air
and standing on `Warren::floor_below`.

Pass 2 (on 0.255's dug rock): all three show and are found (`game_*_pass*.webp`). The cave
is still the orange glare, so the glow-worm roof of the cistern hardly reads yet.

On the cloud the game uses about 12.7 GB of the 15 GB, so build nothing while a shot runs.

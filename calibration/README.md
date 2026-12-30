# Calibration scenes

See the [scene quality bar](../docs/SCENE_QUALITY.md) for worked examples, review criteria and a reproducible camera tour.

A calibration scene rebuilds one concept plate from `world_bible/art/` in Engine, from the same
camera, so the plate and an Engine screenshot can be put side by side. The difference is the gap
list: what Solvane's art direction asks for that Engine cannot draw yet. Each gap becomes a general
Engine feature; then the scene is shot again.

These scenes are measuring tools, not game content: blockout shapes and stand-in characters.
Stone uses Solvane's own texture sets (`assets/textures/`, made from generated photographs; how
and with which prompts is in the README there); the rest uses Engine's generated textures.

| Scene | Plate | What it tests |
| --- | --- | --- |
| `plate07` | `07_torchlit_dungeon_delve.jpg` | night, rain, wet stone, torch and cold lamps with shadows, the Pale Crown, fog |
| `patch` | none: a generated 1 km² of the Suncoast Downs from `data/areas/` | the area method: generated land, POI recipes, hand spots; grass and barley on streamed ground; the hero view and the walking audit (`PATCH_VIEW=hero|audit`) against `patch/concept/` and `patch/reference/` |
| `continent` | none: Veridia from `data/world/veridia/map.json` with the Suncoast patch set in | the walkable continent (world plan W1): `CONT_VIEW=fly` along the roads from `CONT_FROM` to `CONT_TO` (Valenport to Grom-Vash) with a frame log (`target/continent/frames.csv`, frame time per region), `tour` (stops along the way, for shots), `place` (`CONT_EYE`/`CONT_LOOK`), `shot_list` (`CONT_SHOTS="ex,ez,eye_m,lx,lz,look_m;..."`, heights over the ground; works inside tunnels). `CONT_LANTERN=1` carries the player's lantern at the camera, for shots under a roof |
| [chalk window](chalk_window/README.md) | `continent` with `CONT_VIEW=window` or `window_ride` | A raised chalk headland over the Suncoast road, observed on both sides of the voxel transition and from below |
| `bridges` | none: one road bridge on a quick mesh of its land | that each bridge rests on its banks (`BRIDGE=<n>`, `BRIDGE_VIEW=side\|end\|high`) against `bridges/reference/`; shots in `bridges/shots/` |
| `game` | none: the game itself (`game/`, `solvane_game`) | the third-person game camera on the Suncoast patch: concept views from the description (`game/concept/`), paint-overs of the game's own frames (`game/reference/`), shots per pass (`game/shots/`) |
| [`faces`](faces/README.md) | none: random faces of each people in a row | whether random faces are different people and look good: `FACES=<people>-<f\|m>,...`, `FACES_VIEW=half\|side`, `FACES_WEAR=<garment>`, against `faces/reference/` |
| `wardrobe` | [`wardrobe/reference/`](wardrobe/README.md) | whole kits of clothes and armour on any people, standing or walking: `WARDROBE_KITS`, `WARDROBE_BASES`, `WARDROBE_CLIP`; shots in `wardrobe/shots/` |
| `ladder` | none | players climbing off the top of the Underways' ladders and back down from above, by the game's own latch and rig: `LADDER_PEOPLE=<people>-<f\|m>,...` (one after another), `LADDER_PIN=<entrance>`, `LADDER_YAW=<degrees round the hatch>`, `LADDER_NEAR=<metres>`; it reports when each step begins and ends. `LADDER_PETS=<creature>,...` shows pets going down and up instead, from under the deck (220 frames each; try `LADDER_YAW=10`) |
| `carry` | none | how players carry every kind of weapon, moved by the game's own rig: `CARRY=<class>:<item>[+<off hand>],...`, `CARRY_ACTS=stand\|walk\|run\|ready\|tread\|swim\|dive\|climb\|fight_tread\|...`, in the air `jump\|walk_jump\|run_jump\|fight_jump\|fight_run_jump\|fall`, `CARRY_YAWS`, `CARRY_PEOPLE=<people>-<f\|m>`, `CARRY_NEAR`; it reports the frames to shoot |
| `humanoids` | none: a faction's humanoid mobs (`data/looks/humanoids.json`) in a row on a green | outfits, weapons in hand and clips of each faction's ranks, dressed as the game dresses them: `HUMANOIDS_FACTION=<factions.json id>`, `HUMANOIDS_ACT=attack\|fight\|death\|<camp act>`, `HUMANOIDS_VIEW=close`, `HUMANOIDS_YAW`/`HUMANOIDS_PITCH`; shots in `humanoids/shots/` |
| `folk` ([how](townsfolk/README.md)) | none | what one person of the quest book does at their post (`gesture` in `data/townsfolk.json`), alone on a floor in half a minute: `FOLK=<id>,...`, `FOLK_HOLD`, `FOLK_SOLID=1`, `FOLK_FOLLOW=1`, `FOLK_TALK=from,to`, `FOLK_DONE=<quest>`; an example of the game, not a scene |
| `bestiary` | none: bestiary creatures in a row on dry ground, drawn as the game draws mobs | models, clips and effect volumes (grave-wisp veil, dust-devil column): `BESTIARY=<id>,...` (default the pockets-spec creatures), `BESTIARY_ACT=attack\|death\|walk` (`story`: stand, walk, run, turn, strike, take blows and die, all in step; `deaths`: struck dead from four sides; `swim`: treading, swimming, striking, diving and coming up in deep water), `BESTIARY_HOUR`, `BESTIARY_YAW`/`BESTIARY_PITCH`/`BESTIARY_DIST`; shots in `bestiary/shots/` |
| `spell_effects` | none: before and after | every effect of `game/assets/fx` side by side on open paving, on one body or flying between two: `EFFECTS=<part of a name>,...`, `EFFECTS_PAGE`, `EFFECTS_POWER`, `EFFECTS_CAST`, `EFFECTS_HOUR`, `EFFECTS_VIEW=player`; `EFFECTS_LASTING=1` (in full and settled to its hint, side by side; `a+b` on one person), `EFFECTS_LIGHT=day`, `night` or `dungeon` for the game's light |
| `rifts` | none: the rift a caster opens onto their spell's plane (`data/planes.json`) | each of the eleven pocket worlds through a rift beside a caster, with the target in sight (`RIFT_PLANE`, `RIFT_POWER`, `RIFT_OPACITY`) against `rifts/concept/` and `rifts/reference/` |
| `closeup` | none (Engine's `materials_up_close` scene) | stone from across a court and from half a metre; `CLOSEUP_TEXTURES=texgen` swaps in Engine's textures for a side-by-side |

`plate07` shots so far: `first-pass.png`, `second-pass.png` (moonlit clouds, rain),
`third-pass.png` (stone up close, Solvane's own stone textures), `fourth-pass.png` and
`fourth-pass-daylight.png` (dressed stone towers, limestone, mud, lighter stone tint),
`fifth-pass.png` (Engine's rain wetness: puddles, reflections, dry under roofs), `sixth-pass.png` (lamps and torches glow in the rainy air), `eighth-pass.png` (moonlight through a cloud gap on the wet court; the seventh, weathering, barely shows at this distance and was not kept), `ninth-pass.png` (the Pale Crown: cracked Heart-Shard and its debris ribbon), `tenth-pass.png` (spruce and fir instead of pines), `eleventh-pass.png` (eye adaptation opens the night court by about a stop), `twelfth-pass.png` (moonbeams in the rain: light shafts).

`patch` shots: `patch/shots/hero-pass1.jpg` (flat land, aqueduct end-on),
`hero-pass3.png` and `audit-pass3.jpg` (little hills, the aqueduct side-on across its valley,
walls and hedgerows, barley).

## Run

```bash
cargo run --release -p plate07
```

## Screenshot (verify run)

Engine's `tools/verify.py` builds the scene, runs a fixed number of frames on a fixed time step
and writes `screenshot.png` and `report.json` (passed, checks, values):

```bash
python <Engine>/tools/verify.py plate07 --manifest-path Cargo.toml --width 1376 --height 768
python <Engine>/tools/verify.py closeup --manifest-path Cargo.toml --frames 150 --shots 60
```

`PLATE07_DAYLIGHT=1` shoots plate07 under an afternoon sky without rain, to judge the materials
where night hides them (`PLATE07_HOUR` picks another hour).

`PLATE07_CLOSEUP=1` looks the torch-bearer in the face from under a metre, untinted, to judge a
character under the plate's light. `PLATE07_CHARACTER=<file>` loads another model from
`calibration/assets/` for the whole party (the default is `character.glb`), so two characters
can be compared shot for shot.

`PLATE07_PARTY=metahuman` casts the party from the two MetaHumans, Celeste (ranger, mage) and
Lorenzo (knight, dwarf, rogue), in their own colours. They are Epic MetaHuman content, so they
live in the private PrivateAssets repo (`metahuman/solvane/`): check it out next to this repository
or set `PRIVATE_ASSETS` to it. Made by `tools/metahuman_convert.py`.
Their skin, hair and shirt get Engine's character looks (`SurfaceLook`, Engine 0.096): warm
light past the shadow line, soft hair cards with strand highlights, a sheen on the cloth.
`PLATE07_LOOKS=off` renders them plain, to compare with the old look.

Results land in `target/verify/<scene>/` (`--out <dir>` for another folder). `<Engine>` is a
checkout of the Engine repository. Give plate07 its size: verify runs default to 1280 x 720.

The window is 1376 x 768, the plates' size.

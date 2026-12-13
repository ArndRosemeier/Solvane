# Duskhollow courtyard creatures: study (issue #375)

Scope: the ordinary bog-stained men-at-arms and the waking stone gargoyles of the Rain-Lashed
Gatehouse & Courtyard (chapter 03, Duskhollow Keep, Lv 15-18). Bosses, combat, spawn tables, AI
and animation systems are out of scope. Nothing in the game, its data or its systems changed;
the only code is the study scene `calibration/duskhollow_creatures`.

## 1. What already exists (reusable as is)

| Bestiary id | Model (game/assets/creatures) | Source spec (AssetGenerator) | Height | Rig | Clips | Tris | Textures | LODs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `vane_man_at_arms` (Lv 15-22) | `creature_risen_skeleton_bog` | `creature_risen_skeleton_bog.json`: variant of `creature_risen_skeleton` (scale 1.054, two recolour rules to bog brown) | 1.90 m | 18 joints, the risen-skeleton biped | Idle 3.1 s, Walk 1.0 s (0.92 m/s), Run 0.6 s (3.96 m/s), Attack 1.2 s, Death 2.1 s, Watch 9.2 s (camp life `watch`) | 15,957 | 1 material, 3 PNG maps (~4.4 MB) | none |
| `stone_gargoyle` (Lv 15-20) | `creature_slate_gargoyle`, `creature_slate_gargoyle_v2` | `creature_slate_gargoyle.json` (fal Hunyuan3D from sheet c12), `_v2` variant (scale 0.931, bulk 0.927, longer legs and head) | 2.00 / 1.86 m | 22 joints, biped + 3-bone wings | Idle, Walk (0.89 m/s), Run (3.73 m/s), Attack, Death, Fly | 15,871 | 1 material, 3 PNG maps (~4.1 MB, shared by both) | none |

Also on hand: sheet `world_bible/art/creatures/c12_gargoyle.jpg` (gargoyle 1.25 m crouched as a statue,
2.0 m standing, 3.5 m wingspan) and `c20_risen_skeleton.jpg` (ivory / bog-stained / sun-bleached recolours of one model);
`vane_plate_knight` (Lv 20-26) is in the bestiary but is outside this study; the bleached and ivory skeletons are
recolours of the same rig and clips, so any addition below fits all three.
Engine pieces used by the study: `FxBody` glow volumes (`game/src/fx_bodies.rs`), point lamps, physical-sky rain
with wet surfaces (`SkyWeather::rain`, `World::set_wetness`), `Place::with_tint`, `World::set_animation_speed(0)`
to hold a clip still.

## 2. Studies

Run: `STUDY_DIST=<m> [STUDY_TORCH=0] python <Engine>/tools/verify.py duskhollow_creatures --manifest-path Cargo.toml --frames 200 --shots 180`
(cloud: `apt-get install libasound2-dev libudev-dev libxkbcommon-x11-0 mesa-vulkan-drivers xvfb`). Night (hour 1.5),
storm rain 0.9, soaked ground, two brazier fires in front of the piers, the player's torch at hand height
3.6 m ahead of the camera. Left pier: a gargoyle as a statue (clip held, tinted to the pier's grey, no eyes).
In front of the right pier: a woken gargoyle (idle plays, eye glow volume plus a 0.5 / 0.7 m eye lamp on its head
bone). Two men-at-arms patrol across the gateway, one keeps watch. Blockout boxes, not the gatehouse.

- `frames/d8.png`, `d16.png`, `d30.png`: player 8, 16, 30 m from the piers, torch on.
- `frames/d16_notorch.png`: 16 m, braziers only.
- `concept/`: three views from the description alone (Meta Muse, no input picture, 2026-12-13): the courtyard
  with statue and woken gargoyle, the two gargoyle states side by side, a patrol of men-at-arms at 30 m.
- `reference/paintover_d8.webp`, `paintover_d16.webp`, `paintover_d16_braziers.webp`: Muse (`meta/muse-image`,
  `--ref` the frame of the same name) repaints of those frames with the prompt below. `paintover_d16_braziers`
  drew the statue as a weeping angel and moved the woken gargoyle: use it for light and mood only.

Prompt (paint-overs): "Repaint this same frame, same camera, keep every shape and position: a ruined gothic keep's
gateway at night in torrential rain, seen by a player carrying a torch. Turn the flat boxes into wet, broken, mossy
stone masonry ... The gargoyle on the left pier is a DORMANT STATUE: crouched low, wings folded tight, head bowed,
the same wet grey stone as the pier, dark eyes, perfectly still. The gargoyle in front of the right pier is AWAKE:
standing, wings half spread, two small burning amber eyes, stone flakes falling from its shoulders. The skeletons
... are men-at-arms of a drowned noble house: bog-brown bones, rusted mail, dented kettle helms, rotten dark green
tabards, round shields and rusty swords. Realistic fantasy game graphics just below photoreal, rich detail, no text"

### What the frames show

1. **Statue and woken gargoyle read alike.** With today's clips a held gargoyle stands upright with its wings
   half open, exactly like the woken one; at 16 m and beyond only the outline counts, so the player cannot tell
   them apart. The grey tint does not help in warm firelight. Every concept and paint-over makes the difference
   with the **pose**: crouched low, wings folded, head bowed (statue, about 1.25 m tall on its plinth) against
   upright, wings spread, head up (awake, 2 m). That needs a perch pose and a wake clip (gap G1).
2. **Eyes.** A 6 cm glow volume is invisible in brazier light. The small eye lamp works: braziers-only at 16 m the
   woken gargoyle's face and chest catch a warm light the statue lacks. Under the player's torch the cue weakens
   (everything is warm). Proper glowing eyes need emission on the model (gap G2); until then the eye lamp is the
   cue, cheap (one unshadowed point lamp, 0.7 m reach, per woken gargoyle).
3. **Men-at-arms vanish.** Bog-brown, thin skeletons against dark wet stone are lost at 16 m and gone at 30 m,
   and nothing tells them from the barrow skeletons of Brambleford (the same model). Every concept gives them
   mass and a profile: a kettle helm, mail, a dark green tabard, the round shield (gap G3).
4. **Light.** The torch's reflection on soaked cobbles fills the lower third of the frame and tints the rain
   orange; the braziers already light the gateway. Not a creature asset matter: noted for the lighting audit (#374).

## 3. Gaps and the smallest additions

All three are additions to AssetGenerator specs (provenance: the existing fal meshes from sheets c12/c20, AssetGenerator
`mesh.source` rigs, keyed clips; no new source meshes, no licensed assets). The game picks them up through
`data/looks/creatures.json` with no code change except where noted.

| Gap | Addition | Where | Fits | Cost |
| --- | --- | --- | --- | --- |
| G1 statue vs awake | Clips `Perch` (loop: hips down about 0.75 m, thighs and shins folded, chest pitched forward, head bowed, wings folded back along the body, no motion so a held frame and the loop match) and `Wake` (once, about 1.4 s: from `Perch` to the `Idle` stance, wings flare to their idle spread, head lifts) | `creature_slate_gargoyle.json` `rig.clips` (the `_v2` variant inherits them) | same 22-joint rig; game: looks `clips` map, and the encounter work (#379) decides when Perch ends; the graph needs a perch state, which is runtime work outside this study | two clips, a few KB; no triangles |
| G2 eyes | an `eyes` part on the head carrying an emissive material (amber, about 4 linear, Engine glow range) that the game can switch per mob (dormant 0, awake 1) | `creature_slate_gargoyle.json` parts + material; Solvane looks field for the switch | same rig (head bone) | a second material on one small part: one more draw per gargoyle; meanwhile the eye lamp of the study |
| G3 men-at-arms profile | variant `creature_risen_skeleton_vane`: base `creature_risen_skeleton_bog` plus a rusted kettle helm on the head bone and a ragged dark green tabard (two panels, chest and hips; Vane colours from chapter 03) as rigid parts, as the gnoll builders carry props on bones | new AG spec + `tools/creatures/biped.py` props | same 18-joint rig and all six clips (Watch included); `vane_man_at_arms` switches its model in `data/looks/creatures.json` | about +1.5k triangles, one more material |

Optional, after G1: stone flakes and dust when a gargoyle wakes (an `fx.json` burst at the wake event); belongs to
the encounter work.

## 4. Hand-off

| Candidate id | Bestiary | Scale | Rig | Material variants | Likely cost |
| --- | --- | --- | --- | --- | --- |
| `creature_slate_gargoyle` (+ `Perch`, `Wake`, `eyes`) | `stone_gargoyle` | 1.0 (2.0 m standing, about 1.25 m perched) | 22 joints, existing clips kept | stone as is; eyes 0/1 emission | 15.9k tris skinned, 1 (+1 eyes) material, 3 maps 1024 |
| `creature_slate_gargoyle_v2` | `stone_gargoyle` | 0.931 | same, inherits the clips | as base | as base, maps shared |
| `creature_risen_skeleton_vane` (new variant) | `vane_man_at_arms` | 1.054 (1.90 m, as the bog variant) | 18 joints, all clips inherited | bog bones + helm iron + tabard cloth | about 17.5k tris skinned, 2 materials |
| `creature_risen_skeleton_bog` (unchanged) | `bog_stained_skeleton`, `drain_skeleton`, `roadside_skeleton` | 1.054 | 18 joints | bog recolour | 16k tris |

Rendering cost of a full courtyard (about 8 men-at-arms and 4 gargoyles in view): about 200k skinned triangles,
12 to 16 draws, a few eye lamps. None of these models has LODs: AssetGenerator `lods` levels (as `sculpt_cave_toad`)
would roughly halve that beyond 20 m; worth doing when the courtyard is built (#379), not needed for the study.

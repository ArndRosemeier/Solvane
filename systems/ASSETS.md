# Assets the game ships

Decision (Arnd, 2026-12-07): no stand-ins and no hidden errors, ever. The game ships every file
it needs, in this repo, each marked with its licence; a checkout (or `start.bat`, which pulls
main) has everything. If a file is missing, the game does not start: it stops with one error that
lists every missing file (`game/src/main.rs` `check_assets`, `character::missing_assets`).

| Path | What | Made by | Licence |
| --- | --- | --- | --- |
| `assets/metahuman/actors-player.glb` (+ `.spec.json`) | the default player (demos, verify runs) | Actors `mh-export.mjs` (`GAME=1`) | Epic MetaHuman |
| `assets/metahuman/tailored/<id>.glb/.json/.dye.jpg`, `body.bin`, `head.bin` | all clothes and armour, made once on `human-m` and carried to every body by the game; the two `.bin` are that body's skin points | `tools/garments/` ([how](../docs/GARMENTS.md)) | made for this project (on Epic MetaHuman's body) |
| `assets/metahuman/garments/<id>.glb/.json` | garments fitted to that player: only the briefs are worn | Actors `mh-export.mjs` | Epic MetaHuman (fitted to it) |
| `assets/metahuman/peoples/<people>-<f\|m>/` | the 20 people bases: `character.glb`, `look.json`, `hair/`, `garments/` | Actors (wardrobe thread) | Epic MetaHuman |
| `assets/metahuman/peoples/<people>-<f\|m>/features.bin` | 20 real MetaHuman faces fitted to that base, as moves of its head's vertices: every face is a mix of them | Actors `mh-features.mjs`; names vertices by their place in `character.glb`, so make both anew together | Epic MetaHuman |
| `assets/metahuman/skins/` | the scanned skins a face can have (colour and relief) | `tools/skins/build.py` from the MetaHuman data of an Actors release; which ones: `data/looks/skins.json` | Epic MetaHuman |
| `assets/hair/*.png` | the strands every haircut and beard is drawn with, in the hair files' own layout | `tools/hair/strands.py` | made for this project |
| `assets/mixamo/clips.pack` | the combat clips, encrypted | `pack_clips` from PrivateAssets `mixamo/clips/` | Adobe Mixamo, game use only |
| `assets/rbstudio/clips.pack` | work clips (humanoid mobs, the towns' people's stances), encrypted | `tools/clips/rbstudio_clips.py` + `pack_clips` from PrivateAssets `fab-rbstudio-survivors/` | RBStudio on Fab (Standard License), inside the game only |
| `assets/sounds/<set>_<n>.ogg` (+ `manifest.json`) | every sound effect, in sets of variants | `tools/sounds/make.py` (Seed Audio through OpenRouter); see [`SOUNDS.md`](SOUNDS.md) | generated for this project, provider's terms |

Licence notes: [`assets/README.md`](../assets/README.md), `assets/metahuman/LICENSE.md`,
`assets/mixamo/README.md`, `assets/rbstudio/README.md`, `assets/sounds/README.md`.

## What the game checks at start

Every people base (`character.glb`, `look.json`, each hair file its `look.json` lists), every
garment of `data/looks/items.json` (base outfit and all armour tiers) for each base and for the
player, the player's body and the clip pack; the townsfolk's work-clip pack and every garment `data/townsfolk.json` dresses them in (`townsfolk::missing_files`); every sound file `data/sounds.json` names (`sounds::missing_files`). Later loads fail loudly too: a garment, hair piece
or morph that does not load is an error that names the file, never a skip.

`SOLVANE_CLIPS=off` leaves the clip pack out on purpose (for test runs); the game says so.

## The Mixamo clips

Adobe's Mixamo terms let a game use the clips but not hand them out as files. So the library
is in the repo only as `clips.pack`: ChaCha20-Poly1305 over the library's files, opened in
memory while the player is built (`game/src/cliplib.rs`). The key is in the source, so this is a
lock against taking the files, not against reading the code. A damaged pack fails to open
(the cipher checks every byte).

## The RBStudio work clips

The Fab Standard License lets a game ship the clips inside it, but never as files on their own or
in a public repository in the open. So they go the same way as the Mixamo clips: one encrypted
`clips.pack`, opened in memory while the townsfolk are dressed. The townsfolk use the RBStudio
clips for work and the Mixamo library for a few stances (talking, kneeling, praying, on guard).

## Replacing files

- MetaHumans (a new Actors export): copy the export's `actors-player.glb`, `garments/` and
  `peoples/` over `assets/metahuman/`, run the game (or a verify run) and commit. Git keeps every
  version, so commit re-exports when they are ready, not every try (each full set is about 1.7 GB).
- Clips: rebuild the library in PrivateAssets, then
  `cargo run --release -p solvane_game --example pack_clips -- <PrivateAssets>/mixamo/clips assets/mixamo/clips.pack`.
  The same library gives the same pack, byte for byte.

The ci workflow (by hand) checks out `assets/` without `metahuman/peoples/` (the tests load the player, its garments and
the clip pack, not the bases).

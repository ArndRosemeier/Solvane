# Licensed assets the game ships

Everything in this folder comes from outside this project (bought, licensed or made by a
machine) and keeps its own licence.
It is here so that a checkout of Solvane has everything the game needs: the game
does not start without these files, and it has no stand-ins for them
(`systems/ASSETS.md` says how they are made and replaced).

| Folder | What | Licence |
| --- | --- | --- |
| [`metahuman/`](metahuman/LICENSE.md) | The player and the ten peoples' bodies (female and male), their hair and the garments fitted to them | **Epic Games MetaHuman content**, under the MetaHuman licence ([metahuman.com/license](https://www.metahuman.com/license)); the garments' patterns come from MakeHuman's CC0 assets through Actors |
| `hair/` | The maps of strands for hair and beards | **Made for this project** (`tools/hair/strands.py`) |
| [`wildmesh3d/`](wildmesh3d/LICENSE.md) | The farm animals in the towns (cows, calves, horses, donkeys, goats, sheep, swine, hens, roosters, geese, ducks, dogs) | **WildMesh3D** animal pack, royalty-free for Arnd's own projects: may not be resold or passed on as assets |
| [`mixamo/`](mixamo/README.md) | The combat animation clips, as one encrypted file | **Adobe Mixamo** animations, under Adobe's Mixamo terms: for use in this game only, not to be extracted or passed on |
| [`rbstudio/`](rbstudio/README.md) | The townsfolk's work clips (smithing, cooking, farm work, sitting and drinking), as one encrypted file | **RBStudio "BUNDLE Survivors Animations"**, bought on Fab under the Fab Standard License: shipped inside the game only, never as files on their own or in the open |
| [`sounds/`](sounds/README.md) | Every sound effect: combat, voices, spells, footsteps, HUD, animals, ambience, portals | **Generated for this project** with ByteDance Seed Audio 1.5 through OpenRouter (prompts in `sounds/manifest.json`); no third-party recordings. Subject to the provider's terms for generated output |
| [`music/`](music/README.md) | The background music: 96 instrumental pieces | **Generated with Google Lyria 3 Pro** through OpenRouter for this game; used under Google's Gemini API terms and OpenRouter's terms |

These licences are not this project's licence. Do not reuse these files outside
Solvane without checking the licence of each.

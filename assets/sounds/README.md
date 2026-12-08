# Sound effects

Every sound of the game that is not music: 853 files in 281 sets (a kind of sound in several
variants, so nothing repeats itself), about 20 MB.

**Made by a machine for this project.** Each file was generated from a text prompt with
ByteDance Seed Audio 1.5 (`bytedance-seed/seed-audio-1-5`) through OpenRouter in December 2026,
then cut, cleaned and levelled by `tools/sounds/make.py`. No recording by anyone else is in
here. [`manifest.json`](manifest.json) lists every file with the exact prompt and take it
came from, its length and its level, so any of them can be made again. The use of these files
is subject to the terms of OpenRouter and of the model's provider for generated output; check
them before using the files outside Solvane.

| Folder | What |
| --- | --- |
| `combat/` | swings by weapon, blows by weapon on flesh, leather, chain, plate, bone, stone, wood, ooze and ghosts, blocks, parries, dodges, bodies falling |
| `voice/` | the players' efforts, cries and deaths (female, male) and every creature family's voice |
| `spell/` | casting, impact and tick per damage type; heals, wards, stuns, roots and the other statuses; channel loops |
| `step/` | footsteps per ground, armour that moves with a step, jumps and landings |
| `ui/` | the moon-glass HUD: clicks, loot by rarity, coins, quests, errors |
| `animal/` | farm animals, cats, songbirds, owls, frogs, crickets |
| `ambience/` | the bed of a place (meadow, forest, night, shore, town, inn, cave, without wind) and things that sound where they stand (fires, forge, fountain) |
| `portal/` | a doorway being called, its hum, stepping through, travel nodes |

Format: Ogg Vorbis, 44.1 kHz; mono (the game places it in the world), stereo for the beds.
Which sound plays when is `data/sounds.json`; how it works and how to add one is
`systems/SOUNDS.md`. The game checks at start that every file the data names is here.

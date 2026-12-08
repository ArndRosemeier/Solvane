# Front end: paint-over references

| Picture | Repaints | Model | Prompt (short) |
| --- | --- | --- | --- |
| `create-paintover-a.webp` | `../shots/create-0.jpg` (first Engine frame of the creation screen, `SOLVANE_DEMO=front`, frame 170, 1376x768) | `meta/muse-image` via OpenRouter, `--ref` | "Repaint this same frame: same camera, keep every shape and every UI panel... rich, moody night showroom: aged bronze dais with an engraved rune ring and a faint warm glow, dark polished stone floor with low ground mist, deep blue twilight sky over distant misty hills, faint crescent moon, no hard horizon line... warm key light front left, cool rim from behind... moon-glass panels slightly more translucent, no gears." |

## Work list (from create-0 against the paint-over)

1. Dais: dark aged bronze, engraved rings, a band of glowing runes. **Done** (custom material `front_dais` in `game/src/front.rs`), see `../shots/create-2.jpg`.
2. No hard horizon: dark stone floor out to 400 m, low hills far off behind a fog bank. **Done**.
3. Mist curling round the dais. **Done** (ground mist, patchy); it still glows a little white where the key light hits it.
4. Class names under the sigils ran into each other: the picked calling is named under the grid with its main role. **Done**.
5. Deity choice overflowed for classes with many deities: now a stepper. **Done**.
6. Sky: the target's sky is darker and deeper blue with a crescent moon; ours is still bright (eye adaptation lifts it). **Open.**
7. The figure was the Actors stand-in. **Done**: the 20 people bases arrived (orc and human in `../shots/create-3-*.jpg`), dressed in the base outfit.
8. Open: the base outfit's hose reads grey and thin under the tunic; skin under the key light is still a little bright.

## The scrying chamber (2026-12-08)

| Picture | Repaints | Model | Prompt (short) |
| --- | --- | --- | --- |
| `scry-paintover-elf.webp` | `../shots/scry-1-elf.jpg` (`SOLVANE_DEMO=front SOLVANE_FRONT_SHOT=orc,elf`, frame 330, 1376x768) | `meta/muse-image`, `--ref` | "Repaint this same frame: same camera, keep every shape and every UI panel... dark, moody night observatory: aged weathered ashlar with deep shadows, lit mainly by warm candlelight pools and cool silver-blue light spilling out of the scrying mirror onto the floor and the figure's back; the glass with faint cracks and a frosted rim, glowing like a window into another world; visible candle flames with soft halos; dust motes in the mirror light; a polished dark stone floor catching reflections; hints of bookcases and brass instruments in the dark at the sides..." |

Work list (scry-1 against the paint-over):

1. Much darker room: the warm key lit the whole wall; light should come in pools (candles) and from the mirror.
2. The mirror glows: brighter land, cracks visible across the glass, cool light onto the floor and the figure's back.
3. A polished dark floor that holds the mirror's reflection.
4. Candle flames big enough to read, with a halo.
5. Cool mist low on the floor; dust motes in the mirror light.
6. Bookcases and instruments in the dark at the sides.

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

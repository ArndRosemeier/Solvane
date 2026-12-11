# Town streets: paint-over target

- `frame-arnd-valenport.jpg`: Arnd's in-game shot of Valenport (2026-12-11, Solvane 0.283), HUD row cropped off. Streets painted on the region's road set, which carries loose pale stones (the "pale bumps").
- `paintover-street-1.webp`: that frame repainted by `meta/muse-image` (OpenRouter, `--ref` the frame, seed 1): "repaint this same frame, same camera, keep every shape; the streets are paved in pale limestone setts with dark joints, worn and slightly uneven, a drain channel, no loose pebbles on the paving; afternoon light". The target: setts with joints, nothing loose on the paving, clutter only at the edges.

Built by construction: recipe role `TOWN_STREET` (`town_street` in a biome's ground, else the road's set without its stones; `Palette::streets_without_stones` refuses a street set with stones). Valenport uses `limestone_setts`. Shots after the change: `../shots/`.

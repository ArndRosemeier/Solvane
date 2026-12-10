# Ashen Marches: paint-over targets

Made with Meta Muse (`meta/muse-image`, OpenRouter, `--ref`) from the v3 shots
(`../shots/<cam>-v3.png`, branch `claude/region-looks-shots-ashen`, build a75e607).

| Picture | Repaints |
| --- | --- |
| a2-v3-po.webp | a2: eye 4200,1600,2.5 looking 4400,1700,1.5 (inside the birch woods) |
| a4-v3-po.webp | a4: eye 3900,1200,2.5 looking 4050,1100,1 (wood edge, open ash beyond) |
| a5-v3-po.webp | a5: eye 3700,800,7 looking 3850,620,0 (wood edge over a clearing) |

Prompt: "Repaint this same frame: same camera, keep every shape (every trunk, the ground
line, rocks, the horizon). Make it a high-end realistic fantasy game screenshot of the
Ashen Marches: dying birch woods under a fall of pale grey star-ash. White birch trunks
with black marks, many of them charred black at the base; thin, sickly crowns of
yellowing and browning leaves with many bare branches; the floor is dead grass and
fallen leaves dusted pale grey with ash, patches of black burnt ground, grey ash drifts,
fallen white logs and charred stumps; amber haze low in the distance, a pale
overcast-lit sky, muted desaturated colours, cool grey ground, no red or pink tint."

What they ask of the region (work list from v3):
1. A pale grey ash floor, also under the trees (v3: maroon under the canopy).
2. Trunks charred black at the foot, charred stumps, fallen white logs (Engine 0.267 `Decay::char_m`, `deadwood_model_charred`).
3. Crowns thin and yellowing olive-brown, not rust.
4. Black burnt patches on the floor.
5. Amber dust haze low between the trunks, a pale sky, ash flakes falling (weather: neon's Star-Ash).

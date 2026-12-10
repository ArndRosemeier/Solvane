# Sundered Coast: paint-over targets

Meta Muse (meta/muse-image, OpenRouter, --ref) from the v3 shots (../shots/<cam>-v3.png, branch claude/region-looks-shots-sundered, build 7466f25).

| Picture | Repaints |
| --- | --- |
| s1-v3-po.webp | s1: eye -2250,1560,12 over the sea, looking -2140,1430,25 at the cliff |
| s5-v3-po.webp | s5: eye -1500,1650,7 looking -1531,1807,0 (clifftop turf) |
| s6-v3-po.webp | s6: eye -1480,2010,4 looking -1850,1870,20 along the cliff edge |

Prompt: "Repaint this same frame: same camera, keep every shape (the cliff line, the land, the horizon, the sea). Make it a high-end realistic fantasy game screenshot of the Sundered Coast: sheer sea-cliffs of dark grey columnar basalt with bold horizontal bands of white marble, the columns large and irregular, the cliff edge ragged with sea stacks and fallen blocks at its foot; violent turquoise surf and white foam breaking at the cliff foot; toppled colossal white marble columns lying in the surf; on top, wind-flattened sea grass with purple heather and pink thrift, grey rock breaking through, broken white marble column drums half sunk in the turf. Storm clouds with shafts of light, cool slate and sea-green palette."

Work list from v3:
1. Cliffs read as a brick wall: big irregular basalt columns with bold white marble bands instead (cliff texture tile 20 m, cliff faces in tall columns: beds 18 m, joints 2.6 m, 1.4 m deep).
2. Rough turquoise sea with white foam at the cliff foot (light.json `water` for the region).
3. Purple heather and pink thrift in the turf; grey rock breaking through.
4. Broken white marble drums in the turf, more and larger; colossal toppled columns in the surf (not yet).
5. Sea stacks and fallen blocks at the cliff foot (not yet).
6. Storm sky with light shafts (weather, not this recipe).

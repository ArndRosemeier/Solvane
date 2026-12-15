# Beyond Veridia

Open **index.html** in a browser from a full Solvane checkout. It runs offline.
Use Contents to choose a journey. Open a topic for its story, or choose Expand all.
Select World map to explore the four continents. Select a continent name to open
its chapter or Veridia’s regional chart. Use Sea routes to highlight a planned
crossing. Zoom with the plus button and drag or scroll to pan.
The corners on each chapter painting open the complete picture. Press Escape to return.

This atlas imagines three future destinations. The small credits next to each summary
point to particular ideas from Claude, Neon and Astra. Synthesis marks a new connection
made when the three proposals were combined.

## Make a portable copy

With Python 3.10 or later, from the repository root, run

```
python world_bible/atlas/build.py beyond-veridia.html
```

The resulting single file includes the paintings, portraits, fonts and licenses.
It can travel on its own.

## Refresh the reader

The chapter text comes from the three final world bible chapters. Keep the short
introductions, topic summaries and credits in `journeys.json` in chapter order.
The layout lives in `atlas.html.in`. After editing, regenerate the repository copy with

```
python world_bible/atlas/build.py --linked
```

The builder checks that each chapter has a summary for every topic. Open the updated
index offline and check each topic, illustration and portrait on narrow and wide screens.

## Map sources

The world painting follows a layout sketch made from Veridia’s playable coast and
rivers, with imagined shores for the other three landmasses in the gazetteer’s
cardinal directions. Distances between continents and offshore courses are illustrative.
The names and endpoints of the five proposed crossings come from the galleon routes
in `data/world.json`. The regional chart uses `data/world/veridia/map.json` for
all ten regions, levels, landmarks, waterways and the planned road network.
Regenerate the atlas when these files change.

## Illustrations

The world chart and seven original paintings were made for this edition with OpenAI image generation.
Each was reviewed against the chapter, then encoded as WebP.

| Voyage | Opening view | Interior view |
| --- | --- | --- |
| Cover | The Pale Crown over the Sundered Sea | |
| East | The wooden fish at Morrow | The lamp school |
| South | Auntie’s Acre | The College of the Tide |
| North | The road beneath the ice | The long supper |

The seven portraits use Solvane’s existing character art. The typefaces are Cinzel,
IM Fell English and Alegreya Sans from the Solvane website. Their licenses appear in
About this atlas.

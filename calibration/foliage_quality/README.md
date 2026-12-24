# Foliage quality (Engine 0.512)

The second pass on plants, after [the first](../foliage_beauty/shots/README.md): leaves, needles and bark
from pictures with relief, trunks that spread into roots, ragged far crowns, bracken, finer grass.

- `reference/`: paint-overs of the game's own frames (the image model Meta Muse through OpenRouter, the frame
  as `--ref`: repaint this same frame, same camera, keep every shape, only improve the plants).
- `shots/`: the same places before (Engine 0.508) and after.

What the targets taught: a trunk never meets the ground as a cylinder, it spreads into roots and carries
moss at the foot. A crown is dark between its tufts, also at middle distance. Few large leaves with gaps
read as leaves; many small ones read as noise.

    CONT_VIEW=shot_list CONT_HOUR=10 CONT_HERO_FRAMES=26 ENGINE_WIDTH=960 ENGINE_HEIGHT=540
    CONT_SHOTS="7540,-1226,2.0,7580,-1212,3.5;7874,-234,2.0,7880,-192,3.5;1068,6496,2.0,1062,6538,3.5;1622,-4906,2.0,1662,-4892,3.5;1016,-1768,2.0,1043,-1736,3.5;2134,1831,2.0,2124,1872,3.5"

The views: Vael-Root, the Whispering Deepwood, the Verdant Rim, Kraghold, Brambleford, the fen. Allow about
three minutes a view in the cloud. The pictures' sources and prompts are in Engine's
`engine/assets/vegetation/` (`README.md`, `made.json`).

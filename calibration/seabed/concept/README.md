# The channel

Swim past the amber plates, under the pale ledge and out through the patch of blue.

[OpenAI ImageGen concept](channel.png), drawn before the rock pass. The pale upper beds run over a dark undercut. Both mouths frame daylight. Colonies belong on the ledge and shoulders, leaving an uninterrupted swim lane. Look back through the tunnel after coming out.

## Prompt

Original fantasy RPG art direction, two wide landscape underwater concept paintings stacked vertically on a single sheet, no labels, no border. Top: from a diver's eye at the bottom of a clear turquoise sea looking forward through a short wide naturally eroded SWIM THROUGH CAVE under a great stratified limestone reef. Very organic fluted pillars and very irregular overhung rock slabs, both entrances daylight blue, sand on submerged floor, clusters of warm terracotta stacked plate corals, red sea fans, kelp and a few bright small fish, bright caustics through a skylight and strong silhouette. Bottom: reverse camera just outside the cave showing the entire naturally lumpy structure from the side above the sand, daylight and little fish visible through two openings, showing how stepped flattish layered reef shelves connect to the seabed, light sandy path snaking between them. Solvane game, detailed faceted rocks with soft painted colors, outdoors fantasy game quality. No divers or people, no text.

## Surveyed channel

[Approach](../shots/approach.png) · [Reverse view](../shots/return.png)

The Veridia sample centred on x −1265.46, z 3950.61, bed −9.52 m, yaw 235.65° comes from `reef_survey`. Its two openings face northwest and southeast. The export includes one channel, its terrain and its rooted growth. These are Blender studio views with camera haze and side lighting. The game applies regional rock material, animates fish and streams adjacent cells. Check the moving camera and performance on a GPU.

The first pass exposed a flat rim. The second pass added a broken limestone cap, two stepped shoulders per opening and colonies along the edges. They leave the central swim lane open in both directions.

## The neighbours in the sand

[OpenAI ImageGen concept](tide.png). The octopus's eyes should read even from inside the jar. The small animals need distinct silhouettes against the sand. Keep the arms free to curl, break up the starfish with raised knobs and let the fans of the scallops catch the sun.

### Prompt

Original Solvane fantasy RPG asset design reference. One sheet of richly colored miniature shore life in a stylized, faceted hand-painted low poly 3D game. Three-quarter overhead, subtle realistic light underwater, on pale warm textured rippled sand with small pebbles, reddish plate coral ledge at right framing background. In center one charming expressive burnt orange octopus with 8 independently curled arms, large golden eyes with dark horizontal pupils, speckled mantle, copper and pale suckers, shyly looking up from beside a broken terracotta pot. Nearby ONE tiny teal copper-shelled crab, two orange and violet five armed knobbly starfish, a pink striped scallop and a pearly spiraled seashell. All inviting and clear silhouettes like high-end stylized game assets, no faces on shells or starfish. No humans, no UI, no lettering.

## The open reef

[Meta Muse concept](open_reef.webp) (2026-12-23), drawn from the description alone before the second light pass. Slanting shafts fall from a bright window of sky. The surface is a moving, wavy ceiling. Specks drift near the eye, corals and kelp have a texture of their own, and the distance closes in blue with only silhouettes left.

## The open floor

[Meta Muse concept](open_floor.webp) (`meta/muse-image-2`, 2026-12-25), drawn from a description alone: an ordinary stretch of sunlit sea floor, eight metres down, far from any reef or ruin, with nothing special about it. What it teaches:

- The sand is never bare for more than a few steps, and never covered from edge to edge either. Sea grass lies in long meadows with sandy lanes between.
- Coral heads stand singly, each on a stone the sand half covers, a few metres apart and all different.
- The small things make it live: starfish, black urchins, a sea cucumber, shells and rubble in patches, a waterlogged timber.

Built in `game/src/land/seabed/floor.rs`. The slow test `the_sea_floor_is_lively_almost_everywhere` measures it: with the reefs alone, 6 spots in 10 had nothing within 5 m.

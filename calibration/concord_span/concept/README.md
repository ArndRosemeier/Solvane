# The Concord Span to Solkara

Four original concept views for [Solvane #576](https://github.com/ArndRosemeier/Solvane/issues/576).
These are proposals for the crossing. In **0.497** the road from Cinderwick
ends at a gate after the fourth bay. The south shore, refuge and chamber
below are design work. Keep the existing gate until a player can reach a
safe landing and walk home.

**The first time you see Solkara, its fire fits inside a bronze ring. The
next time, you are standing beside the fire looking back at the ring.**

## 1. Across the sound

![A long run of pale arches over a bright reef. A staircase wraps the instrument pier.](crossing.png)

Read the route in three shapes even in fog. Pale arches carry the eye out
of Cinderwick. The single tall ring interrupts their rhythm. Beyond it, a
red stair cuts across a dark green shoulder. Keep an arch open over the
shipping lane and the reefs visible in shallow water. A boat gives scale
without committing to a ferry service.

The Silver Concord's surviving waterworks give the crossing a reason to
exist. In this proposal, the pilots have put one of its inspection piers
back to work. A winch and patched copper at the north end show who keeps
the road open. The bronze solar carvings on the far side belong to the
Ember Terraces.

## 2. A pilot's bench

![A wet road, a brass sight beside the left parapet and a stair down on the right.](refuge.png)

Leave the through road clear. A traveller can cross in poor weather with
no quest, fare or puzzle. Off to one side the pilot's bench, two forked
posts and a plumb line invite a closer look. Across the road a warm lamp
marks the optional descent. Use the quiet, worn ring from this picture
with a few short solar points from the wide view. One landmark is enough.

Give the sight a specific job. From the bench, line the plumb with the
terrace beacon. Step sideways and the near plumb moves across the far
fire. The player learns the gesture before hearing the pilot's story.
The little flame held by the ring is a local work light. Keep it hooded
from the shipping channel so it cannot be confused with a navigation fire.

## 3. The tide room

![A bronze dial over a surge pool. Its pointer frames the temple light through a sea window.](tide-room.png)

The stair curls down to a chamber inside one enlarged pier. Below, the
fork of an old pointer brackets a lamp on the drowned temple. The high
terrace light and low temple light guide boats between the reefs. A
third, fainter light is the mystery in the [southern story](../../../world_bible/concepts/final/ashen_archipelago.md).

Keep the road sight and the sea-level sight distinct. A player looking
down from a high bridge cannot reproduce a pilot's view from a skiff.
Give the lower window a bearing on the temple and leave the exact
two-fire alignment to the pilot's frame and Solkara's practice court.
Try one optional interaction here. Turn the pointer to the temple and
watch a second glimmer move out of the fork. Let the player take that
observation to Irrai. Keep the source of the false light unresolved.

Leave a dry ledge around the pool, a visible stair back and space for a
companion to pass. Water can surge behind the grate without feeding the
terrain simulation. If the level ever governs a route, test the inlet,
drain and recovery separately. A player who skips the room can still
start the investigation on the other shore.

## 4. The Ember Terraces

![Two Drakeborn arrive at a broad red stair below carved basalt, steaming baths and a fire bowl.](landfall.png)

The first colour to emerge through the cloud is red sandstone. The stair
arrives before the detail in the dragon reliefs. Keep the inhabited
caldera dormant and the smoking peak inland. Fit a low-gradient public
climb, with enough turning space for tails, and a second route through the
baths that bypasses the temple. Keep the market and passage keeper
reachable from both. The painting's crowd indicates scale. Use dependable
service posts, moving water, awnings and furnace light to bring the
landing to life.

At the first landing, turn back. The refuge ring should still cut a
recognisable silhouette above the lamps, with Cinderwick's chimneys
behind it. Capture that reverse view before dressing the terraces.

## What to settle before the blockout

- **Find ground for the landing.** The current [bridge profile](../../../game/src/towns/landmarks/concord.rs)
  runs south from the [abutment](../../../data/world/veridia/map.json)
  at X −1250, Z 3630. Its 17 bays of 40 m end at Z 4310. The current
  map ends at Z 4512, leaving only 202 m south of the deck. Plan the
  Verdant Rim and extend the bounds before choosing a final crossing
  length. Keep the existing origin. The paintings compress distance.
- **Prove the sightlines.** Place the ring, temple lamp and terrace
  beacon as three world positions. Check the deck, bench, low window,
  training court and reverse view before committing the coastline. Put
  the instrument on a widened pier outside the 12 m road. The exaggerated
  water height in the deck painting is unsuitable for setting the sea level.
- **Test the whole crossing.** One profile should govern the visible
  structure, walk surface, collision and restored height. Verify the
  centre and edges in both directions, a swimmer below, a companion
  on the stair, and a reload inside the chamber. Check streaming from
  both shores and the middle with neither town nearby. The optional
  room must never block the public path.
- **Compare in motion.** Take matching game views, then paint over
  those frames before judging them. Include squall, clear weather and
  night. Keep lights distinguishable by position and silhouette. A
  portal can serve repeat trips once both markets and return landings
  are working. See [Expansion](../../../docs/EXPANSION.md) and the
  [continent guide](../../../docs/CONTINENT_CREATION.md).

## Provenance

OpenAI built-in image generation, 16 December 2026. Each view was generated
from text alone. See the [complete prompts](PROMPTS.md) and the
[art direction](../../../world_bible/05_visual_art_and_engine_direction.md).
The first matched paint-overs will follow the blockout.

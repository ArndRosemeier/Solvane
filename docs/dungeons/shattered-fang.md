# Ziggurat of the Shattered Fang

[Vertical routes](verticality.md) · [Original proposal](ziggurat-of-the-shattered-fang-plan-neon.md) · [Survey](../../data/dungeons/ziggurat_of_the_shattered_fang.json) · [Cameras](../../data/looks/dungeons/ziggurat_of_the_shattered_fang.json)

## Walking the temple

Walk 100 metres east from the Third Fire Star-Circle in the Ashen Archipelago, or use **Teleport into a dungeon** and choose the Ziggurat. The serpent gate stands at (3830, 7080). The water at either side climbs towards the summit. The old channel through the mouth leads down.

**The rites.** Scale-Kin priests sing over bronze bowls, and green light climbs out of them. Leave a priest alone for 45 seconds and a Veil-spawn steps out. Hit the priest, or knock the bowl over, and the light sinks ([how it works](rites.md)). The forecourt shows it with one bowl, one singer and two guards.

* At the forecourt, look for the locked return sluice straight ahead. Both forks lead to its far side.
* The north fork climbs to the Hall of Shed Scales. Two guards and a conch-blower stand at its door: stop the conch, or the next pair comes. Behind them Ssketh sings himself. Overhead hang the skins his god has shed this year.
* In the west wall of that hall, behind one of the skins, a scale is a latch. The gallery behind it holds every older skin, from one as long as a cart to one as long as a hand. From its end the priests' own stair climbs to an old shrine with the stump of the black fang, and to a door onto the north terrace. It avoids the winding house, the breach and the watch.
* The south fork takes you through the Jade Locks. The short passage leads straight to Kaelor and the siphon wheels. Follow the drain south instead to find the writ and a second way into the vault.
* In the south-east of the vault a wet stone rolls aside. In the scale-house behind it Kaelor's metal was weighed, twice.
* Where the forks rejoin at the Split Stair, raise the grate for the whole party. The shortcut descends west to the forecourt. The way to the sky starts north and winds back to the winding house.
* Walk east through the breach. At the watch you stand **26 metres above the serpent gate**. Turn right for the short ascent on the east wall or left for the longer walk around the parapet to the north ascent. A rite is sung on each of them, and its light shows from one end of the terrace to the other. Follow either current up another 28 metres to Azzaroth. Walk back along the other wall to the same breach.

Kett Shard in Verdant Landing gives **The Empty Skin**. The three kills still count in any order. Vorak stands outside by the old crossing and remains optional.

## Who is here

The Scale-Kin fight as a troop: guards with spear and shield, shield-sworn who stand before the priests behind a shield as tall as they are, spear-throwers, and conch-blowers with a red pennon who call the next room. Emerald basilisks and jade serpent-constructs keep the ways between. What the rites bring is a Veil-spawn. 38 enemies, and up to eight more if nobody stops the priests. Two naga priestesses of veteran strength want company: one in the shale south of the locks, one on the north ascent. The short passage and the east wall go round them.

## How it works

The same terrain supports combat, weather and the player's feet. The survey's `terraces` field defines a stepped square earthwork, compass directions for climbs, the pieces outdoors and the passages that break through to them. Open routes must match the terrain. Buried rooms still need rock over their roofs. The passage through the wall can shed its roof but must keep its floor. Automatic wall torches and timber frames stay inside.

`game/src/dungeon/landmarks/fang/skins.rs` makes the skins, the gallery, the balance and the shrine. The serpent entrance style selects the masonry, teeth, chained altars, siphons and the broken crown. The land worker builds the meshes. One moving material drives the uphill water, sky tear and suspended stone. The streams are visual cues. Only the pools have swimmable water. There is no gravity change, required jump or ride. The new emerald basilisks use the stone basilisk rig. The bosses retain their existing models.

For a route check use `shattered_fang_climbs_follow_daylight_both_ways` in the areas tests and the slower `fang_walks` and `walk_authored_wings` in the game tests. The last check uses the complete continent.

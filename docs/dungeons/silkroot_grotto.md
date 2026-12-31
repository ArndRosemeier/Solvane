# Silkroot Grotto

**Spiders nest among the roots of the forest.** A cave for characters of level 3 to 4, 300 m north-east of Oakhaven. Its twist: the white egg sacs. Whoever comes close to one wakes what is in it. One that is destroyed from a distance stays empty.

It is one of the twelve starter caves, reworked on 31 December 2026 by [the principles](PRINCIPLES.md). Its shape is `data/dungeons/silkroot_grotto.json`, its spiders `data/encounters/silkroot_grotto.json`, its look `data/looks/dungeons/silkroot_grotto.json` and `game/src/dungeon/landmarks/silkroot.rs`.

## The way through

| Room | What is there |
| --- | --- |
| The door (`room_0`) | Daylight behind you, two silk spinners at the back. One sac on the left, well off the way, with small eggs and torn shells round it. The first lesson costs little. |
| The ambush (`room_1`) | A tunnel weaver and a spinner on one flank. A web closes the larder (`larder`): three blows cut it, and they are heard. Behind it hangs what the spiders put by, and Tolly's pack. |
| The Dew-Bell Canopy (`room_2`) | The wonder hangs over it. The trodden middle is clear, the sacs lie along the walls. Two spinners walk between here and the ambush: the round this cave never had. |
| The overlook (`overlook`) | A gallery that ends in the wall of the brood pit, 11 m over its floor. The best place to shoot sacs from, and a jump down for whoever is in a hurry. |
| The brood pit (`brood_pit`) | Ramps lead down from the canopy and up again behind the den. A root as thick as three people goes through it. Most of the brood is here. |
| The den (`room_3`) | The Silk matron, or Bellspindle in her place. Her sacs lie at the edges, so nobody wakes one who fights in the middle. |

Three ways reach the den: from the ambush, from the canopy, and from below. The first two are as they were.

## What is hidden

- **The cutters' hide**, between the door and the canopy. Three people from Oakhaven cut old silk for a living and built two walls of bark on frames. Prints lead up to the one at the door, and the one at the canopy lets their lantern through. It is a way round the ambush, with their pay and the rules they lived by, which say what the sacs are.
- **The bell-hangers' room**, behind the den. Far older people hung nine bells on the spiders' threads to hear when something walks. A draught and a clean joint give its wall away.

Until this rework the hide was an open passage from the door to the canopy. Whoever saved the game in it stands in the hide now, and both walls open from inside.

## Density

Low: seven sacs. Normal: ten. High: twelve. The groups of spiders are the same at every density.

A brood is two hatchlings a level below the cave, or one in the den, because the matron with two of them beats most classes that come alone. Nothing here pulls more than two grown spiders at once: the walkers turn round 9 m before the ambush.

## Changed on purpose

- `hollow_camps_follow_the_route_without_renumbering_saves` checks what the generator promised for the small caves. This one is laid out by hand now and has left its list. The three old camps keep their ids.
- `starter_hollows_are_accessible_on_the_live_land` counts groups without the nests.

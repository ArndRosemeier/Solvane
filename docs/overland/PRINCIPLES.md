# Principles of the open land

Agreed with Arnd on 2026-12-31, after the dungeons were made anew. For every agent that changes what lives, waits or walks
under the open sky. The shared parts are in [the groundwork](GROUNDWORK.md), the regions in [the queue](QUEUE.md). For places
under the ground: [the principles of dungeon construction](../dungeons/PRINCIPLES.md).

The open land is **wild and alive, and the same walk is different every evening**. It notices the player, and the player can
read it.

## The principles

### 1. Still fun the tenth time

The test for every idea. A trick one knows after the second time is left out, or comes so rarely that one has forgotten it.
What stays fresh turns out differently each time: another group in the ruin, another beast on the trail, another winner.

### 2. Wild, and mostly in plain sight

Off the roads there is plenty, and it is dangerous. Most of it can be seen from afar, and the player chooses a way through it.
**Hidden threats are uncommon** (Arnd): pits, ambushes and lurkers together at most one on about ten minutes of walking, never
two at once, and each has a sign that everybody can see.

### 3. Whoever lives out there attacks on sight

No beast warns first, and nobody asks the player to behave, pay or wait (Arnd: “Something like that is getting old fast”).
People whose standing with the player is good enough are the only exception, as everywhere in the game.

### 4. One can always get away

- **Nobody hunts the player in a coordinated way**, and nobody remembers them (Arnd: “That would get tiresome”). No hunting
  parties, no revenge. A camp that hears a fight comes to help there, and goes home again.
- Whoever runs far enough is free. No enemy follows for ever, whatever its pace.
- **Kinds differ in pace.** Slow ones can be walked away from. A few are faster than a player on foot, and those give up soon.
- A rider passes nearly everything. That is what a horse is for. So is invisibility.

### 5. Roads are safe, more or less

A road belongs to somebody, whose guards walk it in pairs and keep it clean. They fight whatever strays onto it, and they
judge the player by standing: an elf on an orc road has a problem. At night they carry a lantern and are seen from afar. Now
and then something happens on a road all the same. No pit is ever dug in one.

### 6. The land can be read

Smoke, birds, tracks, a carcass, a light at night: each says who is near before they are near. A sign is always true.
The beasts live off each other, and the player may arrive in the middle of it.

### 7. Places change hands

A ruin, a cave mouth, a hollow tree or a camp is held by bandits today, by skeletons tomorrow and by a drake at night. One sees from
outside who is at home. So one looks before one walks in, also at a place one knows.

### 8. Tracks need an eye

- Each track has a **fixed cunning** from which one sees it. Below that it is simply not there (Arnd). Fresh boar tracks are
  for nearly everybody, the faint trail to a buried chest is for few. Whoever comes back with more cunning finds trails where
  there were none.
- A track says who, how many, which way and how fresh. Rain washes it away.
- **It leads somewhere, always:** to a beast worth hunting, a lair, a buried store, a ledge in a cliff.
- This hard limit is for tracks alone. A pit, an ambush or a false wall shows itself to everybody in the end; cunning only
  decides from how far.
- Nobody ever needs a track to get on.

### 9. Traps have owners

Only thinking people dig pits and set snares: bandits, gnolls, poachers. They do it on the paths to their own camp, away from
the water and off the roads. So a trap says that a camp is near. It hurts and holds one for a moment, it never kills somebody
healthy, and its owner may come to look. Enemies fall in too.

### 10. Weather and night count

Fog and rain shorten everybody's senses, the player's and the enemies'. Some things come only in fog, in a storm or at night,
and one sees the fog roll in first. A light in the dark is seen from far away.
In thick fog, and only there, somebody may stand before one without having been seen: the fog itself is the sign (the exception to principle 6). So
fog is a bank one can walk round or wait out, never the ordinary weather of a road, and in it too one meets one enemy or a pair.

### 11. Now and then something big is about

And one never knows what (Arnd, 2026-12-31: one big beast per region “is too static”). On most days there is nothing. On others it is
a lone giant, a herd on the move, a drake that passes over, or two big ones that fight each other. It comes from somewhere and goes
somewhere, never on a fixed round, and at another place and hour each time. Some regions see it often, others hardly ever. One feels or sees it long before
it is near: the ground shakes, trees move, a shadow passes.

### 12. One player alone can do it

- One fight is one enemy or a pair, as in the dungeons. Three are an exception with a reason. Classes may have weak spots.
- **One trouble at a time:** patrols, big beasts and ambushes keep out of each other's way.
- Next to a start town it stays mild. The rings of `starter_rings.json` hold what they hold now: singles of level 1 at the gate.
  No pits, no ambushes, nothing big in the inner band.
- The monster density setting changes how many groups there are, never how large they are.

### 13. Each region is itself

Every region has one thing one tells others about, and its own mix of the parts above. If your plan could be moved to another region by
changing the names, it is not finished. Not every part belongs in every region.

### 14. Nobody stands about for decoration

Whoever is out there has something to do, and the player can do something with them: fight, trade, help or follow. No campfire
for the player: resting is quick already (Arnd).

## How to write each part

[Trails](trails.md), [traps and ambushes](traps.md), [places that change hands](holders.md), [weather, fog and steam](WEATHER.md),
[measuring a walk](WALKS.md). Whose a road is: `data/world/veridia/roads.json`. Who eats whom: `prey` in a habitat's file, and what birds say ([beasts](beasts.md)). How fast somebody is and
what big things come by (`great`): order G in [the groundwork](GROUNDWORK.md). For all of them: `docs/SPINE.md`, "Camps, wars, world events and wilderness".

## How to make a region wild

1. **Walk it** on the map and in its data: roads, places, ruins, camps, who lives where, at what level. Run
   `python3 tools/region_walk.py <id>` ([how to read it](WALKS.md)) and keep its page: that is your "before".
   Then look where one can walk at all: `cargo run -p solvane_areas --example walkable <id>` draws it in letters, and the levels of the walks say whether the
   region's higher levels are anywhere. In Vael-Root 70% of the land was too steep, half its levels lay in the sea, and its pockets stayed away because the map said
   `"alpha": false`. What to turn: the region's ridges and `alpha` in `map.json`, `crags_m` and `rugged` in its biome, `levels.anchors` in its own file.
2. **Say in one sentence** what one tells others about this region. [The queue](QUEUE.md) has a proposal.
3. **Roads first.** Whose is each road, where do the guards turn round, where does one owner's stretch end?
4. **Places that change hands.** Name the empty and dull places: ruins, caves, wells, fallen giants. Give each two to four holders who
   suit it, and for each the sign one sees from outside.
5. **Beasts.** Who eats whom here? A hunt needs prey within 90 m, and that is mostly wild animals. Twelve regions have none (Aurora Peaks, Sundered
   Fjord, Glacial Spine, Bloodsteppe, Sundered Coast, Duskhollow, Ashen Marches, Chasm, Solkara, Emerald Reef, Veil-Scarred, Soot-Glass): give them a kind or
   two in `data/wildlife.json` (`regions`) and `data/bestiary.json` (`where`). Where do they drink? What big things may come through, from where to where?
6. **What hides.** Few, each with its owner and its sign.
7. **What sharp eyes find.** At least five trails, for low, middle and high cunning, one of them to a named beast and one
   to something buried. New small places at their ends are welcome: a ledge, a den, a cave of one room.
8. **Night, fog, storm.** What is out then that is not out by day?
9. **Something new to see.** At least two new sights off the road that are worth a detour. New 3D scenes need reference pictures
   first, as everywhere.
10. Walk it again with `tools/region_walk.py`, at low, normal and high density.

## When it is done

- [ ] One sentence says what this region is known for, and one meets it on an ordinary walk.
- [ ] The same walk of ten minutes, on three different days, meets different things.
- [ ] By road from one end to the other on foot: at most one fight one did not choose.
- [ ] Straight across the wild: plenty to see and to fight, and a way through for whoever looks.
- [ ] Every road has an owner, and the guards were tried with a friend and with an enemy of theirs.
- [ ] Every hidden threat has an owner and a sign, and none is on a road or in the inner band of a start town.
- [ ] From every ordinary enemy one can run away on foot, from the place where the fight begins.
- [ ] Every trail ends at something worth the walk.
- [ ] Most of the 14 classes win the ordinary fights alone at the region's level (`combat-sim`, see systems/COMBAT.md).
- [ ] Quests still work: whoever a quest sends the player to is there, whoever else holds the place today.
- [ ] The tests of the region ran, also the slow ones that name it (`game/tests/world_life.rs`, 26 s), and the game starts.
- [ ] `docs/overland/<id>.md` says what is there, how it is made, and what nobody has played yet.

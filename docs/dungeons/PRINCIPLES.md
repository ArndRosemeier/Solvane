# Principles of dungeon construction

Agreed with Arnd on 2026-12-30. Copied from [the shared document](https://claude.ai/artifact/8LFAA4FgCW1DgVtFpnrTHg).

**The shared systems, all there since 1.122.** Use them, and never build a private version for one dungeon:

| You want | Read |
| --- | --- |
| A crew with rounds, runners, alarm and density | [crews.md](crews.md) |
| Loners that follow the smell of blood, one after the other (`scents`) | [crews.md](crews.md#beasts-that-follow-blood-scents) |
| A bell that calls the next watch, until one gets to whoever strikes it (`bell_s`) | [crews.md](crews.md#a-bell-that-calls-the-next-watch-bell_s) |
| Prisoners at work who run once their guards are dead (`captives`); a watch that `warns` a crew below it | [captives.md](captives.md) |
| Households behind doors of their own, who come out one after the other when they hear a fight, unless one bars them in (`neighbours`, `lay`) | [crews.md](crews.md#households-that-come-out-one-after-the-other-neighbours) |
| A street of houses with lit fronts and rooms one can enter, in any light (`vane::front`, `vane::House`, `drowned::Glow`), and a crier whose whistle calls the next household (`called_by`) | [underways_below_market.md](underways_below_market.md#where-it-lives) |
| A load that somebody carries on its back along the round, and drops in a fight (`hauls`) | [crews.md](crews.md#what-they-carry-hauls) |
| Enemies that find their way through all rooms, and whether a room can be reached | They do it by themselves; the test for a changed shape: [the groundwork](GROUNDWORK.md), order A |
| Nests, egg sacs and graves that open, and that one can destroy; loose walls that something breaks through; alarm bells that hear a fight and call the next room, and great anvils that a hand keeps silent; hatches that hear a fight and send somebody out to mend whoever fights there | [nests.md](nests.md) |
| Smoke in which the dead are stronger and get up once more, until somebody knocks the censer over | [censers.md](censers.md) |
| Priests who sing over a bowl: a light grows, and something comes through when nobody stops them | [rites.md](rites.md) |
| A pair that goes under a veil: only a shimmer shows until it strikes | [crews.md](crews.md#pairs-that-go-veiled-veiled) |
| Something that waits under the roof and drops, given away by threads that glitter | [hangs.md](hangs.md) |
| A beast that breaks off when it is hurt and waits further in, and lamps that burn low round it | [hangs.md](hangs.md#it-comes-back) |
| Rot that creeps over the floor out of a knot, until one breaks it (`creeps`) | [creeping_rot.md](creeping_rot.md) |
| A guard that stands among statues like one of them and wakes when somebody comes near | [statues.md](statues.md) |
| Canals or a tide that rise over their banks from time to time, and sleepers who get up with the water and lie down after it | [high_water.md](high_water.md) |
| A light that turns red from time to time and makes who lives there stronger, and rooms that are safe from it | [dark_hours.md](dark_hours.md) |
| Doors with owners, bars, keys on belts, winches | [doors.md](doors.md) |
| A drake that sweeps over a bridge, its shadow first, until somebody attacks it on its perch | [swoops.md](swoops.md) |
| A beast under a lake that snatches at the edge of a jetty where the water swells, until somebody goes to its home; jetties over water | [lurkers.md](lurkers.md) |
| Steam, melt and current in water that come on their own beat, and hit enemies too; gusts of wind that carry one along | [steam.md](steam.md) |
| Stones that circle a middle on a steady beat and strike whoever is in their way | [steam.md](steam.md#circling-stones) |
| Deep mud that holds people back but not who lives in it, with reeds where the ground is firm | [mire.md](mire.md) |
| False walls with a clue, and small finds without a room: a loose stone, a false bottom, hidden writing, a tripwire | [secrets.md](secrets.md) |
| Trades for enemies | [Trades](../../systems/BESTIARY.md#trades) |
| What one notices from how far, lurkers, quiet and loud kinds | [the groundwork](GROUNDWORK.md), order C |
| Two sides that fight, clashes, neutral people | [the spine](../SPINE.md#dungeons) |
| Is it fair for one player? | `cargo run --release -p solvane_sim -- --dungeon <id>`, [Groups](../../systems/COMBAT.md) |

They are new, and nobody has seen them at work in a real dungeon. Look closely at the first one you use. If something is broken or missing, say so in the thread "Discuss our dungeons in general" and go on with the rest.

A dungeon is a place where somebody lives, works or lies buried, and where a visitor is in danger. This guide is for an agent that changes an existing dungeon of Solvane until that is true. The worked example is [the smuggler den below Cinderwick](smuggler-den-example.md).

## Everything is on the table

**The shape of a dungeon is not sacred.** Move, add, join, split, flood or fill rooms and passages whenever the place plays better for it. The same goes for doors, inhabitants, bosses, treasure, light, notes and the order in which a visitor meets things. Never keep a weak layout because it is already built, and never put a new behaviour into rooms that do not suit it.

**For secret areas, new digging is the normal case.** The rooms of today were carved without secrets in mind. Expect to cut new spaces behind, above and below them. A rework that adds no newly carved secret needs a reason.

Three things are kept, whatever else changes:

- **What makes the place itself:** its history, its one great sight, its named dead and living. You may show them better.
- **What players already have:** quests under way, places discovered and doors opened in saved games still work.
- **The way out:** nobody loads a saved game inside solid rock or behind a door that cannot be opened.

## The principles

### 1. A classical dungeon with foes, and simple to grasp

Every dungeon is a place full of foes that one fights through, down to somebody worth beating. Say in one plain sentence who lives here: “A gang of ale thieves lives behind the casks.” A new player understands it in the first room, by looking.

- **Nobody has to understand the place before they can play it.** Whoever just goes in and fights has a good dungeon. Whoever watches first has an easier one.
- **One twist for each place, not a set of rules.** It shows itself the first time it happens: the dead lie in rows, a bell rings, a row gets up.
- **Foes attack on sight.** No dungeon asks the visitor to behave, pay, wait, creep or answer correctly.
- No two dungeons have the same foes with the same twist.

### 2. Nothing exists only because this is a game

Ask of every thing: who made it, and what for?

- A door opens the way its owner opens it: a key on somebody’s belt, a bar on the inside, a winch right beside the gate, a knock.
- A lever, wheel or rope that opens something out of sight goes. So do riddles, sequences and buttons.
- Machinery may stay where a worker would stand to use it and can see what it does.
- Dungeons are not puzzle places.

### 3. The place notices you

Inhabitants hear, look, miss each other and act on it. They run for help, search, bar doors, flee, hide, or carry off what they value. What you did in one room matters in the next.

### 4. Danger shows itself first

The place can kill a careless visitor. Before it does, they could see it, hear it or read it in the traces. Running away works: there is always a way back, and pursuers can be shaken off or held in a narrow spot. Only lurkers may surprise, and never with more than one player can survive.

### 5. One player alone can finish it

- One fight is one enemy or a pair. Three are an exception: two or more levels below the visitor, or placed so that they can be taken one by one. (Simulated fights of 1.102: alone against three of the same level, ten of the 14 classes mostly lose.)
- Below level 15 nobody has to beat a spectral enemy: only magic weapons, spells and pets hurt one, and weapons are magic from item level 15 on, so six classes cannot win. Such a ghost guards no key and stands on no way that everybody takes. Where the place is about the dead, give them bodies (the family `skeleton`, not `spectral`), or let the ghost be the dangerous thing one walks round. `--dungeon <id>` marks these fights as `needs magic`.
- A bigger band does not stand around as a bigger fight. It sends out pairs that can be caught one by one until the rest is manageable.
- The monster density setting changes how many pairs, nests or graves there are, not how many fight at once. Bosses and quest enemies stay the same.
- Nobody is replaced while a player is inside.

### 6. Enemies are somebody

People and other clever enemies have a trade, like a small character class: four to six abilities that belong together, and gear that shows them. Some trades exist only for enemies, such as a lookout or a grave-caller. Animals have instincts instead of trades. Every ability has an answer that every class can find.

### 7. Cunning decides from how far you notice

Each enemy and each secret becomes apparent at a certain distance. Cunning stretches or shortens it. Within arm’s reach everybody notices everything. The numbers are in `data/perception.json`.

### 8. Secrets are extra, and there are plenty

The main way never needs a secret or high cunning. Beside it there is always more to find than one visit shows.

### 9. No two alike

Rooms, doors, ways in, fights and secrets differ from those of the neighbouring dungeons. If your plan could be moved to another dungeon by changing the names, it is not finished.

### 10. Some places have two groups that fight each other

About one dungeon in seven. The queue names them under `sides`.

- **Two sides, never three.** One sees at a glance who belongs to which: people against spiders, the living against the drowned.
- **Each has its own part of the place,** with its own boss. Between them lies ground where they meet, and there they fight now and then.
- **The visitor gets to see it.** A battle starts when somebody is near enough to hear it, not in an empty hall.
- **Both sides attack the visitor on sight, until the visitor kills one of them.** Then the other side lets the visitor be, and the names of its people stop being red. Bad outweighs good: a side that has lost one of its own to the visitor stays hostile, so whoever kills indiscriminately has both after them. It counts for the whole party until they leave the dungeon, and changes no standing outside. (Arnd, 2026-12-31.)
- **Nobody has to know that.** Whoever fights everybody has a good dungeon too. Both bosses can be fought, also that of the calm side.
- **It stays fair for one player.** At a clash there are at most three a side, and those who win are hurt. Foes who fall to each other give no experience and no loot of their own.

### 11. A few places have somebody who is simply neutral

A merchant in a side gallery, who sells to everybody and whom everybody leaves alone. One in ten or fewer, so that it stays a surprise. They have a trade that makes sense there, look different from every foe at a distance, never fight and can't be fought. They need no quest and explain nothing one has to know. The queue names them under `neutral`.

## Danger by kind of inhabitant

| Who lives here | How they are dangerous | What density changes | What the rooms need |
| --- | --- | --- | --- |
| People and other thinking enemies | Pairs on their rounds, runners, alarm, hunting parties | Pairs | A home, rounds that meet the visitor’s way, a back door, a spot to watch from |
| Animals | They smell blood, defend their young, flee and come back with the pack | Nests | A lair, a feeding place, several holes in and out |
| The dead | They lie still until something wakes them, and some rise again unless burned or blessed | Graves that can open | Rows of graves, quiet and loud floors, one grave that matters |
| Slimes, spiders and crawlers | They wait on ceilings and in water, and nests hatch until destroyed | Nests | High roofs, wet corners, a nest deep inside with a way to reach it |
| Guardians and machines | They keep a rule: a line not to cross, a round that never changes | Guardians awake | A visible line or track, something worth guarding, a way to see the round first |

Mix kinds only when one sees at once how they live beside each other, or that they are at war.

## Secret areas and other finds

A secret has four parts. If one is missing, leave the secret out.

1. **A maker with a reason.** Somebody hid, forgot, walled up or lost it.
2. **A clue for whoever notices it.** A false wall and a loose stone look like the wall round them until then, and nothing else may mark the place. What everybody can see before it must also stand where nothing is hidden. A writing, a wire or a false bottom is there for every eye.
3. **A distance** at which ordinary cunning notices it (half of what the file says, for what looks like bare wall). Low cunning halves it, high cunning doubles it, and it never falls below 1.5 m.
4. **Something worth finding:** a way round a fight, a place to watch from, treasure, a piece of the story, a rest, or a warning.

| Who hid it | The space you carve | The clue |
| --- | --- | --- |
| Smugglers, thieves | A store behind a false wall, with a second way out | Footprints that end at the bricks, a draught in the cobwebs |
| Builders of a tomb | A true burial chamber behind the one everybody robs | One stone without dirt in its joints, a wall that is thicker than it should be |
| Miners | A drift walled up after an accident | Newer stone in an old wall, tally marks that stop |
| Animals | A crawlway or a den under roots | Hair on the edges, a worn floor, bones |
| Water | A cave behind a fall or above a flood line | Air on the face, a shelf that stays dry |
| Servants, monks, guards | A passage inside the walls, with peepholes | Light through a crack, a carpet worn towards a blank wall |
| Nobody: it was forgotten | An older place that the diggers broke into | Different masonry, a floor that sounds hollow |

Smaller finds need no new room: a loose flagstone, a false bottom in a chest, an inscription under soot, a tripwire, a chest that breathes, a forged letter, talk behind a door.

**Rules for finding:** no button to search with, no random roll, no message that pops up. The character turns their head and the clue appears. Whoever leans on a false wall goes through it, noticed or not. Anybody can also try every torch, barrel, shelf and statue, and a few of them [open a false wall](secrets.md#an-ordinary-thing-that-opens-it).

**How many:** a small dungeon has two or three secret areas and several small finds. A large one has at least one secret area in every district. At least one in each dungeon changes how the place can be played, for example a way in behind everybody.

## How to rework a dungeon

1. **Walk it as a player.** Read its data, its document and its history. Write down the way a visitor takes, who they meet, and every place where a principle is broken.
2. **Say who lives here** in one plain sentence, and add one twist. Check both against the other dungeons. [The queue](QUEUE.md) has a proposal for each place.
3. **Give the inhabitants a day.** Where do they sleep, eat, work and keep watch? Which way do they walk, and who would miss whom?
4. **Now judge the shape.** Draw the place from above and from the side. Ask whether the rooms serve that day:
   - Is there a home worth finding and a spot from which to watch it?
   - Do the rounds cross the visitor’s way, with side rooms to hide in?
   - Are there at least two ways to reach the heart of the place?
   - Can somebody who runs away get out?
   - Is it a string of rooms? Then add a loop, a drop or a shortcut.
5. **Change the shape** where an answer is no. Carve first, then furnish.
6. **Dig the secret areas** and lay their clues.
7. **Replace the doors and levers** that break principle 2.
8. **Give the enemies their trades** and set the numbers for low, normal and high density.
9. **Decide what stays changed** after the visit: who is gone, what was carried off, who remembers.
10. **Update the words:** quests, notes, signs and history describe the place as it is now.

New or reshaped rooms need reference pictures before they are judged, as everywhere in Solvane.

The shared systems stand at the top of this guide. If one lacks something you need, report that and stop with that part. Never build a private version for one dungeon.

## Where things live, and what hangs on the shape

Paths are in the Solvane repository, as of version 1.088.

| What | Where |
| --- | --- |
| Rooms, passages, pools, doors, chests, marks | `data/dungeons/<id>.json`, the small caves among them ([what hangs together in those](../HOLLOWS.md#rework-a-small-cave)) |
| How rooms and passages are shaped | `docs/dungeons/forms.md`, `excavation.md`, `verticality.md` |
| Doors, notes, chests | `docs/dungeons/doors.md` |
| Who stands where, patrols | `data/encounters/<place>.json` |
| What they are and can do | `data/bestiary/<place>.json` (the place, its wings, its bosses, whoever lives nowhere else), `data/bestiary.json` (everybody else), `data/mobs.json` (families) |
| How enemies notice, flee and call | `data/ai.json` |
| From how far players notice enemies and secrets, and who lies in wait | `data/perception.json` |
| Furniture, light, litter, set pieces | `data/looks/dungeons/`, `game/src/dungeon/landmarks/` |
| Everything else, with its guards | `docs/SPINE.md`, section Dungeons |

**Limits of the rock:** a passage is at least 4 m wide and 4.5 m high. Rock is carved in steps of 1 m, so a wall or pillar thinner than 1.5 m is lost. Keep 3 m of rock between a square room and whatever it does not join. All dungeons of the world share 256 boxes of special stone.

**When a room moves, these move with it.** Search the repository for the dungeon’s id and for the room’s id:

- camps and patrol routes, which carry their own positions and floor heights
- doors, chests, notes, pools, lamps and set pieces
- quest targets, and the directions given in quest texts and signs
- the arrival point of its picture in the Athenaeum, and the travel destinations
- its history and its own document in `docs/dungeons/`

Keep the ids of entrances, doors, chests and bosses that stay, because saved games refer to them. A new thing gets a new id.

**Old checks may defend old rules.** For example, a test in `game/src/encounters/hollows.rs` demands that groups stand far apart and that patrols turn round before they meet another group. Where a check contradicts a principle, change the check and say so. Never weaken one that guards floors, bodies, flicker or saved games.

**Doors to replace first.** In the dungeon files, three doors open from a lever, wheel or rope 22 to 108 m away: one each in the Cinderwick Under-Vaults, the Quarry of Ur-Korrath and the Undercroft Cisterns.

## When it is done

- [ ] One plain sentence says who lives here, and the first room shows it. No other dungeon has the same foes with the same twist.
- [ ] Somebody who reads nothing, watches nothing and only fights gets through and has a good time.
- [ ] Where two sides fight each other, a visitor sees it happen on an ordinary visit.
- [ ] Every door, lever and machine has an owner and a purpose, and nothing opens out of sight.
- [ ] The inhabitants react when somebody is missing, when they hear a fight and when one of them gets away.
- [ ] Every deadly danger can be noticed beforehand, and running away works from every room.
- [ ] Most of the 14 classes, alone and at the dungeon’s level, beat the ordinary fights of the place in at least 8 of 10 simulations, at every density. A group of three has a reason why it is fair. **Classes may have weak spots** (Arnd, 2026-12-31: “the goal is not for every class to feel the same against all enemies”), so a fight that one or two classes lose stays as it is. Look again when most classes lose a fight, or when one class loses nearly everywhere in the place. No ordinary fight is harder than two plain fighters of that level.
- [ ] A character with the lowest cunning can finish it without finding a secret.
- [ ] There is at least one newly carved secret area, and at least one that changes how the place can be played.
- [ ] Quests, signs, map, Athenaeum picture and history match the new shape.
- [ ] An old saved game inside this dungeon loads at a safe spot.
- [ ] The set piece test `nobody_stands_inside_a_set_piece` names this place in its list, and passes.
- [ ] The place was built once **before** its merge: no quick test makes its dressing or loads its creatures, and one set piece without a wall, or one hand that holds a thing `data/looks/moves.json` does not know, stops the game. A test like `the_below_market_can_be_built` takes a second; one picture with `GNOLL_MOBS` loads the creatures.
- [ ] The slow dungeon tests ran for this place with `DUNGEON=<id>`: `a_mob_gets_from_every_room_to_every_other` (a quay a swimmer can climb stands no more than 0.9 m out of the water), `walk_authored_wings`, `dungeon_camps_stand_on_floors`, `no_face_of_a_dungeon_flickers`, `nothing_of_a_dungeon_hangs_in_the_air`, `nothing_solid_in_a_dungeon_is_walked_through`.
- [ ] After rooms moved: `python3 tools/starts.py` (starts the game, about 6 minutes). It finds what other files still place in the old rooms, such as the strongboxes of `data/world/veridia/underways_treasure.json`.
- [ ] The report says what was changed in the shape and why, what was tested, and what nobody has played yet.

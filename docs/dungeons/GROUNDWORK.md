# The shared groundwork for the dungeons

Arnd, 2026-12-30: a first swarm of agents builds what every dungeon needs, before the first dungeon is reworked.
Seven work orders, one agent each, and an eighth (H) added the same evening. Read [the principles](PRINCIPLES.md) and [the example den](smuggler-den-example.md)
first, then your own order, then "Rules for all". Facts about the code are as of 1.089 and come from reading it,
not from running it: check them before you build on them.

**Shared or per dungeon?** If a second dungeon would need the same thing, it is shared and belongs here. Who lives in a
place, its shape, its secret areas, its doors, its own trades and its fairness check belong to the agent of that dungeon.
**Nobody in this swarm reworks a dungeon.** Prove your piece in tests and in small made-up places.

| | Work order | Needs | Gives the others |
| --- | --- | --- | --- |
| A | Finding the way in carved rock | nothing | B: a way between any two rooms |
| B | Dens with a crew | A for the way across rooms, D for barring doors | E, D: `raise_alarm` |
| C | Perception and Cunning | nothing | D: the noticing distance |
| D | Doors with owners, and secrets | C for the distance | B: doors that can be shut and barred again |
| E | Trades for enemies | B for the alarm | content for every dungeon |
| F | Fight simulator for groups | nothing | E: is it fair alone? |
| G | One enemy file per dungeon, and generated caves set free | nothing | everybody: fewer merge conflicts |
| H | Two groups that fight each other, and neutral people | B for pairs on their rounds | content for the places with `sides` or `neutral` in the queue |

A to G can start at once, H when B's pairs walk. Whoever is needed by others merges **a small first slice early** (named below), so that nobody
waits for a finished system.

## Rules for all

- **First look, then build.** `docs/SPINE.md` names the seams. Extend one that exists. A new seam gets its row there.
- **`game/src/host.rs` is a hotspot.** Put new code into a child file of its own (`host_<topic>.rs`) and leave one call
  behind. The functions there are at their length limit.
- **State that changes the world** reaches guests (`host_view.rs`, `host_server.rs`), saves (`host_save.rs`) and survives a
  camp that sleeps. Say in your report how you proved each. Old saves load.
- **Nothing heavy on the main thread** while the game plays.
- **Until a dungeon is reworked it plays as before**, except where an order says that something becomes true everywhere.
- **Numbers are data** in `data/`, with a comment on what they mean. The numbers here are first proposals.
- Fast tests stay under 100 ms. Merge in small steps with `tools/merge.py`, and run its `check` afterwards.
- A need outside your order goes to the agent who owns it, not into a private version. A design question goes to the thread
  "Discuss our dungeons in general".
- At the end: replace your order below by three lines (what exists, how to use it, what nobody has played yet) and update
  the principles where they still say that your piece is missing.

## A. Finding the way in carved rock

**Today** `Routes` in `game/src/nav.rs` has walk maps for towns, open land and built rooms. A carved cave, the Underways
included, has none except round its door frames. An enemy there goes straight at its goal and slips along the walls
(`host_snag.rs`).

**Build**
- A way between any two points of a carved place, over several rooms, ramps and storeys, for enemies, pets and companions.
  The dungeon's plan already knows its rooms and passages, so a coarse way over those with a fine one inside each may be enough.
- It respects shut doors (`Host::into_gate`, `host_shut.rs`), and opens again when the door does.
- It says whether there is a way and how long it is, so that a crew can judge who is near.
- Maps are made on a worker, while the place loads. Name their cost in memory.
- A drop one can jump down but not climb is a one-way link. Say so if it does not fit into the first version.

**First slice:** the function others call, working in one carved place.

**Done when** a test sends an enemy from every room of every carved dungeon to every other room it should reach, and names
the ones it cannot reach. Slow is fine; a small one stays among the fast tests.

**Yours:** `nav.rs`, `host_snag.rs`, and how a mob takes its next step.

## B. Dens with a crew

**Today** a patrol is a whole camp on one fixed line (`host_patrol.rs`). Everybody else stands at a post. `data/ai.json` has
rules for fleeing, calling for help and fetching friends that the game never reads. Dungeon enemies come back after 15 to
24 minutes by the clock. The density setting (`Population`) only changes roaming enemies outdoors.

**Build** a crew as data: a home, members, pairs with their rounds, a daily rhythm, and numbers for low, normal and high
density.
- **Rounds** cross the whole place and look in at home. Whoever is killed outside is missing inside.
- **Overdue:** the next pair goes to look. They find bodies, call, and walk closer together.
- **Runners:** somebody nearly beaten runs for home, slower than any player. If they arrive, the alarm is up.
- **Alarm:** the den bars its doors and sends one pair at a time to hunt. It calms down after a while.
  `Host::raise_alarm(at, by)` is the one way in, for a runner, a whistle, a tripwire or a noise.
- **What they do at a loss** is a choice in the data: hold out, flee, or carry goods away.
- **Density** changes the number of pairs, never how many fight at once. It takes effect for crews. It never changes bosses
  and quest enemies.
- **Nobody comes back while a player is inside.** This becomes true for every dungeon at once.
- A crew's day goes on while nobody is near (`host_sleep.rs` puts camps away), without costing anything then.
- Nests and graves are the same idea for creatures without a mind: a number that density changes, and a source one can
  destroy. Make room for them in the data. Build them after the crew works.

**First slice:** `Host::raise_alarm`, which at first only wakes the camp it belongs to.

**Done when** a made-up den in a test loses a pair, looks for it, takes a runner in, raises the alarm, hunts and calms down,
at each density, and also with a guest and across a save.

**Yours:** `host_patrol.rs`, `host_population*`, respawning, `data/ai.json`, and in `Host::notice` the part where one enemy
pulls others along (move it into a file of its own first).

## C. Perception and Cunning

**Today** the minimap shows every living enemy within 520 m, through walls (`foes` in `game/src/play_loop.rs`).
`Rules::aggro_radius` knows darkness, a lit player and sneaking, but `Host::notice_radius` passes them as false. The belt
lantern (`game/src/lantern.rs`) has a key already.

**Agreed with Arnd**
- **Dexterity is called Cunning** for the player, everywhere: windows, items, manual, world bible. The key `dex` in data and
  saves stays.
- Every enemy has **one distance at which it becomes apparent** to ordinary cunning for that level. Its size gives the first
  guess and its kind changes it. Low cunning halves the distance, high cunning doubles it, and within arm's reach (1.5 m)
  everybody notices everything.
- Cunning works on the minimap first. On the body in view it works **less**: only somebody in hiding is hard to see. An
  ordinary enemy never pops into view. Its name may appear later.

**Proposals, change them if they play badly**
- The minimap shows only what was noticed. Behind a wall one hears it: half the distance and a vague mark. What slips away
  leaves a mark that fades.
- Cunning is measured against the level. Gear counts, but less than class and level.
- In a group the best eyes count for everyone.
- An ordinary enemy always becomes apparent before it notices an unlit player, even with low cunning. Only lurkers surprise.
- Dark, lantern and sneaking count from now on for how early an enemy notices the player, underground and at night. A test
  shows the distances before and after, by rank.
- Skills and racial gifts that already speak of senses (tracking, Keen Eye, Stone-Sense, Sense the Dead, Sense Traps) get a
  real part in this.

This changes every fight in the world, outdoors too. Put the strength of the change into data so that it can be turned down.

**First slice:** the pure function for the distance in the `rules` crate, with its numbers in data.

**Yours:** `notice_radius` and who sights whom in `Host::notice`, `Rules::aggro_radius`, the minimap's enemies, names over
heads, and every shown "Dexterity".

## D. Doors with owners, and secrets

**Today** a door that was opened stays on an append-only list (`opened_fixtures`), so nobody can shut it again. Only bosses
carry keys. There is no secret door and no shared way to hide anything. [How doors work](doors.md).

**Build for doors**
- a key on the belt of an ordinary enemy, or of a member of a crew, which is found on the body
- a bar that can only be moved from one side, and that inhabitants can put back
- a winch or a bolt right beside its own gate
- a door that inhabitants use, and shut behind them

**Build for secrets** one kind of thing that any place can have, as data: where it is, its clue, the distance for ordinary
cunning, and what it opens or gives.
- The clue is really in the world, and everybody can see it without any interface. Start with footprints that end at a wall,
  a draught in a cobweb, scratches on the floor, a stone without dirt in its joints, and light through a crack.
- When the character comes near enough they turn their head to it and it stands out a little. No button for searching, no
  dice, no message.
- **A false wall:** looks like its wall, gives way to whoever leans on it, and enemies who know it may use it.
- Small finds that need no room: a loose stone, a false bottom in a chest, an inscription, a tripwire that raises the alarm.
- A secret works at once for whoever sees it on their own, whether or not their character noticed it.
- Found or not is kept per player. An opened wall is open for everybody.

**First slice:** a door that can be shut and barred again.

**Yours:** `host_doors.rs`, `host_shut.rs`, `host_mechanisms.rs`, the fittings of a dungeon file, and a new file for secrets.

## E. Trades for enemies

**Today** of 887 ordinary dungeon enemies 236 have no ability and 493 have one. Enemies, players and companions share one
format for abilities and their order of use (`data/mobs.json`).

**Build**
- The missing conditions, such as: a friend is hurt, a friend has died, I am alone, the alarm is up. They work for players'
  companions too.
- **About ten trades**, each with four to six abilities that belong together, and gear that shows them. Some borrow from
  player classes, some exist only for enemies. A first list to argue with: shield-bearer, brawler, cutpurse, archer, lookout
  (a whistle that calls the den and can be interrupted), firebrand, field healer, pack master, grave-caller (raises the
  fallen), hexer. The six helper families of 1.052 are a good start: extend them, don't double them.
- A trade fits any people and any level, so a new gang needs only names and faces.
- **Every ability has an answer** that each class can find: interrupt, step aside, look away, kill first.
- An effect the rules cannot give yet is a new general effect. Ability ids never appear in code.
- Existing enemies keep what they have. The agent of each dungeon hands out the trades.

**Done when** each trade, in a pair with a plain fighter, is won alone by every class in 8 of 10 fights at equal level (use F
once it is there), and none of them feels like a plain fighter with more health.

**Yours:** `data/mobs.json`, abilities and looks of enemies, conditions in `rules`.

## F. A fight simulator for groups

**Today** `cargo run --release -p solvane_sim` plays one player against one enemy on a line.

**Build**
- one player, or a small group, against two to ten enemies, which can also arrive one after another
- all 14 classes at a chosen level, with ordinary gear, and the share of fights won, the time, and the health left
- a player who is not perfect: a delay before they react, and sometimes the wrong target. Without that the numbers flatter us
- running away: does it work, at which distance, for whom?
- a check that a dungeon's agent can run by the dungeon's id: every ordinary group of the place against every class alone, in
  minutes, with the failures named

**First slice:** one player against two enemies.

**Yours:** `sim/`, and the tests in `rules/tests/` that play fights.

## G. One enemy file per dungeon, and generated caves set free

**Do the split first, and merge it at once**, because the others touch the same data.
- `data/encounters.json` holds the enemies of all dungeons. Give every place a file of its own, for example
  `data/encounters/<place>.json`, read by one loader. No camp changes: a test compares the camps before and after.
- Look for the same trouble in other shared files that a dungeon's agent must touch (`bestiary.json`, `quests.json`,
  `delves.json`, `hollows.json`), and split only where it pays.

**Then give generated caves a way out of the generator.** The twelve starter caves (`hollows.json`) and six delves
(`delves.json`) are made from recipes, so they can't be reworked one by one. Make it possible to turn one into a dungeon file
of its own under its old id. Camps, wonders, quests, maps and old saves go on working. Prove it with one of each kind, and
write down how it is done in [HOLLOWS.md](../HOLLOWS.md). The place plays as before afterwards.

The list of situations that this order once asked for exists already: [the queue](QUEUE.md). Correct it where the data say
otherwise.

**Yours:** the loader (`game/src/encounters.rs`) and the lists of places.

## H. Two groups that fight each other, and neutral people

Arnd, 2026-12-30: dungeons stay classical and simple to grasp, but some host more than one group, with occasional battles, and
some have a surprise such as a merchant who is completely neutral. "Battlegrounds do this already."

**Today** two camps fight when their factions are enemies (`Host::feud_notice`, underground too). The war fronts build on that:
at a `clash` two bands meet, fall and come back in waves (`areas/src/fronts.rs`, `host_front.rs`). But a front needs open land
and two public factions, with standing and an oath. Nearly all dungeon creatures have no faction, so they never fight each
other. People who talk and trade (`quests.json` `people`) can stand in the Underways and in the realms, not in other dungeons.

**Build**
- **Sides of a place** as data in its own enemy file: two names, and which camps and crews belong to each. They feud with each
  other. No public faction and no standing. It uses the same teams and feuds as everybody else.
- **A hair trigger** (Arnd, 2026-12-31): both sides attack players on sight, but killing just one of a side stops the other side
  from doing so. Bad outweighs good: a side that the party has killed one of stays hostile, so a side is calm only while the
  party has killed somebody of the other and nobody of its own. It counts for the whole party (pets and companions included)
  until they have left the dungeon, reaches guests and saves, and shows in the sign on a target. A fight
  that is under way goes on. A blow against a calm one wakes that one and its pair; only a kill turns the side. The calm side
  does not come to help.
- **A clash:** a named piece of ground between the two homes. Now and then a pair of each side meets there and they fight. It
  begins when a player is near enough to hear it, so that somebody sees it. Reuse what the fronts have; do not write it twice.
- **It must not empty the place.** Nobody comes back while a player is inside, so say in data how many each side may lose to the
  other during one visit. After that they threaten each other and keep apart. Bosses and quest enemies never join in.
- **Fair alone:** at most three a side at a clash. The winners keep their wounds long enough to matter. Foes who fall to each
  other give nothing; a foe the player had a hand in counts as it does on a front.
- **Neutral people** at a post in any dungeon: they talk and trade with the windows that exist. Nothing attacks them, they
  attack nobody, and no fight pulls them in. On the map and by their look they are no foe.

**First slice:** the sides in the data, with a test in which two camps of one place fight and two of the same side do not.

**Done when** a made-up place in a test has a clash that a player hears, sees and survives at every density, also with a guest
and across a save, and a merchant who comes through it unharmed and still sells.

**Yours:** `feud_notice` in `host_factions.rs`, and what of `host_front.rs` both need (move it into a file of its own first).

## When all of them are done

One agent builds [the smuggler den](smuggler-den-example.md) with them, and Arnd plays it. It tests the pieces and the
guide. Only then do many agents take one dungeon each, from [the queue](QUEUE.md).

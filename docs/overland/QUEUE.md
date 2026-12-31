# The queue of regions

Arnd, 2026-12-31: every region becomes wild, by an agent swarm. Cinderwick first, because all characters start there, then
the others by level.

- **The tasks, in order:** [queue.json](queue.json): 27 regions. The Veil of Flame is left out: it has no open land of its own.
- **Who has what:** [the issue with the live list](https://github.com/ArndRosemeier/Solvane/issues/1432).
- **How to make a region wild:** [the principles](PRINCIPLES.md). The shared parts: [the groundwork](GROUNDWORK.md).

## The round of an agent

1. `git fetch origin main`, and start your branch from it.
2. `python3 tools/dungeon_queue.py --regions claim --by "<name of your thread>"`. It prints your task. Never pick one by hand. When it
   says that there is nothing to take, stop and say so.
3. Follow "How to make a region wild" in the principles. The task holds a proposal: what the region is known for (`situation`), what makes it
   dangerous (`danger`), something big that may come through now and then (`big`, one idea among several), and what to know first (`first`). Make it better, but keep it
   simple and unlike the other regions. If you change it, change `queue.json` in the same merge.
4. After each big step, and at least once a day: `python3 tools/dungeon_queue.py --regions news <id> "<one line>"`. A claim without news
   for 24 hours may be taken over.
5. Merge in steps with `tools/merge.py`. The region must be playable after each of them.
6. Go through "When it is done". Then `python3 tools/dungeon_queue.py --regions done <id> "<pull request, and what nobody has
   played yet>"`.
7. Back to 1.

Can't go on? `python3 tools/dungeon_queue.py --regions release <id> "<why, and where your work is>"`. If a shared part is missing or broken, tell
the thread "Discuss our dungeons in general" as well, and go on with the rest.

## Rules of the queue

- **It opens when the first slices of the groundwork are merged.** Until then there is nothing to take.
- **Keep to your own region:** its file in `data/world/veridia/regions/`, its own camp recipes and habitats, its own small places. In shared
  files (`map.json`, `roads.json`, `quests.json`, `rares.json`) change only your own entries, and merge often. A camp recipe that other
  regions use too is not yours: copy it under a new name if yours must differ.
- **Roads cross borders.** A road's owner is changed only by the agent in whose region the longest part of it lies. The others say so in the issue.
- **Dungeons stay as they are.** They were made anew this week. Around their mouths nobody camps within 76 m.
- **Battlefronts stay as they are** (`fronts.json`), and so do towns.
- **Learn from each other:** read `docs/overland/<id>.md` of the finished regions first. What all need to know goes into the principles, in one or two
  lines. When Arnd's word changes a rule, it stands there, so fetch main before each step.
- **After each merge** stay with `python3 tools/merge.py check` until it answers, and mend what is yours before anything else.
- **Try the tests that read your data while you work,** as soon as you touch prey, skirmishes, creatures or their sounds. On 2026-12-31 main failed for two
  hours over such lists, and Arnd got nothing new. Once compiled they take seconds:
  `cargo test --locked -p solvane_game --lib -- host::prey host::factions host::great sounds:: encounters`.
  When you change what is laid or lives at the start, run `python3 tools/starts.py` as well: six versions of that day did not start at all.
- **Classes may have weak spots:** one or two classes that lose a fight are no reason to change it.

# The queue of dungeons

Arnd, 2026-12-30: every dungeon and delve gets reworked, the lowest levels first, because that is what players meet
first. An agent takes the next free task, finishes it, and takes the next one.

- **The tasks, in order:** [queue.json](queue.json). Each has the place, its level, a proposal for what is going on there,
  how one gets into trouble, and what to know before starting.
- **Who has what:** [the issue with the live list](https://github.com/ArndRosemeier/Solvane/issues/1233).
- **How to rework a place:** [the principles](PRINCIPLES.md).

## The round of an agent

1. `git fetch origin main`, and start your branch from it.
2. `python3 tools/dungeon_queue.py claim --by "<name of your thread>"`. It prints your task. Never pick one by hand.
   When it says that there is nothing to take, stop and say so.
3. Follow "How to rework a dungeon" in the principles. The task says who lives there (`situation`), what makes it dangerous
   (`danger`), and in some places which two groups fight each other (`sides`) or who is neutral (`neutral`). These are
   proposals: make them better, but keep them simple and unlike the others in the list. If you change them, change
   `queue.json` in the same merge.
4. Once a day at least, and after each big step: `python3 tools/dungeon_queue.py news <id> "<one line>"`. A claim without
   news for 24 hours may be taken over by the next agent.
5. Merge in steps with `tools/merge.py`. The place must be playable after each of them.
6. Go through "When it is done" in the principles. Then `python3 tools/dungeon_queue.py done <id> "<pull request, and what
   nobody has played yet>"`.
7. Back to 1.

Can't go on? `python3 tools/dungeon_queue.py release <id> "<why, and where your work is>"`. If a shared part is missing or
broken, tell the thread "Discuss our dungeons in general" as well.

## Rules of the queue

- **The queue is open since 2026-12-31**, and ten agents work on it at once (Arnd). [The groundwork](GROUNDWORK.md) is there.
- **Learn from each other.** Before you plan a place, read what the finished ones say in their `docs/dungeons/` files. What
  you learn that others need goes into [the principles](PRINCIPLES.md), in one or two lines. Arnd plays finished places while
  the others are being built: when his word changes a rule, it stands in the principles, so fetch main before each step.
- **Ten at once.** Keep to the files of your own place. In the shared ones (`quests.json`, `townsfolk.json`, `humanoids.json`,
  `bestiary.json`) change only your own entries, and merge often, so that conflicts stay small. Write what you made and learnt
  into `docs/dungeons/<id>.md`.
- **A place is finished when the server has passed it.** While main fails, no finished place reaches Arnd. So after each merge
  stay with `python3 tools/merge.py check` until it answers, and mend what is yours before anything else. A dungeon has tests in
  three crates, not only in the game: `cargo test -p solvane_areas -p solvane_rules -p solvane_game` (its shape, its stories and
  errands, its picture in the Athenaeum, its enemies).
- **Parts of one place side by side.** The last tasks are all parts of the Underways, and several agents may work there at
  once. They share `data/dungeons/underways.json`, `data/encounters/underways.json` and the looks: change only the rooms, camps
  and fittings of your own part, keep the ways that lead into the others where they are, never reorder or reformat the file,
  and merge often. The room of a neighbour stays closed to you, also for a secret.
- **Every fight again with the stronger classes.** Since 1.238 thirteen classes are stronger from level 9 on while two or more
  enemies fight them, and the simulated player plays better. Older numbers no longer hold: before you change a fight for its
  fairness, measure it on the newest main (`cargo run --release -p solvane_sim --bin combat-sim -- --dungeon <id>`). A class
  that still cannot pass is helped at the place: let the two come one after the other, or give one a weak side.
- **The twelve starter caves and six delves** came out of a generator and have ordinary files now, like every other dungeon.
  What hangs together in them: [Rework a small cave](../HOLLOWS.md#rework-a-small-cave).
- A new dungeon gets a task at the place its level gives it. `python3 -B tools/test_dungeon_queue.py` tells when one is missing.
- Sylvaris and the Palace of the Thirteenth Hour are not in the list. They are towns and stories first, with an order of
  their own.

# Beasts that live off each other, and birds that tell

What a region gets by itself, what you can write into its files, and what each sign says. Numbers: `data/ai.json`, `prey` and `birds`.

## What happens

- **A hunt.** Every few minutes, where a player can see it and nobody fights, one beast goes for its prey within 90 m: another group's
  enemy or a wild animal. It feeds, and goes home. Who takes its prey has the beast.
- **A carcass** draws the next eater, alone. So does, now and then, what players kill (never in a start town's ring).
- **A pack at its kill.** About one group in five of those with `prey` is found with a dead deer, boar or sheep at its home, drawn anew every eight hours of the
  world's clock. One of them eats, and notices later than the others.
- **Circling birds** hang over every one of these carcasses, and over ground where three or more of one group have died. One sees them from 460 m, by
  day only. So they always mean: something lies dead there, and most often hunters are with it.
- **Birds that rise.** Whoever *runs* through a wood or a meadow scares birds up every 160 to 480 m; whoever walks never does. Groups within 70 m look that way for
  14 seconds and notice from 1.3 times as far. Birds rise from under patrols too, which tells players that somebody walks there.
- **Two groups that fight** (`skirmish_*`) are at it when one comes near.

## What you write

- **Who eats whom:** `"prey": ["red_deer_hind", "wild_rabbit"]` in `data/areas/habitats/<recipe>.json`: creatures of the bestiary, wild animals included. At
  least one of them has to live in a region of the hunter (the start of the game says so otherwise).
- **Wild animals:** without them hardly anybody hunts, because groups live too far apart. Add the region to a kind in `data/wildlife.json` (`regions`) and to its
  creature in `data/bestiary.json` (`where`).
- **The birds:** `"birds": "vulture"` (or `crow`, `gull`, `bat`) in the region's file. Without it there are gulls near the sea and crows elsewhere, which are the ravens of the snow. Bats
  circle by night as well, for cave land.
- **What lies at a kill:** `found.of` in `data/ai.json` `prey`, the first whose creature the pack hunts.
- **A skirmish:** a recipe `data/areas/camps/skirmish_<name>.json` with creatures of two factions that are enemies in `data/factions.json`, no `faction` of its
  own, its habitat file beside the others, and a line in the region's `life`. `skirmish_quay_road` near Cinderwick is the example. The test `a_skirmish_is_two_bands_that_feud` lets
  every one of them come to blows. Seven older regions have them as 2 to 3 of every hundred groups: about one in ten minutes across the wild, seldom one on a road. That is
  enough; aim for the same.

## Where it is

`game/src/host_prey.rs` (hunts, meals, kills), `game/src/host_birds.rs` (circles, birds that rise), `game/src/carrion.rs` (the dead animal), `game/src/ambient.rs` (the birds, drawn
by Engine's `Critters::set_circles` and `flush`). The host decides everything and guests are told; nothing is saved. All of it is above ground only: dungeons have
`scents` (docs/dungeons/crews.md).

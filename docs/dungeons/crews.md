# A den with a crew

People and other thinking enemies of a dungeon act together when its file `data/encounters/<map>.json` gives them a crew. Everything below comes with that; there is nothing to program.

```json
"crews": [{
  "id": "smugglers", "name": "Smugglers",
  "home": {
    "at": [12.0, -31.5, 40.0],
    "mobs": [
      { "creature": "cask_hand", "level": 5, "at": [-2, 1], "yaw_deg": 90 },
      { "creature": "mixer", "level": 5, "at": [2, 1], "from": "normal" }
    ]
  },
  "pairs": [
    { "id": "shore", "round": [[14, -31.5, 42], [30, -31, 55], [52, -30, 55]],
      "pause_s": [4, 9], "rest_s": 90,
      "mobs": [{ "creature": "cask_hand", "level": 5 }, { "creature": "lookout", "level": 4, "at": [1.5, 1.8] }] },
    { "id": "well", "from": "normal", "closed": true, "round": ["..."], "pause_s": [4, 9], "rest_s": 90, "mobs": ["..."] }
  ],
  "home_hours": [[19, 21.5]],
  "at_loss": { "do": "carry", "way": [[8, -31, 30], [-20, -30, 12]], "goods": ["den_strongbox"] }
}]
```

- **Places** are `[x, y, z]` in the world, y roughly the floor. They walk in a straight line from each point to the next, so put one at every corner and doorway. The first point of a round is where that pair rests, in sight of the home's `at`; so is the first point of `way`. Rounds that share a point are joined there, and the crew uses these ways for everything.
- **`from`** is the lowest monster density at which a pair or a member is there: `low` (the default), `normal` or `high`. Somebody is at home and a pair outside at every density. Density adds pairs; a pair is one to three, best two that need each other. A boss, a key's owner or whoever a quest needs is always `low`.
- **A light on their rounds**: give a creature's `volumes` entry in `data/looks/creatures.json` a `light` (`"light": {"strength": 1.4, "reach_m": 5.5}`, in the volume's own colour). It shines on the rock round whoever carries it, so in an `unlit` passage one sees them coming and can count them. The Low Shift's thieves do (`lamp_thief`).
- **`closed`**: from the last point straight to the first. Otherwise they come back the way they went.
- **`calls`: true**: a pair that turns for home calls out, heard over 200 m from where it is, at most one a minute per den. It is the warning before they come. The sound is `far` of its family in `data/sounds.json` (wolves howl, gnolls whoop); a family without one needs one first.
- **`home_hours`**: everybody is at home then. An hour of the day is three real minutes.
- **Its doors** name the crew in their own `used_by` ([doors](doors.md)). The crew opens and shuts them, and under an alarm it lays the bar across those that have one.
- **`at_loss`**, after five minutes of alarm or when one is left: `hold` (they stay at home), `flee`, or `carry`, which takes along what is left in the chests `goods`. Whoever has it drops it when killed. Let `way` end where a visitor does not see them vanish.

Its groups are ordinary camps with the ids `smugglers`, `smugglers_shore`, `smugglers_well`. In `sides`, the crew's id stands for all of them.

## What they do

| What happens | What the den does |
| --- | --- |
| Nothing | Pairs walk and rest in turns, so some are always out and some at home |
| A pair does not come back | The next one that has rested goes round that way and looks |
| They come upon a body, or find nobody | For ten minutes they walk closer together and notice you from farther away |
| One of them is nearly beaten (`ai.json` `flee`) | It runs home at 70 % of its speed. A root or a stun stops it |
| It gets there, or a whistle, a tripwire or blows on the door give you away (`Host::raise_alarm`) | The door is barred, and one pair at a time goes where you were last seen |
| They have not seen you for ten minutes | They calm down |
| Nobody is near | They sleep and cost nothing. When you come back, the clock says where each pair is |

`Host::send_crew_pair(camp, to)` sends one pair somewhere for a look round, as long as it has nothing better to do.

Their dead come back twenty minutes after the last player has left. The numbers are in `ai.json` under `crew`. What one reads of them stands there too, under `says`: one list of words for each kind of creature, chosen by the tags of its family in `data/mobs.json`. Animals have theirs. For the dead or for insects add another list before the last one; a word it leaves out comes from the last.

## Beasts that follow blood (`scents`)

`"scents": true` makes a crew of loners: lions, hyenas and whatever else shares a cool hole or a carcass and otherwise keeps apart.
Nobody runs for help, nobody is missed and nobody hunts in pairs. Instead:

- Where something bleeds to death within 25 m of their ways, whoever it is, the next of them comes for it after 25 s. The order is
  that of `pairs`, so put the weakest first. It says so from afar as it sets out (`far` of its family or creature in `data/sounds.json`).
- One at a time: while one of them fights or feeds, the others lie still.
- At the body it feeds for 45 s and notices a visitor from less than half as far.
- A trail that nobody has followed is cold after four minutes.

Each of the `pairs` holds one mob, there are no `calls`, and `at_loss` is `hold`. The one at home stays at home. The first points
of the rounds are where they lie: 16 m or more apart, or one fight becomes two. The numbers are in `ai.json` under `crew`
(`scent_m`, `scent_s`, `scent_lasts_s`, `feeds_s`, `feeds_notice`). First used in [the Shattered Sump](korrath_basalt_sump.md).

## Households that come out one after the other (`neighbours`)

`"neighbours": {"called_by": "vane_reeve"}` makes a crew of households: a village, a row of cells, a street of workshops. Each of
the `pairs` lives behind a door of its own, walks its round, greets whom it meets and otherwise minds its own business. Nobody runs
for help and nobody is missed. But a fight is heard through a door:

- A fight of 3 s or more within 18 m of a fireside is heard there, and whoever hears it says so (`listens`).
- 7 s after it is over the nearest household comes out to where it was (`comes_out`), and only when that one is dead or home again,
  the next. After 90 s they have forgotten it.
- A fight with a single enemy that lasts 30 s brings one more in. Two at once bring nobody.
- **A bar across the door from outside keeps them in.** They pound on it (`pounds`) and stay. Give the door `close` and a `bar` with
  `lay` ([doors.md](doors.md#boards-that-a-visitor-lays-lay)) and name the household in its `used_by` as `<crew>_<pair>`.
- `called_by` names a camp. When somebody of it uses an ability with `alarm`, the nearest household that is not shut in comes at once.

The first point of a round is the fireside, the second the doorstep. The rounds have to meet out of doors, and firesides stay apart.
`at_loss` is `hold`, and there are no `calls`. The numbers are in `ai.json` under `crew` (`hears_m`, `noise_s`, `comes_s`,
`joins_s`, `heard_s`), the code is `game/src/host_crew/street.rs`. First used in [Sunken Vane's Crossing](sunken_vanes_crossing.md).

## A bell that calls the next watch (`bell_s`)

`"bell_s": 180` makes a crew that keeps watches: a warship, a fort, a temple with hours. Nobody walks because it has rested. Whoever
stands at home strikes the bell every so many seconds (60 to 600, by the clock of the world), and only then does the next pair set out.

- While the bell can be struck, a pair that you beat is followed by the next one at the next stroke, never earlier. So a visitor counts,
  and goes on the first stroke.
- Under an alarm the pair that the bell calls goes to where the visitor was last seen. Nobody runs into a fight of the others.
- **When nobody at home is left, nobody comes any more.** The way to end the watches is to get to the bell.
- Home needs one that has a `far` voice in `data/sounds.json` (the bell itself: `crew/ship_bell`), says `rings` (`ai.json`), and stays in
  one place. It does not go together with `calls`, `scents` or `neighbours`; `at_loss` is `hold`.

The code is `game/src/host_crew/watch.rs`. First used in [the *Silver Sovereign*](silver-sovereign.md).

## What they carry (`hauls`)

A pair can carry something along a part of its round: `"hauls": {"load": "assets/props/weir/prop_hauled_block.glb", "from": 3, "to": 7}`.
The first of the pair has the load on its back from the fourth point of `round` to the eighth (they count from 0), then goes home
without it and takes a new one next time. In a fight, and when it dies, it lets go of it, and the load lies on the ground beside it.
The model stands on y = 0 with the carrier's back at +z; the body needs a bone `chest`. Who carries what follows from where they are
(`game/src/hauls.rs`), so guests see it too, and nothing is saved. First used in [the Weir-Sluice Cistern](amber_weir_cistern.md).

## Pairs that go veiled (`veiled`)

`"veiled": true` on one of the `pairs` hides it on its rounds: nothing shows of them but a shimmer in the air, a little brighter at
the edges. What they hold goes unseen too. The veil drops when they are about to strike (6 m from whoever they are after), when they
cast, and when they are hurt; 5 s after a fight it is back. Whoever is charmed does not wear one.

- **The shimmer is the warning.** Everybody notices a veiled pair later than others, by the rule for those that hang under a roof
  (`data/perception.json`), and cunning helps as always. So put the first veiled round where it crosses a lit, open place, and let
  one see it there before it matters.
- An area spell or an arrow into the shimmer tears the veil, and they fight as everybody else does.
- They never wait in a corner: they walk a round like any pair, so there is a time when they are elsewhere.
- Two veiled pairs in a place are enough, and at most two in a pair.

The numbers are in `ai.json` under `crew` (`veil`, `veil_drops_m`, `veil_back_s`), the look is `game/assets/fx/aura_veil_silk.json`,
the code is `game/src/host_crew/veil.rs`. First used in [the Root-Maw Abyss](root-maw.md).

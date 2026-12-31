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

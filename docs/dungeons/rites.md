# Rites: priests who must not be left alone

Priests stand round a bronze bowl. When a visitor comes near enough to see them they begin to sing, and a column of green light climbs out of the bowl. After 45 seconds it stands at its full height, splits, and something steps out. After that they begin the next one, as long as the bowl has anybody left to call.

A blow on one of the priests ends the song, and the light sinks. When they are dead, or the bowl is spilt, nobody comes. Whoever spills the bowl has the priests to deal with.

A player who reads nothing learns it in the first room: the light grows, so somebody ought to do something about it. Outdoors one sees it from the other end of the terrace, and knows how long there is by its height.

## Put one down

A bowl is a [nest](nests.md) with a `rite`. In `data/encounters/<place>.json`:

```json
{"id": "fang_bowl_fore", "name": "Libation bowl", "source": "libation_bowl", "level": 36, "at": [3921, 72, 7080], "yaw_deg": 0,
 "wakes_m": 36, "rite": {"by": "fang_first_song", "light_m": 15},
 "broods": [[{"creature": "veil_spawn", "level": 36, "at": [-2.2, 0], "yaw_deg": 0}]]}
```

- **`by`** is the camp of the same file that sings: one priest, or two, first in its list. Whoever else belongs to that camp guards them and does not sing. Put them 3 to 4 m from the bowl and turn them towards it. They stay where they are until somebody attacks.
- **`wakes_m`**, up to 60: how near a visitor who can see the bowl has to be. Take the length of the room, so that the rite begins as soon as one looks in, and the fight before the priests is a race.
- **`light_m`**, 3 to 80: how high the light is at the end. Indoors about a metre less than the roof, or it goes through it. Outdoors 40 to 50, to be seen from afar.
- **`broods`**: who comes, one list for each rite. One enemy each; two rites at most, or it has no end.
- Leave 1.2 m free round the bowl.
- One guard beside a priest is an ordinary fight; two priests together are too much for most who come alone. Set further guards between the door and the priests: the choice is to fight through, to run past, or to shoot the priest from the door.
- A boss may sing. High Hierophant Ssketh does until somebody hits him.

How somebody gains from it: arrive unseen (sneaking counts), hit the priest from a distance, or knock the bowl over from behind. A second way in that comes out beside the bowl is worth a detour.

## The numbers

`data/ai.json`, `nests`: `rite_s` (how long one lasts) and `rite`, the status on the bowl whose stacks are how far it is. So a guest sees the same light as the host. `data/mobs.json`, `sources`, `libation_bowl`: its health, `stirs` (the words when it begins) and `rite` (the words when it ends). Another thing to sing over is another source with a `rite`.

Priests move their arms while they sing if their model has `"life": {"chant": "<clip>"}` in `data/looks/creatures.json`.

Code: `game/src/host_nests/rite.rs`; the light is `RiteLights` in `game/src/rites_shown.rs`. Body: `tools/creatures/libation_bowl.py`. Guards: `a_rite_that_nobody_disturbs_brings_something_through`, `a_blow_on_the_priest_ends_the_rite`, `whoever_spills_the_bowl_has_the_priest_to_deal_with`. Example: [the Ziggurat of the Shattered Fang](shattered-fang.md).

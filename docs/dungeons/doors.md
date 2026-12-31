# Doors, levers and notes

Arnd (2026-12-28): the last three dungeons he looked at all had a door that read the same sentence. A count of all of them: 33 of 38 doors said it, with the same iron lever beside the same iron leaves, and nearly every note lay on the same altar. Some doors should just open, let something out, or bite.

**The rule:** no two doors in the game say the same, and neighbours differ in how they open or what they are made of. `no_two_doors_of_the_game_say_the_same_and_each_opens_its_own_way` holds it, and lets no way and no look have more than two fifths of all doors.

A door is a fitting of kind `door` in `data/dungeons/<id>.json`:

```json
{"kind": "door", "id": "bowl_net", "at": [-592, 26.95, 1772.8], "yaw": 54, "name": "Matriarch’s net",
 "opens": "hand", "look": "net", "open": "Let the net down", "close": "Haul the net tight",
 "shut": "A net across the way, hauled tight. The line runs back to a cleat on the ledge side.",
 "says": "The line comes off its cleat, and the net comes down with a year of feathers in it.",
 "handle": {"at": [-588.7, 26.3, 1773.3], "yaw": 325, "pull": "rope"}}
```

| `opens` | What it asks | Needs |
| --- | --- | --- |
| `key` (or left out) | the mark `key` was found or pulled; with `boss` as well, that boss carries the key. A lever, wheel or rope opens its door by itself | `key`, `shut` |
| `hand` | nothing: it opens. With `from` (`front` or `behind`) only from that side; with `blows` (2 to 5) it has to be broken down | `open`, and `shut` with `from` |
| `boss` | it opens by itself when `boss` falls | `boss`, `shut` |
| `mimic` | it is no door. The camp in `data/encounters/<place>.json` whose `poses_as` names it wakes on whoever tries it | `open` |

- `open` is the prompt, `shut` what it says to whoever cannot open it, `says` what the party reads as it gives way.
- A rogue's Pick Locks opens a door whose key lies somewhere in the dungeon (`Host::has_a_lock`), and none that a lever, a puzzle or a boss opens.
- `rouses` names a camp that comes out at whoever opened it.
- `look`: `iron`, `planks`, `boards`, `stone`, `roots`, `web`, `red_web`, `net`, `portcullis`, `withies`. Boards, stone and withies go piece by piece under the blows. A door's sounds follow from its look (`doors` in `data/sounds.json`).
- `yaw` is the way its front faces, along the passage. A door has to stand **across** its passage: the masonry is made to fit the passage as carved, and one that stands along it or in the open hall stops the game from loading, with its name. Seven doors stood like that before and closed nothing.

### Doors that are shut again

With `close` (the prompt for shutting it) a door of kind `hand` or `key` can be shut again, by a player or by whoever lives there. It never falls shut on anybody who stands in the doorway. A `bar` can lie across such a door:

```json
{"kind": "door", "id": "den_door", "at": [12, 4, 80], "yaw": 90, "name": "Den door", "look": "planks",
 "opens": "hand", "open": "Push the door open", "says": "The hinges have been oiled.",
 "close": "Pull the door shut",
 "bar": {"side": "behind", "outside": "Throw yourself against the barred door", "down": true, "blows": 8}}
```

- `side` is where the bar is laid. Whoever shuts the door from there bars it, and only from there it is lifted. From there a lock turns without a key, so nobody is locked in.
- `outside` is the prompt on the other side. Every blow takes over a second and raises the alarm of the nearest camp in earshot (`Host::raise_alarm`). The last one breaks the bar, and that door is never barred again. So no bar shuts anybody out for ever, and a saved game never ends behind one.
- `down`: it is barred when the world begins, and those who live there lay it again whenever they can.
- `says` is read once, the first time a player opens it.
- A `hand` door that shuts and has `from` or a `handle` opens from one side only. Put that side where a player can be caught, or somebody shuts them in.

In code, `Host::door_stand` says how such a door stands (`Open`, `Shut`, `Barred`), and `Host::swing_door(id, to, by)` moves it for an enemy. It answers `false` while somebody stands in the doorway: try again on a later tick. Code: `game/src/host_door_stands.rs`.

### Boards that a visitor lays (`lay`)

`"lay": "Drop the flood board across the miller's door"` in a `bar` is a prompt of its own: on the side of the bar a player who finds
the door shut lays it with one touch, without having opened the door first. The next touch lifts it and opens the door. So a visitor
can shut somebody in before a fight. Whoever lives there cannot get out, and the visitor's way in stays open at any time. Made for
[neighbours](crews.md#households-that-come-out-one-after-the-other-neighbours).

### Doors that somebody uses

`"used_by": ["den_watch", "den_pair_1"]` names the camps (or the [crew](crews.md), which stands for all its groups) whose people go through a door with `close`, in peace and in a fight. They stop at it for 0.7 s, open it, and shut it behind them once nobody of theirs is on the way there. They leave it open while they fight. Every other enemy is held by it as by any shut door.

If the bar lies across it, only whoever stands on its side opens it, or somebody in there who hears the knock (12 m). When all of them are out or dead, it holds for them too. The bar goes back if it was `down` when the world began and one of them is there to lay it.

`Host::may_pass(unit, a, b)` tells whoever plans a way whether that enemy gets through. Code: `game/src/host_door_users.rs`.

### A key on a belt

```json
{"kind": "door", "id": "den_store", "opens": "key", "key": "den_store_key", "name": "tarred key",
 "carried_by": [{"camp": "den_cook", "mob": 0}], "shut": "Locked. The cook comes here", "at": [12, 4, 80], "yaw": 90}
```

An ordinary enemy has the key, by its place in the camp's list. It lies with the body for everybody who had a hand in the fight, and for 15 minutes. Whoever takes it has it for the whole party: it goes into no bag. Left lying until the body is gone, or until the game is closed, it counts as pocketed, so no door ever loses its key. Let `shut` hint at who has it. Pick Locks works on such a door.

### A winch beside its gate

```json
{"kind": "door", "id": "den_gate", "opens": "hand", "look": "portcullis", "open": "Wind the gate up", "close": "Let the gate down",
 "shut": "The winch stands on the other side of the bars",
 "handle": {"at": [14, 4, 82], "yaw": 90, "pull": "wheel"}, "at": [12, 4, 80], "yaw": 90, "name": "Den gate"}
```

`handle` is a lever, wheel or rope on a post at most 5 m from the gate, and with `close` it works both ways. The gate opens only from there. A lever far away from its door is something nobody builds: no new ones (`no_lever_is_out_of_sight_of_its_door`, whose list of old ones only gets shorter).

### The wall round a door

It is built by the lining of the place the door stands in: `data/looks/dungeons/surrounds.json`, one line for every lining, no two alike (`every_lining_has_a_way_to_build_round_a_door`). Until 2026-12-28 one brown block wall stood round all of them.

| `build` | What it is |
| --- | --- |
| `ashlar`, `brick`, `stepped` | cut blocks under a long lintel; bricks with a flat arch of bricks on end; blocks with three frames round the opening, each prouder |
| `rubble`, `megalith`, `columns` | broken stones laid dry; two standing stones and a capstone; upright columns under a lintel of columns laid flat |
| `planks`, `logs`, `timbered` | boards on bolted ribs; round logs between posts; posts, rails and braces with daub or earth between |
| `plates`, `roots` | riveted iron; a post frame that roots have grown over |

`of` is the texture set of its pieces (planks, timber and plates have their own) and has to be plain stone: a set with joints of its own would show joints within a block. `behind` is what is seen between them. `tint`, `mixed` (another tint for a share of them), `course_m`, `long_m` and `moss` tell two of one build apart.

### Chests

A `cache` names what it is kept in: `"look"` is `trunk`, `sea_chest`, `coffer`, `strongbox`, `log`, `crate`, `casket`, `sack`, `cask`, `crock` or `tin`. Let it fit the find's name (a purse lies in no strongbox) and let no two in one place be alike where it can be helped: `no_dungeon_keeps_its_treasure_in_one_kind_of_box`. All but the trunk are made in `game/src/dungeon/delves/chests.rs`, each a little different from the next of its kind.

Look at either alone, in a minute: `SIGHT=door_walls SIGHT_OF=galleon,undercroft` and `SIGHT=dungeon_chests` ([how](../../calibration/sights/README.md)); the pictures they were drawn from are in [`calibration/dungeon_doors/concept`](../../calibration/dungeon_doors/README.md).

A `mark` is worked or read:

- worked: `lever` (the way it faces) and `pull` (`lever`, `wheel` or `rope`);
- read: `on` (`altar`, `slab`, `board`, `crate`, `barrel`) and `yaw`, the way that faces.

A mimic that was killed never comes back. One that was fled from waits in its doorway, no longer a door, until somebody kills it.

A delve that is still generated (a line of `sites` in `data/world/<world>/delves.json`) gives its locked door `shut`, `says` and `look` under `door`. In the file of a delve they stand with the door, under `delve.fixtures`.

Code: `areas/src/dungeon/doors.rs` (what a door asks), `fittings.rs` (the file, and the measuring), `game/src/host_doors.rs` (blows, words, who comes out), `game/src/dungeon/delves/{leaves,surround,pulls,notes,chests}.rs` (what one sees).

# Doors, levers and notes

Arnd (2026-12-28): the last three dungeons he looked at all had a door that read the same sentence. A count of all of them: 33 of 38 doors said it, with the same iron lever beside the same iron leaves, and nearly every note lay on the same altar. Some doors should just open, let something out, or bite.

**The rule:** no two doors in the game say the same, and neighbours differ in how they open or what they are made of. `no_two_doors_of_the_game_say_the_same_and_each_opens_its_own_way` holds it, and lets no way and no look have more than two fifths of all doors.

A door is a fitting of kind `door` in `data/dungeons/<id>.json`:

```json
{"kind": "door", "id": "bowl_net", "at": [-592, 23.1, 1771], "yaw": 49, "name": "Matriarch’s net",
 "key": "roost_capstan", "look": "net",
 "shut": "A net across the way, hauled tight by a capstan",
 "says": "The capstan spins free, and the net goes up."}
```

| `opens` | What it asks | Needs |
| --- | --- | --- |
| `key` (or left out) | the mark `key` was found or pulled; with `boss` as well, that boss carries the key. A lever, wheel or rope opens its door by itself | `key`, `shut` |
| `hand` | nothing: it opens. With `from` (`front` or `behind`) only from that side; with `blows` (2 to 5) it has to be broken down | `open`, and `shut` with `from` |
| `boss` | it opens by itself when `boss` falls | `boss`, `shut` |
| `mimic` | it is no door. The camp in `data/encounters.json` whose `poses_as` names it wakes on whoever tries it | `open` |

- `open` is the prompt, `shut` what it says to whoever cannot open it, `says` what the party reads as it gives way.
- `rouses` names a camp that comes out at whoever opened it.
- `look`: `iron`, `planks`, `boards`, `stone`, `roots`, `web`, `net`, `portcullis`, `withies`. Boards, stone and withies go piece by piece under the blows. A door's sounds follow from its look (`doors` in `data/sounds.json`).
- `yaw` is the way its front faces, along the passage. A door has to stand **across** its passage: the masonry is made to fit the passage as carved, and one that stands along it or in the open hall stops the game from loading, with its name. Seven doors stood like that before and closed nothing.

A `mark` is worked or read:

- worked: `lever` (the way it faces) and `pull` (`lever`, `wheel` or `rope`);
- read: `on` (`altar`, `slab`, `board`, `crate`, `barrel`) and `yaw`, the way that faces.

A mimic that was killed never comes back. One that was fled from waits in its doorway, no longer a door, until somebody kills it.

A delve of `data/world/<world>/delves.json` whose plan has a locked door gives it `shut`, `says` and `look` under `door`.

Code: `areas/src/dungeon/doors.rs` (what a door asks), `fittings.rs` (the file, and the measuring), `game/src/host_doors.rs` (blows, words, who comes out), `game/src/dungeon/delves/{leaves,pulls,notes}.rs` (what one sees).

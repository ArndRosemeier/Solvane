# How a place is built

Arnd (2026-12-23): most dungeons looked alike, the same walls, the same kinds of
rooms. Every place therefore says how it is built, and no two places say the same.
Without a word a room is a rounded cave and a passage a rounded arch.

`build` stands on a warren (`data/dungeons/*.json`), or on the line of a cave that is still generated
(`delves.json`, `hollows.json`), and holds for the whole place:

```json
"build": {
  "room": { "plan": "box", "roof": "barrel", "spring": 0.45,
            "aisles": { "width_m": 4, "height_m": 5, "every_m": 6, "pier_m": 2 } },
  "way":  { "section": "square" },
  "rock": { "kind": "dressed", "bed_m": 1.2, "joint_m": 2.4, "wear": 0.05 }
}
```

A **wing** of a big dungeon (`wings` in `data/dungeons/*.json`) may have a `build` and a
`lining` of its own: they hold for the pieces it lists, so two districts of one place never look
the same. A piece's own words win over its wing's, the wing's over the place's.

One piece may differ: `form` (as `room`), `way`, `rock` and `lining` beside its `id`. In the
[object form](excavation.md) a room takes `form`, `rock`, `lining`, a link takes `way`, `rock`,
`lining`, and `form` beside `rooms` holds for all rooms (use it instead of `build.room` there:
links are measured from the walls).

| Field | Values |
| --- | --- |
| `plan` | `cave`, `oval`, `box`, `octagon`, `cross`, `apse` (round at +z), `lens` (pointed at both ends) |
| `roof` | `dome`, `flat`, `barrel`, `lancet`, `gable`, `steps` (with `steps`), `cleft`, `bell`, `sky` (open above) |
| `spring` | where the roof leaves the walls, as a share of the height |
| `ribs` | so many ribs under a dome |
| `aisles` | low side aisles behind square piers, along both x walls |
| `ledges` | walkable rings round the wall, `[{ "y_m": 6, "width_m": 3 }]`, lowest first. The room's size is the widest ring |
| `even` | a floor somebody levelled for boards or tiles: `true` leaves out the dips and swells of the rock (12 cm) |
| `section` | `vault`, `square`, `barrel`, `lancet`, `trapeze`, `steps`, `round`, `cleft` |
| `rock.kind` | `bedded`, `columns`, `ice`, `earth`, `dressed` (`wear`: share of fallen blocks) |
| `rock.bed_m`, `joint_m`, `jut` | how thick the beds, how far apart the joints, how strongly it breaks |

A roof runs along the room's own z, so turn a hall with `yaw_deg`. For a hall of many square
pillars list them in the chamber's `pillars` (`[x, z, half_m]`, `x` and `z` as shares of its half
width and depth): in `dressed` rock they are square and stand floor to roof. Voxels are 1 m: a pier or a wall
thinner than 1.5 m is lost, and trim belongs to the dressing.

A `box` reaches further than a round room of the same size: keep 3 m of rock between its
corners and what it does not join.

## Its stone

A `lining` names a pair of walls and floors in the ground paint
(`data/areas/biomes/suncoast_downs.json`, `linings`). Its `tint` (`walls`, `floors`: red, green,
blue in linear light, 1 leaves it alone) makes one texture set serve several places. Give each
lining a colour for its loose stones in `data/looks/dungeons/stones.json`: the wall as it looks
after the tint. Rooms and wings with a stone of their own become boxes (`dungeon/lining.rs` lays
neighbours of one stone together). Engine takes 256 in all, for every dungeon of the world.

Sand and dust would lie on every shelf high in a tall room. `"high_lining": "<lining>"` beside the
place's `lining` gives its rooms of 9 m and more another stone from 4.5 m over the floor (the
Shattered Sump of Korrath: red sand below, bare basalt above). One box a room.

Caves are damp, with puddles in their hollows. `"damp": 0.0` on the lining makes a place dry (a
burrow in the desert, a crypt that burned); 0.3 leaves it moist.

## Hollows

Beside `build` and `lining` a hollow's site may say what its theme's recipe otherwise says:

| Field | What it does |
| --- | --- |
| `room_kinds` | how often each kind of room comes (`nook`, `chamber`, `hall`, `pillared`, `cavern`) |
| `keeper` | the kind of its last room |
| `passage_kinds` | how often each kind of passage comes (`tunnel`, `gallery`, `squeeze`, `rift`) |
| `tall` | how much higher its rooms are than usual |

What burns in it and how its air looks stands in `data/looks/dungeons/hollow_lights.json`, one entry
for each hollow. See them all with `calibration/gnollcrag` (`WARREN_ID=<id> GNOLL_ROOMS=1`).

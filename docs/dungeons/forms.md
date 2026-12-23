# How a place is built

Arnd (2026-12-23): most dungeons looked alike, the same walls, the same kinds of
rooms. Every place therefore says how it is built, and no two places say the same.
Without a word a room is a rounded cave and a passage a rounded arch.

`build` stands on a warren (`data/dungeons/*.json`), on a delve (`delves.json`) or on a
hollow (`hollows.json`), and holds for the whole place:

```json
"build": {
  "room": { "plan": "box", "roof": "barrel", "spring": 0.45,
            "aisles": { "width_m": 4, "height_m": 5, "every_m": 6, "pier_m": 2 } },
  "way":  { "section": "square" },
  "rock": { "kind": "dressed", "bed_m": 1.2, "joint_m": 2.4, "wear": 0.05 }
}
```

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
| `section` | `vault`, `square`, `barrel`, `lancet`, `trapeze`, `steps`, `round`, `cleft` |
| `rock.kind` | `bedded`, `columns`, `ice`, `earth`, `dressed` (`wear`: share of fallen blocks) |
| `rock.bed_m`, `joint_m`, `jut` | how thick the beds, how far apart the joints, how strongly it breaks |

A roof runs along the room's own z, so turn a hall with `yaw_deg`. For a hall of many square
pillars list them in the chamber's `pillars` (`[x, z, half_m]`, `x` and `z` as shares of its half
width and depth): in `dressed` rock they are square and stand floor to roof. Voxels are 1 m: a pier or a wall
thinner than 1.5 m is lost, and trim belongs to the dressing.

A `box` reaches further than a round room of the same size: keep 3 m of rock between its
corners and what it does not join.

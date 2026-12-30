# Excavating an irregular dungeon

[The Hollow Sun](../../data/dungeons/hollow_sun.json) uses the object form of
`pieces`. A regular list of raw pieces remains valid. Both load into the same
Warren, so collision, carving, map queries and encounters see the same space.

## Start with a section through the rock

Decide which spaces can see each other, which share a floor and which pass
over each other. In the Hollow Sun the dry inspection walk looks across the
clock hub, while the path into the flooded cistern crosses underneath it.
The two solar instruments share a vertical axis with 60 m between their floors.
Only the final ceremonial approach needs to feel straight and measured.

For a small delve, try one cavity with an elbow leading out of sight, a
narrow way back and one overlook. Cluster small cuts on the accessible side
of a seam. Leave some rock untouched. Give a side route a purpose, such as a
way around a patrol. Check both the view from the entrance and the way home.

## An example pieces object

```json
{
  "rooms": [
    {"id":"bench", "at":[0,8,0], "size":[10,7,5], "yaw_deg":30,
     "spurs":[{"end":[-13,12], "bend_m":4, "radius_m":4, "height_m":6}]},
    {"id":"sink", "at":[58,1,16], "size":[6,14,13]}
  ],
  "links": [
    {"from":"bench", "to":"sink", "bore":[5,7],
     "via":[[20,8],[32,5,12,10],[44,10,4,5]]}
  ]
}
```

- Room centres are world `[x, floor_y, z]` in metres. Sizes are local half
  width, full height and half depth. Pillars use the existing chamber format.
- A spur's end is a local offset in metres. The signed bend displaces its
  midpoint. Overlapping cuts taper into the rock. Use a link for a long
  passage, a change in elevation or a separate encounter room.
- Links get IDs such as `bench_to_sink` for wing membership. A bend takes
  world `[x,z]` or `[x,z,width,height]` to change the section along the way.
  `bore` gives the default full width and height. Optional `threshold`
  gives the section at the room centres. Keep bends outside both landings.
  The compiler measures the rotated walls along the exit directions and
  distributes the rise across the intervening length.
- Use `fixed` for raw daylight tunnels and other special cuts. Keep the final
  point of each entrance at its destination room centre. Retain the entrance
  IDs for saved discoveries.
- Fittings in the [look file](../../data/looks/dungeons/hollow_sun.json)
  take `at` in fractions of the core half extents. A value beyond one can
  reach into a spur. Check the floor and sightline there. Camps and patrols
  in `data/encounters/<place>.json` still need explicit positions and floor heights.

## Reuse and checks

The [delve generator](../../areas/src/dungeon/delves/vary.rs) uses the same
[spur builder](../../areas/src/dungeon/excavation.rs) on suitable rooms.
It checks each cut against passages, fixtures, roof height and adjacent rooms.
A rejected sweep falls back to a single bay. The delve graph still owns locks,
returns and required routes.

After reshaping a room, check all crossings in 3D. A valid grade alone cannot
detect a tunnel opening through the floor of a different ramp. Run
`cargo test -p solvane_areas --lib dungeon:: -- --include-ignored` and
`cargo test -p solvane_game --lib dungeon::landmarks:: -- --include-ignored`.
The latter walks the dressed paths, patrols and entrances. Use the
[calibration](../../calibration/hollow_sun/reference/README.md) with
`09_high_walk` and `10_clock_floor` to see the wheel from both levels.

# The Sea-Cliff Roosts

**Harpies nest in the sea cliff, and those who robbed the nests still hang there on their ropes.** The twist: a crier screams, and
the next pair comes. Stop her before she has finished, or fight four.

Level 7 to 10, for one player. White cliffs about 2,000 m south and a little east of Millwright's Crossing: the egg-gatherers' stair
leads down from the yard at (-560, 1689). A second door, on the beach, opens from the inside.

## The place

| Room | What it is |
| --- | --- |
| `egg_landing` | One harpy, the packing tables, and the gatherers' rule cut in the wall. The first lesson: harpies, and they have been robbed |
| `window_gallery` | Windows over the surf. The way forks here: down to the floor of the great roost, or along the windows |
| `ledge_way` | The first roped skeleton (from normal), and a string of egg shells across the way |
| the ledge | Seven metres over the floor of the great roost, two to four metres wide, a rope for a handrail where it still stands. This is the way on. Wing Buffet throws people off it, and they land in the nests |
| `great_roost` | The harpies' home, on the floor below. Nobody has to go there |
| `net_way` | The net, its line on a cleat beside it, and two harpies behind it |
| `matriarchs_bowl` | Mother Skerry, under the open sky |
| `surf_stair`, `tide_cave` | From the roost's floor down to the crabs, Old Pincher and the beach door |

Two rings: windows, ledge, down into the roost and back up by `roost_way`; and roost, surf stair, the hidden stair, the bowl, the
net and the ledge. Until now the net opened by a capstan 80 m away in the tide cave.

## Who lives here

Crew `sc_sisters`, Skerry's Sisters (`data/encounters/sea_cliff_roosts.json`). `calls` is on: the scream of one brings the others.

- **Two** at home on the floor of the roost (the crier from high).
- **The window pair** (always) walks from the roost along the windows and out on the ledge. **The landing pair** (from normal) goes up
  to the egg landing. **The surf pair** (high) goes down the surf stair. Each is a crier and a harpy.
- From 21 to 23:30 everybody is at home.
- **A chalk crier** (family `harpy_crier`) casts *Cry for the Rest* for 2.4 seconds: it raises the crew. She is thin and has little
  health. **A chalk harpy** (family `cliff_harpy`) buffets, stoops and rakes.

Four of the gatherers of 598 hang from the roof on their ropes, dead, and come down when somebody passes
([hangs.md](hangs.md), "On a rope"). They belong to nobody.

## What is hidden

- **The counting room** (`roost_counting_wall`, off the egg landing: footprints and a draught). Here they counted what they took. Its
  far end opens high over the ledge: one sees who is at home, and can drop to the ledge without passing the windows.
- **The eleventh man's stair** (`roost_eleventh_wall`, on the surf stair: scratches and a draught). The history says the crew of eleven
  were let go. One went back for his button. His hide leads on up to a painted sail behind Mother Skerry's nest, past the net.
- In the open or nearly: a chalk plug with six painted eggs, a false bottom, scratches by the pool, the egg shells on a string, and a
  hat on the third ledge.

## Not played yet

Nobody has played it. In the simulator every class wins nine of ten ordinary fights in at least 80 % of the tries; the two harpies
behind the net are close for a shadowknight (78 %). Worth watching: how often people are thrown off the ledge, whether that is fun
the third time, and whether one hears the crier in time to stop her.

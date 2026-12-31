# The Copper Lode

**Armoured beasts that eat metal live in the mine.** The twist: they come out of the walls. Stones rattle and dust trickles for four
seconds before one breaks through.

Level 4 to 6, for one player. In `brambleford_vale`, the mouth at (843, -1798).

## The place

| Room | What it is |
| --- | --- |
| `room_0`, the loading floor | Rails with bites in them, an ore cart with half a side missing, two young borers. The first loose wall is here |
| `room_1`, the long stope | The tall old gallery. A borer and a young one. From here a bored tunnel runs down to the lair |
| `room_2`, the singing seam | One borer, and the wonder `copper_lode_singing_seam` |
| `room_3`, the far stope | Home of the borers that walk about. From here the other bored tunnel goes down |
| `fork` | A round hole where three tunnels meet. Everything past it was dug by jaws, not by picks |
| `room_4`, the lair | Old Greenback, 12 m below the galleries, on what was too hard to eat |
| `strong_room` | Hidden. Keel Nine-Nails and everything the borers have not found yet |
| `old_drift` | Hidden. The gallery the miners walled up, with five of them behind it |

Two rings: the old galleries, and the two bored tunnels that both end in the lair.

## Who lives here

- **Lode borers** (`lode_borer`, `lode_borer_young`; family `borer`): *Gnaw Metal* takes 18 % of your armour for ten seconds.
- **Old Greenback** spits verdigris (2 s, one can step out of it). Below two thirds of his health he rears up and falls on
  whatever is within 6 m (3 s of warning).
- **Crew `the_copper_lode_room_3`:** one pair walks the long gallery, from normal density a second one the way to the singing
  seam, at high density a third one the bored tunnel.
- **Loose walls:** two at low density (loading floor, long gallery), four at normal, six at high. A nest in the side tunnel from normal.
- **Keel Nine-Nails** is always at home now, in the strong room.

## What is hidden

- **The strong room** (`lode_nail_wall`, in the tunnel past the fork: a clean joint and a line of light). A ledge behind it looks
  down on the lair, 5.6 m up: one sees Greenback before he sees anybody, and can jump down beside him.
- **The walled-up drift** (`lode_drift_wall`, on the way to the west stope: a clean joint and a draught). The miners shut five of
  their own in when the knocking began. It is also a short cut round the long stope, out through `lode_drift_back`.
- **A loose stone** in the far stope, with what the foreman kept for himself.

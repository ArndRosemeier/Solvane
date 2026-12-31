# Briarjaw Hollow

**A wolf pack dens under the briars.** The twist: the pack comes home in pairs while one is inside, and one hears them howl
before they come.

Level 3, for one player. In `brambleford_vale`, west of Brambleford, the mouth at (238, -1206), the bolt hole at (92, -1064).

## The place

| Room | What it is |
| --- | --- |
| the briar mouth | Canes as thick as a leg close over it like jaws, with wool on the thorns. The warden's board says to count them |
| `room_0`, the gnawing floor | The first fight: one young wolf over sheep bones. It says who lives here |
| `room_1`, the rub | Roots that carry the roof, rubbed bright at a wolf's shoulder. The old Den alpha lies here, on the straight way |
| `room_2`, the lantern-cap hall | Nobody: a place to rest between fights (wonder `briarjaw_lantern_cap_fall`) |
| `whelping_den` | Two pups and the wolf that minds them. The other way to the great den, round the alpha |
| `room_3`, the great den | Grey Latch on nineteen winters of fleece |
| `bolt_hole` | The pack's back door, up on the hill to the south-west: it comes out behind Grey Latch |

Two rings: mouth, rub, great den, nursery; and over the land from one mouth to the other.

## The pack

Crew `briarjaw_hollow_guardian` (`data/encounters/briarjaw_hollow.json`), `calls: true`.

- **Grey Latch** is always at home. *Off Your Feet* is a slow bite one can step out of. Below half his health he howls (*Call Them
  Home*, 2.6 s, can be interrupted): that raises the den's alarm, and whoever of the pack still lives comes.
- **The fold pair** (always; one wolf at low density) goes out by the briar mouth, so it can come in behind a visitor.
- **The hill pair** (from normal) goes out by the bolt hole. **The nursery pair** (high) walks the inner ring.
- From 11 to 13:30 everybody sleeps at home.

So the good plan is to meet the pairs on the way in, one by one, and Grey Latch last, when nobody is left to hear him.

## What is hidden

- **The warden's hide** (`briarjaw_hide_wall`, in the lantern-cap hall: small boot prints and scrapes on the floor). O. Fernsby
  counted the pack for nineteen years from a ledge five metres above the great den. From there one sees who is at home, and can drop
  in beside Grey Latch. The last page of the book says why nobody sits there now.
- **The root cellar** (`briarjaw_cellar_wall`, east of the rub: a clean joint and a draught). A halfling hid apples and honey from
  the tithe-man behind a plastered wall. Its stair has fallen in.
- **The bolt hole** itself, for whoever follows a howl over the hill.
- In the open: a pedlar's sack the pack dragged home.

## Not played yet

Nobody has played it. Worth watching: whether the howl leaves enough time, whether the drop from the hide feels good, and whether
the way round by the nursery is found.

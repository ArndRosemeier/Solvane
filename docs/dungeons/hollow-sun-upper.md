# The Hollow Sun: the arcade and the court

**Scavengers are breaking the brass out of a sun temple, and its guards have woken up.** The twist: the guards look like statues until
somebody comes near.

Levels 5 to 13, for one player. West of Brambleford: the Pickers' Gate (-160, -1050) leads into the arcade (5 to 9), the Watch Gate
(-160, -1300) into the court (10 to 13). [The three parts below](hollow-sun-lower.md) have a page of their own.

## The arcade: Nix's gang

The great dial in the False Dawn had twelve hours of brass in its floor. Eleven beds are empty; the last still has a wedge and a bar under it.

Nix sits in the Tinker Court and his pickers walk from there, always two together: round the dial, at normal density also over the
sorting floor, at high density also round by the scrap loft. When a pair is lost the others keep to their rounds. The alarm, the calls
and the density are the shared [crews](crews.md). The rats, sparks and slimes in the side rooms have nothing to do with them.

## The court: which one is alive?

| Room | What stands there |
| --- | --- |
| Vespers, the first behind the gate | One living guard in a row of dead ones, an empty base, and a warden's word on the wall: look at the eye |
| Glass Watch | Two rows with a living one in each; at high density a third by the way to the captain. A skeleton in the middle still walks its watch |
| Broken Lens | One among broken ones |
| Barracks | One against the wall between the beds, from normal density up |
| Captain's hall | Dead ones only. Meret is enough |

How that works in every place: [statues.md](statues.md).

## What is hidden

- **The Eleven Hours** (`sun_kiln_back`, in the cold kiln): Nix's own room. All eleven hours lean against its walls. A second way
  leaves it, a bolt-hole that comes out in the scrap loft (`sun_bolt_hole`): so one gets from the loft to the Tinker Court behind the gang's back, or out again.
- **The apprentices' room** (`sun_apprentice_wall`, in the lamp rest): four bunks, their heights cut into the wall, and the sun clock
  they built for themselves.
- **The watch's own way** (`sun_watch_door` in the sentry's room, `sun_captain_door` behind Meret): round the Glass Watch, past the bench
  where the relief should have come.
- **The masons' yard** (`sun_mason_wall`, in the Broken Lens; footprints lead out of the wall): three guards still in their blocks, eyes
  that were never set, and one guard that was finished.

## In the code

`game/src/dungeon/landmarks/hollow_sun.rs` builds the hours and the four hidden rooms. The guard is AssetGenerator's
`tools/props/sun_guard.py`. The script that laid the rooms, rows and rounds is in the project's files (`dungeons/hollow_sun/sun.py`);
it asks the carved cave where the walls are, because a room's `size` does not say: passages and spurs widen it.
Concept pictures: [calibration](../../calibration/hollow_sun/concept/upper/README.md).

Old saves: every camp keeps its id. `sun_tinker_court` is now the home of the crew; `sun_sorting` is gone, its pickers walk a round.

## Not played yet

Nobody has played it. Worth watching: whether the living eye is seen from far enough, and whether anybody finds the back of the kiln.

# Dungeons beyond the starter hollows

[Playable work and open questions](https://github.com/ArndRosemeier/Solvane/issues/372) · [Claude's proposals](missing-dungeons-ideas-claude-opus-5.5.md) · [Neon's proposals](../dungeon_ideas_neon_gemini.md)

The two proposals are snapshots. Check the world and encounter data before adopting names, levels, locations or drops. In particular, the starter routes changed in [0.383](https://github.com/ArndRosemeier/Solvane/pull/436).

## Old Mariner's Barrow

Both proposals bring the player to a ship burial in the Suncoast Downs between the starter caves and Gnollcrag. The tomb is a short solo expedition for levels 6-9. The field and interior share a site. See the [four concept views](../../calibration/old_mariners_barrow/concept/README.md) and [paint-over](../../calibration/old_mariners_barrow/reference/README.md).

**The promise at the door.** You see a high wooden prow and three lamps through a grille. By the time you stand beside those lamps you should recognize the doorway from the other side. Claude's ship with lit ribs supplies a destination. Neon's grille and barred return let you measure the journey against it.

1. From the cairn, head north toward the light at the cut into the third mound (`540, 970`). Keep the two other mounds intact. Leave the first landing quiet so you can look through the bars before anything pulls.
2. At the fork, choose the dry chalk shelf or the shorter passage through the skeleton patrol. The shelf is slower but lets a solo player avoid that patrol. At night a grave-wisp can draw you off the shelf toward an optional find. Never put a required key on a night spawn.
3. Rejoin at the boarding stair. Face a distinct tomb keeper here, Bosun Haldrick. Keep a clear retreat down the steps. On the deck, a lever within reach opens the grille from the far side. Put the reward beside the lamps, out of reach from the entrance. Leave the long route open too.

## Placement and checks

- The [map](../../data/world/veridia/map.json) landmark and [field](../../data/world/veridia/pockets.json) both center on `[550, 1000]`. That is the cairn. The third mound provides the cover needed by the ship. The original surveyed positions are in the ignored barrow_survey test. Preserve discovery, grass cover, the cairn and the surface path. A blanket exclusion or a second entrance through the cairn would destroy the site.
- Keep [Sir Aldric](../../data/world/veridia/rares.json) in his outdoor camp. The [grave-wisp](../../data/bestiary.json) is nocturnal. Bosun Haldrick guarantees gear and offers Haldrick's Tide Ring on the first kill. The shared reliquary contains the Mariner's Sounding Lead. Keep mandatory progress independent of time and rare rolls.
- Extend the existing [delve planner](../../areas/src/dungeon/delves.rs) for the ship burial. ShipBurial anchors the hull to the goal chamber. Give the carved space, fixtures, camps, collision and minimap one shared plan. Reuse the host's barred return and shared loot handling. Prepare the hull off the frame thread.
- Prove that a player cannot take the reward or release the return through the bars. Walk both paths in both directions, including after a wipe. Check floor support, camera clearance beneath ribs, a second player joining late, and save and reload before and after the lever. Compare the four camera views against paint-overs before judging the art.

## Thornwall Estate

The haunted garden estate west of the Wayfarer's Rest (levels 12-20) has its grounds, camps, Captain Rook and both Wonders built. See [thornwall.md](thornwall.md) for the plan, what is still to build, and how to shoot it.

## After the ship

[Saint Veyn's route study](saint-veyn.md) follows Blight Road to the gate. It covers the four wings, a measured first circuit through the quarantine cloister, the concept views and the missing gameplay support. The next step is a walkable blockout.

For [the Pale Conclave](https://github.com/ArndRosemeier/Solvane/issues/387) prototype the view from the drowned seawall toward the astrolabe and a dry retreat before committing to a whole underwater wing. Both need their own references and route tests.

# Map landmarks

The seven named places of the Veridia map that had nothing built (marker hunt 2026-12-14):
Lighthouse of Solarius, Sheared Spire, Shattered Pillar of Korrath, Iron Quarantine Wall,
Three-Arches Toll Bridge, Griffin Crags, Old Mariner's Barrow.

- `concept/`: step 0, free concept views from the bible text (Meta Muse, text only).
- `shots/`: frames from the `continent` scene (Solvane 0.395, cloud lavapipe, 1376x768, hour 15.5).
- `reference/`: paint-overs of those frames (Meta Muse `meta/muse-image`, `--ref` the frame of the
  same name; prompt "Repaint this same frame, same camera, keep every shape and its place, as the
  FINISHED game art: <place description>" plus the chapter 05 art direction).

## Shoot

```
SOLVANE_MUTE=1 CONT_VIEW=shot_list CONT_HERO_FRAMES=40 CONT_HOUR=15.5 \
CONT_SHOTS="-2700,-180,6,-2750,-250,6;-1150,1985,4,-1150,1900,20;4295,-1455,3,4250,-1500,14;2898,880,3,2850,850,7;1674,-557,5,1718,-547,6;1670,-475,3,1692,-500,6;2700,-1700,4,2650,-1650,8;556,1012,1.7,550,1000,1.5" \
python3 ../Engine/tools/verify.py continent --manifest-path Cargo.toml --width 1376 --height 768 \
  --frames 320 --shots 38,78,118,158,198,238,278,318
```

`CONT_SHOTS` is a list of cameras `eye x,z,height over ground, look x,z,height over ground`.
Needs a 12 GB swap in the cloud (see `calibration/pockets/shots/README.md`); ~10 min.

## Work list (frame against paint-over)

- Lighthouse: the lantern should glow by day too; rocks, kelp and tide wrack along the shore and the mole.
- Sheared Spire: the cut face should read as glassy, faintly violet (a see-through/custom material on the cut).
- Korrath: fine in shape; more chips and rubble round the plinth.
- Quarantine Wall: darker, mossier wall; an iron portcullis in the gate; bigger brazier fires; banners,
  plague signs and debris on the road.
- Three-Arches: darker weathered stone, ivy and moss on the arches, cutwaters at the piers.
- Toll: a toll barrier pole, cobbles at the bridge end, a lantern.
- Griffin Crags: grey granite tors (the pocket's tor parts read red), a bigger eyrie.
- Old Mariner's Barrow: the lintel stands near the mound top; the interior belongs to the barrow dungeon
  proposal (`calibration/old_mariners_barrow`).

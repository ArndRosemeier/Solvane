# Emberweb Rift

Level 5, near Grom-Vash. Fire spiders hatch along a hot cleft. Three silk gatherers went in; what became of them can be
read on the way.

```
              the gatherers' hide ···· back way ····.
                    :                               :
                 larder                             :
                    |                               :
 mouth ── porch ── the cleft ═══════ red veil ── the kiln
             |       ( ledge, 6 m up )
            loom ───────┘
             :
        tally store            ── open   ··· behind a false wall
```

- **The cleft** is one room of 62 m, seen whole from its mouth. A crack of melt runs down its floor (`landmarks/ember.rs`,
  `fissure::seam`: it only glows). Where the crack bursts into a star, it throws fire: those four are vents.
- **Eggs** are nests (`data/encounters/emberweb_rift.json`): three at the lowest monster density, seven at the highest. They
  hatch one spiderling after another until they are broken, from afar too.
- **The ledge** round the cleft is reached from the Cinder-Loom. A pair walks it. From up there one looks down on every egg.
- **Red silk is the queen's**, grey silk the brood's: the red veil across the narrow end, the funnel over her kiln. She
  swells and glows for 2.6 s before she lets the heat out. The veil gives way to three blows.
- **Two false walls.** Boot prints that end at the wall of the larder lead to the gatherers' hide, and from there a crawl
  comes out behind the queen, past a string of tins they hung as an alarm. A draught in the loom leads to where they kept their count.

`cargo run --release -p solvane_areas --example warren_plan emberweb_rift 142.35 3290 3356 -2505 -2438` prints the floor.
Pictures: `WARREN_ID=emberweb_rift GNOLL_VIEW=tour:cleft,kiln,larder` in `calibration/gnollcrag`.

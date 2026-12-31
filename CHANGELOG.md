# Changelog

The version is in `VERSION`. It starts at 0.001 and goes up by exactly 0.001 with every merge to `main`.
A branch writes its entry on top under the heading `## next`; `tools/merge.py` gives it its number and date.

## next

- At night a light gives its owner away: camps with a fire and whoever carries a lantern are noticed from about 90 m, by sharp eyes from farther off.
- Camp fires glow in the night air, so that you see them from far over the land.
- Sea fog is now really thick: you see about 95 m into it, hills stand out of it and valleys fill.
- The steam vents at Penny Springs stand on knee-high cones of crusted stone, stained yellow and rust, on bare wet ground.
- Foul yellow gas seeps out of a crack beside the Last Shift. It lies low over the ground and chokes whoever stands in it, enemies too.
- For makers: vents of the open land can be `gas`, and the continent calibration shows vents (`CONT_VENTS`).

## 1.306 (2026-12-31)

- For makers: the walk through a region also leads through mountains, up to 45 degrees where there is no easier ground (Aurora Peaks), and its rides are really on a horse.

## 1.305 (2026-12-31)

- Birds tell you things in the open land. Where they circle, something lies dead: a hunter's kill, or the losers of a fight. You see them from far off.
- Now and then a pack is found at its kill, one of them with its head down in it.
- Run through a wood or a meadow and birds burst out of it now and then. Groups nearby look that way and notice you from farther off, so walking is quieter. Birds that rise
  where you are not tell you that somebody walks there.
- Near Cinderwick the cartels' road guards sometimes fight robbers beside the road.
- A wild boar that is killed falls over. It used to stay on its feet.
- For makers: `birds` in a region's file, and [docs/overland/beasts.md](docs/overland/beasts.md).

## 1.304 (2026-12-31)

- For makers: `"lantern": true` in a camp's recipe (`data/areas/camps/<id>.json`) gives its first one a lantern that burns at night, like the guards on the roads.

## 1.303 (2026-12-31)

- Most roads have guards now, all over the continent: the Valenport Guard, the Yeomanry, the Shire-Wardens, the Pineward Rangers, the Merchant Guild, the Iron-Tusk Clans, the Dawnwardens and eleven more walk their own roads in pairs, a few levels above the land beside it. The old patrols of five regions are part of this.
- At night one of each pair has a lantern at the belt, so one sees them coming.
- Where a road changes hands stands a signpost that says whose it is, each way, and at some places their banners.
- What roams the wild goes on its rounds beside a guarded road, no longer across it.
- Now and then one comes upon a pair in a fight with raiders, or dead on the road. Rare, and never at the same place.
- For makers: `data/world/veridia/roads.json` has it all (`guards`, `sign`, `foes`, `trouble`).

## 1.302 (2026-12-31)

- The largest beasts are felt before they are seen: near Old Bellows the ground shakes with every step from about 120 m, his steps are heard, and birds close to him fly up.
- For makers: `treads` in `data/sounds.json` gives one creature a step of its own, and `shakes_m` how far away its step still shakes the view.

## 1.301 (2026-12-31)

- For makers: the walk through a region (`tools/region_walk.py`) steps off a ledge instead of stopping there, which had kept it out of most regions; whoever stands before one in thick fog is no fault, and who is about to leave is not counted.

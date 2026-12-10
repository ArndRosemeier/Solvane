# Magic planes: the rift while casting

All magic comes from other planes (world_bible/01). While a spell with a cast time is cast, a
torn rift opens beside the caster onto a small pocket world of that spell's plane, alive inside,
and shuts when the spell goes off, is stopped or the caster dies. Everyone's casts open one
(players and mobs); the nearest two to the camera are drawn.

- **Data:** `data/planes.json`. A spell's plane: its ability override, else heal (`orchard`),
  else its damage type, else hex (a spell at a foe without damage, `labyrinth`), else ward (on
  self, `stone`). Eleven planes: flame, tide, gale, stone, astral, orrery (ley-arcana), sun,
  orchard (healing), bough (the wild), labyrinth (shadow, the mind), ossuary (death). Each says
  its backdrop glow, stone, vein colour, piece kind, flow (river, beams or none), motes and rim.
- **Size:** scale = `size[0] + size[1] * power`, power from `data/fx.json` (1 at level 1 to 4 at
  60): a level 60 spell's rift is about 1.5 times a level 1 one.
- **See-through:** `opacity` [centre, edge]: strong at the tear, clear in the middle, so the
  target stays in sight; the rift also stands to the caster's side, not between caster and target.
- **Engine:** each plane is a named space (no sky, no ground) built once behind the loading
  screen: a dome, pieces in the 20 degree cone the rift shows, materials shared by every plane
  (colours in the vertices), motes in that space. Each drawn slot owns one view-only portal per
  plane, made at load, so a cast only switches a portal on (`World::set_portal_enabled`, no
  renderer rebuild since Engine 0.248) and moves the openings. A lamp and a few motes spill the
  plane's light into the world.
- **Schools:** magic schools are back as a concept (Arnd, 2026-12-10), nothing is built on them yet.
- **Code:** `game/src/rifts.rs` (`Rifts::build`, `on_event`, `update`); calibration scene
  `calibration/rifts` with concepts, paint-overs and the work list.

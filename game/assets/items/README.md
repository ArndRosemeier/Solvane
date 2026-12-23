# Held items: weapons, shields, bard instruments

Every `.glb` here is made by us. No third-party model, scan or texture is in them, so they carry
no licence of their own beyond this repository's.

- `weapon_<model>_t<tier>.glb`: 32 weapons and shields, each in six metals of its own design:
  1 Frontier Iron, 2 Veridian Steel, 3 Bel-Khaz Deep-Iron, 4 Solkara Obsidian-Bronze,
  5 Stoneborn Runesteel, 6 Star-Ash Damascus. Made from drawings (2026-12-23) by
  `tools/items/drawn/`: about 3000 triangles and one 512 px map set each.
- `instrument_<kind>_t<tier>.glb`: lute, wind flute, drum, brass horn (the bard's item bases),
  lyre and fiddle (props for inn bards), in two tiers. From numbers: AssetGenerator
  `tools/weapons/instruments.py`, packed by `tools/items/ship_weapons.py`.

`data/looks/items.json` maps each item base to a model. Each model has the common
`held.tiers_built` plus its own optional `extra_tiers`. The game selects the closest
available tier, preferring the lower one on ties.

A weapon has two materials on the same maps, `metal` and `grip`. The game puts an enchantment's
sheen only on parts whose maps are mostly metal. Never name a material after wood, bark or a trunk:
Engine then draws its own wood grain over the painted map.

Empty nodes (marks) say how a thing is held: `grip` and `grip2` (hands; +Y up the handle, +Z the
leading edge, `extras.thickness` in metres), `sheath`, `tip`, `tip2`, `nock`, `strap`, and on
instruments `mouth` (flute, horn) or `chin` (fiddle): the player's head frame while playing
(+Y the player's up, +Z the way they face). A bow's `string`, the drum's `beater` and the
fiddle's `bow` are their own mesh node; the beater's and the bow's `grip` is on them.

## Make one again, or a new one

See [tools/items/drawn](../../../tools/items/drawn/README.md). After a model changes, paint its
icon again with `tools/icons/render_item_icons.py`.

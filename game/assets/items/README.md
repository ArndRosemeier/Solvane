# Held items: weapons, shields, bard instruments

Every `.glb` here is made by us from numbers: AssetGenerator `prop.assembly` specs
(`assets/specs/weapon_*.json` from `tools/weapons/kit.py`, `instrument_*.json` from
`tools/weapons/instruments.py`), shapes and baked materials alike. No third-party model, scan
or texture is in them, so they carry no licence of their own beyond this repository's.

- `weapon_<model>_t<tier>.glb`: 32 weapons and shields in two material tiers.
- `instrument_<kind>_t<tier>.glb`: lute, wind flute, drum, brass horn (the bard's item bases),
  lyre and fiddle (props for inn bards), in two tiers.

Which item base uses which model: `data/looks/items.json`. The files are copied here, with
lighter textures (JPEG, 1024 px), by `tools/items/ship_weapons.py <AssetGenerator>/assets/out`.

Empty nodes (marks) say how a thing is held: `grip` and `grip2` (hands; +Y up the handle, +Z the
leading edge, `extras.thickness` in metres), `sheath`, `tip`, `tip2`, `nock`, `strap`, and on
instruments `mouth` (flute, horn) or `chin` (fiddle): the player's head frame while playing
(+Y the player's up, +Z the way they face). A bow's `string`, the drum's `beater` and the
fiddle's `bow` are their own mesh node; the beater's and the bow's `grip` is on them.

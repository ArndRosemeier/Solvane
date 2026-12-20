# Held items: weapons, shields, bard instruments

Every `.glb` here is made by us from numbers: AssetGenerator `prop.assembly` specs
(`assets/specs/weapon_*.json` from `tools/weapons/kit.py`, `instrument_*.json` from
`tools/weapons/instruments.py`), shapes and baked materials alike. No third-party model, scan
or texture is in them, so they carry no licence of their own beyond this repository's.

- `weapon_<model>_t<tier>.glb`: 32 weapons and shields in two material tiers.
  The short sword, longsword, greatsword, hand axe, warhammer and kite shield
  also have Bel-Khaz Deep-Iron models at tier 3.
- `instrument_<kind>_t<tier>.glb`: lute, wind flute, drum, brass horn (the bard's item bases),
  lyre and fiddle (props for inn bards), in two tiers.

`data/looks/items.json` maps each item base to a model. Each model has the common
`held.tiers_built` plus its own optional `extra_tiers`. The game selects the closest
available tier, preferring the lower one on ties. The shipping script packs JPEG
textures at up to 512 px by default. Older tier 1 and 2 files can contain 1024 px maps.

Empty nodes (marks) say how a thing is held: `grip` and `grip2` (hands; +Y up the handle, +Z the
leading edge, `extras.thickness` in metres), `sheath`, `tip`, `tip2`, `nock`, `strap`, and on
instruments `mouth` (flute, horn) or `chin` (fiddle): the player's head frame while playing
(+Y the player's up, +Z the way they face). A bow's `string`, the drum's `beater` and the
fiddle's `bow` are their own mesh node; the beater's and the bow's `grip` is on them.

## Rebuild Bel-Khaz Deep-Iron

Run from the Solvane root. Set `AG` to an absolute AssetGenerator checkout
(tested with `b4903f44e8db67d8103506707a85e3e0a1b12786`) and `BLENDER_PYTHON`
to its Python interpreter with bpy and manifold3d. The recipes reuse the kit's grip,
sheath and tip frames. Inspect the sheets under `$AG/assets/out/look` before shipping.

```bash
set -e
specs=$(mktemp -d)
python3 tools/items/deep_iron.py "$AG" "$specs"
for spec in "$specs"/weapon_*_t3.json; do
    (cd "$AG" && "$BLENDER_PYTHON" tools/ag.py generate "$spec" --no-preview)
done
python3 tools/items/ship_weapons.py "$AG/assets/out" --tier 3
```

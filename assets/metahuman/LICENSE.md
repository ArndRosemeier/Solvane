# Epic Games MetaHuman content

**Everything in this folder contains Epic Games MetaHuman content** and is used under the
MetaHuman licence: <https://www.metahuman.com/license>. MetaHuman is free to use in any
engine for anyone under the Unreal Engine revenue threshold; above it the Unreal Engine
standard terms apply. Epic Games owns the MetaHuman assets; this folder holds characters
made from them with MetaHuman Creator (Unreal Engine 5.8) and converted for Solvane by
Actors ([ArndRosemeier/Actors](https://github.com/ArndRosemeier/Actors),
`apps/viewer/scripts/mh-export.mjs`).

- `actors-player.glb`: the default player (spec: `actors-player.spec.json`).
- `peoples/<people>-<f|m>/`: the ten peoples' base bodies (`character.glb`, `look.json` with
  the face sliders, colours and hair list), their hair (`hair/`, MetaHuman grooms as cards)
  and the garments fitted to each body (`garments/`). `features.bin`: how the heads of other
  MetaHuman Creator characters differ from the base's.
- `skins/`: MetaHuman skin scans at 512 texels, brought to one tone (`tools/skins/build.py`).
- `garments/`: the garments fitted to `actors-player.glb` (see `garments/README.md`).

The garments are Actors wardrobe items (patterns from MakeHuman's CC0 assets) fitted to the
MetaHuman bodies, so they are shipped under the same MetaHuman terms as the bodies they
fit.

These files are not under Solvane's own licence. Use them only as the MetaHuman licence
allows.

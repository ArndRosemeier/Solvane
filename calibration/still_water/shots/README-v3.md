# Still water shots v3 (PyrionDesktop, 2026-12-16)

Branch `claude/project-thread-0qrvfs` at 416d6cfa, Engine 0.365 (5f81bf3) **plus one local,
unpushed Engine fix**: at 5f81bf3 every run panics at start-up with
`Shader 'water-under-shader' parsing error: no definition in scope for identifier: scene_light`
(`engine/src/render/water_gpu.rs`: `sky_seen` in `COMMON_WGSL` calls `scene_light()`, which is
defined only in `SURFACE_WGSL`). For these shots `scene_light()` was moved into `COMMON_WGSL`.

Verify runs: release, 240 frames, 1920x1080, `--shots 120,239`, muted,
`SOLVANE_DEMO=0 SOLVANE_SHOT=landscape SOLVANE_CLIPS=off`, scratch saves and options.

| Name | `SOLVANE_AT` | Note |
| --- | --- | --- |
| saltwick-e | `-1989.2,9.9,-519.0,90` | Saltwick Cut `room_2` (the salt pool), west of the pool, facing east. The asked spot `-1965.7,11.4,-508.9` has no dungeon floor (between chambers). |
| saltwick-w | `-1979.2,9.9,-519.0,270` | `room_2`, east of the pool, facing west (asked spot `-1957.7,...` has no floor either). |
| penny-n | `-1800,3119,180` | as asked |
| penny-s | `-1801,3100,0` | as asked |

Pool centre computed from `wonders.rs` (`room.map([0.08, 0.05])`): about `-1984.7, -519.0`,
radius 3.6 m.

Files: `v3-NAME-120.png`, `v3-NAME-239.png`, `v3-NAME-last.png` (screenshot.png),
`v3-NAME-report.json`, `v3-NAME-hitch.log`.

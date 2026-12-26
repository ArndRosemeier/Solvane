# The Great Shaft of Bel-Khaz

For the full game, use **Dungeons → Bel-Khaz · Ore Gantry** and climb the freight tunnel. [Section drawing](section.svg) · [Player route and technical plan](../../docs/dungeons/bel-khaz-implementation.md) · [Cameras](../../data/looks/dungeons/sunken_forge_of_bel_khaz.json)

## Reproduce the views

Run from the Solvane root. The default example isolates the machine, water and lamps. Frames 5, 11, 17, 23 and 29 show the gantry, boarding threshold, inspection view, crusher gallery and return turn.

```sh
ENGINE_VERIFY=/tmp/bel-khaz ENGINE_VERIFY_FRAMES=30 ENGINE_VERIFY_SHOTS=5,11,17,23,29 \
  cargo run -p solvane_game --example great_shaft
```

Set one of these variables before starting the example.

| Variable | View |
| --- | --- |
| `SOLVANE_FORGE_WINGS=1` | Same frame numbers for the scales, mill, pressure line, furnace and heart. Loads the dungeon fittings, lights and a local cut of the voxel terrain for each view. These studies omit the party, live encounters and surrounding overworld. |
| `SOLVANE_FORGE_ROOMS=moat,slag,canal,tap` | With the wings: these of the looks' `views` instead, six frames each. The walls and floors are the game's own linings, streamed as in the game. |
| `SOLVANE_SHAFT_TOUR=1` | The four inspection cameras repeat every 16 seconds while the chain runs at game speed. |
| `SOLVANE_SHAFT_RIDE=1` | Eye height on passenger cage zero. Add `SOLVANE_SHAFT_LAP_FRAMES=320` to fit a complete circuit into 320 frames. Only the hoist clock accelerates. |
| `SOLVANE_SHAFT_PROBE=1` | Without a GPU, move from outside the site to the gantry and back twice. Each stop samples 1,800 updates. The probe checks live entity and physics body counts after installation and retirement. |

For a stationary control, repeat the default camera run with `SOLVANE_SHAFT_STATIC=1`. Keep resolution and frame count identical. Use `ENGINE_CPU_TRACE=1` to record timings. Run `cargo test -p solvane_game --lib hoist -- --include-ignored` for the support and party checks, and `cargo test -p solvane_game --test server_world bel_khaz_udp -- --ignored` for a loopback visit.

## Engine captures

[Crusher gallery](shots/crusher.png) and [inspection view](shots/inspection.png) show the original two-stop machine on Engine 0.448, Vulkan, 1280×720. Use the inspection view to check deck alignment and the crusher view to read the signals at eye level.

Engine 0.449 on Vulkan, 1280×720, High with TAA, captured the [regulator](shots/regulator.png), [Furnace Four](shots/furnace.png) and [Thorek’s hammer](shots/anvil.png). The cave cut uses the game’s limestone texture at 512 pixels. The regulator repeats in the mill and pressure line. Check whether it is easy to tell these rooms apart on a first visit.

## Checks on the three-stop layout

- The support test uses a physical walker for the complete circuit. The greatest measured displacement from the chain was 4 cm. The separate rider camera samples the moving deck directly. It shows the full 114.4 s flight in 20 s at 16 fps with the 320-frame setting.
- The UDP loopback test joins through the real server, polls every fourth tick, leaves with a held gate, then joins during descent. It checks the dry spawn and the guest’s view of the protected deck. Run the entire `server_world` test binary to cover the standalone server too.
- Two near visits with the headless probe each installed 76 drawable entities and 52 bodies. Each departure took both counts back to zero. This mode skips the app’s end-of-frame texture sweep. For texture counts, use `SOLVANE_SHAFT_PROBE=render` with `ENGINE_VERIFY_FRAMES=18` and an `ENGINE_VERIFY` output directory. This second check mounts the machine synchronously, then uses the normal retirement path and compares resources on frames 4, 8, 12 and 16.
- For human review, start at the foot of the Ore Trace without directions. Try the signals in both directions, miss a stop with a companion, wipe beyond Furnace Four and walk back from the entrance. Check route recognition, the seal reward and the return to dry ground. Test two actual PCs under delay and packet loss. Loopback and automated movement do not settle these questions.

### Performance review

Measured on Linux using Engine 0.449, Vulkan llvmpipe and an optimized development build. The 60-frame fixed camera sequence ran at 512×288 with the machine held still and then with moving cages. The two runs kept the same camera cuts. Excluding the first five frames for startup gave these results.

| Metric | Stationary | Moving |
| --- | ---: | ---: |
| Median wall frame on the software GPU | 556.8 ms | 603.9 ms |
| Median main-thread update CPU time | 0.2 ms | 0.2 ms |
| Multi-draw count per frame | 37 | 37 |
| Mesh creations / rebuilds per frame | 0 / 0 | 0 / 0 |
| Transforms touched per frame | 0 | 71 |

These are isolated machine measurements. The software renderer spends most of its time in submission. A single pair of runs cannot predict frame rate or establish the cost on a player’s GPU. On the rendered retirement check, frames 4 and 12 each had 76 entities, 52 bodies and 35 textures. Frames 8 and 16 had zero of all three. No GPU memory counter was available.

The cold probe originally measured 69.9 ms in the worst installation call. With `ENGINE_LOG_PIPELINES=1`, 57.1 ms of that was waterfall shader validation. The covered world load now registers the shared material before play. The foundry and the moving cages still build only on approach.

In the follow-up run the covered call took 51.3 ms. Elapsed time until ready includes the background job. Installation is the longest individual call to `Shaft::sync` during that wait.

| Visit | Elapsed until ready | Installation | Steady sync p95 | Retirement |
| --- | ---: | ---: | ---: | ---: |
| First | 1.08 s | 19.8 ms | 13.2 µs | 3.70 ms |
| Return | 182 ms | 1.65 ms | 8.31 µs | 3.75 ms |

Distant sync measured 0.08 µs at p95. Process resident memory in this headless probe was 24 MiB before the first visit and 48 then 41 MiB after each departure. That includes reusable allocations and texture data pending the renderer’s sweep. Check a full game trace on hardware for the first upload, real frame time and VRAM use. A 19.8 ms first installation can still miss a frame at 60 Hz.

## Art studies

Both pictures are generated studies made with OpenAI image generation during the blockout. They are separate from the rendered game.

- [Concept triptych](concept/gantry.png). Prompt summary — three game views of a vast circular subterranean stone drum in Ironspine. Two open iron cages, tall chain, enormous waterwheel, turquoise glacial waterfall, molten iron 36 m below. Dark indigo, brass fans, lit work bays and amber and blue signals. Read the hanging cages against the far wall, expose the return turn and use human-sized railings to establish scale.
- [Crusher paint-over](reference/crusher.png). Prompt summary — repaint the initial Engine frame 23 at the same camera. Keep the two open doors, amber and blue chevrons, bronze wheel and circular drum. Replace the repeated church windows with industrial galleries, furnace grilles and brass machinery. Add rivets, bevels and a gilded fan motif. The follow-up pass alternates kilns, valves and lit bays, adds bracing, picks out the ironwork and carries the fan onto the gates.

Review the cold water against the hot return, legibility of closed freight and open passenger gates, rail continuity on the stairs, and the contrast on the wheel from the lower station. The next visual pass should compare full dungeon lighting, a player silhouette and steam density at both landings.

## Lava

The slag canals of Furnaces Two to Four and the moat round Thorek’s anvil are `lava` in the [dungeon file](../../data/dungeons/sunken_forge_of_bel_khaz.json): a line, a width, the lip it pours from and the bridges over it. The bed is cut by `areas/src/dungeon/melt.rs`, dressed by `game/src/dungeon/landmarks/melt.rs`, and `game/src/dungeon/embers.rs` adds sparks and haze. The melt is the volcano’s own shader. Furnace One is cold on purpose.

The example also lays the hall’s fire vents (`game/src/dungeon/delves/fissure.rs`) and shows them burning, smouldering and about to burst, one phase per room in turn.

```sh
SOLVANE_FORGE_WINGS=1 SOLVANE_FORGE_ROOMS=heart,moat,slag,canal,tap,furnace ENGINE_VERIFY=/tmp/lava \
  ENGINE_VERIFY_FRAMES=36 ENGINE_VERIFY_SHOTS=5,11,17,23,29,35 cargo run --release -p solvane_game --example great_shaft
```

- Concepts, drawn by Meta Muse from words alone: [the anvil island](concept/lava-anvil.jpg), [a slag canal along a wall](concept/lava-canal.jpg), [a stream from an iron lip](concept/lava-fall.jpg). Each prompt began “In-game screenshot of a realistic high-end fantasy RPG, third-person game camera at eye height, worn dwarven masonry, oiled dark stone, cast iron and bronze, no text, no HUD, no characters.” What they teach: broad orange melt between black crusts instead of thin yellow cracks, a low kerb bound in iron, bridges with railings, and light from the lava on floor, walls and haze.
- [Paint-over of the moat](reference/lava-moat.jpg) by the same model, over our frame: “Repaint this same frame, same camera, keep every shape in its place … black crust plates with broad orange melt between them, embers, a warm haze, soot, chipped worn stone.”
- Ours, with the game’s own grade and eye: [the moat](shots/lava-moat.jpg), [Furnace Four pouring](shots/lava-slag.jpg), [Furnace Three’s canal](shots/lava-canal.jpg). Judge the glow only with that grade: without it the same melt looks far too dull.

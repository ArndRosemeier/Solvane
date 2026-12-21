# The Great Shaft of Bel-Khaz

Use the game’s **Dungeons → Bel-Khaz · Ore Gantry** destination for the approach from Ironspine. The example runs the same hoist, waterfall and lamps in isolation. It omits the surrounding voxel cave, dungeon exposure and people.

```sh
ENGINE_VERIFY=/tmp/bel-khaz ENGINE_VERIFY_FRAMES=30 ENGINE_VERIFY_SHOTS=5,11,17,23,29 \
  cargo run -p solvane_game --example great_shaft
```

For a continuous run at game speed use `SOLVANE_SHAFT_TOUR=1 cargo run -p solvane_game --example great_shaft`. The cameras repeat every 16 seconds while the chain keeps running. For a clip use `ENGINE_FIXED_DT=0.0625` and capture frames 1–256 at 16 fps.

Frames 5, 11, 17, 23 and 29 show the gantry, boarding threshold, inspection view, lower rail and return turn. Positions are in [the dungeon look](../../data/looks/dungeons/sunken_forge_of_bel_khaz.json). For physical tests run `cargo test -p solvane_game --lib hoist -- --include-ignored`. The travel tests use the actual walker and installed colliders. The terrain survey builds Veridia separately.

## Engine captures

[Crusher gallery](shots/crusher.png) and [inspection view](shots/inspection.png) were rendered with Engine 0.448 on Vulkan at 1280×720. Use the inspection view to check deck alignment from above and the crusher view to see whether the signals read at eye level.

## Art studies

Both pictures are generated studies made with OpenAI image generation during the blockout. They are separate from the rendered game.

- [Concept triptych](concept/gantry.png). Prompt summary — three game views of a vast circular subterranean stone drum in Ironspine. Two open iron cages, tall chain, enormous waterwheel, turquoise glacial waterfall, molten iron 36 m below. Dark indigo, brass fans, lit work bays and amber and blue signals. Read the hanging cages against the far wall, expose the return turn and use human-sized railings to establish scale.
- [Crusher paint-over](reference/crusher.png). Prompt summary — repaint the initial Engine frame 23 at the same camera. Keep the two open doors, amber and blue chevrons, bronze wheel and circular drum. Replace the repeated church windows with industrial galleries, furnace grilles and brass machinery. Add rivets, bevels and a gilded fan motif. The follow-up pass alternates kilns, valves and lit bays, adds bracing, picks out the ironwork and carries the fan onto the gates.

Review the cold water against the hot return, legibility of closed freight and open passenger gates, rail continuity on the stairs, and the contrast on the wheel from the lower station. The next visual pass should compare full dungeon lighting, a player silhouette and steam density at both landings.

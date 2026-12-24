# Rivers and brooks

What running water in Veridia should look like, and how to compare the game with it.
The land is made by `areas/src/continent/rivers.rs` (courses, channels, banks), the dressing along the
water by `game/src/land/streams.rs`, the water itself by Engine (`Water::set_inland`, example
`running_water`). Brooks are traced once by `game/examples/trace_brooks.rs` into
`data/world/veridia/brooks.json`.

## Concept views (`concept/`)

Drawn from the description alone, before any code (Muse, 2026-12-24). Every prompt ends with:

> In-engine screenshot of a high-end fantasy RPG, third-person game camera about three metres over the
> ground, no character, no interface, realistic, natural afternoon light, rich lush detail, not a painting.

| File | Subject |
| --- | --- |
| `brook_meadow` | a meadow brook 1 to 2 m wide between undercut banks, watercress, stones, a pool and a riffle |
| `brook_forest` | a steep forest brook of steps and pools between mossy boulders, a fallen log |
| `brook_ford` | a dirt road through a 3 m brook at a ford, stepping stones beside it |
| `brook_mouth` | a brook running into a river over a fan of gravel, reeds and willows |
| `river_lowland` | an amber lowland river 30 m wide: gravel bar, cut bank with roots, willows, backwater, wooded island |
| `river_rapids` | mountain rapids 8 m wide between ledges: green water, standing waves, foam streaks |

What they teach:

- The water is seldom the subject. The edge is: a dark wet rim, stones half in and half out, plants leaning over.
- The bed shows through almost everywhere under half a metre. Colour starts in the pools.
- A riffle and the pool below it differ in width, depth, sound and light within twenty metres.
- Foam lies in threads along the current and behind stones. It is never a rim round the water.
- Gravel lies on the inside of a bend, the cut bank stands on the outside.

## Paint-overs (`reference/`)

Our own frames of 2026-12-24 repainted by Muse ("Repaint this same frame, same camera, keep every shape,
tree, bank and the course of the water where they are. Make it an in-engine screenshot of a high-end
fantasy RPG, realistic, natural light, rich detail, not a painting, no text, no character.") with the
subject added: `meadow_brook` (clear and shallow over pebbles, ripples along the current, small mossy
stones trailing foam, wet dark margins), `forest_brook` (small riffles and foam threads between grey
stones, ferns leaning over) and `valen_gorge` (fast and green, standing waves, foam streaks, broken
ledges, scree).

## Shooting it

The `continent` scene with a list of cameras, `x,y,z,x,y,z;...` (eye, then the point looked at; y is
metres over the ground), 24 frames each. About 5 minutes to load and 1.5 a view without a graphics card:

```sh
CONT_VIEW=shot_list CONT_HERO_FRAMES=24 CONT_SHOTS="815.1,-1931.7,2.4,833.1,-1927.7,0.2;987.2,-2401.4,2.4,974.4,-2389.2,0.2;7931.7,-198.5,2.4,7927.2,-180.0,0.2;794.7,-2433.8,2.4,837.0,-2404.6,0.2;1461.8,-678.6,2.4,1404.1,-631.2,0.2;1520.0,-704.7,2.4,1499.4,-671.5,0.2;-1863.4,-743.3,2.4,-1918.5,-688.3,0.2" \
  python3 ../Engine/tools/verify.py continent --manifest-path Cargo.toml --frames 168 --shots 24,48,72,96,120,144,168
```

In order: a meadow brook, a steep brook, a forest brook, the Valen's gorge, the Valen with an island, a
brook's mouth under willows, the wide lower Valen. For the water alone, Engine's `running_water` example
takes a minute (`RUNNING_WATER_VIEW=riffle|rapids|pool|brook`).

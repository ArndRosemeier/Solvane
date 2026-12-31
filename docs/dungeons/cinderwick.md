# Cinderwick Under-Vaults (levels 28 to 40)

The Red-Sail corsairs hold a harbour under the harbour, and its drowned crew wants it back. **The drowned lie in the water. It foams first, then they get up.**

[Vertical routes](verticality.md) · [Original proposal](cinderwick-under-vaults-plan-neon.md) · [Survey](../../data/dungeons/cinderwick_under_vaults.json) · [Who lives there](../../data/encounters/cinderwick_under_vaults.json) · [Cameras and mill](../../data/looks/dungeons/cinderwick_under_vaults.json). Reworked on 2026-12-31.

| Entrance | World X, Z | First opposition |
| --- | --- | --- |
| Cinderwick · Bilge Grate | −1325, 3470 | a level 28 cutthroat, and an arm with a cutlass that sticks out of the water |
| Cinderwick · Smugglers’ Sea-Arch | −1175, 3580 | a level 33 pair with a lookout |

Use **Teleport into a dungeon** in the cheat window or approach the headland east of the Brass Quays. Both entrances count as Cinderwick for the rogue’s relic hunt.

## How it plays

- **The first room says it all:** one corsair on the dry side, one drowned sailor in the water, and a chalk sign at the mouth: IF IT FOAMS, STEP BACK.
- **The drowned** are nests with the source `floater` ([nests](nests.md)): the water foams while somebody stands too near, which leaves time to step back or strike first. One struck down while it lies there never gets up. They lie only in the bilge pools (`pools`), so dry floor is safe. More of them at normal and high density.
- **Two sides** ([SPINE, Dungeons](../SPINE.md#dungeons)): corsairs and the drowned crew hate each other, and they fight in the bow room. Hurt one side only, and the other leaves you alone until you lose its patience.
- **One crew** ([crews](crews.md)), the Prize Crew at the eastern winch, with pairs over the high wire and through the goods way. The lookouts of the smokehouse and the customs house `warn` it.
- **Tibb Dryhand** in the counting room buys from the corsairs, from the drowned and from you.
- **Captain Marlowe** at −69 m has his mate, his gunner and his ship’s boy in the water round him. They get up when he does.

## The way down

From the **Bilge Grate**, follow the lamp oil through the upper locks or go down to the counting room. Both ways lead to the shaft, which has three ways across at different heights.

* **High walk, −13 m.** Cross east. The northern passage goes down through the ballast room to the Tide-Clock Automaton on the shaft floor at −44 m. A service tunnel rises from there to the clutch.
* **Chain walk, −28 m.** The gate of the tide clutch is wound up by the wheel beside it, and the mill’s upper wheel stands still while it is open. Cross west and turn south towards the sail loft.
* **Sail loft, −20 m.** The crew’s pair crosses above the dock. The **Sea-Arch** route joins at the eastern winch by way of the smokehouse and customs.

Cross the **brig** at −31 m, where Bilge-Baron Skrixx holds the deck. From the bow, the slipway goes down through the pump house into the brine under the keel. The marble works form a loop: the coin steps lead to Captain Marlowe, the tollgate climbs to a drain, and the dry return opens there as a shortcut back to the chain walk.

![Routes through the tide mill, the brig and the flooded vault](cinderwick.svg)

## What is hidden

| What | Where | What it gives |
| --- | --- | --- |
| Tibb’s dry way | west wall of the counting room, and by the ship’s stern | from the first rooms straight to the brig, past the shaft and the loft, and back |
| The lamp oil | the upper locks | six weeks of the harbour’s stolen oil |
| The listener’s cell | the ballast room, a seam in the bronze | a horn that comes up out of the deep, and a tally that stops in the middle of a five |
| The reef lights | behind the smoke rack | the lanterns that called the ships onto the reef, and the pilot’s coat |
| The dry room | the stair below the coin steps, sealed from outside | a table laid for eight who paid for a dry place, twice |
| Small ones | the till and the contraband (false bottoms), the gauges and the pawl room (loose plates), the bow room (writing), the goods way (a tripwire) | |

## How it is built

- The horn, the reef lights, the oil and the table are in `game/src/dungeon/landmarks/harbour.rs`; beds, chairs and crates are `places` in the looks file.
- Every way that leaves a pool climbs a sill first, or the water runs down the stairs. Walls, stones and chests need dry floor.
- The floater’s body: `tools/creatures/floater.py`.
- Pictures: `WARREN_ID=cinderwick_under_vaults GNOLL_VIEW=tour:sieve,lamps,reef,horn,supper,counting,bow,ledgers` in the `gnollcrag` scene. It shows no humanoids.

## Building another crossing

The tunnel defines the space and wing. A level `crossings` entry provides the floor. Set `kind` to `gantry` or `brig` for one deck, or `hollow_root` with `depth_m` for two. Extend the endpoints into supported rock. The footprint supplies floor queries for patrols and blocks sight between decks. The art pass uses the same dimensions for planks, rails and collision. The entrance style in the looks file is independent of the crossings.

The mill reuses the Bel-Khaz wheel. Its prepared meshes turn on the host clock near the player. The upper wheel reads the same latch as the gate. The walkway is fixed, so changing the clutch cannot drop someone mid-crossing. The two pools use the shared still-water system.

The first version uses existing creature rigs and equipment. The proposal’s distant pressure line to Auntie’s Acre, changes to the harbour and additional faction quests remain separate ideas.

## Surfaces and views

[Mill](../../calibration/cinderwick/shots/mill.png) · [Loft](../../calibration/cinderwick/shots/loft.png) · [Deck](../../calibration/cinderwick/shots/deck.png) · [Keel](../../calibration/cinderwick/shots/keel.png) · [Capture instructions](../../calibration/cinderwick/shots/README.md)

Coastal dungeon fixtures can reuse the [salt finishes](../../game/src/dungeon/weather.rs) for oak, canvas and metal. The preparation worker derives each layer once from the existing material maps. Larger marks follow the object itself, including the worn track across planks, the old waterline and the damp masonry courses.

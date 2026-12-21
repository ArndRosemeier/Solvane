# Cinderwick Under-Vaults

[Vertical routes](verticality.md) · [Original proposal](cinderwick-under-vaults-plan-neon.md) · [Survey](../../data/dungeons/cinderwick_under_vaults.json) · [Cameras and mill](../../data/looks/dungeons/cinderwick_under_vaults.json)

## Finding the wreck

Use **Teleport into a dungeon** in the cheat window or approach the headland east of the Brass Quays. Both entrances count as Cinderwick for the rogue’s relic hunt. The two sites in the original proposal fell below sea level on the generated coast.

| Entrance | World X, Z | First opposition |
| --- | --- | --- |
| Cinderwick · Bilge Grate | −1325, 3470 | Level 28 clockwork arachnid |
| Cinderwick · Smugglers’ Sea-Arch | −1175, 3580 | Level 33 Red-Sail cutthroat |

From the **Bilge Grate**, either follow the lamp oil through the upper locks or descend to the counting room. Both ways lead to the high walk. Watch the spider cross before stepping out. The same shaft has three ways across at different heights.

* **High walk, −13 m.** Cross east. Beyond the far end, the longer northern passage descends through the ballast room to the Tide-Clock Automaton on the shaft floor at −44 m. A service tunnel rises from there to the clutch.
* **Chain walk, −28 m.** Follow the ratchet passage on the east side to the sump. Release the pawl and open the gate to stop the upper wheel and gain access to the chain walk. Cross west and turn south towards the sail loft. A narrower salvage tunnel reaches the other end of the loft without needing the clutch.
* **Sail loft, −20 m.** The patrol crosses above the dock. From either end take the outside passage down to the ship. The **Sea-Arch** route joins at the eastern winch by way of the smokehouse and customs.

Cross the **brig** at −31 m. Bilge-Baron Skrixx holds the deck. Check the captain’s cabin at the stern for the false beacon orders. From the bow, take the slipway down through the pump house. Step into the brine and look up. You are now 23 m below the deck, with the keel overhead.

The older marble works form a loop. The coin steps lead to Captain Marlowe at −69 m. Beyond the captain, the tollgate climbs to a drain. Open the dry return here for a shortcut back to the western end of the chain walk. The broken seal leads straight back under the ship. Both levers are shared by the party.

![Routes through the tide mill, the brig and the flooded vault](cinderwick.svg)

## Building another crossing

The tunnel defines the space and wing. A level `crossings` entry provides the floor. Set `kind` to `gantry` or `brig` for one deck, or `hollow_root` with `depth_m` for two. Extend the endpoints into supported rock. The footprint supplies floor queries for patrols and blocks sight between decks. The art pass uses the same dimensions for planks, rails and collision. The entrance style in the looks file is independent of the crossings.

The mill reuses the Bel-Khaz wheel. Its prepared meshes turn on the host clock near the player. The upper wheel reads the same latch as the gate. The walkway is fixed, so changing the clutch cannot drop someone mid-crossing. The two pools use the shared still-water system.

The first version uses existing creature rigs and equipment. The proposal’s distant pressure line to Auntie’s Acre, changes to the harbour and additional faction quests remain separate ideas.

## Surfaces and views

[Mill](../../calibration/cinderwick/shots/mill.png) · [Loft](../../calibration/cinderwick/shots/loft.png) · [Deck](../../calibration/cinderwick/shots/deck.png) · [Keel](../../calibration/cinderwick/shots/keel.png) · [Capture instructions](../../calibration/cinderwick/shots/README.md)

Coastal dungeon fixtures can reuse the [salt finishes](../../game/src/dungeon/weather.rs) for oak, canvas and metal. The preparation worker derives each layer once from the existing material maps. Larger marks follow the object itself, including the worn track across planks, the old waterline and the damp masonry courses.

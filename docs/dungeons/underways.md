# The Underways

**Cinderwick’s great starter dungeon · Design brief · 21 December 2026**

[New player experience](../NEW_PLAYER_EXPERIENCE.md) · [Existing Under-Vaults](cinderwick.md) · [Vertical routes](verticality.md) · [Excavation](excavation.md) · [Cinderwick and the Brass Coast](../BRASS_COAST.md)

> “Dropped a copper down there forty years ago. Still waiting for the splash.”
>
> — An elderly goblin fishing through the market grate

**Agreed direction.** Give the shared starting town a huge, permanent dungeon with several entrances. The first expedition should be a delight at level 3. People still have reasons to come back in their twenties. Friends can learn the geography and give each other directions. The place must work for a solo character of any calling.

**In the game.** Start at the market grate. The [survey](underways-survey.md) describes the six entrances, nine districts and the return from the flood works. See the [walk](../TESTING.md#underways-walk) for the route, shared mechanisms and outstanding visual checks.

The original brief below describes the design target. The early outing stands on its own. Later districts use fixed pools and dry paths. The room, secret, resident and quest counts at the end are estimates for planning. Count actual content from the [Warren](../../data/dungeons/underways.json) and [quest book](../../data/world/veridia/quests.json).

## What the player sees twice

At level 3, a shore crab drags a wheel of cheese through a hole in the brickwork. Follow it. Beyond the bricks is a white marble parapet, worn smooth by hands much larger than yours. The lantern picks out a few feet of stone. Beyond it, far below the roofs and falling water, **one window burns in a dark tower**. A little figure passes in front of it. There is no stair down from here.

At level 22, climb the tower from a buried street. Look up through the lit window. There is the broken parapet, the wedge of daylight from the drain and, every so often, the silhouette of a crab.

Both views occupy the same space. The player can answer “Where am I?” from either end. Every district owes the player a smaller moment like this.

## Why there is a city down here

When a Cinderwick drain collapses, the Cartels charge for a replacement a little higher up. A flooded workshop becomes a cellar. Its roof becomes a street. A generation later the same street is an excellent foundation for another street. The town has risen for centuries.

The goblins inherited more than an awkward drainage problem. Their earliest pumps tapped the waterways of a buried Concord trading city. That fits the [history of goblin salvage and subterranean trade](../../world_bible/01_cosmology_pantheon_and_history.md). The buried city itself is new fiction. Let the player reconstruct it from toll marks, street lamps, water gauges and progressively older repairs.

The mystery driving the descent is simple. **Who still lights the window?** Proposed answer — the last keeper of a flood-warning station has been signalling the surface every night. A brass shutter sticks on the second stroke. From above it looks like a lamp. Repairing the signal makes a warning bell ring in the market for the first time in living memory. The keeper can finally show the player what the warning means.

## A section through the island

Connections below are walkable in both directions unless marked as a shortcut. This is a route sketch. Survey the actual coast and rock before choosing positions or depths.

```text
     Market grate                                      Inn cellar
          |                                                |
     Crooked Drains ===== flood chamber ========== Forgotten Cellars
          |  \                                            /   |
          |   broken parapet . . . sightline . . .       /    |
          |                                      .      /     |
Aqueduct--Lanterncap Wood ------ cooling flumes --.--- Rustworks--Factory
              |                                  .       |
              +----------- Below Market --------- . ------+----Well
                             |                   .       |
Sea cave ---- Blackwater ----+---- spillway ----- . -- Inverted Towers
                    |                            .       |
               old ferry stairs             lit window   |
                    +--------------------- Buried City --+
                                               |
                                     Heart of the Machine
```

The Below Market is the inhabited crossroads. The quiet path through it and the louder route along the flumes give the party different approaches. The ferry stairs and the towers reach opposite ends of the same ancient boulevard. A maintained towpath follows the lake for travellers who cannot swim. The window is a sightline only.

| District | First opposition | What changes the way you play | What brings you back |
|---|---|---|---|
| Crooked Drains | 3–5 | Read the water marks, pick a lone scavenger, discover who stole the cheese. | A shelf above the intake and the broken parapet. |
| Forgotten Cellars | 4–7 | Listen for a patrol through the floorboards. Choose the cooper’s loft or the wine run. | Unbar the inn hatch from below. A familiar floor is suddenly a ceiling. |
| Lanterncap Wood | 6–10 | [Reworked](underways_lanterncap.md): puffballs that blind friend and foe under tree-sized luminous caps. The Gillmother calls her young. | One rare bloom opens beside the vent when the works run. |
| Rustworks | 8–12 | Machines walk rounds and wait in stalls. Break the alarm bell before you fight in its hall. [How it plays](underways_rustworks.md) | Restart a freight route back to the cellars. Three hidden rooms, one of them a way past two halls. |
| Below Market | 10–14 | Halfpenny Row belongs to the Dues. Stop the crier's whistle, or the next door opens. Decide whose water claim to support. [How it plays](underways_below_market.md) | A safe inn, merchants, gossip, a bargain with the cartographer and a possible earned bind. |
| Blackwater | 12–16 | Cross an underground lake on a jetty while something large swims beneath it. [Its own page](underways_blackwater.md). | Look over the lake from a net loft behind a painted wall. |
| Inverted Towers | 15–19 | Three towers hang upside down on chains over a lake, and stone watchmen push whoever has no lease off the walks. See [the towers](underways_inverted_towers.md). | Lower a stair to the market’s far side. Two stairs lead back up from the lake. |
| Buried City | 18–23 | Three canals rise over their quays every few minutes, and the drowned watch gets up. Cross the bridges, or go below at low water. Find the keeper. [How it plays](underways_buried_city.md). | Restore the warning, open a municipal passage and revisit the first balcony from below. |
| Heart of the Machine | 22–26 | The flood engine defends itself: hatches hear a fight and send menders out. [How it plays](underways_heart.md) | A changed surface landmark and an explanation of what lies farther east. |

These are fixed population bands. An experienced adventurer passing the cheese stall should feel how far they have come. Stronger enemies stay behind recognisable boundaries. A long sightline never joins two fights through several floors of rock.

### Six ways in

| Surface entrance | Arrival | Reading the risk from outside |
|---|---|---|
| Market storm drain | Crooked Drains, 3 | Cheese tracks, the fisherman and a broad stair with daylight behind you. |
| Inn cellar | Forgotten Cellars, 4 | Casks stamped with the inn’s mark. Unbar the hatch on the first return, then use it both ways. |
| Broken aqueduct outside town | Lanterncap Wood, 6 | Luminous caps grow through a breach. A dry ledge looks onto the first pack. |
| Abandoned factory | Rustworks, 8 | A tag board without a tag, and one boiler hand walking its round far down the inspection walk. |
| Farm well | Below Market outskirts, 11 | A bell rope, an occupied landing and a warning scratched into the windlass. |
| Sea cave | Blackwater, 14 | A swim to a lit shelf. Air, a place to turn back and a visible way out before combat. |

Never put an aggressive pack on a transition, climb end or first place to breathe. Put a readable foe or wreckage beyond the threshold, with room to inspect and retreat. From every district provide a dry, ordinary way back to daylight. Every shortcut must work from both ends once opened. A person arriving by a later entrance can learn where it leads without accepting the market quest.

## The first expedition

**The Great Cheese Robbery** should make a group laugh, give a solo player a small victory and leave both with an unanswered question. Aim for a satisfying first return in 10–15 minutes from the grate. Time is a playtest question.

1. **The missing wheel.** A cheesemonger blames the rats. A wheel rolls down a slope against the flow of water. Little claw marks and a trail of cutlery lead through the grate. Anyone can follow. The quest supplies a reason to care and a person to tell afterwards.
2. **The split channel.** One scavenger feeds alone. Two more quarrel over a spoon farther in. A dry ledge offers range, a narrow arch limits the approach and a side drain avoids the pair. Place pulls far enough apart to make the choice real under the actual social and help rules. Give the first useful class opportunity here. See [the class briefs](../NEW_PLAYER_EXPERIENCE.md#fourteen-first-lessons).
3. **The flood chamber.** Three stone islands, two brass sluices, one high maintenance walk. Water stains, a rising float and a clatter of empty buckets announce the surge. Show the first surge from safety. A valve exposes the cheese trail. A slower high path stays open. A mistake sweeps the beginner onto a recovery shelf. Prototype with a fixed pool and moving grates before committing to changing water levels.
4. **His Majesty of the Spoons.** A rat king in a wedding-ring crown sits on a throne of stolen cutlery. His court props up a cracked culvert with cheese wheels. Pulling out the missing wheel starts a leak. Bring a cooper’s bung from the loft, bargain over the crown, or fight through the guard and secure the outlet. Recover the goods by any route. A character who kills the court before talking can still read the repair marks and finish.
5. **The broken wall.** A second set of water marks appears in white marble, impossibly high above the current channel. Follow one trail past a missing brick to the parapet and the window. Keep this discovery optional. A journal sketch should preserve what the character saw and leave the way down unresolved.
6. **The familiar song.** Follow the innkeeper’s song through the floorboards. Lift the bar. The party comes up beside the ale barrels. The innkeeper recognises the crown or the cooper’s stamp. At the market, let the cheesemonger offer a practical reward and change the stall to reflect the outcome.

**The escaped apprentice** is a separate optional hunt. An alchemist has enlarged a domestic snail to the size of a carriage. It plates its head, paints a line of slime, then withdraws before lunging along that line. A broken barrel demonstrates the attack. Circle to the soft flank, lure it into a salt spill or wait in the dry recess for it to turn. A solo melee fighter must have time to answer. Reuse the warning shape later on a Rustworks piston where the floor is less forgiving.

## Life, secrets and consequences

The Below Market has its own interests. A dwarven engineer wants the flumes running. The mushroom growers rely on the overflow. The inn buys lamp oil from a suspiciously respectable necromancer. A blind cartographer knows the tunnels by the notes of their drainpipes. One adventurer has spent thirty years looking for a door the player may already have passed.

Give each resident a useful transaction, lead or consequence. A choice about the flumes can open a different stall or change a price. Keep the buyer, inn, way out and any bound character’s safe landing available to both sides. Let people tell conflicting stories about the keeper.

| First clue | Later understanding | Payoff |
|---|---|---|
| Wet footprints vanish beneath a grate. | The underside is visible from a dry overflow pipe. | A hidden strongbox and a short way back. |
| A brass shelf gleams above the intake. | Springheel changes an ordinary jump. A party member can lower a ladder from above. | A surveyor’s alcove and a second, unmarked opportunity in the flumes. |
| Three statues hold different numbers of fingers above water. | Read them in the order of the old procession. | A lock behind a functioning shop. |
| A skeleton carries an undelivered letter. | Its addressee is still alive in the Below Market. | A personal story, a contact and directions to a door without a handle. |
| A shadow moves behind an iron grille. | The lake drains past the other side. | A voluntary hunt with a retreat route. |

Make the place worth remembering even without a completion counter. Use the existing [treasure rules](../../systems/TREASURE_PLAN.md). A genuine treasure chest includes enchanted equipment. Mundane supplies and story objects can sit in ordinary containers. A shared, emptied cache must never deny a late guest their quest, clue or escape. Class powers, rare gear and swimming can reveal optional routes. Every required objective has a route on foot with ordinary equipment.

## Wall and floor finishes

The drains of the Underways and the Under-Vaults share `"lining": "cinderwick_drains"`.
Every other district has a stone and rooms of its own (`lining` and `build` on its wing, see
[how a place is built](forms.md)).
The wall courses use weathered ashlar at 3 metres per tile. The paving
uses smaller limestone setts at 2.4 metres per tile. Both keep their
joints aligned with `plain` tiling and use the existing cave dampness.

To give another built dungeon a finish, name its `lining` in the dungeon
file and define `walls` and `floors` in the biome’s `ground.paint.linings`
table. Each takes a texture set and `tile_m`. See
[`suncoast_downs.json`](../../data/areas/biomes/suncoast_downs.json) and
[`ground_tiling.json`](../../data/looks/ground_tiling.json).
The finish applies to carved terrain inside the dungeon’s bounds. It
does not change the shape of the passage, collision or placed props.
Omit `lining` for natural cave rock. Engine supports 256 boxes, with
later boxes taking precedence where they overlap.

## Authoring and technical boundaries

- **Survey first.** Reserve the market, homes, inn, coast, roads, gate circle, Athenaeum and existing underground volumes. The [Under-Vaults](cinderwick.md) already occupy the eastern headland at levels 28–40, with the Bilge Grate and Sea-Arch. Keep their mill, brig, treasury and relic route distinct. Preserve Boiler Sink and the Lost Assay as independent level 3 and 6 outings. A late connection to the Under-Vaults is optional future work with a conspicuous change of danger and a retreat before the first pull.
- **Author the geography.** Fix the section, entrances, sightlines, important rooms, shortcuts, named encounters and clue locations. Give every district its own light, construction history, sound and silhouette. Start concept views and route review under the [scene quality bar](../SCENE_QUALITY.md) before blockout. Compare the ordinary approach, return, dark route and distant reveal as well as hero views.
- **Generate the detail.** Use seeded excavation and dressing for secondary chambers, branching drains, broken brick, mineral runs, fungus, pipes, worn stairs, litter and local packs. Keep seeds and landmarks stable across visits and co-op. Reserve the sightline and walking lanes before dressing. Give moving structures visible support and motive power.
- **One connected place.** Use the existing Warren mouths and wing labels, the same pieces for terrain, floor and map queries, and the [vertical traversal rules](verticality.md). Test stacked floors for collision, light leaks, camera clearance, aggro, sound and return directions. Keep a safe walk around any active machine.
- **One shared world.** The host owns shortcut latches, mechanisms, shared loot and encounter state. Characters keep personal discoveries and quest credit. A guest present for a solution can learn it. A later guest can inspect the resulting evidence. Rejoining, reloading or operating a valve from the other side must never strand a player, companion or corpse. Preserve an exit during a reset.
- **Budget the view.** Stream nearby populations using actual observer positions, including separated parties. A distant window can be a cheap light and silhouette. Seeing it must not wake a city. Prepare geometry, models and dressing on workers, then check traversal and returns on a real GPU, including the hitch log.

## Build order and scale

| Stage | Prove before expanding |
|---|---|
| Survey and concepts | The section fits the terrain. The first overlook and its reverse agree. The market entrance reads distinctly from the dangerous Bilge Grate. |
| Market to inn | One complete outing, two approaches, a working return, the optional snail and a convincing glimpse of the distant tower. A novice can finish unaided, a veteran can skip the lesson, and a friend can join partway through. |
| Two ways to the Below Market | Build the fungal and industrial approaches. Demonstrate a shortcut, an optional equipment secret, a safe settlement and a reason to revisit the opposite branch. |
| Lake, towers and buried streets | Reach the same boulevard by both routes. Players recognise the parapet from the window and can navigate back by landmarks. |
| Heart and return | Let the party resolve the warning and see a surface consequence. Verify all entrances, saves, reconnects, split groups and recovery after death before adding an eastern link. |

**Provisional scale.** Across nine districts, explore 6–10 entrances, 150–250 significant spaces, 20–30 landmarks, 30–50 named enemies, 9–12 major bosses, 25–40 friendly or neutral residents, 40–60 quests and at least 60 secrets. Test a vertical span of 200–300 metres against available rock, sea level, sightlines and streaming. Cut repeated rooms before cutting the long view or the second way home.

The most useful playtest happens on the surface. Ask the player to show a friend how to get back. Listen for the route they describe and what they still want to find.

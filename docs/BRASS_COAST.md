# Cinderwick and the Brass Coast

**Regional design brief · 22 December 2026 · Levels 1–8, with reasons to return at 20 and 30**

[First adventures](NEW_PLAYER_EXPERIENCE.md) · [The Underways](dungeons/underways.md) · [Under-Vaults](dungeons/cinderwick.md) · [Histories](../world_bible/07_histories_of_places.md) · [Scene quality](SCENE_QUALITY.md)

> “We both went looking for the book. You came back with a receipt. I came back with a house.”

Two friends meet at the inn after their first evening. One followed the beach hands through a dispute about a wreck. The other followed a shoal through a broken window and found someone living under the sea. Both can take the other back there by giving directions.

**Scope.** The Brass Coast is a working title for the region around the Brass Quays. Cinderwick remains the shared starting town. Keep the free gates, the two salvage claims, the Good Aunt and the existing dungeon entrances. Everything proposed below is an invitation. Players can leave straight away, take the gate stone back for training, or come in from the wrong end of a story. The [quest book](../data/world/veridia/quests.json) and [map](../data/world/veridia/map.json) record what is live.

### First playable outing

Talk to Rissa Brass at the Cinderwick market. Select **A Thoroughly Waterproof Contract** from her level 1 quests and choose **Take it**. Follow Salvage Road west, then south. Look east from the Good Aunt for the yellow buoy. Swim out on the surface, dive under the buoy and inspect the book inside the giant clam. You can also find it on your own. The clam keeps the book, each swimmer takes an impression and Rissa honours it even if you sign up afterwards. Ask Boro Rivet about the **valve** order to find out why the delivery address worries him.

The [first inlet](../game/src/shallows.rs) has two low living ridges with an open route to air, seagrass and three animated fish species. Each species shares eight swimming poses across three colours through Engine’s placement tint. See the [route and visual checks](TESTING.md#salvage-beach). The first contract works without joining the society or earning any gear.

## Playing the expansion

The expansion adds **40 optional quests** to the first dive. Twenty-four begin with residents around town. Sixteen follow the diving society, from the first bucket to a return visit after Keeper Orr’s repair. Both original salvage claims still work. You can find things before taking the corresponding jobs.

| Where to start | First quests | What to expect |
|---|---|---|
| Lix Shade and Bim Bright at the market | Lv 2 **An Acre of Shade** and **One Ray on Credit** | Two people rent out the same patch of shade. Take the dispute to auction. |
| Old Fenn at the harbour | Lv 2 **The Returning Catch** | Follow missing baskets, an unfinished song and the night boats at Contraband Cove. |
| Oona Fizz by the workshops | Lv 2 **What Goes Up** | A demonstration goes wrong. Follow the debris from the boiler to the cliffs and Last Shift. |
| Vela Velvet at the houses | Lv 3 **An Excellent Tenant** | Read the charcoal burner’s tablet and investigate some surprisingly industrious tenants. |
| Slip Plumb at the hall | Lv 3 **Number Twelve** | Find the old milepost and work out why the orchard is sinking. |
| Tilda Tin at the helmet shed | Lv 1 **Personal Atmospheric Reservation Vessel**, then Lv 2 **The Missing Third Member** | Learn to dive, find Pella and follow the brass line the crabs have been repairing. |

Each of the fourteen callings has a chance to resolve an outing by questioning a witness. Players can also finish the ordinary hunt. The [quest file](../data/world/veridia/quests.json) gives the precise requirements and return contacts.

### The dive route

![The society, red mast, kelp, bell and Blue Hole, original concept views](../calibration/outer_isle/concept/expedition.png)

1. **Salvage Beach.** Walk east from the Good Aunt towards the helmet shed. Tilda’s practice bucket is at the open front. The book buoy lies east of the shed. Look southeast for the red mast.
2. **Wreck Garden.** Dive to the nameplate. Pella’s furnished brass dome lies nine metres west. Enter the dome and watch your air gauge recover. Take her lease to Tilda, then visit Cora. The lead boots are south of the wreck.
3. **Kelp Forest.** Swim south from the wreck. The current pushes east through the reeds. Brace with Walk once you have the boots. Find the green lens, inspect the brass line and stop at the second dome for air.
4. **Drowned Quarter.** Follow the lit street south to the belfry. Its lanterns hold glowing jellies and anemones, for no flame burns under water. Two ruined houses, the stumps of the gate and a fallen consul of the Concord stand about it (`shallows/quarter/ruins.rs`); the doors are open to swim through, and the key lies in the western house. The broken toll gate 26 m east of the bell is where Mister Exact or a drowned tollkeeper still collects (`shallows/quarter/toll.rs`). Read the sign, take the bell impression and turn the mirror southwest of the chain. Talk to Boro, Tilda and Tivik. The optional predator hunts are east of the three main stops. Surface swimmers can pass over them.
5. **Blue Hole.** Choose **End of the Measuring Tape** with Old Fenn at level 8. Read the rim marker first. Refill your breath on the surface, swim 14 metres south and dive straight down to the blue lamp. The current here runs west. Tilda can turn the wick into a permanent regulator.
6. **Blackwater.** Choose **Return Fare Included** with Tilda at level 12. The brass ring six metres east and three metres south of the chain takes you to the dry eastern side of the net pier. Use the return ring to surface above the street. The ride is an explicit interaction. No new dungeon entrance replaces an existing one.
7. **A third stroke.** After the bell survey and **The Second Stroke**, choose **Who Pays the Bell Ringer?** with Tivik at level 21. Return to the pull and listen again. Everyone can study a repaired world, including a guest who arrived after the shutter was fixed.

The [five diving upgrades](../rules/src/quests/dives.rs) take effect on hand-in and stay with the character. They use completed quests, take no bag or equipment slots and travel to other waters. The bucket stretches a normal 30-second breath to 45 seconds. The boots and bladder each increase the relevant vertical speed by half. The window extends underwater inspection from 2 to 2.8 metres. The regulator and water-breathing magic both refill the gauge. The society’s spear is a joke about the hunting contract. Use your own weapon.

### A day in town

The [six events](../data/world/veridia/quay_rounds.json) leave sealed notes for late visitors. Keepers remain available at their usual posts. The inn’s bell, meal and toast reflect the current shift and the diner’s earlier choices.

| Local time | Look for |
|---|---|
| 05–08 | The first fish basket at the pier |
| 09–12 | Two leases for one awning in the market |
| 13–16 | A flotation trial by the winch |
| 17–20 | The supper list at the inn |
| 21–02 | Green flashes at Contraband Cove |
| Three hours after a sea squall | New wrack by the stranded boiler |

Look for fifteen small unmarked objects on the strand and below it, plus the six event traces. Eight new named encounters carry their own keepsakes. The [survey](../data/world/veridia/dives.json) contains spoilers. See [the concept notes](../calibration/outer_isle/concept/expedition.md) for the visual targets.

## Design brief and future ideas

The following sections preserve the wider design. The guide above describes the playable routes. A continuous underground swim, active inventory gadgets, a choice to bring Pella ashore, additional hideaways and a further expedition at level 30 remain ideas for later work.

![Existing concept for the Brass Quays, from the bridge to the beach](../calibration/outer_isle/concept/brass-quays.png)

## A town built on the last town

Cinderwick’s first workshops grew inside a wrecked Stoneborn siege engine. Later, the Concord kept a trading harbour below the goblin warrens. The surges of Year 0 drowned it. Today’s Cartels still auction anything the water gives back. Ask **why the modern quays follow the streets of a port nobody remembers surveying**. Who has been keeping those streets in repair?

Give the player three ways to investigate, each enjoyable on its own.

| Layer | Follow | What changes on a second visit |
|---|---|---|
| Streets and countryside | A suspended boiler, the smithy hammer, a procession of stamped crates | The auction, pub gossip and workers’ routines reflect whom you helped. |
| Below the streets | The cheese thief, the broken sill and a single amber window | From Keeper Orr’s tower, look up at the parapet where you first saw him. |
| Below the sea | Silver fish, a bell buoy and the roof of a flooded belfry | Look back along the submerged street. Its lamps point at the crane above the modern quay. |

The comedy belongs to people doing their jobs earnestly. The clerk who denies that the market is sinking has raised his desk on four bricks. Let the player notice. Leave the first view of the drowned street quiet.

## Give every road a destination

Survey these routes against the existing island before fixing positions. Keep the beach road, first lone crabs, trainers and safe retreat visible. Give each outing a landmark, a modest discovery and a reason to go farther.

| Outing | Landmark and first business | Beyond the obvious |
|---|---|---|
| Salvage Beach | The stranded boiler and the Good Aunt. Help the hands, hunt shore crabs or get your feet wet. | A loose plate, a rock pool and a tiny island reachable by swimming. |
| Farmland by Penny Springs | A windlass that turns by itself. Trace missing livestock to a subsiding field. | A second line of water marks inside the well hints at the Below Market. |
| Coastal cliffs | Follow a lighthouse beam to a disputed nest. | A smuggler’s path to Contraband Cove and a cave visible only from the water. |
| Woods | Follow charcoal smoke to an empty burner’s camp. | Fungi grow round a shrine in the outline of an old street. |
| Outer harbour | Track a crane load past warehouses towards Last Shift Works. | The same boiler changes hands five times without moving. Someone has removed the sixth receipt. |
| Old road | Meet a caravan at a ruined watchtower and deal with bandits. | The driver remembers a different coastline. A route on his map runs straight into the sea. |
| Underways | Follow Cora’s spoons from the market to the inn. | A white marble sill above an impossible drop, then a long way round to the other side. |

Leave room for things found without accepting work. Hide a chest behind a waterfall, a sailor’s last letter in a boot, a named giant crab, a ladder in an ordinary house, a night trader and a magical compass that points to the nearest unpaid invoice. A shimmer, silhouette, rumour or sound should make each find explainable. Leave most off the map. A required errand still gets clear directions, visible progress and an explicit return contact. Point the HUD at a known person or fixed place only when the next step is unambiguous.

## People worth returning to

| Resident | What they want | How paths cross |
|---|---|---|
| Rissa Brass, appraiser | Keep the scales honest and the queue moving. | The Cartel and the night crew each want the first look at a damaged manifest. Remember the player’s claim. |
| Boro Rivet, inspector | Prove his tide tables are right. | His prediction is correct. The water goes uphill anyway. Mili Tongs recognises the alloy in a broken valve. |
| Cora Cork, provisioner | Keep her stock dry and her accounts square. | Cheese goes missing down a drain. Later she needs a delivery made to an address below sea level. |
| Tivik, historian | Get a primary source with the date still attached. | He can overlay a rubbing, a lighthouse mark and a map. Let him admit when his own account is incomplete. |
| Pax Bell, innkeeper | Get the pumps started before the cellar floods. | Recognises Orr’s warning. After the repair, ask him what could be answering from the bay. |

Build out the cast with the diving society’s three members, the rival merchants, an implausibly wealthy rat catcher, a subsidence clerk and the old fisherman who knows about the second ocean. Let children drop coins down the grate. Let a diver find one with yesterday’s date.

### Six things that happen without the player

1. **Dawn catch.** Boats unload, fish scatter under the pier and stalls fill. Follow the empty baskets back to the shed.
2. **Market quarrel.** Two traders dispute ownership of the shadow cast by an awning. The clerk moves the boundary peg with the sun.
3. **Afternoon trial.** An inventor demonstrates emergency flotation. The test weight lands on a roof. A betting pool opens before the next attempt.
4. **Shift change.** Workers walk from the works to the inn. A kitchen choice changes the meal and the toast.
5. **Night landing.** A merchant lights a shuttered lamp, smugglers come ashore and different animals hunt the wrack line.
6. **After a storm.** A new piece of wreckage, unusual shell beds or a rare visitor appears. Let players learn to check the strand after rain.

Keep essential services reachable. A missed performance leaves a witness or physical clue. Use the same clock for the party, preserve personal choices and make a late arrival able to catch up.

## A pleasure for every calling

Use the [fourteen first lessons](NEW_PLAYER_EXPERIENCE.md) as the foundation. Build optional approaches to shared problems. Offer a lead only if the player knows the relevant ability, has a useful target and can act safely. Check pet owners with their pets present. Always leave a mundane solution. These are encounter ideas, including possible new interactions.

| Situation | Different ways to shine |
|---|---|
| Prize fight on the pier | A Warrior times a recovery, a Monk breaks a guard, a Shadowknight sustains a long bout. |
| Boiler accident | A Cleric tends a deckhand, a Paladin defends the rescue, a Shaman shields the first person through. |
| Stolen delivery | A Ranger follows tracks, a Rogue finds a concealed entry, an Enchanter separates the watch with mesmerisation. |
| Flooded orchard | A Druid holds a pursuer, a Wizard controls the crossing, a Magician sends an elemental to take first contact. |
| The missing verse | A Bard recognises a work song’s timing. A Necromancer learns the last line from a drowned sailor. |

## Cinderwick Society for the Advancement of Subaquatic Commerce

Headquarters occupies a shed on the beach. Membership stands at three. One is missing. The secretary insists the society has doubled its territory since the accident.

| Prototype | What the player can do with it |
|---|---|
| Personal Atmospheric Reservation Vessel | An upside-down bucket for a short practice dive. Show the reserve before the player leaves shore. |
| Emergency Ascension System | Inflate a pig bladder for a quick ascent in open water. Check overhead clearance. |
| Improved Diving Boots | Sink to the bottom and walk against a mild current. Release them immediately to swim up. |
| Portable Ocean Window | Goggles make nearby inscriptions legible through silt. |
| Aquatic Hostility Negotiation Device | A spear. The instructions are unusually brief. |

Swimming, diving, breath and magical water breathing already exist. Use the [world’s breath rules](../data/world.json) and recognise effects such as the Enchanter’s [Enduring Breath](../data/classes/enchanter.json). Let every calling eventually earn reliable diving equipment usable elsewhere. A working spell or a trained party member can make a longer dive possible early.

### From the beach to the Blue Hole

| Water | Suggested level | What draws you in | How you get home |
|---|---|---|---|
| Shallows | 1–2 | Sunlit ripples, fish over grass, shells, lost belongings and crabs | Stand up on sand or ascend anywhere. The boiler breaks the skyline. |
| Wreck Garden | 2–4 | Ribbed hulls, eels, a chest and a lit cabin trapped under a wreck | Surface through broken ribs. Learn what a real air pocket looks like before combat. |
| Kelp Forest | 3–5 | Swaying fronds part around predators and a hidden passage | Follow a pale strip of sand back to open water. |
| Drowned Quarter | 5–8 | A tower roof gives way to a whole street of doors, statues and toll marks | Broken roofs and air chambers break the swim into short legs. A dry landing precedes the deep route. |
| Blue Hole | 8+ | A sudden absence of fish, a vertical shaft, lights beyond sight of the bottom | A level 1 swimmer can look down safely from the rim. No forced descent or current on the lip. |

For the first dive, let a slow unbuffed swimmer turn round at the objective and reach air with half a breath to spare. Teach descent and ascent in sight of the surface. Show remaining air, a clear early warning and a visible exit even with sound muted. Distinguish air pockets from pretty streams of bubbles. Keep current, overhead hazards and hostile pulls out of the first practice area.

Later, support movement and fighting above and below a target. Check depth, reach and line of sight through intact hulls. Give pets a safe way to follow or wait and rejoin. Let a player turn back if a breathing effect runs low. Test ascent, death, recovery, disconnects, guests joining mid-dive and two swimmers on different floors at the same map position.

## Life below the surface

[First dive concept and camera notes](../calibration/outer_isle/concept/shallows.md)

![Proposed first dive at Salvage Beach](../calibration/outer_isle/concept/shallows.png)

A player should recognise a habitat from the way the fish move before the bottom comes into view. Start with **three reusable fish shapes**. Give each a mouth, eyes, gill covers, paired fins and a tail that drives the stroke. Keep the markings readable at swimming distance. Change the shape when the animal needs a different way of moving.

| Base fish | Recolours | Behaviour and habitat |
|---|---|---|
| Forktail, slender with a deeply split tail | Silver and blue, copper stripe, green back | Small loose shoals turn together above sand. They split round a swimmer, flash their flanks and gather again. |
| Buttonfish, deep body and broad fins | Lemon with charcoal bars, rust and cream, turquoise | Pairs pick at growth on a reef, hover, then dart into cover. |
| Longfin, low body with a broad head | Sand speckle, olive, slate with pale fin tips | Rest beside shells or under a ledge. Burst forward a short distance when disturbed, then settle. |

Use the existing asset recolouring path. Share the base shape, motion and detail levels across variants. Keep the dark eye, pale belly and fin markings when changing the body colour. [Town cats](../game/src/town_cats.rs) show how one animal can have several coats. For subtle variation on shared scenery use Engine’s existing placement tint, as in [cave litter](../game/src/cave_litter.rs). Check all colours in shallow sun, green water and lantern light. Size, outline and behaviour carry threat information even in poor light.

**Build the seabed from the ground up.**

- On sheltered sand, grow seagrass in uneven meadows with bare feeding patches, scattered shells and short red weed at the margins. Root every tuft on the bed. Bend blades from the base with the local flow.
- On rock, let encrusting growth give way to low shelves, branching coral, fans, sponges and occasional anemones. Build recognisable reef ridges with gaps, overhangs and small refuges. Break the line of a wreck with living growth while leaving its doors and markings readable.
- In deeper light, stand tall kelp in groves. Keep a corridor wide enough for a party to turn round. Thin the canopy towards the surface. Keep fronds out of the camera at the air pockets.
- At the drop, fade from crowded ridges to sparse pale fans and finally bare dark rock. The last fish turn back. Far below, a light moves against the current.

Repeat the kit with different species mixes, palettes, water clarity and depth bands in other regions. Keep shoals in water, clear of the shore, hulls, solid reef and each other. Let small decorative fish live locally. Reserve shared simulation for catches, enemies and changes that affect players. Stream nearby detail, reduce distant motion and bound the cost per visible patch. A harbour full of swimmers must still leave room for a fight.

### Open water in 0.801

The coast kit now streams across Veridia. The [terrain survey](../game/src/land/seabed.rs) samples a world-seeded 32 m grid. A rock belongs to the tile containing its anchor. On submerged ground a low shelf can form in 3 m of water. From 9 m down a bank can carry a short two-ended cave. A 5 by 5 survey checks ground slope, depth and clearance. The same closed mesh supplies the inside floor, ceiling, rim and upper bed for drawing and collision. The underlying terrain remains continuous. The channels stay flooded and have no air pocket.

Reef outcrops, scroll corals, kelp, fans and grass use shared models. Deep banks grow sparser, pale fans. Freshwater has grass and rock without marine colonies. [Nearby schools](../game/src/shallows/waters.rs) use a shared library of swim poses. The corners between candidate reefs leave room for fish to flee. Each client handles these decorative fish locally. Existing dive objectives, dungeon pools and the original beach school keep their own placement.

### Beaches and surf

Every open coast has a strand of its region's own ground (role `beach` in the biome: pale sand in the warm south, shingle, black cinders or silt elsewhere, never a ground that carries a wood's litter). `strand_relief` in [continent.rs](../areas/src/continent.rs) bends it into bays and horns and lays a broken bar offshore, so no foam line runs straight. It fades out round every settlement. The waves are Engine's surf (`Sea::with_surf`): they need no placing, break where the bed shelves and leave harbours calm. Marram grows at the top of the strand, and nothing on the sand itself. Offshore rocks are stepped bare rock. See [the concepts](../calibration/surf/concept/README.md).

West of Salvage Beach lies the first great reef, the Copper Gardens: 500 m of coral terraces with winding lanes of sand and a wall over deeper water ([reefs.json](../data/world/veridia/reefs.json)). Coral grows edge to edge there, the water is clearer than elsewhere, and streams of orange and blue fish pass over it. It follows the first of the [eight views](../calibration/seabed/concept/views); [the shots](../calibration/seabed/shots) show how near it comes. Seaward it ends in a drop-off (`drop` in the same file), after the second view: a wall that falls about 28 m in sheer faces and ledges, with shelves of broken rock over dark hollows, fans, whips and sponges on and under them, a deep blue beyond, silver shoals that turn beside the wall and [manta rays](../game/src/shallows/rays.rs) out in the open.

Below the lighthouse near Valenport stands the first forest of giant kelp ([kelp.json](../data/world/veridia/kelp.json)), after the third view: pillars of kelp from broken rock up to the surface, where their crowns float and show from the shore, with a winding aisle of sand between them, sunbeams through the gaps and files of silver fish. Its water is a little greener than the open sea's, and its beams are stronger (`kelp_forests` in [light.json](../data/looks/light.json)).

In the sheltered bay below the Emerald Reef lies the first lagoon ([lagoons.json](../data/world/veridia/lagoons.json)), after the fourth view: a shallow floor of bright sand, some 180 round heads of coral with ways between them, meadows of sea grass where [green turtles](../game/src/shallows/turtles.rs) swim and graze, three stacks of black basalt columns grown over with green, one of them an arch a boat can pass, and a wooded shore with palms behind a pale beach. Its water is bright turquoise (`coral_lagoon` in the same light file).

Off the Sundered Coast, about 370 m south of Siren's Arch, a gate of rock leads into a valley on the sea's bed ([arches.json](../data/world/veridia/arches.json)), after the fifth view: limestone in broken beds, some 35 m wide and 11 m high, with crimson fans, violet sponges and weed on every face and hanging from the roof, and a hole in the roof for the light. A winding way of sand leads through it between spires of the same rock, and some 560 yellow fish pour in and out. The daylight that the sand outside throws back into the gate is three lamps without shadows ([bounce.rs](../game/src/shallows/bounce.rs)), out at night. The gate is the sea's work, not the Concord's: the temple's gate is the one that stands in the surf.

Off Moon-Tide Harbor, below Sylvaris, lies a wide valley on the sea's bed ([valleys.json](../data/world/veridia/valleys.json)), after the seventh view: rippled sand down its middle, 19 m under the surface, a ridge of coral ledges on the shore's side, a slope of sea grass on the other and eleven small reefs that lead on into the blue. A whale and her calf live over it ([whales.rs](../game/src/shallows/whales.rs)): they go up one side and down the other, some 6 m under the surface, by the clock alone, and shoals of silver fish hang below them. The pod that passes the coasts is a world event and not these two.

In the strait west of Solkara lies the Lantern Deep, a night reef after the sixth view ([night.rs](../game/src/land/seabed/night.rs), an entry with `life: night` in the same valleys.json): a lane of sand 15 m under the surface, 9 m wide, between two walls of broken rock, with low arches over it. By night its anemones, branching corals and star corals glow sea green, leaf green and violet and light the sand beside them, jellies drift over the lane and sparks of plankton hang in the moonbeams ([jellies.rs](../game/src/shallows/jellies.rs)). By day the glow is turned down (`glow::NIGHT_REEF`) and it is a reef like others.

Off Contraband Cove lies the *Cove Runner*, a smuggler's ship that never made it in, after the eighth view ([ship.rs](../game/src/land/seabed/ship.rs), an entry with `life: ship` in the same valleys.json). She lies on her side on the sand, 14 m down, one flank torn open: bare ribs arch over the gap, silver fish pour through it, and one can swim in where three ribs have snapped and out over the deck. Her mast hangs over the stern with yard, crow's nest, shrouds and long weed. Corals and purple fans grow wherever her wood looks up, and her guns, jars, chests and anchor lie on the sand before her.

Underwater rock, corals and kelp wear texture sets of their own ([skin.rs](../game/src/shallows/skin.rs)). The broken beds of a reef are a few shared blocks that the stream places, not part of each reef's mesh.

### Diving the gardens

From the striped shed on Salvage Beach, look for the orange buoy. The two banks below it leave four metres of open water between them. The book sits on that centre line. Swim south past the anchor to see the gardens around the broken hull of the *Free Rent*. Both ends of the hull and the approach to the tenant’s dome stay open.

Offshore, a pair of buttonfish patrols each end of a shallow reef tunnel. Watch them part as you swim through. Look back from the other side for the small fans, violet sponges and orange scrolls on the stepped rock. The tallest ribbons grow behind the low colonies. The clear coasts admit warm light for the first few metres, with a bluer distance. The fjords stay colder and the fens stay murky.

### Under the ledges

Swim out from Salvage Beach towards the buoy. A chipped jar sits on the right, a few metres before the book. Watch its occupant from a short distance. A closer look sends the octopus backwards into the jar in a puff of ink. Wait to see it peek out, then back away to let it explore again.

Small crabs slip under slabs of stone. Starfish creep across the sand and perch on the stone above them. Look for fluted scallops and spiral whelks among the pebbles. These are local scenery throughout the coastal waters. The shore crabs for Boro’s quest remain separate.

## Four adventures that meet underwater

**A Thoroughly Waterproof Contract.** A merchant drops a book into the harbour. He guarantees the binding. Follow silver tails over a sandy lane to a book held open by a clam. The pages are pulp, but pressure marks on the brass cover record shipments of machinery. Bring an impression to Rissa. If you have joined the night crew, she makes a rubbing for them. Either way, Boro recognises a valve order for a street below present sea level.

**The Missing Third Member.** Two signatures authorise a rescue. Find the third member quite dry in a furnished room under the Wreck Garden. The diver refuses evacuation until the Cartel acknowledges the property claim. Carry home a signed lease or persuade the diver to come back as the society’s first landlord. The room remains a place to breathe. Cora has a new customer.

**The Crabs Have Unionised.** A foreman wants to know who is organising the shore crabs. Observe three groups moving bright scraps into rows. Replace a missing piece and watch the pattern travel towards the kelp. The animals are following vibrations from the old machinery. Keep this encounter separate from Boro’s two ordinary shore crabs. Leave enough of those along the strand for several newcomers.

**The Bell Beneath the Waves.** At night a single submerged note carries to the cliffs. A buoy shivers and a line of bubbles betrays the tower by day. Dive past its roof and see a street below. In the belfry, read the same mark found on the lighthouse and the farm well. Take an impression to Tivik. Let someone who found the tower first work backwards through the evidence.

### What answers Keeper Orr?

The bell offshore is a proposed outlying receiver of the old flood warning. Before the [existing shutter repair](../data/world/veridia/quests.json) it sounds once, then waits. After Orr’s two strokes reach the market, a second note carries back from the sea. Respect worlds where someone has already repaired the linkage. Leave a physical record of the missed beat for late arrivals. Only the existing quest repairs the shutter.

| When | What the player can put together |
|---|---|
| First evening | Giant rivets in the walls, a ledger without ink, crabs arranging metal, one bell. |
| Around level 5 | The old map, the valve receipts and the underwater street line up. Something still draws power below the market. |
| Around level 20 | The answer from the sea gives Orr’s signal a direction. A modern repair sits on the far side of the drowned tower. Who signed for it? |
| A later visit | Return with friends to follow the lights below the Blue Hole or trace the shipments beyond Cinderwick. The inn has a different story about the first expedition. |

**The meeting of the routes.** Swim through a broken floor in the Drowned Quarter. Surface at a lit refuge on Blackwater. Hear the ferry chain. Through a break in the stone, recognise the amber signal first seen from Cora’s broken wall. Survey this sightline in the actual geometry. If the tower is hidden, use its reflection in a signal mirror or reveal it farther along the walk. Preserve the existing sea cave, the six [Underways entrances](dungeons/underways-survey.md) and the separate Under-Vaults. Blackwater is a later hunting ground. Keep the first landing safe, show the danger beyond and provide an immediate swim back. Verify the return before opening the connection.

## Build and playtest

These are **planning ranges** for the expanded region. Count a recurring person once, a quest once across its branches and a rare encounter once across recolours.

| Content | Aim |
|---|---|
| Recurring residents | 12–15, including familiar faces |
| Additional quests | 30–40 across several intersecting stories |
| Unmarked finds | 20–30 |
| Named rare encounters | 8–12 |
| Small adventure locations | 6–8 cellars, caves, wrecks and hideaways |
| Recurring events | 4–6 |
| Longer threads | One complete introductory diving adventure and one mystery lasting beyond the starting levels |

1. **One living inlet.** Start on the ordinary path to Salvage Beach. Build one reef, a clear sand lane, three fish shapes with recolours and a seagrass bed. See the fish from shore, swim through them, find the way home without a marker. Keep crab hunting and the Good Aunt approach intact.
2. **One complete errand.** Add the society’s shed and the contract. Find the book first or hear about it first. Turn it in, see the receipt understood and get a useful next lead. Try every calling without water breathing, then with a trained party.
3. **A town worth revisiting.** Follow the shift change, develop the recurring cast, add the other surface outings, class opportunities, secrets and rare encounters. Test both salvage claims and a visitor arriving by gate.
4. **Open water.** Add the wreck, kelp, currents, air pockets, deeper combat and the remaining diving stories. Prove a safe return in both directions before connecting the Drowned Quarter to Blackwater.
5. **Come back years later.** Test the signal before and after repair, a late guest, and a veteran returning with a newcomer. Give the Blue Hole its own expedition once players can recognise danger from the rim.

For each pass use the [walking and swimming checks](TESTING.md) and [ordinary camera views](SCENE_QUALITY.md). Repeat with sound muted and the HUD hidden. Ask a first-time player to describe the way back, who would care about the discovery and what they would like to try next. A good answer is a story they can tell someone at the inn.

# Sylvaris · The Eclipsed Spires

**Playable first pass and design targets** · Emerald Reach · Levels 5–40 · Solo and 2–4 player co-op

This refines [Neon’s original proposal](sylvaris-plan-neon.md) after the design discussion. Use this document for the direction of the city and the rules of the Ascension Wells. The original remains a useful inventory of locations, quests and encounter ideas. The status below describes the first playable implementation. The design chapters and unchecked acceptance list describe the wider target.

[First visit](#the-first-visit) · [Ascension Wells](#ascension-wells) · [Routes](#a-city-of-return-journeys) · [Districts](#seven-districts) · [Eclipse](#the-eclipse) · [People and rewards](#people-and-rewards) · [Building it](#building-it) · [Acceptance](#acceptance)

## Playing the first pass

Start at Moon-Tide Harbor. Ask Erel about **lights** and try the Post Loft just east of the quay. Tap Jump repeatedly or hold it to rise. Release to sink, and steer onto the rim when you reach the top. The glow protects a traveller from both sides of a fight. The guard posts outside it are ordinary encounters. Inspect the guards before you approach. No level or kill check controls a ride.

In the cheat menu, open **Dungeons** and look for **Sylvaris**. Each well has its own stop, facing its upper exit. For ordinary play, follow the road east from the lower market to the first pair of towers. The numbered pairs below are the two guards' levels. Coordinates use world X and Z.

| Stop | Foot | Guards | Route |
| --- | --- | --- | --- |
| Post Loft | 6802, 829 | Clear | Short practice climb at the harbour |
| Petals | 7225, 836 | 8 and 11 | South to the Silk Exchange |
| Silver | 7364, 827 | 12 and 16 | South to the bank |
| Thorns | 7044, 915 | 18 and 22 | East to the Hall of Arms |
| Echoes | 7459, 986 | 28 and 32 | West to the choir |
| Stars | 7550, 1136 | 33 and 35 | West to the archives |
| Eclipse | 7172, 1320 | 37 and 39 | North to the Dusk Lodge, open in every phase |
| Fracture and Zenith | 7494 and 7514, 1254 | Protected transfer | Two flights above the shutters, both heading east |
| Chandelier | 7224, 956 | Timed entrance | East to the Inverted Palace beneath the court |

**Above and below the river.** Enter the plunge pool below the split falls and find the submerged stair between the curtains of water. It climbs south to Vexis and the pumping hall. On the west bank the Chandelier well admits riders for the first four minutes of each eighteen-minute host cycle. Amber bands warn of the next opening 45 seconds ahead. When the current subsides the gallery stays in place. The descent stays open, and riders above the entry can keep climbing. The palace floor stays upright.

**The summit.** Attune the Seal of Names in the stacks, the Mirror Seal in the salon and the Seal of the Meridian at the observatory. Visit the Dusk and Dawn anchors on the two highest terraces. The five shutters stand east of the Hollowed Spire. Beyond them take the spiral around the pendulum or the two offset wells to Orelian. Seals use the party’s shared progress record. The thirteen caches use the ordinary magical treasure rules.

**People.** All ten occupied venues keep their map and inspection locations. Their former keepers work in the lower town, including the trainers and Aevan Light. The original postal quests retain their IDs. Lorn, Sael, Ilva and Erel offer seven optional hunts. Each pays independently, so a returning visitor can pick up the story in a later district. The [survey](../../data/world/veridia/sylvaris.json) supplies the well positions, guard levels, event timing, camps, seals and caches. Heights there are relative to the grove origin, except that the loft rises from the local ground and the suspended wells rise from their own bases.

**Rare hunts.** Two named enemies per district can turn up in place of ordinary residents. The Gutter-Scribe, the Precentor and Parallax have night posts. No quest requires a rare roll. Their signature pieces share three passive effects. Answering Light heals on a hit taken, Twin Echo adds two astral strikes after a critical hit, and Roseglass wounds and slows enemies. The item definitions and cooldowns live in [loot.json](../../data/loot.json).

| District | First hunt | Second hunt |
| --- | --- | --- |
| Bleached Quarter | Gutter-Scribe · Register of Rain | Rosethorn · Gloves of the First Cutting |
| Prism Ascent | Nine-Quills · The Auditor’s Quill | Gilded Tax Collector · The Widow’s Exception |
| Sky-Orchards | The Long Whistle · Mantle of Pinions | Shatter-Wing · Talonsteps |
| Gorge | Vel · Veil of the Third Watch | Drath Wire-Cut · The Winch Key |
| Crossing | Precentor · Reed of the Deep Choir | Orin · Orin’s Vigil |
| Archives | Second Reflection · Unsilvered Eye | Parallax · Shoulders of the Spheres |
| Spire | Lilac Envoy · The Unopened Letter | Pendulum-Keeper · The Final Measure |

**Still to build or verify.** This pass uses existing creature models and ability effects. The specific staged boss mechanics below, the two-lever timed sluice, Drath branches, new gear effects, additional interiors, moving bridge fragments, performer routines and sound cues remain design targets. Test split-party play, reconnects, safe walking routes and live combat balance in game before marking the acceptance list complete.

## The first visit

At Moon-Tide Harbor the postman climbs through a window, walks the crown of a white arch and tips a sack of wooden fish into the waterfall. Every fish carries a letter. Someone above the barricades still answers.

A porter steps into a shaft of light. Two small jumps carry her up to the awnings. On the way down she stands quite still, a basket in each hand. Beyond her, two silver wardens guard a much taller column. Above them, in a dining room without a roof, a hundred guests raise their glasses in perfect unison.

**Sylvaris is still falling.** The city works well enough that people risk their lives to stay. Give the player a reason to care about it before asking them to fight for it.

### The Second Tuning

A Shattered Conclave cell used Star-Ash lenses to retune the High Elves’ ley network through the Spire of the Star-Weaver. The spire keeps repeating the last order it understood. Preserve the city. Certain wardens now treat the inhabitants as intruders. The choir has held the same phrase for weeks. House Drath is hauling the city’s records out through the roots.

Keep the crystal skyline, clear water, living gardens and gold ribs. Let damage tell a specific story. One gallery has been sheared off cleanly, the chairs still set along its edge. A cleaning automaton polishes the same patch of floor under a leak. At Vael-Root people shape the forest around their lives. Here the city is starting to shape people around its routines.

## Ascension Wells

**A well is a place where gravity changes.** Each is an octagonal column of light in an octagonal opening, and the lift follows the same octagon. Walk into the light with the ordinary movement controls. There is no platform to summon, destination menu or loading transition. The column runs continuously through the city and may serve several landings.

- **Tap Jump** to gain height, including in mid-air. Each press gives a predictable lift. Limit upward speed so repeated presses cannot launch a player past the crown.
- **Hold Jump** for a steady ascent without repeated tapping. Releasing it eases the traveller into a slow descent. With no input they settle on the lower apron.
- **Steer sideways** at any height. Carry enough momentum across the rim to step onto a balcony. Use broad catch ledges and keep the camera under player control. A missed ordinary landing should put the player back in the light or on a lower shelf.
- **Read the field** through drifting crystal flakes, fine rising motes, a soft harmonic tone and a translucent edge. Show landing heights with fixed bands in the stonework. Keep the centre clear enough to see the next opening from below. Sound and colour each have a visible counterpart.
- Teach the controls with a short, unguarded practice column at the harbour sorting loft. The porter’s route shows both directions. The first guarded well is visible from the loft.

### Guardians tell you where you are going

Guardians stand on the **ground approach**, in view from a safe scouting position. Their actual levels and ordinary difficulty indicators are the primary warning about the district above. Players decide whether to fight, sneak past or come back later. No level check, kill counter or key is required to ride.

Give every well a distinct outline and emblem repeated at its landings. An empty post after a kill still has its district name, heraldry and a visible view of the destination. Use the map’s existing danger shading as a secondary clue. Keep approach guards present in both phases and independent of wilderness density. Put difficult guard posts off the main road, with room for a novice to turn around.

| Well and emblem | Proposed ground guards | First substantial destination |
| --- | --- | --- |
| Petals · open flower | 8–11, briar keepers | Artisan awnings and the lower gardens |
| Silver · paired scales | 12–16, Spire-Wardens | Silk Exchange and the bank gatehouses |
| Thorns · hooked branch | 18–22, orchard sentries | Feral Sky-Orchards and Hall of Arms |
| Echoes · split bell | 28–32, hollowed cantors | Fractured Galleries and the edge of Crown Crossing |
| Stars · nested rings | 33–35, orrery sentinels | Mirror Archives and observatories |
| Eclipse · broken halo | 37–39, the last royal guard | Dusk Lodge and the outer spire approach |

**Moving residents.** Arnd (2026-12-20) asked for patrols on the connections and residents that move a little. Eighteen patrols walk the bridges (`syl_bridge_<n>`), on a span between two districts only on the higher half and in the higher district's creature, and fifteen walk round tree platforms (`syl_round_<n>`). Twenty-six ordinary posts wander between their place and two spots 5 to 11 m away. About three in five of the city's residents now move. A patrol on the decks gives `floors`, one per point, in the same canopy metres as `y`. The slow `sylvaris_survey` walks every patrol both ways, each mob at its place in the file and turned about, and fails where one would leave a deck, meet a solid or enter a lift.

The two guards stand for the lowest and highest level a rider meets near the top (Arnd, 2026-12-20: the Thorns guards were 17 and 20 while the level 22 Matriarch waited 44 m from the landing). Nothing within 75 m of a landing on its floor, or on the ground within 60 m of a foot, lies outside its well's band, and the wild keeps 90 m from every guarded foot. `a_wells_guards_speak_for_its_foot_and_its_top` checks the authored residents. A level-five character can explore the first streets before facing the Petals guards. The Eclipse well delivers travellers to the approach, leaving the summit defence and its story intact.

### No combat in transit

A sword fighter must be as safe as an archer while travelling. Apply the same rule to every well, including temporary and broken ones. **Fight on the approach or beyond the landing, never in the column.**

| Place | Player experience |
| --- | --- |
| Guard court | Ordinary combat, cover and retreat routes. A visible threshold separates the fight from the well. Patrols and leashes end here. |
| Entry apron, shaft and transfer ledges | Both directions of combat are disabled. Enemies cannot target, pursue, shoot through or knock a traveller out. Travellers, pets and companions cannot attack, heal combatants outside or trigger offensive gear effects from safety. |
| Arrival balcony | A sheltered, clearly marked place to orient, regroup or descend again. No spawn points, firing lines or hazard volumes on the landing. Normal combat resumes past a visible boundary on solid ground. |

Place a return or bend between each guard court and its apron. Keep the guardians visible **before** the bend. Make room for a retreating party without letting anyone shoot from the protected side. An arrow already in flight, a delayed spell, a lingering area effect or a damage tick must respect protection when it resolves. Crossing the boundary grants no cleanse, free recovery or encounter credit. Timers keep running. Handle threat and leashing under the normal encounter rules.

A deliberate side exit into open air ends the ride. Carry the traveller safely across the short gap to a designed landing. Never let a sliver of unprotected space between two broken sections turn a transfer into a ranged ambush. Ordinary fall rules apply beyond the marked routes.

## A city of return journeys

Seven districts describe the population. Players can enter them in different orders, cross between them, descend under them and discover another way home. The sketch shows proposed journeys. It is schematic and omits most of the existing bridges.

```mermaid
flowchart BT
  H["Moon-Tide · safe harbour and Way-Spire"] --- G["Ground streets and guarded well courts"]
  G <-->|Petals| L["Lower gardens"]
  G <-->|Silver| B["Twin Gatehouses"]
  G <-->|Thorns| O["Sky-Orchards"]
  G <-->|Echoes| C["Crown Crossing"]
  G <-->|Stars| A["Mirror Archives"]
  G <-->|Eclipse| D["Dusk Lodge"]
  L ---|Prism Ascent| B
  B --- O
  B ---|exposed direct spans| C
  O --- A
  O ---|service descent| V["Cataract and Root-Vaults"]
  V ---|sluice stair| C
  C --- A
  A --- D
  D ---|resonance bridge| S["Star-Weaver Spire"]
  C -.->|during Eclipse| P["Inverted Palace"]
```

The [existing bridge network](https://github.com/ArndRosemeier/Engine/blob/403aaadb9a3d10d5986322a2663ec5fd2346bdbc/canopy/src/city.rs) connects both gatehouse trees directly to the central court. Preserve that tempting view into danger. A player crossing from the level 12 gatehouse should see the court’s sentries across the span, hear the choir and have a chance to back away. Keep high-level patrols out of beginner streets. A well is one way of reading the city, so bridges and stairs need equally legible warnings.

**Make shortcuts earn their place.** Unbar a market service stair from inside the bank, follow the orchard keepers’ path to the archive, or open a return route through a drained vault. A shortcut should save a dangerous crossing, expose a secret or lead to a different side of a defended room. The proposed tree 2 to tree 4 span in the original plan would need new construction. The existing route goes via tree 6 or tree 0.

## Seven districts

Keep the seven encounters from the proposal. Each district needs a place that once served a civic purpose, an interior worth exploring and a way to see another part of the city from an unexpected angle.

| District | What the player discovers | Encounter on solid footing |
| --- | --- | --- |
| **1 · Bleached Quarter, 5–11** | A roof route over a poachers’ blind, a copyist’s flooded cellar and a gutter that fills with the dead after dusk. The market dome can be entered through the stalls or from the awnings. | **Briar-Thorn Warden, 11** in the market. Separate the briars from their keeper. |
| **2 · Prism Ascent, 11–16** | The public stairs pass two crystal gates. An audit passage beneath the counting tables looks through a grille into the Silver Scales vault. Gargoyles wake along the stairs, outside the well approaches. | **Warden-Captain Caleth, 16** on the gatehouse floor. Use the doorways to break sight lines. |
| **3 · Feral Sky-Orchards, 16–22** | Fruit trees root in abandoned training courts. Climb the outer ribs to a griffin nest, then follow a keeper’s ladder down through the Hall of Arms. | **Shatter-Plume Matriarch, 22** lands in the court. Include grounded attack windows for melee. |
| **4 · Cataract Gorge, 22–28** | Watch a wooden fish vanish behind the 35 m split fall. A ledge there leads to limestone vaults and House Drath’s winches. Open the sluice to expose the drowned causeway. | **Siphon-Lord Vexis, 28** in the pumping hall. Change the flow to clear vents and reach cover. |
| **5 · Crown Crossing, 26–32** | The Hall of Faith looks down through a fractured floor into the spray. Relight the braziers to clear Star-Ash haze. At night, spectral worshippers follow the old procession route. | **Cantor-Prelate Syril, 32** in the nave. Bells signal cleansing windows. Piers give cover. |
| **6 · Mirror Archives, 31–36** | In the Glass Mirror Salon, a reflected reading room still holds the records erased from the real one. Search the archive stacks, salon and observatory for three personal seals. | **The Refracted Curator, 36** in the Hall of the Arcane. Read the changing safe rings from the moving astrolabe. |
| **7 · Dusk Lodge and Hollowed Spire, 36–40** | Break the two anchor prisms at the lodge. The seals and anchors open the resonance bridge. Descend to the pendulum vault or climb to the Crown Observatory. | **Arch-Tuner Orelian, 40** on the summit platform. Use prism cover and interrupt the keepers. No combat phase requires entering a well. |

### Two routes to remember

**The sluice heist.** Show the causeway through the water long before the player can drain it. Put each counterweight in a different pier. A solo player can latch one, cross a maintenance gallery and pull the second. A party can split up. Only the optional treasury window is timed. When the pool refills, a high walkway leads out. The opened stair back to Crown Crossing stays usable. Change a contained vault basin so the main falls remain visible and audible from town.

**The broken ascent.** The final well has slipped out of alignment. For a moment at the end of one column the player can see the next shaft shining through a tilted window. Step onto a fragment of the old observatory, cross it and jump back into the light. Keep the fragments wide, protected and recoverable from below. A continuous interior spiral provides a walkable route to the same summit. An exterior rib climb and Springheel jumps can shorten the journey. No equipment, timed event or precision jump is compulsory. Neither route bypasses the story seals.

## The Eclipse

The Eclipse is a **recurring change in the city**. Let the player see the same place in two conditions and make plans for a return visit. Day and night continue independently. The daytime city should have secrets too.

1. **Warning.** The tuned rain bowls sound in sequence up the hill. An amber line climbs the spire. The choir stops. Stable columns keep their familiar rhythm.
2. **Resonance.** Loose shards rise into missing arches. A spectral bridge completes itself. Dormant side wells open and a few marked currents reverse. A magistrate who was hostile becomes lucid long enough to speak. Elsewhere, sentinels wake on the abandoned procession route.
3. **Release.** The choir resumes one voice at a time. Stop new entries to closing routes first. Keep support under occupied spans and preserve each rider’s direction to a safe landing. Leave an exit for anyone still inside a temporary district.

**The Inverted Palace** hangs beneath the court. From the cataract it first appears to be a reflection in the spray. During resonance the player can follow an upside-down chandelier chain into the queen’s audience hall. Start with inverted architecture around an upright, walkable gallery. Prototype local gravity and camera rotation separately. The player can enjoy the reveal even if full inversion is uncomfortable.

Keep the six ordinary wells predictable. Reserve reversal for visibly distinct side currents, announce the direction before entry and never flip an occupied route. Keep the summit, essential services and every mandatory quest available outside the event. Give a clear warning before a lucid NPC reverts, finish active dialogue safely and allow withdrawal. Share the phase across the party and restore it coherently after loading.

## People and rewards

### A city worth saving

- **Moon-Tide Pierhead.** Keep the harbour, Way-Spire and the entire walk between them safe. They are about 190 m apart. Protect the onward road out of town too. Preserve both shipping routes and Oris Reed at the Way-Spire, who opens gates to gravestones. Keep bind, lodging, supplies, repairs, banking and corpse recall available before the first fight.
- **Surviving enclaves.** Keep Erel and the postal service at the quay. A choir school holds a ward over the archive stair. The bank clerks have turned the night vault into a dormitory. Give the survivors competing priorities. A clerk needs a ledger destroyed to protect witnesses. A teacher needs the same book to prove whose child was erased.
- **Training and recruitment.** Split the five trainers between the pierhead, a warded school and Vael-Root. Suggested first assignments keep Theron Foil with Inelle at the pier and Aevan Light with Elun at Vael-Root. Preserve the low-level companions’ home, recruitment and return rules at their new posts. Leave safe access to early training. Elves currently start in Oakhaven. Preserve the option of a future Sylvaris start.
- **Faction choices.** Distinguish the surviving High Council, the enthralled Court, the Conclave and House Drath. Let a Drath fence trade information for favours. Umbral or Shadow-Pact standing can open a conversation earlier. Other characters can earn trust. A disguise changes recognition under existing faction rules. It confers no universal pass. Stage live clashes in the winch yards, away from transit.
- **The post.** Carry the [Emerald Reach story](../../world_bible/concepts/final/emerald_reach.md) through the districts. A rubbed address leads to a false register, the register to a missing shipment, and the shipment to a Conclave survey. Follow the fish down to the roots or investigate the records from above. Leave some letters unanswered until a later visit.

Keep Erel’s early investigation and all seven existing quest IDs viable, including saves already on a hand-in. In particular, reroute `a_light_in_the_register` to an accessible witness and keep `the_fish_points_home` connected to Morrow. Preserve a route to **amiably** with the High Council for the Enchanter epic. Give the level 26–40 districts their own stories and repeat visits. A pier bounty can point to an underused route. Measure the wider progression gap separately.

### Hunting and treasure

Begin with small, separable pulls and readable patrols. Give a solo player a chance to observe the route, take one guard and recover. Use larger formations for deliberate set pieces. Let the sound of a winch, a bell or a breaking branch warn of a patrol. Cover must work from both sides of the street.

Keep Neon’s fourteen rare hunts and roughly eighteen to twenty caches as planning estimates. Fit them to believable hiding places. A collector hides a copy behind a mirror, a gardener hoists valuables into the crown, a smuggler waits for low water. Some caches can be unguarded. Use the [shared treasure rules](../../systems/TREASURE_PLAN.md) and guarantee at least a minor magical item. Keep keys separate from loot.

| Proposed passive aspect | Effect while equipped |
| --- | --- |
| Prism Step · boots or cloak | Halve fall damage and leave a brief crystal shimmer on landing. Safe routes work without it. |
| Mirror Ward · shield or ring | Occasionally reflect a spell with a restrained flash. Prevent reflection loops and respect protected transit. |
| Star Sight · circlet or helm | Extend treasure sensing and help the wearer read dark vaults. Give a useful cue even without a Treasure Seeker weapon. |

Use the common item effect format. Keep effects passive and reversible. Prioritise two distinctive new silhouettes, the Alabaster Orrery Sentinel with its rotating brass heavens and a low, faceted Shard-Hound. Dress elven wardens and Umbral raiders with the existing armour and dye system.

## Building it

### Reusable systems

| Responsibility | Direction |
| --- | --- |
| Movement | Give the shared movement solver a spatial field with bounds, local up, gravity, drag, lift impulse, speed limits and lateral control. Use the same field on the host and in local movement prediction. Define how overlapping fields hand off. Keep the movement feature independent of Sylvaris and of combat policy. |
| Combat | Model protected passages as world data. Use one shared eligibility rule for targeting, ability resolution, ongoing effects, AI, procs and hazards. Test paths that cross the field even when both endpoints are outside. Keep checks out of individual spells, weapons and well scripts. |
| Navigation | Describe the connected boarding points and exits with actual floor heights. A follower waits safely, follows the leader’s chosen landing and regroups before normal pursuit resumes. Never route a companion to a different floor just because it is close in plan view. Support changing direction mid-ride, split parties, disconnects and saving aloft. Recover to a known safe landing if the route has changed. |
| World and art | Author locations, encounters and timing in game data. Build and validate geometry, collision and route indices off the main thread. Use bounded GPU effects for motes and refraction. Keep field edges and exits legible on low settings, with reduced motion and against the bright falls. |
| Streaming | Use explicit floor heights for stacked encounters. Check actual awake counts with parties spread over several levels. The [sleep code](../../game/src/host_sleep.rs) weights vertical separation for ordinary camps. Watch posts still use horizontal distance. A camp already awake also has a larger sleep radius. Treat the original slot estimate as a hypothesis. |

Ground the work in the [city and harbour data](../../data/world/veridia/map.json), [canopy](../../game/src/towns/canopy.rs), [river](../../game/src/towns/canopy/river.rs), [quests](../../data/world/veridia/quests.json) and [companions](../../data/world/veridia/companions.json). Use one coordinate system per plan and convert at the site boundary. The court’s local height of 63 m is relative to the grove origin, roughly 124 m above world zero here. Survey the actual floor before placing a landing, camp or sluice.

### Delivery order

1. **Prove one journey.** Build the safe pier route, the practice shaft and one guarded Petals well with two exits. Include an inhabited room, a hidden return path and a view of the summit. Try the entire trip with a melee character and a companion before relocating the city’s services.
2. **Open the lower city.** Complete the service and quest migration together. Build the first three districts, Silver and Thorns, their interiors, alternate approaches and first rare hunts. Test the direct warning routes to the court.
3. **Connect the gorge.** Build the cataract entrance, vault, sluice and shortcut. Introduce the Drath faction choice and the Echoes route. Validate the crossing above and below the same waterfall.
4. **Reach the summit.** Finish the upper districts, Stars and Eclipse, the archives, broken ascent, spiral and summit fight. Test both summit approaches without traversal gear.
5. **Change the city.** Add a complete resonance cycle, the palace excursion and temporary paths. Tune encounters, rewards, lighting, sound and performance against repeated visits. Keep each earlier district playable while this work proceeds.

### Acceptance

- [ ] A first-time visitor can get from either arrival to services and the outbound roads without taking aggro. Existing quest saves, bind points, corpse recovery and recruitment still work.
- [ ] From safety, a player can inspect each guard’s level and identify a harder route. A clever player can bypass a guard. A cleared post still gives a warning.
- [ ] Tap, hold, release, drift, descend, reverse and exit on different floors. Repeat with short and tall characters, low frame rates and a companion. A basic trip needs no special gear.
- [ ] A melee-only character with an archer on the approach can ascend, transfer and return unharmed. Test incoming projectiles, delayed damage, knockback, ground effects, pet orders, outgoing attacks and healing across the boundary. Neither side can exploit a protected route as a firing position.
- [ ] Split a party across the same horizontal coordinates on different floors. Check aggro, line of sight, companion paths, treasure cues and camp wake counts. Verify a safe return after a save, disconnect or phase change mid-journey.
- [ ] A solo player can operate the sluice, miss the treasury window and still escape. A party can divide the work. The falls above continue to run.
- [ ] A traveller already inside the palace or crossing a temporary bridge can get home when resonance ends. An ordinary well never reverses under a rider.
- [ ] Review the pier skyline, an upward view through a well, a landing looking back, the cataract reveal and the inverted court in motion. Confirm that Sylvaris and Vael-Root remain recognisably different from the first approach.

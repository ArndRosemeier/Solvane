# First adventures in Cinderwick

**New player experience · Design decision and implementation brief · 21 December 2026**

[The Underways](dungeons/underways.md) · [Starting a continent](CONTINENT_CREATION.md) · [Starter hollows](HOLLOWS.md) · [Test guide](TESTING.md) · [Cinderwick and the Brass Coast](BRASS_COAST.md)

> “I slept the other one while you fought. I found a door into the inn from underneath. There’s a light down there I want to go back for.”

Give a new player three things to tell a friend after the first hour. Something they worked out, something they changed and somewhere they want to go next.

## Decisions

- **Cinderwick is the single starting town for new characters of all peoples and callings.** Dedicated servers now gather new arrivals on the same streets. Co-op guests already join beside the host. Concentrate the work of teaching the game in one exceptional place. Keep the town unmistakably goblin.
- **Every introduction knows the character and the situation.** Write fourteen different first lessons. The place, position, learned abilities, equipment, party, current danger and what the player has already done all affect whether a lesson fits. Crowd control is one calling’s pleasure among many.
- **Let the player leave.** The Circle of Nations is open from the start. No mandatory training, quest chain, level gate or graduation unlocks the rest of Veridia. An experienced player can get moving immediately.
- **Keep homelands and history.** People, appearance, belief, relationships and native stories matter beyond the starting location. Preserve other towns’ quests, hunting grounds, trainers and discoveries. Keep existing characters, bind points, graves and saved worlds where they are.
- **Make the first five levels worth replaying.** The [Underways](dungeons/underways.md) open a longer adventure around level 3. A character can grow into that dungeon for another twenty levels while taking trips elsewhere.

**Current opening.** [New arrivals](../data/world/veridia/starts.json) use Cinderwick by default. The other five starting regions keep their low-level stories for travellers. The [opening checks](TESTING.md#cinderwick-opening) cover access, the two claims and the private exercises. See the [design review](https://github.com/ArndRosemeier/Solvane/pull/811#issuecomment-7914714829) for the risks that informed implementation.

The scenes and delivery order below record the design at 0.740. Test cues against live fight facts. Give directions to people on the right floor and leave combat movement to the player. Use the recorded baseline when comparing starts so a first-time player can try the current game unaided.

## A place to arrive

Every newcomer needs a reason to be on the Brass Quays. A foreign arrival might carry an embassy introduction, a passage receipt or a family address. A local goblin might know exactly which clerk sold the same salvage badge twice. Change the greeting, the point of view and a later conversation. Keep friends in sight of the same unmistakable landmark, close enough to talk to one another immediately.

From the first controllable view, frame **a person, a problem and a horizon**. Rissa Brass is disputing a claim at the scales. A shore crab drags away a piece of somebody’s livelihood. The tops of the embassy gates promise a larger world. Leave the player free to follow any of them. Check the composition at halfling and giantkin heights and from the reverse approach.

At creation, name each sigil and give one sentence about how the calling plays. Show the difference between where the character comes from and where the adventure begins. Make faction consequences legible before confirmation. Offer the detailed overview, the manual and optional examples. Use actual starting equipment for a fresh character preview. Clearly label simulated higher-level kits.

The [Circle of Nations](../areas/src/embassies.rs) already connects nine destinations. The Athenaeum offers a gentler way to look ahead. Give a traveller a lead to a person or place from their own culture. Show when the far side is dangerous to this character, where they can return and what their bind will do. Keep the warning brief and the choice theirs. A visitor can be welcome in Cinderwick and unwelcome abroad.

### A town that works for everyone

The [five halls](../data/services.json) already cover the full roster. The [town records](../data/world/veridia/quests.json) place their masters at different kinds of posts. Give directions to the person as the player approaches from their actual position. A hall’s name alone can send them to the wrong building.

| Master | Look near | Callings |
|---|---|---|
| Grib Wrench | Hall | Warrior, Paladin, Monk |
| Luma Wick | Temple | Cleric, Druid, Shaman |
| Lom Ratline | Inn | Ranger, Rogue, Bard |
| Tiz Flux | Workshop | Wizard, Magician, Enchanter |
| Sen Soot | House serving as the Dusk Lodge | Shadowknight, Necromancer |

Neutrality means that every legal new character can get started. It need not give everyone the same greeting, price or standing. Check the watch, roads, market story, both sides of the first claim, buyer, equipment supply, relevant trainer, inn, grave-keeper, bank, recruitment and return travel for each allowed ancestry, calling and patron. Repeat those checks after choosing the Cartel and again on a character who chose the night crew. Preserve earned hostility later in play.

## The first outing

Keep the existing market story. Give each scene a question the player can answer through play. The levels indicate likely opportunities. An eligible player can do them out of order or miss them altogether.

| Moment | What happens | What the player can take away |
|---|---|---|
| Arrival | Rissa’s **One Badge, Two Owners** leads to Boro at the smithy and back. A crab paid the weight fee in mussels. | A familiar route, two people worth finding again and a choice of equipment. |
| First claim | Choose the Cartel’s fixed wage or the night crew’s shares. Let the next conversation remember it. | A local allegiance with a visible response. Both branches keep the beach, training and dungeon open. |
| Beyond the houses | Boro’s **Teeth of the Comb** asks for two shore crabs. Let players see a lone target, the road back and the danger of Kettleback from a safe position. | A first useful decision with their own kit, a chance to repeat it, and spoils they understand. |
| Around level 2 | Name the new ability awaiting training or the point available to spend. A solo player eligible to recruit can meet a companion near the hall. | A choice between immediate practice, company and another outing. Explain the cost and commitment before recruitment. |
| Levels 2–3 | **Soundings at Salvage Beach** opens a route farther afield. Let a player returning to the market see a wheel of cheese disappearing into a drain. | A choice between coast and city. A new question to investigate without opening a journal. |
| Around level 3 | Offer the short market-to-inn expedition in the Underways. Keep Boro’s existing **Steam by the Spoonful** lead to Boiler Sink, available at level 3 after the claim. | A deep mystery close to home or a self-contained mine with the Wonder *The Second Stroke*. |
| Levels 4–5 | **Brass in the Bilge** and the beach survey feed **The Price of a Kitchen**. Let the galley, its people and its sign show what happened. | A place changed by the character and a lead to the Lost Assay, the Underways or a homeland gate. |

These are invitations. A co-op guest joining at the beach, a player who went straight down the drain and someone returning from a gate must each be able to pick up a useful lead from where they stand.

## Fourteen first lessons

Each row is an authoring brief grounded in the [starting kits](../data/classes). The second opportunity changes the setting and stays quiet. A lesson is useful when it changes a decision. A quick victory that leaves no room for that decision is still a victory.

| Calling | First situation and discovery | Later chance to use it unaided |
|---|---|---|
| Warrior | In a sustained fight, Strike of Iron builds Momentum. When wounded with enough Momentum, see how Second Wind turns it into recovery. | Enter a second encounter in the drains deciding whether to recover or press on. |
| Paladin | Build Zeal with Sun-Lance Smite. When you or a friend is hurt, spend it on an instant Hearth-Light Mend. | Keep fighting while saving a wounded ally or yourself on a narrow crossing. |
| Cleric | Solar Bolt leaves a faster follow-up cast. Let a wounded player recognise a good moment for Sacred Mend. | Judge how much time a heal needs before an incoming blow in the cellars. |
| Druid | Hold an advancing foe with Grasping Vines. Observe the lingering slow if direct damage breaks the roots. | Gain room to cast along a canal even after the first restraint breaks. |
| Shaman | Put Spirit Shield on the character about to take the first blows. Make the prevented harm visible. | Choose who needs protection when the next pull changes direction. |
| Ranger | A crab closes inside bow range. Use Briar-Snare and move back onto clear ground until the shot becomes available. | Choose a firing position on the dry ledge before drawing attention. |
| Rogue | Hide before contact and open with Backstab when eligible. Build Edge with Quick-Stab and spend it if the foe will live long enough. | Decide whether to slip past a cellar patrol or strike while it is occupied. |
| Bard | Hear and see the difference between maintaining Chant of Flame during a fight and bringing up Hymn of Restoration as wounds accumulate. | Judge when to favour recovery over damage during a succession of pulls. |
| Wizard | Use the distance across the beach to cast Spark-Lance. When ground runs out, try Glacial Shackles and reposition. | Decide when an instant Ember Dart, **if trained**, can finish a runner before another long cast. |
| Magician | Let an earth elemental take the first contact. Observe who the foe attacks before joining with Elemental Bolt. | Try another elemental in practice or use the guardian to hold a drain entrance. |
| Enchanter | When two viable targets actually threaten, put one to sleep and direct damage away from it. Against a lone foe, try Mirror-Skin Rune instead. | Recognise a pair at the cheese store, secure one and avoid waking it. |
| Shadowknight | Build Dread with Siphon Strike. Spend it on Vampiric Embrace while there is time to land several more blows. | Decide whether the next stretch of fighting justifies starting the effect now. |
| Necromancer | Let a bone-servant engage, then use Vampiric Lifetap when its healing matters. | Decide who should take the first hit when emerging from a blind corner. |
| Monk | Open with Flying Kick from within reach. Notice the armour fracture and follow with Tiger Claw. | Recognise a skeleton as a particularly good target for Tiger Claw. |

No lesson requires a particular spawn, a wounded friend, a pet or another player to advance the story. Give an Enchanter a single-target opportunity when alone with one foe. Give a healer a useful self-directed case. A Warrior without Bash must never be told to interrupt with it. If an ally already resolved the threat, acknowledge that ally and move on.

## How an introduction earns its place

Use the same decision for a first spell, an equipment comparison, a trainer visit or a dungeon mechanism. Resolve the intended lesson against the current character and the actual place before presenting it.

1. **Find a real opportunity.** Consider the character’s calling, level, trained kit, equipped items, resource pools, party and prior successes. Ask the same rules that determine whether the action can work. A spell available for purchase is a reason to visit a trainer. It cannot solve the current fight.
2. **Check the ground.** Is the right target present, visible, susceptible and in reach? Which floor is the character on? Can they move safely in the suggested direction? A Ranger with a wall behind them needs a way around the crab. A traveller under the inn needs the cellar stair. The innkeeper’s proximity on the floor above is misleading.
3. **Choose the smallest useful cue.** Before danger, a short line or a demonstration can help. During a fight, prefer a recognisable tell, a resource pip or a single pulse on a usable slot. Use the player’s bound key and the actual effect name. Leave space for the world. Drop stale advice when the moment passes.
4. **Recognise the outcome.** Use the authoritative event, its source, recipient and cause. Give immediate credit to the player, companion or pet that did it. Let a player discover a tactic before any hint appears. Never ask them to repeat it to clear a card.
5. **Leave the next opportunity alone.** Vary the situation. Watch whether the player recognises it. Give the option to review or practise at any time.

**Example.** A Warrior sees a wind-up before learning Bash. Show the threat. If there is a safe way out and distance really will prevent the blow, let the ground and the wind-up communicate that. At the hall, a short trial can demonstrate an interrupt. Later, with Bash trained, in range and ready, the same kind of wind-up can draw attention to the opportunity. An enemy hardened against interrupts should look different. If the Warrior’s stun breaks the cast, credit the Warrior once.

Do not infer success from a disappearing cast bar. In [Fight](../rules/src/fight.rs), a stun can stop a cast before the interrupt effect is processed. Range, death and another actor can also end a cast. Preserve the cause at resolution. Feed presentation, the guide and trials from that result. Avoid ability-ID branches in combat, effects and presentation. The named skills above describe writing and test cases.

### The Field Guide and the dojo

Separate **seen**, **tried** and **demonstrated** from **dismissed**. The [guide](../game/src/field_guide.rs) at 0.740 could record completion after twelve seconds, an attempted interaction or an open window. Keep dismissal as a preference. Preserve old saves without treating past dismissals as proof of skill or replaying every hint. Keep progress per character. Muting help must never reduce access to gear, quests or abilities.

The [ability dialog](../game/src/ability_dialog.rs) and [private drill](../game/src/ability_sweep/drill.rs) already demonstrate a real character using real effects. Preserve right-click inspection and the introduction to each new skill. Test showing one signature example on arrival, with the remaining examples available from marked slots and an explicit tour. Compare with today’s full sequence before replacing it. No compulsory reading before movement.

| Mode | What the player does | Boundary |
|---|---|---|
| Watch | Inspect their own ability, including an upcoming lesson at the master. | Show the real cost, target, effects and prerequisites. |
| Practice | Use their own controls, choose targets, make mistakes and reset. | Isolated fight, no real spending, XP, world drops, cooldown carryover or damage. |
| Challenge | Solve a short problem the current kit can answer. Try a different approach immediately. | Optional. A staged drill can count as practice. Record a successful world encounter separately. |

Offer a contextual hall trial when it gives a newly learned ability a purpose. A wounded dummy can teach a healer without waiting for a friend to get hurt. Only offer the two-attacker sleep exercise to a character capable of it. Show an augment’s effect before and after in practice before asking for a real commitment.

## Make the reward legible

- **A handled threat.** Collapse the interrupted effect, show who stopped it and distinguish a resisted attempt. Give a parry a recognisable sound and visible reaction. Show sleep, remaining time and what woke the target. Give help calls and fleeing an observable beginning. Keep the game clock and camera steady.
- **A better choice.** On hand-in, use the same quest offer as the host and the normal item card. Compare the worn slot, relevant stats and special effects gained or lost before committing. The current Cinderwick errand uses the normal three-item Uncommon choice. The separate first-return helper is not the basis for this screen. Preserve low-magic ordinary drops and [enchanted treasure](../systems/TREASURE_PLAN.md).
- **A new level.** Give the level its own readable moment even on entering a new place. Show actual gains, available training and newly earned augment points. Keep a quiet cue until the player finds the right master. Use live eligibility and costs. Avoid promising a mastery tier or any unlock that cannot yet be used.
- **A discovery.** Let the Wonders book remember a sight, the journal recall an unusual deed and an earned creature entry preserve an observed tell or vulnerability. Opening a menu needs no prize. Prefer a useful shortcut, a changed greeting or a new lead over another currency.
- **A defeat.** Show the decisive attack, relative danger, other attackers and one useful response supported by the facts. Explain the actual recovery trade-offs and mark the grave. Spare beginners warnings about penalties they did not incur. If the cause is unknown, give the recovery facts alone.

## Delivery and evidence

| Order | Work | Evidence to proceed |
|---|---|---|
| 1. Establish a baseline | Repair the [first-hour driver](../game/examples/first_hour.rs), including the missing Discover step and the local-prey failure. Record existing starts before changing them. Check the first reward, cast attribution and level-up events. | Reproducible routes with an explicit reason for every early stop. No extrapolation from an incomplete run. |
| 2. Prototype Cinderwick | Try Warrior, Wizard and Enchanter on the same streets, beach and first Underways route. Include one practical hall exercise, gear comparison, a useful failure recap and one unaided second opportunity each. | Three distinct, viable solutions. A newcomer can explain a decision and find their way back. A veteran can skip every prompt. |
| 3. Cover every calling | Write and exercise the other eleven lessons. Test mixed parties, solo play, experienced players, altered controls, different body sizes, alternate orders and early gate departures. | Every legal new character can start, train, trade, recover and leave. Every calling has a useful first outing and an independent route through the first dungeon. |
| 4. Switch new starts | Use [Starts](../areas/src/destinations.rs) and the [start data](../data/world/veridia/starts.json) for local and server creation. Check initial bind, guest entry, saved positions, release and recovery together. Update tests for the old racial start assumptions and keep explicit home-town test fixtures. | New friends meet on the Brass Quays. Existing saves resume where expected. Both story branches, the embassy returns and the original regional content remain playable. |

Keep the current start-town checks for [watch safety](../game/src/host_factions.rs) and [training and trade](../game/src/host_services.rs). Add coverage for every allowed combination, including patrons, and for access from the player’s real floor. Put game rules in data and the rules crate. Reuse existing host intents, equipment offers, combat events and saved guide state. Keep world queries and model preparation off the frame thread. Check the opening, dojo, first descent and return under the [test procedure](TESTING.md).

**Measure pacing with the driver.** Record when the first gear choice, level gain, ability training, augment use, recruitment, dungeon entry, Wonder and return occur where the driver can observe them. Separate offered, declined, unavailable and missed opportunities. The driver’s travel assumptions cannot establish navigation quality. Never count a simulated UI decision as a human discovery.

**Judge enjoyment with people.** Give first-time players the normal opening. Watch without directing. Record time to first voluntary action, missed or stale cues, how someone recovers after failure, independent reuse in a different setting and whether a late guest can contribute. Ask “What did you work out?”, “What changed because of you?” and “Where would you go next?” A short session ending with a plan to return can be a better result than completing every exercise.

## Source reviews and scope

The four reviews addressed 0.736. [Neon #805](https://github.com/ArndRosemeier/Solvane/issues/805) informs combat, progression and reward feedback. [Claude Fable #806](https://github.com/ArndRosemeier/Solvane/issues/806) informs earned recognition, hall trials and learning from defeat. [Codex #807](https://github.com/ArndRosemeier/Solvane/issues/807) informs repeated tactical opportunities, equipment secrets and consequences. [DeepSeek #808](https://github.com/ArndRosemeier/Solvane/issues/808) informs the sequence of existing rewards and the measurement plan.

Keep the wider proposals available for separate work. Full mastery paths, companion equipment, faction privileges, salvage, crafting and endgame progression do not need to ship before the first outing can be tested.

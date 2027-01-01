# Treasure and enchanted equipment

**First playable version · 0.663.** [Items](ITEMS.md) and [Loot](LOOT.md) describe
the underlying systems. Game data owns the numbers.

- [Treasure rolls](../rules/src/loot/treasure.rs) reserve an aspect and a compatible
  base even at level one. [Seven recipes](../data/loot.json) are exclusive to treasure.
  A piece still carries one aspect. A trigger can apply any number of ordered effects,
  including repeated kinds, through the combat evaluator. Old single records still load.
- [Site selection](../game/src/dungeon/delves/treasure.rs) uses existing occupants,
  real camp plans, sheltered passages and habitat pockets. [Tune the weights](../data/world/treasure.json).
  Opening a cache shows its [loot window](../game/src/loot_click.rs), as on a corpse:
  players [take](../game/src/host_cache.rs) one thing or all that fits, each thing once
  per world, shared; a toast names what they took. A chest, a reliquary or a
  hiding place holds one piece of loot and nothing that has no use (Arnd, 2027-01-01).
  Keys and quest items stay separate.
- Borrowed Stature covers spell illusions while the ring is intact and worn. Spell
  time continues underneath. Removing the ring reveals any remaining spell or the
  original character. The disguise affects looks and faction recognition. The
  character keeps their original collision size, ancestry and stats.
- [Paired dyes and weapon colours](../data/looks/items.json) follow the item.
  The local Treasure Seeker checks nearby eligible caches. Emberstride leaves
  [cosmetic footprints](../game/src/footfall_fx.rs). Springheel changes jumps.
  The mechanical spring animation, multiple aspects per item, a broader regional
  library and live multiplayer playtesting remain open.

The rest of this page describes the design target. Unchecked milestones include
features already implemented that still need wider verification.

A player notices a blade taking on a blue sheen near a waterfall. The glow strengthens
on the wet ledge behind it. A strongbox holds a pair of brass spring boots. On the way
out the player reaches a high shelf they had walked past twice. That is the loop we
want to reward throughout levels 1–50. The gear a character wears should tell something
of where they have been.

## Decisions to preserve

- An interesting place can hold treasure. Most treasure is guarded by nearby inhabitants.
  Sometimes observation or a difficult approach is enough. Leave some places empty.
- **Every treasure chest awards at least one genuinely enchanted item, even at level 1.**
  Keep ordinary early creature drops and the safety of starter hunts intact.
- One shared effects format and execution path supports any number of composable effects.
  Equipment supplies passives and automatic responses. A spell, augment, creature,
  consumable or piece of gear can reuse the same underlying action.
- **Equipping and removing gear are the only deliberate controls for item magic.**
  No dedicated activation button, inventory use action, cast or hotbar slot. An item that
  turns its wearer into a halfling does so immediately while worn. Take it off and the
  previous appearance returns. Put it back on and the halfling returns.
- Most enchantments can fit several items. Give each equipment type a small number of
  distinctive possibilities. Restrict the recipe to the gear that makes sense for it.
- Loot should visibly change the wearer. Preserve material detail and regional identity.
  Small, responsive signs of magic are welcome. **Large emissive effects should be rare**
  even at the highest rarity.
- Let equipment change how a player travels. Reward creative shortcuts and protect only
  essential progression gates. Preserve a safe way out when the item comes off.

## Delivery order

- [x] **1. Shared effects and eligibility.** Load existing abilities, augments, items and
  saves. Prove a multi-effect enchantment, repeated effect kinds and a feet-only recipe.
  Start with Emberstride and Springheel as the first two footwear designs.
- [ ] **2. Equipment appearance.** Carry one rolled appearance from inventory to the
  dressed actor. Demonstrate two same-base, same-tier pieces that look distinct, a
  slowly shifting blade and fading fire footprints in motion.
- [ ] **3. Themed item generation.** Use the existing roller for common regional finds
  and authored treasures. Verify a useful low-level enchantment can always be built.
- [ ] **4. Place and claim treasure.** Demonstrate a guarded cache, an unguarded discovery
  and a Treasure Seeker weapon reacting to both. Verify the whole loop in a real world
  save and in co-op before distributing it broadly.
- [ ] **5. Expand the library and tune.** Sample many seeds and all active regions.
  Add traditions, equipment-specific powers, hand-authored signatures and visual variants.
  Publish player-facing descriptions and manual entries from the same data.

## 1. One effects system

Follow [ability execution](../docs/ARCHITECTURE.md#ability-execution).
Today [Effects](../rules/src/data.rs) has single fields for some kinds such as damage
and heal. [Item](../rules/src/loot.rs) has one optional aspect. [Gear](../rules/src/gear.rs)
turns an aspect's status into a passive whose triggered effects already reach
[the fight evaluator](../rules/src/fight.rs). Each `Proc` has a trigger, chance, internal cooldown, condition and an ordered
list of effects. `Fight::land_part` already iterates the base ability and its augments.
Keep the same ordered execution when adding new trigger types.
Pay once and roll the trigger once for the whole sequence. Preserve the existing
caster/area split and switch-off behaviour.

**Proposed authoring model.** An item can reference an ordered list of enchantments.
Each recipe declares eligibility, budget cost, tags and one or more rules. Each rule
describes when it runs, optional conditions, target, chance, cooldown, stacking policy
and an ordered list of shared actions. Multiple actions of the same kind must survive.
Keep stable source identities so removing one ring leaves the other ring's effects intact.

**Trigger and condition ideas.** Reuse existing combat events for hits, critical hits,
being struck, blocks, kills, casts and low health. Consider a grounded step,
a jump, entering water, taking a fall, gathering, opening a chest or discovering a place.
Being in a cave, outdoors, at night, stationary or below a health threshold can qualify a
rule. Only evaluate a condition when its inputs change or its trigger fires. A utility
item must still work outside combat.

| Recipe | When and under what conditions | What happens |
| --- | --- | --- |
| Emberstride · feet | While worn | Increase running speed |
| Emberstride · feet | Each grounded running foot contact | Leave one short-lived fiery print at that foot |
| Springheel · feet | On a valid grounded jump | Increase launch impulse and animate the spring compressing and releasing |
| Treasure Seeker · weapon | While an eligible unopened cache is nearby | Blend the blade toward a faint glow, then fade as distance increases or the cache opens |
| Living metal · compatible finishes | While visible | Slowly shift between two unusual hues while retaining the original shading |

- Normalize existing effect records and legacy single aspects on load. Preserve execution
  order, target selection, costs, trigger behaviour and seeded identities. Use the same
  evaluator for ordered actions. Existing active abilities stay on `Fight::use_ability`.
  Passives contribute through existing gear aggregation. Triggers reuse the shared
  resolution path. Keep movement, inventory and rendering in their existing owners.
- Extend [aspect eligibility](../rules/src/items.rs) beyond `SlotGroup` to exact slots
  and item families. Feet are a subset of armour. Shields are a subset of off-hand items.
  Use one eligibility check in generation, crafting, validation and previews. Keep signature
  aspects out of random pools. Reject incompatible authored combinations at load time.
- Derive persistent effects from the current effective loadout. Reconcile on equipment
  changes, login and resync. Keep the underlying character intact. Define precedence for
  overlapping disguises and remove only the departing source. Test a halfling disguise
  over an existing illusion, then remove each in either order. For instant effects use the existing
  regeneration penalty. Do not introduce a separate gear-swap penalty or lockout.
- Bound event chains, prevent self-trigger loops, define duplicate stacking and respect existing
  cooldowns. Test equip, unequip, breakage, death, save/load and guest reconnect.
  An arbitrary-length list does not imply an unlimited power budget.
- Drive cosmetic footprints from existing alternating foot contacts. Any damaging trail
  is a separate, explicitly budgeted gameplay effect with host-owned positions, duration,
  target checks and hit cadence. Frame rate and graphics settings must never decide damage.
- Route speed and jump changes through shared movement and co-op validation. Test slopes,
  head clearance, landings, repeated jumps, dismounts, locked gates and removal mid-air.
  Check that other sources can reuse the effects without a branch on a named item.

## 2. Make finds visible

[Outfit selection](../game/src/outfit.rs) uses base and level for garments and tier colour,
then seed, rarity and aspect for the dye and edging. [Finishes](../game/src/outfit/finish.rs) already support cloth,
leather, plate, mail and edging. Reuse the existing brightness-preserving recolouring,
[garment layers](../docs/GARMENTS.md) and [held-item looks](../data/looks/items.json).
Include the resolved appearance in outfit change detection and cache keys. Swapping two
equal-level copies of one base must visibly update the character.

Combine primary and secondary dyes, trim, surface finish, ornament and optional magical
responses. Use material masks to separate cloth, leather, metal and edging. Later add
silhouette changes such as raised collars, overlapping plates or shoulder pieces with
animation and clipping checks. Preserve the same appearance through trade, saves, character
selection, equipment previews and multiplayer.

| Visual family | Ideas to keep |
| --- | --- |
| Material | View-dependent iridescence, slow colour drift, dark void metal with a violet sheen, shifting spiritweave patterns |
| Place and time | Moonlit silver, frost crystals in cold air, embroidery taking on local vegetation colours, a ring darkening near undead |
| Combat | Ember veins, steel reddening during combat, a health pulse, runes appearing as a ward activates, embroidery stirring near enemies |
| Discovery | A faint proximity glow and a momentary gleam on a successful claim, with a change in pattern as well as colour |

Common gear can have beautiful workmanship. Uncommon finds may have an unusual sheen.
Rare pieces can react to events. Exquisite and Mythic items can have distinctive combinations
or a unique silhouette. Treat rarity's emissive cap as a ceiling. Check readability in daylight,
at night and in a crowded party. Preserve useful cues at low quality and with reduced motion.

Keep character maps at or below 512 px. Share textures, masks and shader variants.
Prepare and cache finishes off the main thread. Animate parameters on the GPU. Query nearby
treasure once per interested player through a spatial index at a modest rate, then interpolate
locally. Avoid per-item world scans, per-frame texture generation and a light per footstep.

## 3. Regional loot and distinctive finds

Extend [item budgets](../data/items.json) and [loot traditions](../data/loot.json)
through `Rules::loot`. Let region, inhabitants and site history jointly bias compatible
materials, names, affixes, visual palettes and powers. A player should be able to seek
fire gear in a volcanic cult's territory. Keep hand-authored legendaries tied to particular
enemies or places alongside procedural variations. Save the roll so returning, trading or
changing density cannot reroll a find.

| Illustrative find | Appearance and powers |
| --- | --- |
| Emberheart · dwarven cuirass | Blackened steel, copper engraving, fire resistance, a retaliatory burst and a low-health stone defence that lights the seams |
| Mantle of the Drowned | Tarnished silver on deep teal, underwater breathing, faster swimming, improved healing in water and occasional spectral drops |
| Thornmother's Grasp · gloves | Moss-green leather with branching embroidery, stronger nature magic, a chance to root attackers and cheaper summons |

**More candidate powers.** Start with one or two distinctive powers per equipment type.
The library below is a backlog. These examples do not commit the game to every trigger.

| Equipment | Possibilities |
| --- | --- |
| Boots | Emberstride, Springheel, Featherfall, Waterwalker, Ghoststep, temporary Frostpath, better footing on steep slopes |
| Gloves | Giants' Grip for climbing, Spellweaver for occasional mana savings |
| Helmet | Eyes of the Deep for darkness, True Sight for invisible creatures |
| Cloak | Windcatcher for gliding, Chameleon for concealment while still |
| Shield | Mirror Ward for reflection, Unyielding for knockback resistance |
| Belt | Bottomless Pouches for carrying capacity |
| Weapon | Treasure Seeker, Soul Harvest for healing on kills |
| Ring or necklace | Halfling disguise while worn, Second Chance against a fatal blow, Deepbreath for underwater travel |

## 4. Treasure in the world

Extend [wilderness generation](../docs/WILDERNESS.md) and authored dungeon fixtures.
Give each site suitable candidate spots. Rank them by shelter, accessibility, local danger,
history and sightlines. Use deterministic selection, spacing and stable site IDs across cell
boundaries. Check the actual supporting floor, interaction reach, lid clearance and route
to the reward. A cave chest belongs under the roof, accessible from the passage.

| Site | Example and reason to look |
| --- | --- |
| Cave or lair | A lost traveller's strongbox beside remains, or possessions collected by a resident pack |
| Bandit camp or ruined watchtower | Stolen cargo under guard, with a broken cart along the old road as a clue |
| Ruins or abandoned mine | A ceremonial reliquary or a miner's locked tool chest off the main route |
| Waterfall or summit | An unguarded ledge cache or a forgotten expedition pack reached by observation and traversal |
| Shipwreck | The captain's coffer in a sheltered part of the wreck |

Use compatible existing inhabitants as guards. Preserve intentional unguarded finds and
starter-level safety. A reduced density setting may remove guards without moving treasure.
A hidden cache should remain discoverable without a particular item. Use tracks, bones,
discarded gear or damaged scenery to suggest what happened without needing a quest marker.

**Reward contract.** For every treasure chest, including existing treasure fixtures, reserve
one guaranteed enchanted equipment roll before extras. A reasonable initial floor is
Uncommon with at least one functional magical benefit. Validate the benefit explicitly.
The existing `Item.magic` flag governs Magic/Silver hits and tier rules. Neither that flag,
an attractive dye nor a rarity label alone fulfils the guarantee. Preserve quest goods,
keys and scripted rewards. Audit which existing containers are treasure and which serve
only as storage or progression fixtures. Provide a deterministic level-appropriate fallback
if filtering exhausts the pool. Leave ordinary creature drop odds alone.

**Claim contract.** Extend [the host cache interaction](../game/src/host_mechanisms.rs)
from its single reward where needed. Keep `Intent::Interact`, reach and obstruction checks
and existing inventory operations. Persist the cache identity, claimed contents and reset
state. Full bags, simultaneous opens, interrupted looting and reconnects must neither erase
nor duplicate the guaranteed reward. A claimed chest stops signalling to treasure gear.
Prefer a longer reset than nearby guards. Decide shared versus personal claims, reset clock
and exact timing before shipping, then expose the policy in player-facing text.

## 5. Evidence before rollout

- [ ] Load old gear and compare existing ability, augment and proc results. Exercise two
  effects of one kind in sequence, two equipped sources and a deliberately recursive trigger.
- [ ] Roll many seeds across levels 1–50, eligible slots, regions and treasure sources.
  Report empty pools, duplicates, benefit distribution, over-budget combinations and the
  worst outliers. Require zero missing guarantees and zero incompatible slot rolls.
- [ ] Survey guarded and unguarded sites at normal and reduced density. Check each region
  for plausible placement, accessible approaches, variety and appropriate starter levels.
- [ ] Demonstrate the opening story in-game. Check the weapon cue before and after a claim,
  reuse of the boots after a save, and two players reaching the same chest together.
- [ ] Capture moving, worn gear in the real renderer and measure frame cost, memory and
  main-thread work in a crowded scene. Verify tooltip, manual and actual behaviour agree.

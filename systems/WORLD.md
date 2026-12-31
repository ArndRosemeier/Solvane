# World rules: economy, death, AI, quests, co-op and saves

Systems pass 2 (0.009). This fills the economy, death, AI, quest, co-op and save gaps from [`GAPS.md`](./GAPS.md) (ECO, DTH, AI-01..07, QST, COP, SAV, CRF-06, CRF-07). **The numbers live in `data/`; this page explains them.** Data wins over this page and over the bible.

| File | Holds |
| --- | --- |
| `data/economy.json` | Currency, item value, vendor buy/sell, the wage curve, named prices in hours of wage, faction and race price modifiers, vendor restock, inventory, bank, consumables, campfire. |
| `data/death.json` | Echo Penalty, Ashen XP Debt, gravestones, the four recoveries, release and waiting, corpse drag, Summon Remains, death in co-op. |
| `data/ai.json` | Aggro radius, light and stealth, player vision in the dark, social pulls, leashing, fleeing, respawns, day/night swap. |
| `data/quests.json` | Quest types, journal, dialogue, rewards, trainers, the relic stages. |
| `data/session.json` | Party size, who owns what in co-op, loot and XP sharing, mentoring, host leaving, joining, pause, network budget, saves and save versions. |

All five load strictly with the rest of the rules (`Rules::load`); the formulas among them are functions in `rules/src/world_rules.rs`.

## Economy (ECO-01..05, LOT-13)

- **Coin**: copper, silver (100 c) and gold (100 s); names are placeholders for the naming pass. Coin weighs nothing. Loose coin in the purse stays on your gravestone when you die; banked coin is safe.
- **Where coin comes from**: humanoid, skeleton, dragonkin and giant mobs carry coin (`loot.json` → `coin`, `3 + 0.8·L + 0.06·L²` copper for a Standard, ×0.5–1.5, more for higher ranks); everyone else drops trophies to sell. Vendors pay 25% of an item's value.
- **The wage**: income per hour of steady killing at level L, at 50 even-con Standard kills an hour: about 3 silver an hour at Lv 1, 43 s at Lv 30, 1.3 gold at Lv 60 (`economy.json` → `wage`). A pin keeps the wage within 5% of what the loot data really pays, so when drops change, every price moves with them.
- **Prices are in hours of wage**, at the level that matters (the player's, the item's or the ability's): a class ability from a trainer one minute per unlock level up to 0.4 h, a Grave-Keeper tithe 0.25 h, a night at an inn 0.02 h, a Spire-Stone 0.3 h, a Way-Spire Keeper for the party 0.5 h, the Harbor Skiff 0.05 h, a Loom-Reforge fee 0.3 h (materials on top), a vendor bag 1 h, a plain horse 5 h at Lv 15 (mounts from Lv 15), potions 0.03 h. Item value is `3 × budget(iLvl) × rarity value` copper (Common 1, Uncommon 2.5, Rare 6, Exquisite 15, Mythic 40).
- **Price modifiers** (ECO-03): faction standing (Ally −15%, Warmly −10%, Kindly −5%, Amiably and Indifferently 0, Apprehensively +15%, worse: no trade) plus race (Human −5%) add up and clamp to −20%..+15%.
- **Restock**: vendors restock every Solvanic day (72 real minutes). There are no seasons in v1. Loom-Forged vendors: see [`LOOT.md`](./LOOT.md).
- **Inventory** (ECO-04): a 16-slot backpack and 4 bag slots (vendor bags 8 slots, crafted 10–16). Stacks: consumables 20, materials 100, ammunition 200. There is no carrying capacity (removed 0.063): items keep a weight for flavour, but nothing slows you down.
- **Bank** (ECO-05): 32 slots per character in every capital and major town, +16 in the inner-sanctum vault at Warmly; one 16-slot Heirloom Chest shared by all characters of one player on one machine.

## Consumables and campfires (CRF-06, CRF-07)

- Healing (35% health), mana (30%) and endurance (40%) potions share one 90 s cooldown. Resist phials (+45 to one channel for 10 min) do not.
- **No hunger or thirst.** Cooked meals are eaten at a campfire for a 45-minute Well-Fed buff; Magician conjured food needs no fire.
- A lantern burns one flask of lamp oil per 60 real minutes lit; a torch burns out after 30; lightstones and censers need nothing.
- Basic ammunition is unlimited from an equipped quiver or thrown weapon; special arrows (silver-tipped, blunt-head, barbed snare) are used up.
- Reagents: Coffin-Shard (Summon Remains), Star-Ash Mote (spell research and scribing), Kindling (campfires). Teleports need none.
- **Campfire**: one Kindling bundle, out of combat, no awake hostile within 15 m, indoors and in dungeons too, one per party, lasts 120 s, resting regeneration ×4 for everyone within 6 m. 04's "30–60 s" is canonical; to make ×4 and 30–60 s agree, resting health regeneration is now 0.75% a second (`combat.json`), so empty to full takes about 33 s at a fire and 133 s without.

## Death and recovery (DTH-01..07)

Below the XP debt threshold (level 5 in `data/death.json`), a fall leaves no new gravestone, Echo penalty or debt. You keep your purse. Gear still wears, and you can wait for a resurrection or release. A stone from an older save keeps its coin until recovered.

From that threshold onward the following rules apply.

- **Echo Penalty**: stats from equipped items −20% until recovered; never stacks.
- **Ashen XP Debt**: each death adds 10% of the level's XP-to-next, capped at one level's worth; while in debt, half of every XP gain pays it off. You never lose a level.
- **One gravestone per character**; gravestones never decay. Dying again while fractured moves the old stone's coin into the new one and the old one dissolves.
- **Waiting or releasing**: you may wait at your body up to 5 minutes (for a resurrection or a Rogue's drag) or release at once; solo players get the release prompt immediately. A resurrection on your gravestone works any time later too and brings a released player back to it (this settles 01's "hours of resonance" against 04's "awaken immediately").
- **Recoveries**: walking back clears the penalty, returns the coin and removes half the debt; a Grave-Keeper (0.25 h tithe) or a night at an inn clears the penalty and returns the coin but keeps the debt; a resurrection clears the penalty, returns the coin and removes the debt share its spell says (Paladin 85%, Cleric 96%).
- **Corpse drag** (DTH-05): moves a party member's body that has not released yet, 20 m at half speed; gravestones cannot be dragged.
- **Summon Remains** (DTH-04): one Coffin-Shard moves a party member's (or your own) gravestone from anywhere in the same dungeon, or within 1 km in the open, to the Necromancer. 02's "coffin-stones" is now "Coffin-Shards".
- **Durability**: −10 on every equipped item per death (`items.json`).
- **In co-op** (DTH-07): death rules are per character. On a wipe everyone releases to their own bind point in the host's world; a guest's first bind point there is the host's until the guest binds. A guest who leaves with a gravestone still in the host's world gets an automatic Grave-Keeper recovery without the tithe.

## AI, aggro and spawns (AI-01..07)

- **Aggro radius** (AI-01): Minion 9 m, Standard 12, Veteran 14, Boss 18, Sovereign 22, scaled by `aggro.per_level` in `data/ai.json` and bounded by `min_mult` and `max_mult`. Gray-con mobs ignore you unless they are undead, constructs or outsiders.
- **Light and darkness**: at night and underground, mobs without darkvision notice you at ×0.6 when your lantern is out. With a light you are noticed as by day (`lit_mult`, 1.0 until the dungeons are laid out for more). `aggro.senses_strength` turns all of it down.
- **What you notice** (`data/perception.json`): every enemy becomes apparent at one distance, by its size and kind; Cunning stretches it (×0.5 to ×2). Only what was noticed is on the minimap and has a name over it. Behind a wall it is a question mark at half the distance. A few creatures lie in wait and are noticed only from close by.
- **Stealth** (AI-05): sneaking (a quiet walk, for a class with the skill) halves the radius at full skill; stealth rating above the mob's detection shrinks it further (`× 100 / (100 + edge)`), never below 15% of normal; a lit light cancels sneaking. Sylvan Forest-Meld ×0.7, Shadow-Panther at night ×0.8.
- **Seeing in the dark**: players can see and tab-target unlit things up to 8 m (normal vision), 20 m (low-light), 40 m (infravision, warm targets only beyond 8 m; ultravision). 04's "vanish past 8 m" is a gameplay rule, not only a look.
- **Social pulls** (AI-02): pulling one mob pulls its whole camp and same-family, same-faction mobs within 9 m; humanoids at half health call for help within 15 m.
- **Leash and reset** (AI-03): a mob gives up 80 m from its spawn anchor outdoors (50 m in a dungeon) once it has taken no damage for 6 s; outdoors also once it has run `gives_up_m` of its pace from where the fight began (45 m for wolves and cats, 60 for people, 65 to 70 for the slow ones); or 6 s after you cross a Sanctuary Threshold (towns, waystations, dungeon entrances); it walks home immune and recovers gradually at the normal out-of-combat rate. Arriving home does not refill HP.
- **Fleeing** (AI-04): humanoids flee at 20% health, beasts at 15%, giants at 10%, at 70% speed for up to 40 m, then turn and fight. Undead, constructs, spectral and dragonkin never flee. Runners (Gnoll runners) fetch 4–6 allies within 60 m. Snares and roots stop a flight.
- **Respawns** (AI-06): Standard 6 min outdoors, 18 min in dungeons; Veterans 10 and 24 min; ±20%. In a dungeon nobody comes back while a player is inside, nor within 5 min after the last one left. A named sits on a placeholder's spot: each placeholder respawn has a 10% chance to be the named instead. Bosses return after 2 h, Sovereigns after 6 h. All timers run on world time (time the world's host plays).
- **Day and night** (AI-07): spawn points hold a day, a night or an always population. At dusk and dawn mobs of the wrong half leave once no player is within 60 m and they are not fighting; a fight in progress is never interrupted.

## Quests and NPCs (QST-01..04)

- **Types**: kill, collect, deliver, turn-in, bounty, explore, escort. A journal lists quests with the giver's words. The maps and [quest signs](MAP.md) show each character’s next conversations, available work and ready hand-ins.
- **Collecting is real** (0.111): what a collect quest asks for lies in the bags, and the turn-in takes it. A quest thing (a Bone Fetish) lies on the bodies of the creatures that carry it only while you are on that step, and no vendor buys it. Ordinary loot a quest takes (a mob family's trophies: Gnoll Fangs for the Yeomanry's bounty) drops as always, counts from the moment the quest is taken, and is marked "Quest item" in the bags, the loot window and its tooltip even before, so it is not sold blindly. Sold or destroyed things open the step again. In a party the body holds the looter's quest thing; the others on the quest get theirs straight into the bags.
- **Talking** opens the speaker’s quest list alongside their dialogue. Each row gives the recommended level and availability. A follow-up is listed only once the quests before it are done. Choose a title to preview the work and rewards, then **Take it** to accept. **Continue** advances the selected errand or questions a witness. Ordinary conversation can still link to local lore. The speaker reviews rewards before hand-in.
- **Rewards**: quest XP = `kill_xp(quest level) × white × kill equivalents` (small 1.05, normal 2.1, big 4.2, relic stage 8.75: scaled with the faster curve of 0.075); coin 0.05–0.5 h of wage; normal and big quests offer a choice of 3 items rolled for your class (Uncommon, Rare). To supply the planned 35% of all XP, each level needs quests worth about 0.54 × that level's kills: about 4–5 normal quests per level at Lv 10. Bounty boards repeat once per Solvanic day.
- **Trainers** (QST-04): class abilities are bought from guild trainers at or after their unlock level (one minute of wage per unlock level up to 24 minutes, Indifferently or better with the guild). Rare level 30–60 grimoires come from spell research and drops.
- **Relics** (QST-03): handed over at the end of the first stage at Lv 45 (Exquisite iLvl 48, signature at half strength) and upgraded at 50, 55 and 60, ending as 06 §3.7's Mythic iLvl 64; soulbound. Steps and places come with the content pass.

## Co-op (COP-01..08, LOT-12)

- **Up to four players**; pets and charmed mobs do not count.
- **Ownership** (COP-01, COP-02): a character lives on its player's machine and goes wherever its player joins; everything it gains in a host's world (levels, items, coin, bank, faction, quests, map knowledge, first kills, bind points) comes home with it. The world (who is alive, timers, bosses killed, doors, gravestones in it, clock, weather, vendor stock) belongs to the host. Quest kill and collect credit goes to every party member who has the quest.
- **Loot** is personal ([`LOOT.md`](./LOOT.md)). **XP**: members within 100 m share a kill; the party earns kill XP × 1.0 / 1.2 / 1.4 / 1.6 (for 1–4 players), split evenly; the con comes from the highest-level member.
- **Mentoring** (COP-04): a player 6+ levels above the lowest member may mentor down to within 2 levels of them: stats and abilities as at that level, item stats capped at iLvl level + 5; XP and loot then count at the mentored level.
- **Host leaving** (COP-03): guests get 30 s warning, are saved and go back to their own world where they left it. No host migration, because the world's save lives with the host.
- **Joining** (COP-05): beside the host, once the host is out of combat (at most 60 s wait).
- **Pause** (COP-06): solo games pause fully, even in combat; co-op never pauses. Clock, day and night and galleons follow the host's world.
- **Group teleports** (COP-07) take party members within 30 m of the caster; Call of the Hero summons one member from anywhere in the same world.
- **Network** (COP-08): host-authoritative over gamehub; guests send commands (movement intent, ability and target); the host simulates at 20 Hz and sends snapshots at 20 Hz within 120 m and 4 Hz beyond; budget 16 KB/s per guest; tab-target combat stays playable to 200 ms round trip; guests predict only their own movement.
- **The code** (0.030): crate `coop` on gamehub's Rust client (pinned in `Cargo.toml` like Engine). A `Host` opens a room (party size and leave warning from `session.json`), seats guests 1 to 3, hands their intents to the game with the seat, and publishes each 20 Hz tick's event stream with acks of the guests' intents; a `Guest` brings its character, starts from a snapshot, follows the ticks and asks for a fresh snapshot if one goes missing. Host and guests must run the same build (the room's lobby entry says which). The host quitting or dropping ends the session for guests (`HostGone`). Guest intents go out in batches (at most 30 messages a second) under gamehub's 60-a-second limit. Not yet: the near/far snapshot rates and the per-guest budget check (one stream for the whole room for now); a gamehub app id and key for Solvane on games.futuremagic.de.

## Saves (SAV-01..03)

- **Two kinds of file** (SAV-01): one per character (portable: what the player owns) and one per world (the host's: spawns, timers, bosses, gravestones, clock, weather, vendor stock).
- **When** (SAV-02): autosave every 120 s of play out of combat and on level-up, death, quest change, joining, leaving and quitting; manual save anywhere out of combat; 3 rotating backups of each file. Any number of characters per world; a character's home world is the one it was made in.
- **Versions** (SAV-03): every save names its format number. Loading an older save runs the migrations in order (one per format change, each with a fixture test); a save from a newer game refuses to load and names both versions. Content ids are stable; removed items turn into their vendor value in coin, removed abilities are refunded.

## The world itself (pass 3, 0.024: WLD-01..12)

`data/world.json` holds the world's own rules. Its statuses use the same `StatusDef` the combat seam applies.

- **One seamless world** (Arnd's decision): five continents, each one streamed landmass. Galleons link Veridia, the Emerald Reach, the Ashen Archipelago and the Frozen Crown; the Under-Roots are reached on foot from the Emerald Reach.
- **Clock**: 72 real minutes a day (dawn 8, day 36, dusk 8, night 20), 360-day years, starting at dawn on day 91 of 612 AS. The clock **runs only while the game is hosted**: a solo pause stops it and nothing moves while no one plays. A Crown-Tide (two nights) comes every 28 days. **No seasons in v1**: the date advances and festivals fall on it, but the world keeps its late-spring look.
- **Star-Ash**: a quiet Ashfall on 20% of clear nights and on every Crown-Tide night drops gatherable clusters and wakes undead patrols. A Squall (every Crown-Tide, 3% of other nights) brings Ash-Choke for the unsheltered and Squall Ferocity (+15% damage) to undead and Blighted foes. Over 110 hours of play that is 6–8 Crown-Tides (pinned).
- **Movement**: walk 0.4×, sprint 1.3× out of combat for Endurance, swim 0.6× with 30 s of breath, falls safe to 6 m and lethal at 22 m. Run-speed buffs share one stacking group; a mount replaces them.
- **Mounts** from Lv 15, bought or earned by faction, 35–65% faster. Paladins and Shadowknights summon their own at 20. **Riders dismount to fight**: there is no mounted combat.
- **Travel**: a galleon leaves each port every 15 minutes and sails 4–8; resting in the hold runs the voyage 4× faster (in co-op only when everyone aboard rests). Way-Spires and the Wizard's Translocate are the fast lanes.
- **Bind**: one bind point. Pure casters bind themselves at any outdoor spot outside dungeons; Clerics, Druids, Shamans and Wizards bind others at temples, shrines and Way-Spires; everyone else binds with an NPC.
- **Exposure**: Ash-Choke in Squalls and Chill in the Frozen Crown at night, both kept off by a campfire within 6 m or a roof (Chill also by a lit torch or cold resist at your level). Fog and rain shorten sight.
- **Magic places**: Primal casters pay 20% more mana in Blighted regions; casting within 15 m of a fractured ley-node causes Ley-Burn.
- **Size**: spaces are never closed to a race. Low spaces have 2.4 m clearance; **Giantkin crouch there** at 70% speed unless Shrunk.
- **Vision**: what normal sight, low-light, infravision and ultravision show; tab targeting cycles only what you can see.
- **Utility tags** (0.025): what the world tags of utility spells do (levitate, invisible, water breathing, shrink...); the spells themselves are in the class files ([`PROGRESSION.md`](./PROGRESSION.md)).

The bestiary, bosses and zones are in [`BESTIARY.md`](./BESTIARY.md); factions and deities in [`SOCIETY.md`](./SOCIETY.md); crafting and gathering in [`CRAFTING.md`](./CRAFTING.md); masteries, skills, pets and utilities in [`PROGRESSION.md`](./PROGRESSION.md); endgame and UI in [`ENDGAME_UI.md`](./ENDGAME_UI.md).

## Still open

- The simulator does not use aggro, fleeing, leashing or consumables; the rules are formulas in `world_rules.rs` (aggro, debt, prices, XP split) and data the game will read.
- See [`GAPS.md`](./GAPS.md) for the few rows still open.

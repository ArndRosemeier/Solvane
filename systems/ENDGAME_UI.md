# Endgame, controls and HUD

Systems pass 3 (0.024). Fills END-01..04 and UI-01..05 from [`GAPS.md`](./GAPS.md). **The numbers live in `data/endgame.json` and `data/ui.json`; this page explains them.** Data wins over this page and over the bible. `Rules::threat_warning` is the only place the threat warning level is read.

## Access: the Loom-Key (END-01)

One access path. Four personal **Sovereign Veil-Seals** together forge the character's **Loom-Key** in a Way-Spire. The quest `access.forged_by` does it (*Four Pieces, One Voice*, level 60), and the key is its keepsake:

| Seal | Where | Boss | Reagent |
| --- | --- | --- | --- |
| Seal of the Crucible | Sunken Forge of Bel-Khaz | Runesmith Thorek | none |
| Seal of the Shattered Fang | Ziggurat of the Shattered Fang | Azzaroth | a shard of his heart |
| Seal of the Astrolabe | Vault of the Pale Conclave | Magister Malveron | Astrolabe Key of the Outer Veils |
| Seal of the Frozen Crown | Frozen Crown | King Torvald or Kaelithra | Veil-Touched Dragon-Tear (dragon side) |

The bible's Astrolabe Key and Dragon-Tear were separate keys; they are now reagents of two seals, so there is one key. "Crafted or earned" (01 §4.1) is the same key. The faction triangle decides which side of the Frozen Crown seal a player can reach.

**The story leads to the seals** ([chapter 08](../world_bible/08_the_loom_key.md), Arnd 2026-12-25). `access.story` in `data/endgame.json` is its first quest, and each seal may have a `lead`: the quest from which on the character knows where the piece lies, and what the journal then says of it. A quest waits for a piece with a step of kind `seal`; a piece earned before counts, and that step is passed over. The journal's **Loom-Key page** (`game/src/quest_ui/loom_key.rs`) is there from the first story quest or the first piece on. It draws the key in its four parts and inks in what is found.

There is nothing to gather or craft for it (Arnd, 2026-12-25). The key has a slot of its own in the bags, beside the home stone and the dungeonometer. When it is forged the nearest Way-Spire sings for everyone near (`Host::spire_sings`, `game/assets/fx/spire_voice.json`).

## Tether (END-02)

Any one sealed party member opens the portal. Unsealed friends enter as **Tethered Companions** with boss participation, loot rolls, quest credit and seal progress. If the anchor leaves or dies out of the realm, companions are pulled out after 60 s.

## The planes (END-01, END-04)

- **Every plane mob is level 60.** Planes get harder by rank (standard, veteran, boss, sovereign), not level; solo players close the gap with Heroic Over-Power.
- **v1.0 ships tiers 1–3**, six realms: the surface Veil-tears (tier 1), the four Elemental Veils (tier 2, Loom-Key), the Astral Shard (tier 3, Loom-Key and all four Elemental anchors).
- The nine Throne Dominions (tier 4) come after 1.0.

## After the cap (END-03)

- XP earned at 60 fills **Renown**. Every 250,000 Renown (about 2 hours at the cap) unlocks one **title** from the deeds the player has met (Veilwalker, Thane-Friend, Bane of Vaelryx, Lone Legend...). Renown gives no stats.
- Faction **Ally** tiers unlock capstones: a seeded cosmetic or a capital vendor of that faction's relic templates.
- The class relic lines (`quests.json` relics.lines) run to stage 60.
- **No alternate-advancement points.** Power after the cap is gear, over-power and the relic.

## Controls (UI-01, UI-02)

- **Tab targeting** (Arnd's decision): Tab / Shift+Tab cycle enemies, F1 self, F2–F5 party, F assists, left click picks a unit or nameplate. Only units the player can see are cycled (`world.json` vision).
- WASD moves; the mouse with the right button held turns; Q/E turn. **No click-to-move**: it fights the walk-and-turn feel of tab-target combat.
- Four hotbars of 12; one bar holds a whole kit. Every key can be rebound.
- Controller is supported: sticks move and look, R1/L1 cycle enemies, L2/R2 switch three layers of face-button bars.

## HUD and feedback (UI-03..05)

- Frames are brass orrery rings holding cracked moon-glass (Arnd, 2026-12-06: the Pale Crown orrery for the HUD and play screens; frost on the glass is a cooldown or low health), drawn by Engine's `UiSkin` (`game/ui/skin.json`, `game/src/combat_hud.rs`); the map, journal and quest pages are living ink on vellum. Idle motion is slow and small (ring ticks, moons orbiting portraits, motes, a swaying compass, a pendulum target arm, breathing buff auras); nothing sweeps along the hotbar and buffs never bob. Player, target (name, con colour, health, cast bar, buffs), target of target, party, pet, hotbars, cast bar, buffs, a diegetic compass (cardinal points and the bound campfire, no quest markers), chat in co-op only, XP bar. Most of it hides out of combat.
- **Damage and healing numbers rise from whoever was hit or healed** (Arnd, 2026-12-07; before that they were off by default). Each has a short name of its cause under it (the ability or status, "Attack" for a weapon swing). Only the player's own fight shows: pale for damage dealt, gold and larger for a critical hit, red for damage taken, green with a plus for healing. A number rises once, eases out and fades in 1.3 s; numbers that land together stand beside each other; nothing bounces or bursts (chapter 05). They can be switched off. The combat log is always there. Hits also read through a flash, the target frame and sound.
- **Map**: drawn parchment, one page per named zone, inked in within 60 m of where the player has been. It shows the player, the party and the player's own notes. Quest pins and [overhead signs](MAP.md) identify people. The journal gives directions in words.
- **Threat rim**: a party member's frame gets a crimson rim when their threat on a mob reaches **90%** of what would make the mob switch to them.

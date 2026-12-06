# Factions, deities and character creation

Systems pass 3 (0.024). Fills FAC-01..07, PRG-11 and STA-07 (diplomacy) from [`GAPS.md`](./GAPS.md). **The numbers live in `data/`; this page explains them.** Data wins over this page and over the bible.

| File | Holds |
| --- | --- |
| `data/factions.json` | The standing range and nine tiers, start values per tier, alliances, capitals, the race × faction start matrix, class modifiers, the 47 factions (alliance, seat, allies, enemies, floors), changes per kill and turn-in with ripples, the Frozen Crown triangle, illusions, diplomacy, sneak-trading, Crossbloods. |
| `data/character.json` | The nine deities (triad, faction shifts and floors, quest, gear), which deities each class may follow, Grace and oath-breaking, each race's height range, deities, homeland and classes, Crossblood rules, appearance. |

`Rules::starting_standing(race, class, deity, faction)` and `Rules::standing_changes(faction, event)` are the only faction math (`rules/src/society.rs`).

## Standing (FAC-01, FAC-02, FAC-06)

- **Tiers**: Ally from +1100, Warmly 750, Kindly 500, Amiably 100, Indifferently −99, Apprehensively −499, Dubiously −749, Threateningly −1099, Scowling (kill on sight) below. Vendor prices per tier are `economy.json` price_mods (one place); validation checks the tier ids agree.
- **Starting standing** = the race's start tier for that faction (02 §5 matrix) + class modifiers + the deity's shifts, then the faction's and deity's floors. Cinderwick never starts below Apprehensively. The bible's ranges ("−350 to −600") had to become single numbers; the ones in the data reproduce the bible's own examples, which the old range could not: Necromancers and Shadowknights get −350 with Light and Verdant guards, **−1450 with the Dawnwarden temple** and **+900 with the Undercroft**, so a Human Necromancer starts Kindly with the guard, Dubiously in the Temple Quarter and Kindly in the Undercroft (pinned). Kill-on-sight deity shifts are −2400.
- **Changes**: killing a member costs Minion 2, Standard 5, Veteran 12, Boss 40, Sovereign 80; its allies lose half, its enemies gain half. Quests give the quest's size (`quests.json` rewards.faction: 25, 50 or 100) the other way round; a repeatable turn-in gives 8. Climbing from Scowling to Indifferently by killing a city's enemies takes about 9 hours of play.

## The Frozen Crown triangle (FAC-03, FAC-04)

Three powers: **Scalebound Broods** (dragons), **Stoneborn Thanes** (the giants; the Kraghold Exiles are their southern exiles, one faction) and **Rime-Vault Clans** (frost-dwarves). A deed for one gives +100 to it, −200 to its sworn enemy and −150 to the third, without ripples (pinned). Dwarves start warmer with the Clans, Drakeborn with the Broods, Giantkin with the Thanes.

## Getting past a bad standing (FAC-05, FAC-07, STA-07)

- **Illusion** replaces the caster's race in the race part of the start standing; class, deity and everything earned stay, and temple inquisitors still see a Morvath or Nyssara deity.
- **Diplomacy** (Enchanter Alliance, Bard *Song of Diplomatic Grace*): +250 temporary standing plus 1 per point of WIL above baseline up to +50, so "up to +300"; never above Indifferently on its own.
- **Sneak-trading**: in stealth within 3 m behind a Dubious or Threatening merchant (the rear arc, `combat.json` positional) you trade and turn in as Indifferently. Kill-on-sight NPCs never trade.
- **Crossbloods**: +100 toward the second parent's homeland (capped at Indifferently when the two capitals are at war), +5% faction gain from turn-ins and diplomacy.

## Deities and creation (PRG-11)

- **Nine deities** in three triads (Light and Order, Wild and Balance, Shadow and Ambition), each with faction shifts, floors, a questline and gear. `class_deities` lists who may follow whom; races list their usual deities and homeland.
- **Grace**: Clerics, Druids, Shamans, Paladins and Shadowknights draw on their deity. Killing a member of a faction their deity favours, or an oath-breaking quest choice, severs it: heals −25% and spell cost +25% until 30 penance kills of the deity's enemies.
- **Appearance**: height within the race's range; every face, skin, hair and marking Actors offers for the race; nothing locked by class.

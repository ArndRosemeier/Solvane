# Crafting, gathering, salvage and reforging

Systems pass 3 (0.024). Fills CRF-01..05 from [`GAPS.md`](./GAPS.md). **The numbers live in `data/crafting.json`** (formulas in `rules/src/crafting.rs`); prices are in `economy.json`. Data wins over this page and over the bible.

## Tradeskills (CRF-01..03)

- **Fourteen**: Smithing, Alchemy, Poisoncraft, Tinkering, Scribing, Fletching, Tailoring (cloth, leather and tack), Jewelcrafting, Cooking, and the gathering skills Mining, Herbalism, Skinning, Woodcraft, Fishing.
- **Who**: everyone may learn every craft, except Poisoncraft (Rogues: 02's *Make Poison*), Scribing (casters) and Tinkering (Goblins, or Amiably with the Cinderwick cartels). Alchemy is open to all; Shamans start with it (02 called it "exclusive"; Chapter 04 and the Silver Beak's alchemists say otherwise).
- **Skill 1–300** in four ranks (Apprentice to 75, Journeyman 150, Artisan 225, Master 300). Anyone reaches 225 in every craft; **Master rank in at most two crafts at once** (gathering is never limited). Unlearning drops a craft to 225 and frees the slot.
- **Skill-ups**: a combine below the recipe's trivial level raises the skill with chance `max(0.03, 0.4 × (trivial − skill) / trivial) × (1 + racial bonus)`; none at or above trivial.
- **Success**: `clamp(0.75 + 0.005 × (skill − difficulty), 0.25, 0.98)`. A failure loses the consumable inputs (flux, oil, thread) and keeps the main materials (pinned).
- **Stations**: forge, alchemy table, tinker bench (also a collapsible Camp-Stove), scribe desk, fletching bench, loom, jeweller's bench, campfire for cooking, and the Loom-Anvil in the seven capitals for salvage and reforging. 14 sample recipes show the shape; the full list comes with content.

## Gathering (CRF-04)

Node kinds (ore vein, herb patch, timber, fishing spot, carcass, Star-Ash cluster) with respawn times and yields; a node's tier follows the zone's level. Star-Ash clusters land only during Ashfall Showers and Squalls (`world.json` star_ash), so they come with the night sky, not a timer.

## Salvage and reforging (CRF-05)

- **Salvage** at a Loom-Anvil gives cultural scraps (Common 1–2 up to Mythic 4–6), a regional essence (25% from Uncommon, 60% Rare, always from Exquisite and Mythic) and Star-Ash Shards (0, 1, 2, 4, 8).
- **Reforge** (Rare, Exquisite, Mythic): 2, 4 or 8 shards plus one essence and the fee (`economy.json` reforge_fee). The first reforge picks one affix slot; every later charge rerolls that same slot, for ever ("locks to that slot"). Each uses one Loom-Tempering Charge (5 per item, crafted bases +2).
- **Aspect extraction**: a Rare or Exquisite item's rolled aspect can become a single-use Loom-Sigil (the item is destroyed) to imprint into a higher-iLvl Exquisite or a Mythic's open socket. Mythic signature aspects cannot be extracted.
- **Masterwork shells** from Master-rank crafters: locked cultural material bonus, quality 1.04–1.08.

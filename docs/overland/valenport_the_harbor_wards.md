# Valenport and the Harbor Wards

**In one sentence:** the land round the biggest city of the west lives off what the city throws away, and at night it comes to fetch it.

Level 1 to 5 outside the walls; the ring round the start town (600 m) is as mild as it was. Nobody has played any of this yet.

## Who lives there

| Who | Where and when | What it is like |
| --- | --- | --- |
| Midden rats, one or two | everywhere a bit, most at walls and thickets | the everyday small fight; they flee nowhere and call nobody |
| Alley dogs, one or two | thickets and copses, dusk to dawn | they hunt rats and rabbits, and leave carcasses |
| Cutpurses, one or two | broken walls, dusk and night | the only people out here; they keep off the roads because the guard walks there |
| Bilge ooze, one | wet ground | slow: one can always walk away |
| Overflow oozes | rain and storm only | what the drains cannot hold any more |
| Blacktails and restless bones of the drains | near water and walls; the bones at night and in fog | they come up from the Drain Mouth |
| Shore crabs | within 15 m of the sea | |
| Rag pickers against the road guard | now and then | a fight one may pass by, or join |

**The roads** belong to the Valenport guard: King's Causeway east to the ditch of the Yeomanry, the Coastal Spur south to where the
beat ends ([roads.md](roads.md)). Past that nobody keeps it.

**Places that change hands:** three broken walls and two thickets ([holders.md](holders.md)).

**Hidden:** a chest somebody threw away, with those who threw it, on about one place in three square kilometres.

## What comes by

- **Breakgate**, level 9: the drovers' old bull that went through the pound's rail fence. Slow at a walk, frightening at a run; the ground shakes within
  60 m. By day and at dusk.
- **All the rats at once** (14), at dawn or by night, on their way to or from the city.
- **All the dogs** (6), at dusk or by night.

## Tracks

| Track | Cunning | Ends |
| --- | --- | --- |
| `rats_hoard` | easy | something buried |
| `dogs_kill` | easy | the dogs' lair |
| `cutpurses_sack` | sharp | something buried |
| `breakgates_way` | sharp | Breakgate |
| `old_wicks_way` | rare | Old Wick, the ooze that ate a lamplighter's lantern |
| `senators_box` | rare | something buried that a senator would rather not explain |

## How it is made

`data/world/veridia/regions/valenport_the_harbor_wards.json`, the recipes `midden_rats`, `alley_dogs`, `wall_cutpurses`, `overflow_oozes`,
`drain_blacktails`, `strand_crabs`, `thrown_away_chest` and `skirmish_rag_pickers` in `data/areas/`, and the two named ones in
`data/bestiary.json`. The bull is AssetGenerator's `creature_drovers_bull`; its concept is in `calibration/valenport_wards/concept/`.

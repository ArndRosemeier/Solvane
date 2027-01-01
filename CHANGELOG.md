# Changelog

The version is in `VERSION`. It starts at 0.001 and goes up by exactly 0.001 with every merge to `main`.
A branch writes its entry on top under the heading `## next`; `tools/merge.py` gives it its number and date.

## 1.436 (2027-01-01)

- The machine that checks main (`tools/builder`) also checks Terrania, which is private, and puts its finished game for Windows on GitHub. Nothing changes in Solvane.

## 1.435 (2027-01-01)

- The test that every dungeon's dressing finds its floor is in the quick check again, with its reason.

## 1.434 (2027-01-01)

- Two more tests near 100 ms run with the slow ones now.

## 1.433 (2027-01-01)

- One more test near 100 ms runs with the slow ones now.

## 1.432 (2027-01-01)

- The Cleric's Pillar of Judgement is a column of golden light; it looked like steam.

## 1.431 (2027-01-01)

- Two more tests near 100 ms run with the slow ones now.

## 1.430 (2027-01-01)

- **Helpers are for four classes only, and no two calls are alike.** The Necromancer calls a dozen spiders that die by the blow (Carrion Brood), the Druid a wolf pack that bites hard for 15 seconds (Pack Hunt), the Shaman one white bear that holds an enemy alone for two minutes, once an hour (Bear of the Long Winter). The Magician keeps the Pebble Parade. All other processions are gone.
- **The other ten classes get one strong power at level 12**, free to use, with 10 to 15 minutes of rest: Last Stand (Warrior), Sand in the Eyes (Rogue), Pressure Point (Monk), Bear Trap (Ranger), Sworn Duel (Paladin), Dread Gaze (Shadowknight), Pillar of Judgement (Cleric), Showstopper (Bard), Turncoat (Enchanter) and Time Stop (Wizard). They help about as much against two enemies as the processions did, and everyday damage stays as it was.
- Seven lessons in Cinderwick teach the new powers and tell a new story each. Characters past level 12 know them already. Twelve new icons and a model for the bear trap, open and sprung.
- For abilities in data: `cc: turn`, `target_has_friend`, `ground.springs`, a train's `health` and `threat`, and the status tags `deathless`, `duel`, `duel_foe` and `certain`.

## 1.429 (2027-01-01)

- Plain things have no bonuses any more, of any kind (Arnd: "Mundane items still have boni. I think that should not be the case"). Plain robes gave mana, plain cloaks stealth or resistance, plain rings, amulets, charms and class items a little of this or that. That is gone, also from things you already have.
- A plain cloak has a little armour instead. A staff, wand or scepter keeps its spell power, which is to a caster what damage is to a fighter; the card shows it beside the damage, without a plus.
- Rings, amulets, charms, reliquaries, instruments, quivers and the other class items do nothing without magic, so they are always magic now and never a plain find. The curio dealer and the bowyer sell them as Uncommon. Foes up to level 5 leave none.
- A magic piece now raises only what its card promises: the small extra its kind had is gone from it too. What a class item is for shows in its magic: from about level 15 half of all quivers pierce armour, and half of all drums lend spell power.

## 1.428 (2027-01-01)

- The changelog has its entries before 1.301 again, which 1.320 had lost by mistake, and 1.322 has its own heading back.

## 1.427 (2027-01-01)

- Six more tests near 100 ms run with the slow ones now.

## 1.426 (2027-01-01)

- Four tests that had grown to about 100 ms run with the slow ones now, so that the quick check stays quick.

## 1.425 (2027-01-01)

- Every class now deals the damage its role asks for. Against one enemy of your level, wizard and rogue hurt most, then magician, monk, ranger and necromancer; druid and shaman are in the middle; warrior, enchanter, bard, shadowknight, paladin and cleric hurt less, because they bring toughness, healing or control.
- Rogue: all strikes hit about a third harder, and Cutthroat's Grit adds more damage with every level. Monk: kicks and punches hit a quarter harder, and Zen Meditation grows too. Ranger: more damage from Trail-Hardened and a stronger Quick Shot at low levels. Warrior: Iron Constitution lends the blows more weight with every level, so a warrior out-damages paladin and shadowknight at every level.
- Paladin: Sun-Lance Smite, Consecrated Ground, Beacon of Grace and Judgment of Vaelor hit softer. From level 10 Oathbound takes 30% off all damage. The bonus against undead stays.
- Shadowknight: Siphon Strike, Harm Touch and Soul-Rend Cleave cost more or hit softer, and the cleave now spends three Dread. From level 9 Grave-Hardened halves all damage taken, Siphon Strike heals for more than it deals, and Sovereign of Dusk protects instead of adding damage.
- Bard: Resonant Thrust no longer carries the whole fight; Growing Voice adds a little damage with every level. Enchanter: Psychic Lash is much weaker, and from level 4 Mirrored Self takes 40% off all damage. Against two enemies both need their sleep.
- Cleric: Solar Bolt and Smite the Wicked hit a quarter softer. Druid: Winter Orchard hits harder, so that level 60 is no step back.

## 1.424 (2027-01-01)

- Paladins are tough rather than deadly. Judgment of Vaelor (level 36) used to give back so much mana that a paladin could strike without pause, and their damage more than doubled in one level. It now hits softer, gives no mana and heals the paladin for a tenth of their health. Dawnwarden Smiter follows: its critical hits heal instead of restoring mana, and its extra hit at level 50 is smaller.
- Warriors learn to roll with the blows at level 38: Old Campaigner lets them take 15% less damage. Two enemies of their own level used to become too much for them from about level 40.

## 1.423 (2027-01-01)

- Three checks follow the new processions and the cleric's root. Runes for powers that stay switched on, such as Emboldening, no longer fit a procession that leaves after 45 seconds.

## 1.422 (2027-01-01)

- Clerics learn Shackles of Dawn at level 7. It roots a foe to the ground for 15 seconds, so that you can deal with another first. Direct hits can break the chains.

## 1.421 (2027-01-01)

- Processions (Pied Piper, Spirit Pup, Drake's Apprentice and the others) are now strong helpers for a tight spot. You can call one in the middle of a fight. It fights beside you for 45 seconds, costs no power to keep and then rests for 15 minutes together with your other processions. Its bonus, such as a better recovery while sitting, lasts as long as it does.
- Only the Magician keeps a procession for good. Pebble Parade has no rest, and each pebble costs a tenth of full natural recovery where it used to cost 40%.
- A procession is equally strong whatever its number: three rats do together what two pups do.
- Mend Elemental and other spells on your pet now go to the pet you picked on the pet panel. They used to reach only the newest.

## 1.420 (2027-01-01)

- The engine film can now follow a player up the inverted arch and around all six sides of Ada’s room in the Palace of the Thirteenth Hour. Both camera angles use the same route as the palace walking tests.

## 1.419 (2027-01-01)

- The level 9 powers help most when you are nearly out. For 15 seconds they add 80% of your full natural recovery, however little power is left, where they used to double the slow trickle of an empty bar. In a fight that returns a caster 8 to 15% of the whole pool.

## 1.418 (2027-01-01)

- Added the Cinderwick rooftop time-lapse to the engine film camera scripts. It follows the light across the auction market from sunrise to sunset.

## 1.417 (2027-01-01)

- Dragons draw breath at the snout and exhale a moving plume of frost or fire. The wings, scales and crest now carry separate colours.
- The Sun Vault film example records the seal breaking from either camera, checks its 46 rigid bodies and supports a z-fighting scan. All eight braziers keep their shadows.
- Film runs can time a camera route without writing pictures. A spawned creature without a camp no longer stops the recorder between takes.

## 1.416 (2027-01-01)

- Magicians can call Earth, Fire, Air and Water together from level 1. Each costs 25 mana at the start. Give orders to the group, or use the pet panel to cycle through followers and dismiss one. A freed charm attacks its former master.
- Summons and charms cost power each second. Minor followers defend you and can die. Each costs 40% of full natural recovery, so losing one eases the drain. Watch the signed rates above your portrait, hover over the gauge for a breakdown, or check a power on the bar before casting. If you run out, your newest follower goes first.
- Every class gets a level 9 power you activate yourself. It doubles natural primary recovery for 15 seconds and rests for ten minutes, even through death and logout. Some classes also get armor, health recovery or damage. These replace automatic crowd bonuses. Sustained recovery buffs have been rebalanced.

## 1.415 (2027-01-01)

- For makers: the last four tests over 100 ms are lighter or run with the slow tests.

- For makers: the fast tests measure how much slower the machine is than an agent's cloud machine (`base/tests/yardstick.rs`) and judge each test's time by that, so Arnd's server names only tests that are slow everywhere. Timing slow ones again takes 20 seconds at most, so it no longer pushes the run over its 2 minutes.

## 1.414 (2027-01-01)

- For makers: the fast tests measure how much slower the machine is than an agent's cloud machine (`base/tests/yardstick.rs`) and judge each test's time by that, so Arnd's server names only tests that are slow everywhere. Timing slow ones again takes 20 seconds at most, so it no longer pushes the run over its 2 minutes.

## 1.413 (2027-01-01)

- Each action bar holds ten abilities instead of eight. The new slots are on the keys 9 and 0. Everything on your bars stays where it was, and each bar has two empty slots at its right end: fill them in the Action Bars window (N), or let the next abilities you learn go there.
- If you had put something else on 9 or 0, it stays there and the new slot takes a free key (Settings, Controls).
- The combat log is a little narrower, so that the longer bar does not cover it.
- For makers: save format 12 (`bars.slots` has ten places a bar). The example `party_talk` shows the ability bar, and with `TALK_VIEW=bars` the action bars window.

## 1.412 (2027-01-01)

- In dungeons you can try ordinary things: turn a torch or a lantern, push a barrel or a shelf, turn a statue. Point at one within reach and click. Nearly all of them only give a little. A few, 44 in 32 dungeons, open a secret door in the same room, for anybody and whatever their Cunning. Nothing tells them apart. Leaning on the wall still works.
- For makers: reading a dungeon's file is as fast as before 1.406 again.

## 1.411 (2027-01-01)

- Enchantments are new, and made so that you miss one as soon as you take the item off. 23 of them can turn up in any chest or on any boss. Foes you kill burst into flame, a critical hit freezes your foe to the spot, a wall of stone closes around you when you are badly hurt, every kill makes you faster. Others change how you get around: jump again in mid-air, drift down from any height, walk on still water, breathe under water, see traps.
- The strongest named items each have an enchantment that no other item has: 69 in all. The Collar of the Bear Pits turns you into a white bear when you are badly hurt. Grieve's Long Shovel makes hands reach out of the ground where a foe falls. The bosses' best-known rare finds have their own too, from Old Mange's collar at level 5 on.
- The other named items have no enchantment any more. They raise their one thing, and by a lot. The small heal that 37 of them shared is gone.
- An enchanted item's card says in plain words what it does, with the numbers under it.
- For makers: procs know `on_kill`, `school` and `around`; every enchantment has a `description` and a `weight`; `signature` is optional on a named item and unique.

## 1.410 (2027-01-01)

- The game no longer stops when you come to the Veil of Flame. A check of 1.283 took its crags and mountains for things that stand too far from their own place to be drawn.

## 1.409 (2027-01-01)

- For makers: a fast test's time has three stages. Up to 10 ms is fine, up to 100 ms is flagged, and over 100 ms the test has to leave the fast tests. Its time alone no longer keeps a version from start.bat; `tools/merge.py check` names the ones that have to go.

## 1.408 (2027-01-01)

- Nothing new to play: one of the quick checks took too long on the server and held back 1.406. It reads the dungeon files as written now.

## 1.407 (2027-01-01)

- Magic items are clearer and rarer. An Uncommon item raises one thing, and by enough to notice: a level 20 breastplate gives +21 Strength where it used to give a handful of small bonuses. A Rare one raises two things. Exquisite and Mythic items have a big bonus and always an enchantment; Uncommon and Rare ones never have one.
- Plain gear comes in grades: ordinary, Fine and Masterwork. A masterwork has a fifth more damage or armour than ordinary work, more than any magic item short of a Mythic, so a plain find can be the best sword you have seen.
- Plain gear raises nothing any more. Your character grows stronger by itself instead, so fights are about as hard as before.
- Ordinary foes leave something magic about once in 100 kills (it was once in 40). A boss leaves one magic item and one masterwork. A veteran always leaves something good: mostly a masterwork, magic about one time in three.
- Chests hold a masterwork or a magic item, enchanted about one time in five. The reliquary at the end of a dungeon always holds an enchanted one.
- Small quests pay in finely made plain gear, big ones in Uncommon, the greatest in Rare. Traders sell ordinary, fine and masterwork things.
- Named items raise one thing (the Mythic ones two) and keep their enchantment.
- Items your characters already have stay as they are.
- For makers: `items.json` `crafts` and `kits`; an affix has one `stat`; a named item `raises` stats instead of `locked`, `prefixes` and `suffixes`; `loot.json` has `craft` and `masterworks` per rank, `good_finds` and `treasure`; `combat.json` `own_share`.

## 1.406 (2027-01-01)

- Secret doors look like the wall they are in. Until your character has noticed one there is nothing to see: no outline, no footprints, no cobweb and no other piece of wall, and a click there finds nothing. Ordinary Cunning notices it from about 3.5 metres, low Cunning from less than 2 and high Cunning from 7. Only then do the signs appear, finer than before. Whoever leans on the right spot still goes through.
- When a secret door opens, the rock before it comes down in dust and the wall behind it turns.
- Loose stones in walls are hidden the same way until you notice them.
- The minimap no longer shows a bay in the wall where a secret door is, and rubble lies at its foot as along any other wall.

## 1.405 (2027-01-01)

- A chest from which only the useless keepsake was taken still holds its real loot after the change of 1.404.

## 1.404 (2027-01-01)

- Chests, reliquaries and hiding places no longer hold a keepsake beside their real loot. Those things had no use and showed as empty cells in the bags. The ones you already carry, or keep in the bank or the Heirloom Chest, turn into their worth in coin when the character loads.
- Star metal, sea pearls, moon petals and coins of the old kingdom have pictures, and so has a door's key on a body. All of them were empty cells too.
- For makers: a dungeon's `cache`, and a `secret` that is a `stone` or a `bottom`, have no `name` any more. Save format 11.

## 1.403 (2026-12-31)

- One no longer sinks into the giant's bowl at the Last Board in the Aurora Peaks.
- For makers: where two regions meet, the smaller of their two `faction_gap_m` says how near groups of enemy sides may live. Before, some stood nearer to each other than the count of all camps allows.

## 1.402 (2026-12-31)

- The Aurora Peaks (levels 50 to 60) are wild now. Up there the wind decides: under a clear sky drakes hunt the open snow, and when snow drives nothing flies, and the giants and trolls walk. The weather turns every few hours, with a dark hour between, so that you see it coming.
- Two snow ways lead out of the basin before the Sky-Roost, one to the west rim and one to the east rim. Before, only the road could be walked.
- Three new sights: the Last Board, where a giant left his boot, his bowl and his uniform under a spoon of stone as high as a house; the Shed Wings on the west rim, the only roof up there; and the Long Stare, a giant and a dragon who froze while each waited for the other to blink. Who sits there changes with the sky.
- On some snowy days the Second Company crosses the heights in single file behind Captain Ymra Lastfile, who still looks for somebody to report to. Six trails, and three named beasts and giants: Old Nobody, the Unblinking and the Absent Guest.
- For makers: several strips with `levels_m` in `flats` (`map.json`) run into each other where they meet, so a way can climb in turns. `weather.json` has a climate `crown` of hard clear hours and driving snow. A region's file can say with `faction_gap_m` how near two sides at war may live, where 300 m leave no room.
- An uprooted tree in the Pulled Orchard of the Amber Riverlands lies on the ground and no longer over it.

## 1.401 (2026-12-31)

- The wilted grass over a pit in a meadow is greener and frays out into the grass round it: seen on the real land it was still one round yellow spot.
- The film demo can follow somebody: `whom` with a part of a camp's id (`smugglers_`).

## 1.400 (2026-12-31)

- **The Glacial Spine & Rune-Road is wild** (levels 38 to 48), and half of it can be walked now instead of a sixth. Its golems still sweep the old road, and whoever stands on it is dirt: here the road is not the quiet way,
  and a stone at each end says so. Everything alive goes alone or in twos: strayed golems, small gleaners that carry off what lies about, war bears, griffins, wolves that come with the snow, and golems that get up when a storm lights their runes.
  By night barefoot travellers with lanterns look for their boots.
- **The Shift**, five golems that sat down beside the road and the empty place of the sixth, and **the Sweepings**, where everything that ever stood still on the road lies sorted by size: boots, wheels, travellers.
- On some days **the Quartermaster** goes round her posts, a white war bear in the harness of an army nobody remembers; in snow and by night **the Plough** clears the pass, a golem as high as a house.
- Six trails, one to the Buckle Thief, a griffin; Ninth Broom and One-Boot Hallgrim are two named ones more.
- **Pits under snow**: where snow lies, a pit hides under a crust of snow, a little sunken and blue in its cracks. In every snowy region.
- A kind of small place that finds no room for those who should change there no longer stops the game; `solvane --starts` and `--region-walk` still name it.

## 1.399 (2026-12-31)

- The road to the Gnollcrag Warrens goes up into the yard. It ended at a bank more than two metres high.

## 1.398 (2026-12-31)

- The Sundered Fjord is wild, and some of its stones are trolls. A dead one has snow on its back. The living one is warm, has none, and breathes; it gets up when you come within eight metres. At night and in falling snow they go about, and sit down wherever they stop.
- Two ways lead down from the plateau to the sea now. From the road the Boat Way goes down to a beach where a longboat stands upright in a piece of ice, and behind the war's eastern camp another goes down to the Whale's Strand, where a bear, the trolls or a frost drake eats, whoever is strongest that day.
- New there as well: the ten Sitting Stones (now and then somebody counts eleven), cold lights at the height of a lantern, carriers with half the village's stores, five trails, and three named beasts. On some nights eleven dead mammoths cross the Furrows.
- For whoever builds the open land: `statue` in a camp's recipe lets a creature wait like a stone, `levels_m` lays a beach under a cliff and a way down to it, and `tools/creatures/still_figure.py` makes a prop of any creature in any pose.

## 1.397 (2026-12-31)

- A few shards behind the door of the Half House hung a hand's breadth over the floor. They lie on it now.

## 1.396 (2026-12-31)

- The Sundered Coast is wild, and everything there comes up over the edge. Scale-kin climb the rockfalls with ropes to get round the war, one or two at a time, griffins hunt white goats along the cliff, and Red-Sail wreckers hang a lamp where no harbour is.
- By night, and in fog, gilded footmen go up and down with a lamp and look for guests. The houses they served lie in the sea. In rain and storm pieces of the storm walk about on land.
- Two new places on the cliffs: **the Half House**, a villa whose back fell into the sea, with the table still laid, and **the Ox Larder**, where the griffins
  built their nest of a ship.
- Three rings of long grass lie along the edge. When the grass lies down, a gust is coming.
- On some days the Ox-Thief flies round, a griffin as big as a barn, or a whole spear band comes up at once. Five trails, one of them to Grand Cru, the last bull of the wine terraces, who has found the cellar.
- Both places, outcrops and a cairn belong to somebody else from day to day, and there is treasure to find now.

## 1.395 (2026-12-31)

- The Soot-Glass Caldera is black now: flows of real glass that shine, without the orange haze that hid them. By night whatever burns is mirrored in the ground. The Glass Company are black glass too, and no longer tin.
- For makers: the picture tool `continent` stands on the game's own land in every view, so it shows the camps the game has.

## 1.394 (2026-12-31)

- Not from Here, the wave that Lost Property of the Veil-Scarred Basin sends out, can be seen coming: it is shadow now and has a look.

## 1.393 (2026-12-31)

- The Emerald Reef has a tide now. Twice a day the sea goes out by two metres and comes back, and with it changes who is there: Red-Sail corsairs and crabs as big as carts while it is out, Scale-Kin raiders
  when it stands high, and at night the drowned scholars of the College with their teal lamps. Harpies and a salt puma hunt goats on the cliffs. All of them come alone or in pairs.
- On some days an island gets up and walks: Nobody's Island, a sea turtle with a small wood on her back. On others a whole raid crosses the hook, or a lecture walks home.
- Two sights: the Tide Organ under the cliffs west of Auntie's Acre, eleven marble pipes that sing while the sea comes in, so that one hears in the town when the raiders are due;
  and the Last Lecture on the bar in the north-west, a drowned lecture hall that low water lays bare, with twelve listeners still in their seats.
- Old walls and rocks belong to somebody else from tide to tide. Five trails, to a sea chest, a landing, a lost satchel and Plumstone, the orchard thief. Two more named ones: Old Low-Water and The Late Student.
- The Red-Sail Corsairs attack on sight, as their history says. Only rogues are tolerated.
- For makers: `low_water` and `high_water` in `active`, `sea_m` in a habitat, `tide.daily` in `events.json`, and `grows` for trees on a creature's back.

## 1.392 (2026-12-31)

- The game no longer stops when a smuggler near Cinderwick takes up his crate by night (since 1.335). He carries it on his back now.
- Pits in the open are hidden better. In a meadow one lies under cut grass that has wilted, elsewhere under dead leaves and straw; the ground beside it stays meadow (it was a patch of grey rock), and the hole itself is earth. What gives it away: the grass lies flat and is a little too yellow, a few branch ends, a low bank of fresh earth.
- The film demo prints which traps lie near its scene and who stands there, and the test `smugglers_carry` prints which smugglers are out in which night.

## 1.391 (2026-12-31)

- Duskhollow Fen: the green light that goes ahead of you by night is really green now and can be seen from far off through the reeds. The cloth over the Long Table has torn holes, and bog plants grow between its chairs and round the ferry's landing.
- At Vane's Crossing the drowned villagers stand at their doors all night. They used to look for a bed there and found none.
- For makers: the trail pictures (`CONT_VIEW=trail`) walk behind a light, and the painted targets of both fen sights are in `calibration/fen_sights/reference/`.

## 1.390 (2026-12-31)

- The Veil-Scarred Basin is wild now. Stone figures stand about in it, and all of them look at the place where the basilisk lay that they met. Find a ring of them and you know whose stone it is, today or tomorrow.
- Now and then green star-ash blows over the land for some minutes, and what fell out of the sky with it is about until it settles. By night one of them may have stayed behind.
- Three new sights: the Audience, thirty stone figures round one empty warm rock beside the Glass Road; the Fallen Street, a piece of a town with a burning lamp and a front door in a crater in the far south; and the Road That Is Gone, where a golem lost its head. It still walks the road without it, on some days.
- New there: rams with great horns, people who live off what falls, singers of the Fang over bowls that burn green, six trails, and three named beasts: Standing Ovation, Lost Property and Heavy Landing.
- For makers: `storm_color` gives a region's storm its colour (docs/overland/WEATHER.md), `lean_deg` leans a thing in a small place by so much and not at random, and `tools/stone_figures.py` turns any creature to stone.

## 1.389 (2026-12-31)

- The Ironspine Highlands are wild: the passes belong to whoever is biggest today. A pass giant, a cyclops, harpies, a manticore or hoist goblins sit at the Northern and the Western Toll, at the Giants' Scale, in the Shepherd's Fold and at the Hoist at the Brink, and one sees from outside who it is. At night and in falling snow stone gargoyles go round.
- Three times as much of the land can be walked: two passes lead through the Anvil Stair to a high shelf over the sea, so there is always a second way round. The higher levels live over there.
- On some days the Wool-Gatherer, a cyclops as tall as a house, takes his rams across the heights, or a giant and a cyclops fight for a pass. Five trails lead to a lair, a manticore, buried things and Old Counterweight, who sat down in the scale and never got up. Grandmother Updraft and Mind-the-Drop are about, too.
- Wind blows through the passes, and what falls from the sky there is snow.

- In the Chasm of Falling Roots live quiet deer now, so that the pumas, harpies and bears there have something to hunt. The hollow singers really cast
  light, and the world map shows the land as it is.

## 1.388 (2026-12-31)

- Fog lives: it stands in banks with torn tops that drift over the land and change their shape, and between them are clear lanes in which
  you see far. It lies in the low ground, and hills stand out of it. The even grey veil over everything is gone.
  Dust storms stand in banks as well, brown and faster. Steam and smoke behind a bank are hidden by it.

## 1.387 (2026-12-31)

- The Ninth Voice, the named singer of the Chasm of Falling Roots, casts light too.

## 1.386 (2026-12-31)

- In the Chasm of Falling Roots live quiet deer now, so that the pumas, harpies and bears there have something to hunt. The hollow singers really cast
  light, and the world map shows the land as it is.

## 1.385 (2026-12-31)

- **The Chasm of Falling Roots is wild** (levels 22 to 36): the roots carry every sound, and everybody listens at them. House Drath's listeners and
  the Rim-Watch take each other's posts, hollow singers go from trunk to trunk by night, and a crystal-spider hangs where its threads show. Almost
  everybody goes alone or in a pair. The region has small places and treasure now; it had neither.
- **The Long Ear**, a bronze ear trumpet as high as a house by the road east of Morrow: who stands at it hears far-off places. **The Choir Stalls**, nine
  hollow trunks on the southern headland that hum in the wind and are heard long before they are seen. **The Lift That Was Cut**, a winch at the cliff.
- **Old Answer**, a root worm, comes up on some days where somebody has knocked. On others a whole choir goes by, or the watch and the listeners meet.
- Six trails, one of them to Hush, a black puma; the Ninth Voice and the Tenant are two named beasts more.
- Hollow cantors shine a little, so that one sees them by night. The fallen tree in the Orchard of Roots (Amber Riverlands) lies on the ground.

## 1.384 (2026-12-31)

- Three new sights in the Steam-Vent Valleys. In **the Mammoth Graveyard** the old ones lie on warm ground, whole skeletons and skulls with their tusks; some days a living one stands among them. Round the pools of **the Small Kettles**
  five holes blow, each to a beat of its own, and between them stands a cart full of brass that nobody could pull out. **The Still Hollow** is quiet: hinds and a fox lie in the yellow grass as if asleep, and in the middle stands a sledge, still packed.
- For makers: the hero kinds of small places can be dressed as well (`dress` in pockets.json), and their rocks take the stone of their region.

## 1.383 (2026-12-31)

- The game starts again. Since the Soot-Glass Caldera got its places that change hands (1.381), two kinds in the Verdant Rim next door had no room left, and that stopped the start. They are taken out of the Rim's list.

## 1.382 (2026-12-31)

- In the Whispering Deepwood one of the dwarves' trails no longer ends on a rock nobody can climb, and the great silver-veined stump is solid in its middle.

## 1.381 (2026-12-31)

- The Soot-Glass Caldera is wild, and there the night is the better half: whatever is dangerous is hot, and whatever is hot glows after dark. By day the same drakes and the
  same walking stone lie black on black glass. Goblins gather glass by lantern light, mirror basilisks look at whoever comes by, and the prospectors who came down too late still walk up every night.
- West of the volcano lies a black glass plain now, where only steep rock was. Five cracks in the ground spit fire, and twice in two days an ash storm comes over and lights the embers.
- Two sights on the plain: the Glass Company, seven goblins who had just sat down to supper, and the Burning Lens.
- On some days the Soot Mother's Daughter flies round the mountain, or Slag-Foot goes down to the sea to cool its feet. Five trails, one of them to a basilisk named Mirrorback.

## 1.380 (2026-12-31)

- When the graphics card hangs, the crash report names the drawing step it stood in on NVIDIA cards too, and what the driver says of it. Until now the report of such a crash was empty there.

## 1.379 (2026-12-31)

- Two new sights in the Ashen Marches. In the Queue ten carts still wait before the Quarantine Wall, with birches grown through them; the numbers on the tailboards are 14 to 23. The Bee Wall is a white bow of niches with a straw hive in each, black ribbons on some, and no bees since 568. Who is there changes from day to day and from day to night, and sometimes it is nobody.
- The trail of the last beekeeper may lead to the Bee Wall now.
- For makers: `lod:ash_birch`, the thin yellow birch of the Marches, can stand in any small place.

## 1.378 (2026-12-31)

- The Verdant Rim Jungles are full of statues, and nobody carved them. A basilisk as long as a cart and team, the Grey Mother, crosses the jungle on some days and looks for her young.
- Thorn-shamblers stand among the plants and are one of them until it rains; then they walk. Liana-weavers hang webs across the ways, Scale-Kin hunters set snares and throw darts, moss-back boars are everybody's supper, and by night the alligators walk from pond to pond.
- Two new sights: the Grey Herd, eleven boars that will never get away from the puma behind them, and the Honest Sculptor's stall beside the Glass Road. They and five other places belong to somebody else from day to day.
- Six trails lead to buried things, to an alligator's bed and to Greyfoot, a puma with one paw of stone.

## 1.377 (2026-12-31)

- Duskhollow Fen is wild now, and every light in it means something. Green lights lead you off the road at night. Some wait when you stand still, and lead to what the barony buried. Others come back for you, and something hungry is at their end. A warm light is the Dawnwardens, a cold one the dead of House Vane.
- By day the fen belongs to alligators and black peat boars, and Red Briar men dig in the old walls. When fog lies on the water, the drowned get up. On some days the biggest alligator of the fen changes ponds, and on some nights a whole village walks.
- Two new sights: a ferry that sank at its own landing in the Black Mere, with a lantern still burning under the water, and the long table where House Vane sat down to its last supper.
- The dead who carry a lantern carry a cold blue one everywhere, and ghosts and marsh-lights that shine are seen from afar at night.
- For makers: `light` on a trail makes it a light that goes ahead (docs/overland/trails.md); `prop:cold_lantern` and `prop:green_lantern` for small places.

## 1.376 (2026-12-31)

- Foreman Halfcord leaves his axe behind when he falls, and a stag beetle's antler has its picture in the bag.

## 1.375 (2026-12-31)

- The Whispering Deepwood is wild. Its giants stand 75 m high and close their crowns, so it is evening below. Stag beetles as large as
  cows throw what stands between their antlers, pale moth-weavers hang webs that only moth dust shows, trees walk at night, and Clan
  Deep-Vein cuts what it may not.
- Three places to find there: the Glass-Dew Clearing with its ferns of glass and glowing moss, the Bone-Loom, a laced stump with a light
  inside, and the Charred Spur, the clan's saw pit. Three named foes, five trails, and on some days a beetle as large as a wagon.
- For makers: `lod:glass_fern` and `lod:glow_moss` for any small place, `giants` of another kind (`deep_giant`).

## 1.374 (2026-12-31)

- The game starts again: Tallow-Tooth, Kraghold's named wolf, stood in the list twice, once with a pack that no longer lives there. A named beast listed twice now fails a fast test.

## 1.373 (2026-12-31)

- The Eastern Bloodsteppe lives off its herds now. Wildebeest and antelopes cross the open grass, and lions, hyenas, exiles and Iron Tusk riders follow them, alone or in
  pairs. Rhinoceroses go to the water by day. Packs of four and war parties of six no longer stand in the way.
- Dust storms: twice in two days the steppe goes brown for some minutes, one sees hardly anything, and dust-devils spin in it until it is over.
- Two new sights: the Last Water south of the oasis, a lake that is down to one pool among the bones, and the Thrown Wagon at the western end of the Steppe Highway. The cyclops put it up there.
- Six trails, Old Ploughshare at the end of one of them. Waterholes, shade, high stones and cairns belong to somebody else from day to day. On some days something big crosses the steppe.
- For makers: a dry region gets dust storms with `dust_storms` in `weather.json`; the cheat menu and `SOLVANE_WEATHER=dust` force one.

## 1.372 (2026-12-31)

- The Steam-Vent Valleys round Sulfur Basin are wild now. The ground itself is the first danger: outside the town, too, holes blow steam or gas, each to a beat of its own. Two small ones near the shelter teach one to count.
- Woolly mammoths browse at the green edges and mind nobody who does not mind them. Goblin mud-dredgers scrape brass out of the hot mud, white wolves come off the snow when the light goes, and a snow leopard keeps
  to the rocks. Turquoise oozes live in the pools, and in fog there is steam that does not go anywhere. They come alone or in pairs, and other ones stand there a few days later.
- On some days something large comes through: Scaldback, an old mammoth bull scalded down one side, a whole herd, the wolves of the snowfield, or the drake that sleeps in the hills. It may even meet Scaldback.
- Six tracks to follow: to buried brass, to a wage chest, to a wolves' den, to Scaldback, and two that only sharp eyes find. Two new named ones: Aunt Rivet and The Whistler.
- Springs, warm rocks and boulders change hands from day to day. Goblins dig pits, and not every broken cart by the road is broken.

## 1.371 (2026-12-31)

- The game starts again: Tallow-Tooth of Kraghold was listed a second time among a pack that no longer lives there (since 1.368).

## 1.370 (2026-12-31)

- The Spilled Sledge and the Long Supper near Kraghold show what lies on them: fish, casks, bowls and spoons. The giants' table is as big as giants need it, and the ground round the sledge is soaked with oil.

## 1.369 (2026-12-31)

- The golden wood round Vael-Root shines at night: whatever feeds on the giants' amber carries its light, the goldleaf sprites, the bough-weavers and their young. You see them from
  twice as far in the dark.
- For makers: `glowing` in `data/perception.json` says from how far a creature that shines by itself is seen in the dark. `CONT_VIEW=folk` shows the lights and mists of a creature too.

## 1.368 (2026-12-31)

- The Ashen Marches are wild. By night the dead of the linen villages walk home with candles, in the blue they were buried in, across the meadows and on the Blight Road. In the morning the Dawnwarden come and burn whoever did not get there. By day thieves take the washing of the dead off the racks, and dig a pit before their hide.
- Grey, swollen deer graze there and hounds hunt them, in ones and twos and no longer in threes. Stags the Blight has cracked open go alone. Mist-wraiths come in the amber fog only.
- Ruined walls, old graves and fallen birches there change hands: thieves by day, the owners by night, or somebody with teeth.
- Five trails to follow, and three named ones: Quarantine, the Unlisted and Gate-Shy, each with something of their own.
- On some days something crosses the Marches: a whole village on its way home, two by two, or the Last White Stag, as high as a house.
- No antler hangs in the air any more in the Hart's Shed near Sylvaris.
- For makers: `SMALL_PLACE=<part of a name>` lets the slow test for things that hang in the air look at one small place alone, in under a minute.

## 1.367 (2026-12-31)

- The Amber Riverlands are wild. The Red-Briar take toll at broken walls and in small woods, and lose them again to the militia, to orc outriders and to bears. Crocodiles hold the ponds, and with the night the drowned come up.
- Three places to find there: the Thursday Coach, sunk in the river west of Wayfarer's Rest; the Barefoot Line south of the town, where the Red-Briar hang up the boots of those they robbed; and the Orchard of Roots by the Steppe Highway.
- On some days a giant called Windfall crosses the land. One feels the steps long before one sees who it is.
- Six trails lead to these places, to buried money and to Gnarljaw, the oldest crocodile of the river.

## 1.366 (2026-12-31)

- `tools/merge.py` asks GitHub again when it answers with a page of HTML, a server error or nothing, where the wait for the server's check stopped with a Python error. A merge itself is never sent twice. Its tests run again (two still called `check` the old way).
- The tests `hidden_threats` and `smugglers_carry` look at the land as the game plans it. Until now they looked at a plan with the packs of the open land in it, and printed several pits and snares where the game has none (the one near Cinderwick is at [-1924, 3991]). With `HIDDEN=1` they also print where a web's moths rest and from where one walks into it.

## 1.365 (2026-12-31)

- The great borer breaks out of the ground now: earth and dust fly each time the ground knocks, then it bursts up in a fountain of soil and climbs out. Before, it simply stood there and ducked for a moment.
- Beasts in dungeons that dig themselves out of the ground or the ash begin under it. They stood on it first and then sank.

## 1.364 (2026-12-31)

- Round Kraghold everything follows its nose now. Fish oil drips from the sledges, and white rime wolves come after it, ice bears by day and in snowfall, and by night goblins that live on spilled oil. They come alone or in twos.
- Thickets, rocks and fallen trees there belong to somebody else each day: Mammoth-Hunters, a pair of the Hearth-Clans, goblins on a stolen cask, wolves or a bear.
- Three new sights off the Supper Road: the Spilled Sledge, the Hall Under the Boat on the shore, and the Long Supper, a giants' table nobody cleared away.
- On some days Broken-Tusk, an old mammoth cow with one tusk, goes round the fjord. One feels her steps before one sees her. Four trails lead to buried oil, a wolves' lair, a bear that drinks casks empty, and something a giantkin left for the next guest.
- What falls from the sky round Kraghold is snow.

## 1.363 (2026-12-31)

- Dungeon minimaps fill in as you explore. Rock, walls and closed doors hide rooms and their markers until you can see inside. Your character remembers the routes you have found across visits.

## 1.362 (2026-12-31)

- The drowned crew now covers the full range of the Brass Quays on its own. Mist-wraiths no longer put classes without magic at a disadvantage there.

## 1.361 (2026-12-31)

- The drowned of Cinderwick also walk round the Slag Tooth, where the land is most dangerous: up to level 15.

## 1.360 (2026-12-31)

- The golden wood round Vael-Root, second part. Some of its giants are tapped: rows of taps in the bark, amber running down from them in long shining threads. Under one of them lies a new
  place, **The Bled Giant**, where the sap thieves boil what they took. They are nearly always there.
- **The First to Fall**: the oldest giant lies hollow in the west of the wood, and one walks through it from its roots to its broken end. Who has it today shows from outside.
- Bough-weavers wait on silk now, head down under the giants, with what they caught hanging beside them. The threads glint: whoever looks up sees them in time.
- On some days something crosses the golden wood, once, and is gone: a hollow oak that walks on its roots, with Sennel's bees in it. A pair of bears that want its honey. A weaver with her whole
  brood behind her. And by night the sprites in a long line, all to the same tree.
- For makers: a mob of the open land can wait on silk (`silk`, [docs/dungeons/hangs.md](docs/dungeons/hangs.md#in-the-open)), a habitat can ask for a giant near it (`giant_m`), and
  `CONT_VIEW=folk` of `calibration/continent` shows who lives in the open land from close by, without the game.

## 1.359 (2026-12-31)

- Spiders can hang webs across a way in the open now, in threads so fine that one hardly sees them. A web holds whoever walks into it for three seconds, and two spiders come. A pale stump with white moths stands before each: when somebody comes near, the moths fly up, and their dust shows the web to everybody for a minute and a half. No region has one yet; the Whispering Deepwood gets the first.
- For makers: `"kind": "web"` in `traps` (docs/overland/traps.md).

## 1.358 (2026-12-31)

- Mist-wraiths haunt the upper reaches of the Brass Quays again at night and in fog, filling the gap at level 15.

## 1.357 (2026-12-31)

- Round the start towns where the land is full, Cinderwick first of all, groups of different kinds change places with each other every few days. So another animal
  waits where you met the last one.
- For makers: the walk through a region (`tools/region_walk.py`) spends the time between two walks far off, as a player does who comes back the next day.

## 1.356 (2026-12-31)

- Two new sights in the white wood round Sylvaris. The Dead-Letter Tree is hollow and dead and hung with the elves' wooden letter fish, all of them addressed to somebody who never came for them. In the Hart's Shed lies a heap of antlers higher than you, and the poachers have put their rack beside it. Who is there changes from day to day and from day to night, and sometimes it is nobody.
- The three poachers by the Glade of Fallen Leaves stand alone again, so that a new elf can take them one at a time.
- For makers: a very large prop can keep its colours and take a texture set for its cracks and grain (`game/src/close_bark.rs`), so it stays sharp from close by.

## 1.355 (2026-12-31)

- The night round Solkara is a little calmer: crickets and scorpions keep closer to their holes there and by the other start towns, so that they come one or two
  at a time and not five.
- The loose scales round the wyrm's shed skin are dull horn and no longer shine orange.
- Round Solkara, Cinderwick and Grom-Vash more of the outer groups move on from day to day.
- For makers: a start town's ring that is short of ground looks four times as long for a place before the game refuses to start.

## 1.354 (2026-12-31)

- One can look into the Great Tun of Brambleford Vale, and by night lanterns light the table of the Scarecrow Moot.

## 1.353 (2026-12-31)

- Enchantments are rarer on early Rare and Exquisite gear and become more likely as item level rises. Existing gear keeps its magic, as do Mythic items, named rewards and hidden treasure.
- Hover over Enchantments in the inventory to see which pieces are active. Inspect an item for its trigger and cooldown. The buff bar keeps timed effects and leaves permanent equipment bonuses on the character sheet.

## 1.352 (2026-12-31)

- Three places to find round Valenport. The Tip lies south of King's Causeway: heaps of oyster shells, ash and broken jars, everything the city is done with. Give-Back Strand is
  the beach south of the harbour where the sea returns what it could not use, a carved queen among it. And at the Drovers' Pound beside the Coastal Spur one sees where Breakgate went through the fence.
- Rats, dogs, crabs and cutpurses take turns at all three, as they do at five broken walls and thickets. Some days nobody is there.

## 1.351 (2026-12-31)

- Near Cinderwick the drowned now walk up the beach when the sea fog comes in, one or two at a time, and go back with it. Now and then five of them cross the land in file.
- Three new sights off the road there: the Fog Bell on the western cliff, the smugglers' Night Store above Contraband Cove, and the bed of Old Bellows, burnt into the shore of the bay east of the Slag Tooth. Who one finds there changes with the hour and the weather. In the fog the drowned hold Contraband Cove as well.
- Three more trails: to the rat Spooltail, who is only there while its tracks are, up to the bell, and to a pay chest somebody could not carry far.
- Everybody in the hills there comes alone or in pairs, robbers and crabs too, and right outside the town the beasts stand farther apart, so one fight stays one fight.
- For makers: a start town may set its own `gap_m` in `starter_rings.json`.

## 1.350 (2026-12-31)

- Two new sights on the Suncoast Downs: the barrow that was pushed open from the inside, with a cold light in its door, and the dead tree on the cliff where the harpies
  keep what they stole. A trail leads to each.
- The dead who walk the downs at night carry the lamps they were buried with, so one sees them coming from hill to hill.
- Bones, fires and litter on the downs show from outside who holds a place today.

## 1.349 (2026-12-31)

- Packs in the Red Crags live on steeper ground too, so the canyons between the wells are no longer empty. There are fewer hidden
  threats: one pit, one ambush, a rare giant scorpion.

## 1.348 (2026-12-31)

- Great beasts now cross rough land too. In the Red Crags none ever came, and in Solkara, the Suncoast Downs, Brambleford Vale and the Pineward March they came to few places.
- The cheat menu's "Great beast" sends the next one at once. Before, it waited until the one already on its way was gone.
- For makers: `GREAT_REGION=<part of the id>` tries the great beasts of one region (docs/overland/GROUNDWORK.md, G).

## 1.347 (2026-12-31)

- The brooks run where they ran before 1.333, so the Silver-Bark Road is dry again.
- Linchpin, a grey wolf who has learned what a cart needs to stay on the road, hunts with the cart wolves in the hills of Khaz-Dûrn now and then.
- The lamps in the Lamp Tree burn, and one sees them from the road at night.
- For makers: `prop:burning_lantern` in the dressing of a small place is a lit lantern on a hook.

## 1.346 (2026-12-31)

- In the Pineward March a sick wolf goes alone, and a web has one spider: three or four at once are rare out in the pines now, and mostly beside the Gnollcrag.

## 1.345 (2026-12-31)

- For makers: the queue of regions asks for a test start of the game when a region's life changes.

## 1.344 (2026-12-31)

- The dead horse in the Red Crags lies between the Red-Scrub Flats and Hyena Gulch, with two exiles behind it. Guards had taken over the road it lay at.
- The Dew Nets: behind Grom-Vash, on a shelf high over the sea, somebody hangs nets into the fog and drinks what they catch. An easy trail of full jars leads there.
- The first enemies round a start town keep clear of places that change hands: some stood among the thieves at the nets.
- The crags are less crowded: warthogs, hyenas and scorpions come one at a time.

## 1.343 (2026-12-31)

- Camp fires glow in the night air again, so that you see them from far over the land.
- For makers: flames, smoke and glow of the camps' fires run only within reach of the eye (`camps/burning.rs`), so the world may have as many fires as it likes.

## 1.342 (2026-12-31)

- The beginners' groups farther out from the start towns, Cinderwick's too, no longer stand in the same spot for ever: a third of them moves to another place each
  morning. Those right outside the gate stay, and so does whatever a quest of yours hunts.

## 1.341 (2026-12-31)

- Two new sights in Brambleford Vale. In a field corner north of the village seven scarecrows sit round a table with a lit lantern, and one seat is free. In the east lies a
  cider cask as big as a cottage that rolled away until an oak stopped it; you can walk in, and whoever sleeps there changes with the hour. Both have something to read.
- A sixth trail in the vale: somebody who weighs next to nothing was dragged along. Follow the straw.
- Pairs of hedges and of sprites in the vale are fairer for somebody alone: a walking hedge has at most a sapling beside it, and a sprite whispers to a smaller one. Every ordinary fight there is now won by every class alone.
- There is room for the first enemies round Solkara again: a brook on the map had moved into their ground.

## 1.340 (2026-12-31)

- The game starts again: two brooks near Solkara run where they always did, and the land round the town has room for its animals.
- The Lost Clutch above Solkara's eastern shore lies on a level shelf now, with a nest of its own: black rock and burnt branches, three cold eggs, two empty
  hollows, and the gap where a sledge went through the rim.
- The Slough, the wyrm's shed skin, looks like dry scaled horn, no longer glows and rests on the ground.
- Drake hatchlings on the Ember Terraces bask alone, one to a ledge. Two at once were too much for most casters.

## 1.339 (2026-12-31)

- Three sights off the road in the Pineward March: the Tally Pine, on which the militia and the Redjaw both hang their
  trophies; the Burnt Watch by the Watch-Road, where somebody else sleeps every few nights; and Ironhide's Pine, clawed
  higher than a man can reach.
- Redjaw hunt the steep pines round the Gnollcrag two at a time, more bears and lynxes roam, fewer spiders, and the fog is thinner.

## 1.338 (2026-12-31)

- The game starts again: the hills of Khaz-Dûrn had one word too many in the wild animals' file. The two billy goats have portraits, and the world map shows the new hills.
- The lamps of the Lamp Tree hang from its branches instead of in the air under them, and the Cold Beacon stands in the open.

## 1.337 (2026-12-31)

- For makers: the walk through a region goes round the doors of the Circle of Nations; one near Cinderwick had stepped through and counted another land's enemies.

## 1.336 (2026-12-31)

- The game starts again: the glow of camp fires, one for every fire of the world, was more than Engine can hold. It comes back for the fires near you.

## 1.335 (2026-12-31)

- By night smugglers carry crates from Contraband Cove inland, two of them with a lantern, and bury them at one of three places. Follow them without being seen
  and you know where to dig.
- What you dug up there is buried again after three days, with something else in it.
- For makers: `smugglers` in a region's file and `fills_h` on a trail ([docs/overland/traps.md](docs/overland/traps.md)).

## 1.334 (2026-12-31)

- For makers: the queue of regions names the quick tests that read a region's data.

## 1.333 (2026-12-31)

- The hills round Khaz-Dûrn are wild now. Goblins steal the lamps off the Silver Bark Road and carry them up the hill, still lit, because they are afraid of the dark: by night one sees them climb. On some nights nine of them go in a line.
- The hills there were steep rock nobody could walk on. Twice as much of the land can be crossed now, and a pass leads through the mountains to a high valley for levels 8 to 10.
- Billy goats guard rocks of their own and butt whoever comes near off them. Wild goats graze below, and wolves hunt them.
- Two new sights: the Lamp Tree on its knoll north of the road, and the Cold Beacon on the western crest, where one finds somebody else each time. Six smaller places lie between them and the town, and they change hands too.
- Seven-Lamp Snib, a goblin who wears every lamp he ever took, and Old Lantern-Horn, a billy as tall as a horse with a lit lamp on his horns, who crosses the hills on some evenings.
- For makers: `moves` in `looks/creatures.json` lets a model strike with certain shared moves only, and gives a licensed animal without blows of its own the shared ones.

## 1.332 (2026-12-31)

- Whatever great beast you killed today stays dead when the game is loaded again.
- (Internal) The test of two great beasts that meet takes a third of its time.

## 1.331 (2026-12-31)

- Hunters of the open land hunt what really lives beside them: twenty kinds of prey stood on lists of regions where there are none.

## 1.330 (2026-12-31)

- Tracks no longer stay away at times in steep land; the drake's near Cinderwick was missing on the very first day.
- For makers: `every_trail_finds_its_way` and `where_a_trail_may_end` now walk the game's own land (`cargo test -p solvane_game --test world_life`), and a quick test
  names a beast that stands both at a trail's end and in `rares.json`, which stops the game at loading.

## 1.329 (2026-12-31)

- The game no longer stops where a pack has killed a goat.
- A pack at its kill looks right: the dead animal lies on the ground, and one of the pack you come to has its head in it.
- Birds also burst out of the wood before a tester with the cheat Aggro Off. Only invisibility keeps them quiet.
- For makers: `SOLVANE_DEMO=kill` looks at a pack at its kill and at the birds (docs/TESTING.md).

## 1.328 (2026-12-31)

- The wood round Sylvaris has a life of its own: white hinds graze in its clearings, and everybody there hunts them. Lynx go alone, spiders sit under the fallen giants, poachers go
  from snare to snare by day and with a lamp at night. A light on the road is the council's guard, a light among the trees is a poacher.
- Fallen giants there change hands: a lynx one day, spiders at night, poachers another day, now and then nobody.
- Five trails to follow, from a dragged hide to a postrunner who never came to the harbour. Two lead to the Letter Opener and the Vellum Widow.
- On some days something very large goes through the wood: a grey hart as high as a house in the half light, or the mother of the deadfall spiders at night.
- The High Council of Sylvaris and the Cliff-Bandits are enemies now; one may come upon their guards and poachers in a fight.
- Korr of the Lost Clutch is at the end of a trail only, no longer twice in Solkara (the game stopped at its start over it).
- For makers: `shares_blow` in `data/looks/creatures.json` lets a model without an attack clip strike with the shared blows of its body.

## 1.327 (2026-12-31)

- For makers: a region's own version of a hunter may keep the whole list of what it eats; the test asks that one kind of it lives there, so main passes its check again.
- The Cliff-Bandits and Valenport's guards are enemies, so their skirmish on the road is really fought.

## 1.326 (2026-12-31)

- The game starts again: Korr of the Lost Clutch now waits only at the end of its trail, and no longer in a pack of hatchlings too.

## 1.325 (2026-12-31)

- The amber haulers near Vael-Root no longer stop the game when they light their lantern at night, and the goldleaf sprites there walk their rounds as they should.

## 1.324 (2026-12-31)

- The Red Crags round Grom-Vash are a land that fights over water. Four old wells stand out there with names of their own: the Eleventh Cup, the Drum Well, the Widow's Bucket and
  Old Mudmouth. Each morning and each evening somebody else may hold them: the Iron Tusk, the Blood-Fang exiles, hyenas, warthogs, the thirsty dead, or nobody. A banner and smoke say from afar that a clan is there. Waterholes and the Canyon Cairns change hands too.
- The Lids: seven roofed shafts in a dead straight line across the flats, southeast of the Ash-Well Cisterns. One of them was lifted from below.
- Where the scrub grows in a ring, ride round the ring. A giant scorpion lies in it.
- On some clear days Noontide crosses the crags, a black scorpion with its tail higher than the junipers. One feels its steps. On others the warthogs trek to water, or a clan moves its camp.
- Six trails to read, one to a named beast that nobody finds without it; steam vents by the Ochre Springs; a pit, and two exiles behind a dead horse.
- Almost everybody in the crags goes alone or in a pair now. Before, three to five came at once. Vultures circle where something lies dead.
- For makers: `lod:sagebrush` and `lod:spinifex` for the dressing of story pockets, and [docs/overland/grom_vash_the_red_crags.md](docs/overland/grom_vash_the_red_crags.md).

## 1.323 (2026-12-31)

- The Suncoast Downs change hands at sunset. By day wolves, boars and robbers have the grass and harpies sit on the tors; at dusk the harpies fly home to
  their ledges over the sea, the barrows open, and the dead walk from one to the next until morning.
- On some nights a horse without a rider gallops across the downs. On others its knight's whole company goes by, two by two, and now and then a great wolf pack
  at dawn. They pass; whoever hurts them has them all.
- Groups there are smaller: mostly one enemy or a pair, where it was three to five.
- Seven trails on the downs, among them the highwaymen's strongbox, a fox's hoard and what a grave-robber left behind. Old Greymane, the white-muzzled wolf, is found
  by his tracks alone now.
- The Broken Aqueduct, broken walls, tors, copses, thickets, springs and barrows of the downs have others in them on other days. A pit and a felled tree with
  robbers behind it are somewhere out there too.
- For makers: whoever `great` in a region's file sends across the land must have a look that can fight, or the game says so at the start.

## 1.322 (2026-12-31)

- Round the Slag Tooth a great drake flies over on some days. Its shadow comes first. Whoever stays in the open under it for some seconds it comes down on; in a wood, under a rock or a roof it leaves you alone, and it comes down on nobody twice. After the fight it flies on.
- On other days the ground near Cinderwick begins to knock, and a great borer breaks up through it. Or it meets Old Bellows and they fight. Both are your enemies, but if you strike one down the other leaves you alone, and whoever is left walks on with its wounds.
- The cheat menu has "Great beast" beside the world events: the next great thing of the region you are in, now.
- For makers: `flies_over`, `fights` and `comes_up` as kinds of `great`, `round` for one that comes only near a place, and `great` in a film's scene.

## 1.321 (2026-12-31)

- The land round Valenport is wild now, and its own. Rats, alley dogs, crabs and oozes go alone or in pairs, not five at a time. Cutpurses
  sit in the broken walls after dark, the dead of the drains come up at night and in fog, and when it rains the drains run over and so do the oozes in them.
- Bilge oozes always sit alone now, near Cinderwick too: a pair was more than a rogue or an enchanter could manage.
- A broken wall and a thicket change hands between them.
- Breakgate comes by: the drovers' old bull, who went straight through the fence. One feels every step. Sometimes all the rats of the city come at once, or all the dogs.
- Six tracks to follow, two easy, two sharp and two that few people ever notice. One leads to Breakgate, one to Old Wick, the ooze that ate a lamplighter's lantern, and some to things that somebody buried.
- A chest that somebody seems to have thrown away.
- For makers: [docs/overland/valenport_the_harbor_wards.md](docs/overland/valenport_the_harbor_wards.md).

## 1.320 (2026-12-31)

- At night a light gives its owner away: camps with a fire and whoever carries a lantern are noticed from about 90 m, by sharp eyes from farther off.
- Camp fires glow in the night air, so that you see them from far over the land.
- Sea fog is now really thick: you see about 95 m into it, hills stand out of it and valleys fill.
- The steam vents at Penny Springs stand on knee-high cones of crusted stone, stained yellow and rust, on bare wet ground.
- Foul yellow gas seeps out of a crack beside the Last Shift. It lies low over the ground and chokes whoever stands in it, enemies too.
- For makers: vents of the open land can be `gas`, and the continent calibration shows vents (`CONT_VENTS`).

## 1.319 (2026-12-31)

- The Ember Terraces round Solkara change tenants at dusk. By day young glasswings, piglets and field rats have the warm ground outside the gate, by night cave crickets and a few scorpions
  crawl out on the very same spots.
- Canyon scorpions no longer lie in wait outside Solkara by day. Boars come alone or in pairs. When it rains, oozes creep up from the coast.
- Wild goats graze on the terraces, and what hunts there hunts them.
- Steam breaks out of the rock at three places by the Warm-Spring Cliffs. It hisses first, and it burns enemies too.
- On some days Old Slough, a fire wyrm, drags itself across the island while it moults. On some nights Mother Ashback leads her brood to another gully, or the crickets move house.
- Two places to find: the wyrm's shed skin in the black bowl south-west of Solkara, which one can walk through, and a plundered nest above the eastern shore. Both change
  hands: a glasswing or hatchlings by day, crickets or a black scorpion by night, and now and then nobody.
- Six trails: to the shed skin, to a scorpion's lair, to Korr of the Lost Clutch and to three things somebody buried.
- For makers: `in_turn` in a line of `starter_rings.json` gives a spot of a start town's ring one kind by day and another by night. `crawlers` is a new sign for a place that changes hands.

## 1.318 (2026-12-31)

- For makers: the walk through a region (`tools/region_walk.py`) counts robbers in ambush, pits, snares and steam vents, and names the region's trails and who has the cunning for them.

## 1.317 (2026-12-31)

- The world map shows the hills round Vael-Root as they are since 1.312: lower, and one can walk over them.
- (Internal) Seven tests of the open land that failed since the trails came (1.311) pass again.

## 1.316 (2026-12-31)

- The Pineward March round Oakhaven is wilder. Its clearings, fallen trees and high rocks change hands: one day the militia hold one, another day the Redjaw, wolves, a bear or nobody.
- Wolves and spiders there come alone or in pairs, no longer in threes. Fewer groups stand at the same spot every day.
- Five trails to follow, from a stolen pay chest that a warrior can find to a deserter's hiding place that only a thief's eyes see.
- On some days something big crosses the pines, once: Old Ironhide, a grizzly three metres high at the shoulder, whose steps shake the ground, a Redjaw war band, or all the wolves of the march.
- Fog banks roll through the pines, and the highland spirits come with them.
- For makers: places that change hands may lie on steep ground now, like the packs of any small place, and when none fits the message says why for each. [What the region has](docs/overland/oakhaven_the_pineward_march.md).

## 1.315 (2026-12-31)

- The game no longer stops with a crash when a wild animal is near (a deer, a rabbit, a boar). That was in it since 1.250.

## 1.314 (2026-12-31)

- Brambleford Vale (level 1 to 10) has a character of its own: by day the hedges are hedges, by night they walk. Boars sleep in the thickets by day and come out
  for the windfalls at dusk, goblins go from orchard to orchard, and after dark a hedge beside you may get up and walk on. Everybody comes
  alone or in twos; it used to be up to six at once.
- Broken walls, copses and thickets in the vale change hands between boars, goblins, cutpurses, sprites, the dead and the briar folk. You see from outside who has them: the scrap of the goblins, or a ring of flowers with a small light over it where sprites
  dance. Some days nobody is there.
- Now and then something big passes through the vale: Old Wallop, a boar as big as a cart, a sow with all her piglets, or nine hedges in a row.
- Five trails in the vale for those with sharp eyes. One of them leads to money somebody buried.
- For makers: places that change hands find the same room in tests as in the game, however many wild groups a region has. What is in the vale: [docs/overland/brambleford_vale.md](docs/overland/brambleford_vale.md).

## 1.313 (2026-12-31)

- Some broken carts by the road are what they look like: a trader's, with nobody behind the bush and a chest still among the load. Look at the wheel that lies there. Splintered spokes were an accident; spokes sawn through, all at the same length, were not.

## 1.312 (2026-12-31)

- The golden wood round Vael-Root is wild now. The hills north of the town were steep rock nobody could walk on; they are a wood of giants one can cross, and their far end is
  land for level 10.
- Everything there comes for the amber the giants bleed: goldleaf sprites from dusk to dawn, bears by day, bough-weavers on their round between their webs, and goblin sap thieves, who tap the trees by day and
  carry the amber out by night with a lantern. The wolves are gone from there.
- Glades, thickets, ponds, rocks and fallen giants lie in it for the first time, with treasure in some. Fallen giants, rocks and ponds change hands between day and night.
- Five trails for sharp eyes: to the thieves' buried tub, to where the boars lie, to the bear Sweetjaw, to Old Selvedge, the eldest weaver, and to something one of the Singers buried.
- For makers: `cargo run -p solvane_areas --example walkable [<region>]` says how much of a region a walker can stand on, and draws a map of it in letters.

## 1.311 (2026-12-31)

- Tracks in the open land: whoever has the cunning for them sees prints and pressed grass, and reads who went by, how many, which way and how
  long ago. Two lie near Cinderwick. One leads to what smugglers buried, the other to the drake Sailcloth, who is only there while its tracks are.
  Hard rain washes prints away.
- Turned earth can be dug up by anybody who comes across it.
- For makers: [docs/overland/trails.md](docs/overland/trails.md), and `SOLVANE_DEMO=trail` to look at one.

## 1.310 (2026-12-31)

- Road guards turn round before the Circle of Nations: nobody stands or walks by its embassies.

## 1.309 (2026-12-31)

- For makers: the test of the birds that burst out of a wood takes a third less time, so the check passes again.

## 1.308 (2026-12-31)

- The wild groups of the open land no longer stand in the same spot for ever. Every morning about a third of the land has others, or
  the same kind somewhere else. How many there are stays the same, nobody moves within 400 m of a player, and quest places, camps, road guards and the
  land round the start towns stay as they are.
- One sees from afar who holds a place that changes hands. Robbers have a fire with its smoke, bedrolls and a barrel; the dead a cold
  light over bones and an old cross. The fire goes out when the last of them is dead, and where nobody is at home lies what the last ones left.
- For makers: `sign` on a holder, one file for each kind of holder in `data/areas/signs/` ([docs/overland/holders.md](docs/overland/holders.md)).

## 1.307 (2026-12-31)

- Robbers who lie in wait beside a road now really hide. Two of them crouch behind bushes, and what they want you to stop for lies before them: a felled tree, a dead horse, a chest in the open or a cart that lost a wheel. See them first and the first blow is yours; come too near and they spring up. Where somebody lies in wait no bird sings.
- The Red-Briar highwaymen of the Amber Riverlands do this now, two at a time; they used to stand by the road in plain sight.
- Pits: some camps of robbers dig one on the way to their camp and cover it with branches and leaves. The cover is paler than the ground round it, and fresh earth lies beside it. Whoever falls in loses about a seventh of their health, needs some seconds to climb out, comes off their horse, and is heard in the camp: two come to look, never more. A pit that broke stays open while anybody is near. Enemies who chase you fall in as well; its owners walk round it.
- Snares: a loop at a bent young tree that holds your foot for three seconds.
- For makers: [docs/overland/traps.md](docs/overland/traps.md).

## 1.306 (2026-12-31)

- For makers: the walk through a region also leads through mountains, up to 45 degrees where there is no easier ground (Aurora Peaks), and its rides are really on a horse.

## 1.305 (2026-12-31)

- Birds tell you things in the open land. Where they circle, something lies dead: a hunter's kill, or the losers of a fight. You see them from far off.
- Now and then a pack is found at its kill, one of them with its head down in it.
- Run through a wood or a meadow and birds burst out of it now and then. Groups nearby look that way and notice you from farther off, so walking is quieter. Birds that rise
  where you are not tell you that somebody walks there.
- Near Cinderwick the cartels' road guards sometimes fight robbers beside the road.
- A wild boar that is killed falls over. It used to stay on its feet.
- For makers: `birds` in a region's file, and [docs/overland/beasts.md](docs/overland/beasts.md).

## 1.304 (2026-12-31)

- For makers: `"lantern": true` in a camp's recipe (`data/areas/camps/<id>.json`) gives its first one a lantern that burns at night, like the guards on the roads.

## 1.303 (2026-12-31)

- Most roads have guards now, all over the continent: the Valenport Guard, the Yeomanry, the Shire-Wardens, the Pineward Rangers, the Merchant Guild, the Iron-Tusk Clans, the Dawnwardens and eleven more walk their own roads in pairs, a few levels above the land beside it. The old patrols of five regions are part of this.
- At night one of each pair has a lantern at the belt, so one sees them coming.
- Where a road changes hands stands a signpost that says whose it is, each way, and at some places their banners.
- What roams the wild goes on its rounds beside a guarded road, no longer across it.
- Now and then one comes upon a pair in a fight with raiders, or dead on the road. Rare, and never at the same place.
- For makers: `data/world/veridia/roads.json` has it all (`guards`, `sign`, `foes`, `trouble`).

## 1.302 (2026-12-31)

- The largest beasts are felt before they are seen: near Old Bellows the ground shakes with every step from about 120 m, his steps are heard, and birds close to him fly up.
- For makers: `treads` in `data/sounds.json` gives one creature a step of its own, and `shakes_m` how far away its step still shakes the view.

## 1.301 (2026-12-31)

- For makers: the walk through a region (`tools/region_walk.py`) steps off a ledge instead of stopping there, which had kept it out of most regions; whoever stands before one in thick fog is no fault, and who is about to leave is not counted.

## 1.300 (2026-12-31)

- For makers: the continent picture tool compiles again, and an empty camp for pictures has one constructor (`Camp::stage`), so that a new field cannot break it.

## 1.299 (2026-12-31)

- For makers: the principles of the open land name the guide for each part, say how fog may surprise, and ask that ordinary wild groups change with the day.

## 1.298 (2026-12-31)

- Enemies no longer all run as fast as you. Slimes, treants, skeletons and giants are slow, people run a little slower than you, wolves and hyenas a little faster, and a big cat rushes for three seconds and is then out of breath.
- You can get away. Outside, an enemy gives up once it has run a good way from where the fight began: a wolf after about 45 m, a slime after 70 m. A pack no longer fetches another pack on the way, and on its way home it leaves you alone.
- On some days something big crosses the wild near Cinderwick, once, and is gone: Old Bellows, a slag-wing too heavy to fly, or the crabs' march. Most days have nothing.
- For makers: `pace` per family or creature (`data/mobs.json` `paces`), and `great` in a region's file for what may cross its wild.

## 1.297 (2026-12-31)

- For makers: `python3 tools/region_walk.py <region>` walks through a region of the open land, on its roads and across the wild, by day and by night, and says what one meets and what breaks the principles of the open land (`docs/overland/WALKS.md`); `all` gives one line for each region. `combat-sim --region <region>` lets every class fight the groups that live there.
- Enemies that walk cost the main thread far less: each of them looked through the maps of all dungeons and all their doors every frame, also in the open land.

## 1.296 (2026-12-31)

- Two robbers now wait by the way from Cinderwick to the Contraband Cove. This is the first piece of a larger one: pits and ambushes in the open land. For now they still stand where everybody can see them.
- For makers: a region's file can ask for `traps` (pits and snares with the camp that owns them) and `ambushes` (`docs/overland/traps.md`). The planner keeps them few, far apart, off the roads and away from newcomers.

## 1.295 (2026-12-31)

- Some places in the open land change hands. South of Cinderwick a broken wall belongs to robbers by day and to the bleached dead by night,
  and now and then to nobody. Nobody sees them change, and whom you killed stays dead for his usual time.
- For makers: `holders` in a region's file ([docs/overland/holders.md](docs/overland/holders.md)).

## 1.294 (2026-12-31)

- Fog, rain and snow now count: in thick fog, a storm or heavy snowfall enemies notice you later, and you notice them later too. A storm drowns out noises.
- Sea fog rolls in over the land round Cinderwick now and then, by day and by night, and the mist wraiths come with it. They leave when it lifts, never in front of your eyes.
- Three steam vents hiss and blow beside Penny Springs. They scald you, and enemies in a fight as well.
- At night under the open sky a lit lantern is noticed from farther off (x 1.35). In dungeons it stays as it was.
- The cheat menu has fog among its weathers, and in a game together everybody has the weather that the host chose. The standalone server now knows the hour, so its night camps come out at night.
- For makers: a region's file takes `vents`, and `active` takes `fog`, `rain`, `storm`, `clear` and `snow` beside the hours (`Host::weather_at`, `docs/overland/WEATHER.md`).

## 1.293 (2026-12-31)

- Two roads outside Cinderwick have guards: a pair from the Trade Cartels walks the Salvage Road down to the beach, another the
  Brine Run past the Penny Springs. They cut down every monster and outlaw that comes near the road, let you be as long as the
  cartels have nothing against you, and are really under way, so you meet them somewhere else each time.
- For makers: every road of the world says who owns which part of it (`data/world/veridia/roads.json`). An owner gets guards on
  all its roads by naming the two of a pair there.

## 1.292 (2026-12-31)

- Beasts of the open land live off each other. Now and then, where you can see it, one goes for its prey: a stray dog for a wharf rat outside Cinderwick, a harpy for a crab, a wolf for a boar. It feeds on what it brought down, with its head low, and notices you late. A carcass draws the next beast that is about, and so does what you killed, sometimes. Whoever takes a beast's prey has the beast.

## 1.291 (2026-12-31)

- For makers: a region's file can hold trails (`trails`, docs/overland/trails.md): who went by, how many, what prints they leave,
  how much cunning it takes to see them, and where they lead. The files are checked, the way over the land and the hours a trail
  lies there are worked out, and the first one is written, near Contraband Cove. Nothing of it is seen in the game yet.

## 1.290 (2026-12-31)

- For makers: in the open land something big comes by now and then, never the same and never on a fixed round, instead of one big beast per region.

## 1.289 (2026-12-31)

- For makers: every habitat has a file of its own (`data/areas/habitats/<recipe>.json`), so agents of different regions no longer meet in one file. Nothing changes in the game.

## 1.288 (2026-12-31)

- For makers: the open land gets its own principles, eight work orders for what all regions share, and a list of 27 regions that agents
  work through (`docs/overland/`, `tools/dungeon_queue.py --regions`). Nothing in the game changes yet.

## 1.287 (2026-12-31)

- Rogues lose the trait Seasoned Knife again (15% more health and damage from level 24, new in 1.261). It was there to even out the enemies a rogue is bad against, and a class may have such enemies: single casters, liches, outsiders and nagas are harder for a rogue again, though they still win most of those fights.

## 1.286 (2026-12-31)

- For makers: the dungeon principles say that a class may have enemies it is bad against, so nobody weakens a fight for one or two classes.

## 1.285 (2026-12-31)

- The Undercroft: the lamps round the great cistern stand by the wall, not in the middle of the walk.
- Greybough Deep and Korrath: the tracks on the ground are flat and dark, without a bright edge round them.

## 1.284 (2026-12-31)

- The Gate leads to the Inverted Towers under Cinderwick: the landing, the lake, the Warden of Chains and the masons' hidden room. Its line for Captain Rook at Thornwall works again.

## 1.283 (2026-12-31)

The Inverted Towers, after their first pictures.

- The towers wear their marble: courses of cut stone, windows that stand on their points, cornices, slate roofs that hang down to the lake, and the great chains that carry it all. They were built before, and stopped whoever walked into them, but nobody could see them.
- The mouths of the towers have frames of cut stone, and the rooms marble floors. Cold light from the roof and mist over the lake set the lit windows off.
- The worn cleats of the haul way in the Weir-Sluice Cistern can be seen now, too: the same mistake.
- A set piece that would never be drawn stops the game from loading now, so that this cannot happen unseen again.

## 1.282 (2026-12-31)

- The conch-blowers of the Shattered Fang stand on the ground instead of sinking into it with one foot. Their pennon is a little shorter.

## 1.281 (2026-12-31)

A second look at the places of level 5 to 12, walked from the way in to the boss.

- The Mill-Race: the heap of flour looks like flour, and a lamp hangs over the first goblin, who stood in the dark.
- Gnollcrag, the Blind Mint and the Undercroft: their ways are no longer close to black. Six lamps stand round the great cistern of the Undercroft.
- Greybough Deep: the bears' tracks lie in the ground and no longer stand out of it like slabs.
- Redstinger's Hollows: the sand heap under the well is no longer a ruler-straight cone.
- Rubble doorways everywhere: the stones at their sides look like stones, not like slats.
- For whoever builds dungeons: the tool `warren_walk` gives camera places along the way a player walks.

## 1.280 (2026-12-31)

- **Notice boards of the Underways no longer stand before a hatch.** In the Heart of the Machine two old
  boards had put themselves right in front of the menders' hatches. Every board now keeps 2.2 m from hatches,
  nests, signs and secrets, and these two stand where one sees them: beside the red pipe, and across the hall from
  the ways in.

## 1.279 (2026-12-31)

- Creatures made with a tool of their own keep it: the mourners' candle staffs, the bell hammers,
  the censers, the hauler's pick and others (19 kinds). A plain club or
  staff was put in their hands instead.
- Lanterncap Wood: no spot in the grazers' hall wakes both pairs at once any more.
- Creatures wind up for a blow more smoothly. Gnolls, orcs and the pit's digger no longer jerk
  their hands at the start of one. The test for jumping limbs counts far fewer, and measures lids
  and slimes by their real size (Engine 0.656).

## 1.278 (2026-12-31)

- Cinderwick's Under-Vaults: the old arches are of weathered brick now instead of bright red stone.
- The Veil of Flame: a patch of basalt beside the paving no longer flickers, and nobody walks through the mages' table or the king's chair.

## 1.277 (2026-12-31)

- The Buried City under Cinderwick: the soldiers on the bridges and the drowned watch on the quays notice whoever walks up to them. Until now they let everybody pass and only fought back when struck.
- The neighbour on the city's west boulevard has moved up the street and no longer sees into the procession hall, which is meant to be quiet.

## 1.276 (2026-12-31)

- **Blackwater** after its first pictures: nets hang along the jetty, with barrels, crates and rope on the planks; needles of rock stand in the lake and hang over it; the three secret rooms hold more; the big net, the gate and the last ferry have lamps.

## 1.275 (2026-12-31)

The game starts again: a strongbox under Cinderwick stood in a passage that the rebuilt Inverted Towers no longer have.

- The strongbox stands in the bell chamber now, below the towers on the way to the Buried City.

## 1.274 (2026-12-31)

A second look at the first dungeons (level 2 to 9), walked from the way in to the boss.

- The Boiler Sink: a glowing grate lies in the first room, so one sees the warmth the rats came for.
- The Copper Lode: light beside the first two borers, who stood in the dark. The bowls of glowing ore sit in the ground and no longer seem to float.
- The rats' halls under Cinderwick's market: the filth on the floor no longer looks like cut paper.
- Barrow-Hill: the pair that goes round with the lamp is fair for a shadow knight alone.
- The Sky-Roost: the honour guard comes one or two at a time, so nobody meets the whole table at once.

## 1.273 (2026-12-31)

- **The Inverted Towers under Cinderwick, made anew** (level 15 to 19). Three marble towers hang upside down
  on chains over a lake, joined by walks without a rail. Stone watchmen guard them. They stand among dead
  ones with a lantern in the chest, and when they wake they shove. Whoever goes over the edge lands in the
  water and climbs back up by one of two stairs. The Warden of Chains waits on top of the first tower. The
  masons left a way of their own, and one lodger never moved out. Ways in: the cooling chute from the east side
  of the Underways, the bracket stair from the Cartographer's Turn, or up from the Buried City.
- For builders: walks that hang on chains (`"kind": "hung"`), props on a room's ledge, and a tool that shows
  whose land overlaps (`--example bounds`).

## 1.272 (2026-12-31)

- The Veil of Flame after its first pictures: the basalt outside no longer sticks through the walls and the roof of the mould house, its street watch walks a round on which nobody trips, and a bronze gallery of the Spire holds together.

## 1.271 (2026-12-31)

- The game loads again. Every clue to a secret took a material of its own; with the new dungeons there are 552 clues and Engine holds 512 materials, so entering any world stopped with an error. All clues share two now, and one that you notice borrows its own only while it stands out. The check of a new version now sets up all dungeons and counts, so this is found before you get it.

## 1.270 (2026-12-31)

- For makers: the quick test of what creatures hold in their hands reads only the bones of each file and takes a fraction of its time. The
  slow swimming test leaves out what never walks (nests, bells, beds).

## 1.269 (2026-12-31)

The check of the Underways' dry ways knows the three hidden rooms of the Heart of the Machine. Nothing changes in the game.

## 1.268 (2026-12-31)

- A test of the Underways knows ways that begin at the wall of a room, as the one to the overseer’s box does.

## 1.267 (2026-12-31)

The Buried City, second step: its houses, kerbs and lamp feet are of pale stone like the rest of the city instead of dark brick, there are
more of them along the grand canal with more lit windows, and the watermen's room and the boathouse are lived in. The ramps down to the
quays no longer break off at the canal's edge, and nobody stumbles at the ends of the toll bridge.

## 1.266 (2026-12-31)

- The Heart of the Machine, the last part of the Underways (levels 22 to 26), is made anew. The great flood
  engine runs: three pistons as tall as a house, flywheels, a fan, and guards of bronze.
- New: hatches that hear a fight. A wheel turns from within, and a mender comes out and solders its friends
  together. Break the hatch first, draw the guard away, or stop the mender while it solders.
- The Pressure Regent has a body of its own, with a crown of governor balls, and two hatches in its hall.
- Three hidden rooms down there, one of them with a window high over the Regent.

## 1.265 (2026-12-31)

- The Below Market after its first pictures: strings of lanterns hang across Halfpenny Row, unpaid bills lie about where scrap metal
  lay, the floorboards of the houses are whole, and the rooms of the collectors, the false scales and the debtors' gate are fuller.
- For makers: `"even": true` in a room's `form` gives it a level floor for boards or tiles, and a quick test says when a creature
  holds something that `data/looks/moves.json` does not know, which stopped the game.

## 1.264 (2026-12-31)

- **Blackwater**, the lake under the Underways (level 12 to 16), is made anew. A jetty crosses it now, with the net menders' hut half way, and Netbreaker swims under the planks: where the water swells, step back. Go to its shore and it is there; kill it and the lake is quiet.
- Netbreaker and its young have bodies of their own: blind white efts that snap at ankles, and grown ones that spit the lake at you. Their spawn lies in lost nets and opens when somebody stays near.
- New in Blackwater: a brood shore below the shore stair, a second dry way to the lair, and three secret rooms.
- For places to come: `lurker` (a beast that snatches at the edge of a pool) and `jetty` (planks over water), docs/dungeons/lurkers.md.
- The stones that circle in the Sheared Spire strike where one sees them. They were drawn by another clock than the one they hit by.

## 1.263 (2026-12-31)

- Mirelle's Flooded Dig: the house that fell on its side lies a little deeper in the clay, so no pale patch of its wall shows beside the temple front any more.

## 1.262 (2026-12-31)

The Buried City under Cinderwick has its water back. Every two and a half minutes two strokes sound, three canals rise over their quays, and the drowned
watch that lies there gets up and wades. The streets and bridges stay dry, but the dead hold them. At low water one can slip past
under the bridges. New are the three canal halls with their house fronts, Justice Flint's bench, soldiers and clerks with trades of
their own, and three secret ways with chests: one round the first bridge, one that the watermen used, and one that the Last Toll kept for himself.

## 1.261 (2026-12-31)

Single enemies that beat some classes far too often, repaired.

- Computer companions no longer cast a root or a sleep again and again on somebody who is immune to it. A druid beside you is of use against ghosts now.
- Companion paladins no longer stop in the middle of a fight to cast their blessings anew, and they break spells and finish a wounded enemy more often. Companion monks, rogues and warriors play better too.
- Rogues get a trait at level 24, Seasoned Knife: 15% more health and 15% more damage. They lost too many fights against single casters, outsiders, liches and dragonkin.

## 1.260 (2026-12-31)

- Mirelle's Flooded Dig: the walls that burst are striped clay like the rest of the trench and no longer grey stone. The drowned scholars stand alone, and the timbermen last less long, so that every class can win each ordinary fight there by itself.

## 1.259 (2026-12-31)

- The Ziggurat of the Shattered Fang, fairer alone: priestesses of veteran strength no longer stand on the
  main climb, only in the shale and on the north ascent, and both can be gone round. Young singers and guards have their places.

## 1.258 (2026-12-31)

**The Sky-Roost of Vaelryx made anew (level 52 to 60, at the Last Table Star-Circle in the Frozen Crown, 2.2 km north of Kraghold).** Drakes sit on the crags over the two open bridges and sweep down on whoever is on them. First comes the shadow, then the frost. Shoot one off its perch and its bridge is quiet.

- The honour guard still keeps the host's table laid, and goes its rounds with a horn. Dragons are met one at a time now. At a higher monster density there are more of them.
- Dragon eggs in the aerie and the egg cave hatch when one comes near, unless one is quicker.
- The stones along both bridges can be seen now. They were always there, but nothing drew them.
- Three hidden ways: the tunnel that giants dug under the mountain and never used, the hole of a guest who sat down to count the gold, and the brood's own crawl past the second bridge.
- A new job from level 52: Arvi in Kraghold sends soup up the mountain every midwinter, and would like to know who eats it.

## 1.257 (2026-12-31)

The Vault of the Pale Conclave: the proctors on their round no longer brush the frame of their own door, and a copy that steps
out of the third glass no longer stands in its shards.

## 1.256 (2026-12-31)

**The Veil of Flame made anew (level 60, behind the ring in the dragons' gallery).** Its smiths have great anvils that listen. A fight nearby makes one hum, and then it rings by itself, and the next smiths put down their work and come. Whoever stands at the anvil keeps it silent.

- The first anvil is right beside the first two smiths, and calls only one more. The one in the square calls three groups, one after the other. The one in the hammer hall calls Kharn's strikers.
- Fights are with one or two now, no longer with three. More come at a higher monster density.
- Three hidden places: what eleven mages hung up behind the ring, a room for a king nobody ever had, and the way by which the founders carried their bells into the hall.
- The mould house and the quench house were bare. Now bells are cast in one, and links for the chain cool in the other.
- Seven caches and finds, where there were none.

## 1.255 (2026-12-31)

The Hall of the Frost-Thane (level 48 to 58) made anew: giants and berserkers fight over an empty throne.

- **Two sides.** Skadi’s frost giants hold the south, Hrungnir’s berserkers the north. They fight at the gate and in front of the throne. Kill one of a side, and the other lets you be.
- **The king is not on his throne.** A stair in the throne hall’s west arm goes down to the Long Stare, a hall of ice with a window over the fjord. Torvald stands there among the frozen thanes of old and stares at the dragons. Look closely at the others: at least one of them still breathes.
- **Giants are heard before they are seen.** Their steps carry through two rooms, here and wherever else giants walk.
- **A second way in:** a cleft on the shore of the fjord, below the window.
- **Four hidden walls,** each with a sign that gives it away, and what was put behind them.

## 1.254 (2026-12-31)

- Vetch, Master of the Dues, can hold his seal: the game stopped where Vetch came into view.

## 1.253 (2026-12-31)

- The Ziggurat of the Shattered Fang after its first pictures: the shed skins hang in frayed strips
  with long rips instead of square holes, none hangs over a lamp any more, and nothing blocks the
  view of the table with the first skin, whose room the priests keep swept.

## 1.252 (2026-12-31)

Mirelle's Flooded Dig after its first pictures.

- The pit is a place of work now: boards against the walls, plank ways for the spoil, heaps as high as a man, barrows and baskets.
- In the hall that fell on its side the half columns of its walls lie along floor and roof, and the plaster has come off the stones. Coats still hang where the scholars slept.

## 1.251 (2026-12-31)

- The crier and the Rent Collector of the Below Market can hold their lamp and their spike now. The game stopped where they came into view.
- In the Below Market a lamp of the counting house hangs from the roof, and the bills are pasted on the rock instead of before it.

## 1.250 (2026-12-31)

- The Vault of the Pale Conclave after its first pictures: the dry garden grows lavender, foxgloves and poppies, and the shut door fills its ring.
- Its lectors now weaken and stare instead of flinging spells, its masters call lightning that one can break, and its sphinxes are no veterans any more: every class can
  win nearly every ordinary fight there alone.
- The door to the proctors' lodge stands free (a statue and its niche stood in the way), and the hounds of the Pyre-Fields no longer lie in the edge of their bed of ash.

## 1.249 (2026-12-31)

The Sheared Spire: the Keepers' star charts lie on the floors they were set into instead of sinking into them, and the
stones that circle the light leave a wake that fades instead of a bar. On normal density its echoes and sparks mostly stand alone now,
so that every class can get past them by itself. High density brings the second one back.

## 1.248 (2026-12-31)

- The Star-Circle Barrow after its pictures: the spilled sap in the druids' store is a dull amber pool and no longer glares.

## 1.247 (2026-12-31)

For the agents: several of them may rework parts of the Underways side by side. Nothing changes in the game.

## 1.246 (2026-12-31)

The Wreck of the Silver Sovereign, fairer once more: the drowned stars and the gunners stand by themselves now, so that every class gets past them alone, druids and bards too. No fight aboard her has become longer, there are three more small ones.

## 1.245 (2026-12-31)

- The check of the ship's bell passes again.

## 1.244 (2026-12-31)

- The Underways load again: a line of washing in the Below Market was tied to a wall that is a passage now, and that stopped the whole place.

## 1.243 (2026-12-31)

Mirelle's Flooded Dig (level 42 to 46) made anew: the diggers come through the walls.

- One hears the pick, the wall moves, and a digger of fired clay stands in the hole. Bring the wall down first and it cannot surprise you.
- A new wing, the Face: a pit in three steps where Foreman Two Hundred and Eleven still digs before a temple that lies on its side. "Double Shift" brings a digger through the nearest wall. Break the call, or the walls before the fight.
- Behind the temple front is its hall, with the mosaic floor for a wall and the lamp sticking out of the other. A hidden way leads there past everybody, from the place where the scholars used to sleep. A second hidden room belongs to a digger who liked pretty things.
- A new boss at the sea gate: Linnet Sayle, the head of the dig, who still tells everybody to stop.
- Two errands from Ilse Quill at the Scholars' Cliff Camp: "Told to Stop" and "The Youngest Volunteer".
- New bodies for the diggers and their foreman, and the sound of picks in the clay.

## 1.242 (2026-12-31)

The Wreck of the Silver Sovereign after her first pictures.

- Her planks are dark and wet, so that the lamps and the green light through her gun ports tell.
- The pilot's cabin is hung with sea charts on all four walls. The purser's private venture is a real stack of smuggled goods, burst silver chests lie in the hold, and the star-ash lies in open giant clams.
- Fairer pairs: at each fight one of the marines and gunners is an ordinary crewman now.

## 1.241 (2026-12-31)

- The checks of a new version run faster: which stone lies where in a dungeon is worked out in a fraction of the time.

## 1.240 (2026-12-31)

- The Below Market under Cinderwick made anew (level 10 to 14). Halfpenny Row is a street now, with houses one can go into, and the Dues
  live in them: goblins who collect whatever you are sitting on. Their crier walks the street, and when his whistle ends, the next door opens.
  Break the whistle, or drop the beams across the doors before you begin.
- Vetch, Master of the Dues, waits at his false scales, and the Rent Collector has a gate, a book and new manners. Quill Threepenny
  at the toll gate sells, warns you and has a quest. Four hidden ways, one of them out of a house that is to let.
- The lantern bridge spans a pit with homes on its pillars. Whoever falls lands in water and finds a way out.
- Four new enemies made from pictures: the collectors, the crier, Vetch and the Rent Collector.
- For makers: houses with rooms and lit fronts (`landmarks/vane.rs`) can stand in any street, in any light.

## 1.239 (2026-12-31)

- The fast tests carve the places of the game twice as quickly: the whole run takes 23 s instead of 43 in the cloud, so the check of main has room again.

## 1.238 (2026-12-31)

- Alone against two enemies of one's own level, many classes used to lose from level 9 on (wizard, monk and rogue worst). Every class except the Cleric, who never had the trouble, now learns a trait at level 9 that wakes when two or more enemies fight you and lasts 15 seconds after: depending on the class you take less damage, deal more, and your Mana, Ki or Endurance comes back faster. Druid and Wizard also mend. Its picture stands in the row of buffs while it works. A single enemy, and so most bosses, is no easier for it.
- Ranger and Wizard are sturdier and hit harder from level 9 in every fight (Trail-Hardened, Seasoned Arcanist).
- Companions who are Monks, Rogues, Paladins, Rangers, Wizards or Druids no longer spend all their strength in the first seconds, and do not root or slow somebody who shoots or casts from afar.
- The fight simulator's player now breaks spells with ordinary hands (they never did), and no longer runs in circles from archers and casters. Every number measured before 2026-12-31 was too dark for fights against those.

## 1.237 (2026-12-31)

- **The Vault of the Pale Conclave made anew** (level 42 to 52, under the Sundered Coast). The mirrors are the danger now: a whole mirror trembles when you come near and
  what looked out of it steps through; break it from afar and nobody comes. Seraphine, Malveron and the apprentice call their images out of glasses that stand beside them.
- Drowned proctors with hooks and lanterns and lectors with crescent rods walk a round from their lodge, and the masters of the Conclave have a body of their own: a white hood,
  a silver mask and a collar of star points.
- Five hidden places: the proctors' way to the reading room, the study of the twelfth mage and her own way down, a garden the sea never reached, and the door she pulled shut.

## 1.236 (2026-12-31)

Room for the stone of the dungeons still to come: the ground now holds twice as many places with walls and floors of their own (Engine 0.655).

## 1.235 (2026-12-31)

The Sheared Spire (level 38 to 44) made anew: a tower cut in half, whose keepers have not noticed.

- Marble porters carry the fallen half of the tower home, block by block. Walk behind one and it shows you the way.
- Stones circle the light in the shaft on a steady beat. On the upper ledge one comes by every six seconds and throws off whoever stands in its way. Count first. On the top they hit the Core's helpers too.
- Some of the stone watchers in the observatory are dead and some only sit still. In the refectory look up: whoever dines on the ceiling comes down.
- Five hidden places, among them a back stair for the lamp-lighters, a tunnel under the whole fallen half and two people who were asked to think about it.
- Perrin Vole, just inside the torn end, has two quests, and Ilse Quill at Scholars' Cliff Camp has the third.
- The Root-Maw's crystal spiders have crystals of their own on their backs.

## 1.234 (2026-12-31)

- **The game starts again.** All dungeons together had come to 266 boxes of special stone, and Engine's ground holds 256. A box is now left out where the ones below it show the same stone anyway: 232 are left, and no wall changes its look. A fast test counts them from now on.

## 1.233 (2026-12-31)

**The Ziggurat of the Shattered Fang made anew (level 35 to 48, 100 m east of the Third Fire Star-Circle in the Ashen Archipelago).** Its priests call a god, one song at a time. A priest who is left alone sings a column of green light out of a bowl, and after 45 seconds something steps out of it. Hit the priest or knock the bowl over, and it stops. On the terraces one sees the lights from afar.

- 38 foes instead of 23, and they work together: shield-sworn stand before the priests, spear-throwers behind them, and conch-blowers with a red pennon call the next room.
- The skins of the thing on the summit hang in the Hall of Shed Scales, and water falls over one of them.
- Three new hidden places: the gallery of the older skins with the priests' own stair to the terrace, a shrine with the stump of the black fang, and the house where Kaelor's metal was weighed.
- For other places: a rite is a few lines in the place's file ([docs/dungeons/rites.md](docs/dungeons/rites.md)).

## 1.232 (2026-12-31)

- The Star-Circle Barrow, under the druids' ring at the edge of the Ashen Marches (level 28 to 32), is made anew. From the first room you look through a stone window down on Ansgar Hollow-Heart, 6 m below. The way to him leads round a ring of great stones: on the east side sap still runs in them like honey, on the west side everything is black. The barrow's old singers walk the ring two by two, and among the dead trees along the walls stand some that are not dead.
- On the black side rot creeps over the floor out of knots, a step at a time. It hurts you and mends the wardens. Break the knot, best with fire or a blade, and the rot goes.
- Three hidden places: the bed of the tenth singer, the druids' last clean sap, and a badger's den that leads in past everybody.
- For places: `creeps` on a nest lets rot spread out of it.

## 1.231 (2026-12-31)

- The Cinderwick Under-Vaults after their first pictures: the corsairs' rooms have lanterns, racks of herrings and hand winches, the horn in the
  listener's cell and the bow room are no longer dark, and the dry room has its eight beds and candles on the table.

## 1.230 (2026-12-31)

- Saint Veyn's wards after their first pictures: the night staff sweeps its floors, the saint's own sickroom has a plain
  stone floor, and the washhouse's green tiles no longer run on into the white ward.
- The game starts again: the man who lives behind the shelves of the Pyre-Field Catacombs had two names.
- For every place: a room that stands askew keeps its stone to itself (`areas/src/dungeon/lining.rs`).

## 1.229 (2026-12-31)

**The Pyre-Field Catacombs after their first pictures (level 26 to 30, 300 m west and 310 m south of Ashbury).** Grieve's hall is dug over now: earth beside the aisle, long mounds in their rows, pale headstones, and the open grave banked up all round. The soot-hounds lie in ash they carried in, round a bed that still smoulders. The dyers' cellar is no longer lit as blue as its cloth.

## 1.228 (2026-12-31)

- The Ash-Censer Reliquary after its first pictures: stone ribs carry the vaults, arches stand before the shelves of the dead, the flagstones are swept
  and the ash lies along the walls. The smoke round a censer has an edge one can see (five and a half metres), and a bronze beak hangs over the door.

## 1.227 (2026-12-31)

- The Wreck of the Silver Sovereign made anew (levels 34 to 40). Her drowned crew still stands its watches: somebody on the gun deck strikes the ship's bell every three minutes, and only then does the next pair come on deck. Beat a pair and there is time until the next stroke; get to the bell and no watch comes any more. The sirens of the bath sing one across the water. Hands, gunners, marines, the quartermaster and the captain have bodies and clothes of their own.
- Four hidden places aboard her, each of which leads somewhere: the berth of the boy who lived, a warm room of the old temple with a way over the sirens' heads, what the purser carried for himself, and the cabin where the captain locked up his pilot. A new quest at the Scholars' Cliff Camp asks what the pilot wrote there.
- For builders of dungeons: `bell_s` makes a crew that keeps watches by a bell (docs/dungeons/crews.md), and the trade `siren`.

## 1.226 (2026-12-31)

- The glowing plugs in the flues of Bel-Khaz looked like earth elementals, and the servants of Duskhollow Keep wore
  the colours of other people instead of their dark red livery: each name stood twice in a data file, and only the
  last one counted. `tools/json_twice.py` finds that before a merge now.

## 1.225 (2026-12-31)

- Under Thornwall: the prisoners' hidden tunnel is a hole dug in bare earth, with roots and stones in its walls, no longer a neat brick vault. In the hidden still room roses hang to dry from poles between the shelves.

## 1.224 (2026-12-31)

- The Rustworks: old, sooty scrap in place of bright rust on the floors and less of it, riveted plates on the iron ledge at the upper gauge.
  You can no longer walk into the foot of the furnace.
- For makers: things strewn on a dungeon's floor can take a `tint` (`data/looks/dungeons/strewn.json`).

## 1.223 (2026-12-31)

The Root-Maw Abyss (level 25 to 38) made anew: House Drath against the creatures of the roots.

- House Drath hunts in pairs that one sees only as a shimmer in the air, until they strike. The two sides fight each other, and whoever harms only one of them is left in peace by the other.
- Myconids grow out of closed caps. Cut a cap down in time and nobody comes. Spiders hang under the roof of the sap gallery.
- Five hidden places, among them the old stair of the singers, which leads from the great knot past everybody down to the weavers' store.
- Isk Dimmet sells mushrooms beside the snares, and both sides leave the shop alone.
- Three quests: the missing verses of a song (Nemi, Vael-Root), the loom of House Drath (Sireth, Morrow) and what drinks the root (Arel, Vael-Root).
- The Mycelial Leviathan calls its young when it draws a deep breath. The breath can be broken.

## 1.222 (2026-12-31)

- The Cinderwick Under-Vaults made anew (levels 28 to 40). Red-Sail corsairs hold the harbour under the harbour, and its drowned crew wants it back.
  The drowned lie in knee-deep water: it foams first, then they get up. The two sides hate each other, and whoever hurts only one of them is left alone by
  the other. A crew keeps the winches, its lookouts call it, and a fence in the counting room buys from everybody.
- Five hidden ways: one leads from the first rooms straight to the ship. The gate at the chain walk is wound up by a wheel beside it instead of a
  lever far away.

## 1.221 (2026-12-31)

- The Blighted Abbey of Saint Veyn has a new wing, the Sleepless Wards (28 to 32): an arch between the two stairs of the
  ossuary leads down to rows of sheeted beds. A sheet that moves is a patient, who sits up when you come near and cries
  for the sister; then the night staff comes, a sister who heals and a lay brother who hits. Mother Aldith, who rings the
  night bell, is a new boss.
- Standing censers let out clouds of blight there. The lid rattles first; the cloud harms friend and foe.
- Two secrets below the abbey: the saint's first sickroom, and the road by which the dead were carried out, which is a
  second way in once you have found it.
- Five more enemies in the yard, the garden, the herb store, the nave and the ossuary of the abbey.

## 1.220 (2026-12-31)

- Engine 0.654: no strip of sunlight on the walls of deep halls (the Drowned Dynamo had one of an afternoon). The light
  came in 200 m off, under the edge of the detailed land.

## 1.219 (2026-12-31)

**The Pyre-Field Catacombs made anew (level 26 to 30, 300 m west and 310 m south of Ashbury).** The dead of the burned chapel bury each other over and over, and Sexton Grieve keeps them at it. Whoever falls near a mourner in a blue hood gets up once more, so stop the prayer or kill the mourner first. The first room shows it. Grieve walks from his graves up to the nave and back, and does the same for everybody who fell near him.

- New dead with bodies of their own: mourners with a candle staff, pall-bearers behind a coffin lid, lamplighters with a can of oil. Others lie sewn in linen, under ash or under the earth, and get up when you come close.
- Soot-hounds have dug in from the fields and fight the dead over the bones. If you kill only one side, the other leaves you alone.
- Six new places: the linen room, the ward of the Not Yet, the dyers' cellar, the hounds' den, the hall where Grieve digs his forty graves, and one more grave behind the last headstone. Four hidden ways lead past his people.
- Wim Latch, a linen thief who has been buried twice, lives behind the shelves. He is alive, neutral, and buys and sells.
- Two errands from Oren Vale at Ashbury market: "The Second Column" and "Buried Once".

## 1.218 (2026-12-31)

- The Drowning Sink after its first pictures: the reeds round the mud stand thick and pale, the mud is wet and shines, and mist lies on the floor of the shaft.

## 1.217 (2026-12-31)

- **The Ash-Censer Reliquary is a new place** (level 20 to 24, in the Ashen Marches south of Ashbury). Twelve wardens promised to keep
  the abbey's dead dry until somebody came for them, and nobody came. Bronze censers smoke in their halls. The dead near one hit
  harder and get up once more. Knock it over: the smoke is gone, and its coals burn for you.
- The Reliquary Warden breathes himself whole while he stands in the smoke. Tip his four censers, or draw him out.
- Two places are hidden there, and what lies in the second leads to the abbey. Tessa Wynne in Ashbury has a new task about it.

## 1.216 (2026-12-31)

- Under Thornwall (level 15 to 20, down the grate in the estate's kitchen garden): the Turnkey no longer stands in his cells. He walks through all the cellars with a lantern, and one hears his keys from far off. When he sees somebody he shakes the ring, and his watch comes.
- The way down to the family crypt is locked, and the key is on his belt. There is another way past that gate, which nobody was meant to find.
- Four new kinds of enemy there: an under-gaoler, a postilion with his horn, and two drowned boatmen, one with a bow and one with a boat-hook.
- Behind the butler's bottles lies the room in which the Lady mixed the last toast.

## 1.215 (2026-12-31)

- **The Rustworks** in the Underways (level 8 to 12) are at work again. Boiler hands walk their rounds, others wait in iron stalls among dead ones,
  and in every big hall hangs a bell that hears a fight and calls the next machine. Break the bell first, or take the fight elsewhere.
  Drop hammers, a furnace, steam that hurts machines more than you, and Rivetjaw with a crew of its own. Three hidden rooms, one with a way past two halls.
  Ways in: the abandoned factory in Cinderwick, or down through the cellars of the inn.
- For makers: alarm bells (`rings`, docs/dungeons/nests.md), machines and works props made without any image-to-3D service.

## 1.214 (2026-12-31)

- The lower Hollow Sun after its first pictures: the clock's stone weights hang on chains, pipes sweat on the walls, great wheels run half sunk in the
  floor of the engine, and the archive has its books at last. Stone piers hold up the largest halls. The shade between the fires is cooler.
- In the winder's hidden way the mirrors hand a beam of white light on from one to the next. The hidden rooms are smaller and fuller.

## 1.213 (2026-12-31)

- The Quarry of Ur-Korrath: daylight falls through the giants' own shafts into two of its hidden places, and nobody has lit fires where nobody goes.

## 1.212 (2026-12-31)

- The Weir-Sluice Cistern, in the hill south-east of Wayfarer's Rest (level 9 to 12), is made anew. Gnolls are taking the old waterworks apart for its stone. They come out of their home in pairs, take a block on their back in the hall, carry it up to the daylight and go back for more. Whoever carries one has to drop it before a fight.
- Behind the first grille you see where you want to go, and Hradge the Undercutter. The way there leads through the hall that stands on props and past the gang's fire, or down into the dry canal and up from behind.
- Three hidden places: what one of the haulers keeps for himself, a way the keepers had inside the walls, and the reason why the ferrymen see a rider under water.
- For places: pairs of a crew can carry something on their backs along their round (`hauls`).

## 1.211 (2026-12-31)

**The Sunken Forge of Bel-Khaz made anew (level 18 to 30, south of Khaz-Dûrn).** Goblins loot the forge and the dead smiths fight them for every hall. Both walk in pairs now, they meet and fight on the long gallery, and if you kill only one side the other leaves you alone. A goblin with a whistle calls the shift; stop the whistle first. An oath-keeper with a glowing coal in the hand gets fallen smiths up again. Old flues are closed by slag that still glows, and what lives in the fire breaks out of them.

- The two doors that opened by levers far away are gone: the assay gate has its wheel right beside it, and one of the pourers has the assayer's key on the belt.
- Dagna Stonelist, a dwarf from Khaz-Dûrn, sits in the refuge off the cold rail, writes down the names of the dead and sells bread. Nobody fights her.
- Five hidden places: who winds the hoist, the twelve nursery lamps, the goblins' crawl with the foreman's private share, the smiths' cooling pool, and a chair for a customer. Three of them are also ways round.
- Caravan Pool Grotto: no torches burn in rooms that nobody has entered for sixty years, and the brazier no longer stands in front of the water seller.

## 1.210 (2026-12-31)

- Sunken Vane's Crossing after its first pictures: the houses have plaster, floorboards and swept floors, the street has more buried houses
  along its walls, and the village silver shines.
- For other dungeons: `swept` in a look file names rooms that somebody keeps clean of stones and sticks.

## 1.209 (2026-12-31)

- **The Drowning Sink** in Duskhollow Fen (level 20 to 24) is made anew. The floor of the shaft is deep black mud, and lights hang over it that pull you
  in. Firm ground has reeds on it. Things lie in the mud under blisters of their own breath, and something old lies under the heap of black oaks.
  Water runs down the shaft from ledge to ledge. Three hidden places: the peat-cutters' room, which is also a way round the eels, the bowls
  that were set out for the Sleeper, and what Grendis Mudmother keeps behind her dome.
- For other dungeons: deep mud (`mire`, docs/dungeons/mire.md), the trades `lurer` and `mud_dweller`, the nest `mud_blister`.

## 1.208 (2026-12-31)

- The Quarry of Ur-Korrath made anew. Slavers have prisoners break the giants' last stone. Kill the drivers of a gang and its prisoners
  drop their hammers and run up the haul road, and the next pair of drivers comes to see what the noise is.
- The watchers on the rim and the benches whistle, and the pit's drivers come up the road. Drivers walk their rounds over the pit floor,
  the benches and through the galleries.
- The gate of the giants' stair is wound up at the gate itself, from inside.
- Three hidden places in the quarry, one of them a way round the overseer, and four small finds.
- For every place: prisoners (`captives`), and a watch that `warns` a crew elsewhere.

## 1.207 (2026-12-31)

- Lanterncap Wood: the side caves glow amber, the moss lies thicker, and there is water in the hidden spring.
- For makers: the fast tests time a slow test once when its reason is written down, so the check of a version takes less long.

## 1.206 (2026-12-31)

- **Sunken Vane's Crossing** in Duskhollow Fen (level 18 to 22) keeps house again. The street has real doors now, and behind each of them
  lives somebody. A fight in the street brings them out, one house after the other, unless you drop the flood board across their door first.
  Reeve Hollis reads from his roll, and whoever he names comes. Nine houses to look into, three hidden rooms, and a second way to the chapel.
- Hester Fenn in Wayfarer's Rest has two new quests about the name that is missing from the reeve's roll.
- The columns at the mouth of the Shattered Sump of Korrath reach down into the ground.

## 1.205 (2026-12-31)

- Below stairs at Duskhollow Keep the rooms look like what they were: the kitchen has its great hearth with copper pans and a cauldron on the
  hook, nine bells hang in the servants' hall over a table that is still laid, and three great casks lie in the wine cellar. The door of the
  cellar moved, because a pillar hung in the air above it.

## 1.204 (2026-12-31)

- The Griffin Shelf, second step: the ledges are bare rock with heather, avens and gentians in the cracks, the grass that shows the wind is thick, and broken stones stand round the crown. Inside, pale limestone and the thieves' lanterns.
- Griffins fly alone now, so one player can fight them one by one.
- For other dungeons: `open_air.bare_rock` shows the mountain's own rock on ledges instead of trodden earth.

## 1.203 (2026-12-31)

- Thornwall Estate, every night from eight in the evening to six: in the great hall the family sits down to its last dinner again. They eat, drink the toast and sink down one after the other, and the Lady of the house drinks last. Whoever stands in the hall is looked at.
- A hidden way under Thornwall: behind Captain Rook's coach house a hatch goes down into his own cellar. One of its walls is not a wall, and behind it lie the cells.
- The cell with the candle is the one where the names are scratched into the plaster.

## 1.202 (2026-12-31)

- The Drowned Dynamo after its first pictures: more lamps in the timekeeper's room, a shaft of daylight on the engine, and no more blue veins on the wall that looked like the current.

## 1.201 (2026-12-31)

- The Hollow Sun below the sun temple (level 13 to 25, west of Brambleford) is made anew. The dead who served Solenne's clock still do: drawers
  with their pails, clerks in tall caps, acolytes with a halo of brass, and guards behind a black disc. They stand and walk in pairs.
- Every three minutes all lamps down there turn red for half a minute, and the dead are stronger until it is over. The lamps falter first, and a
  few rooms with white lamps are safe from it: whoever follows you there is as weak as before.
- Five new hidden places: a tunnel that the temple's debtors dug, the clockmaker's room, the one chart that Ved did not strike, the winder's own way
  past the last guard, and a room where it is still summer.
- Solenne wears the eclipse behind her head.
- Any dungeon can have such an hour now (`dark_hour`).

## 1.200 (2026-12-31)

- For makers: the check measures a slightly slow test twice instead of five times, so the fast tests stay inside their 2 minutes.

## 1.199 (2026-12-31)

- **The Caravan Pool Grotto** under the Nomad Oasis (level 17 to 21) is made anew. Lionesses hunt there in pairs, and their keeper blows a
  horn when you attack him: stop it, or they all come. A second way leads to the den through his hollow. Saffa Cupkeeper, who sold water
  there long before the raiders, sells to everybody. Three places are hidden, one of them a whole culvert past the raiders' camp.
- Vek Six-Cups at the gate of Grom-Vash has two new quests that lead there.

## 1.198 (2026-12-31)

- **Duskhollow Keep has a household again** (level 15 to 26, in Duskhollow Fen). Servants hurry along behind the oak panels in its walls; one
  hears them, and then the panel flies open. The eastern stair has a new landing, and from it one gets below stairs: the great kitchen with its
  cook, the servants' hall, the wine cellar. Whoever looks into the ways behind the panels finds more than servants, and the way by which the
  only survivor got out is still there.
- The Mist Ferry Cellars: two lanterns hang beside the bell, and the waiting dead look colder.
- For makers: `wall_panel` puts a panel into the mouth of any passage (docs/dungeons/nests.md).

## 1.197 (2026-12-31)

- The Shattered Sump of Korrath: the garden at the bottom lies in the dark until the well breathes out, and then every stone beast in it
  throws a shadow. More of them stand there. The lions lie in hollows of scraped dust, and no sand hangs on the high walls any more.
- For makers: `high_lining` gives the upper rock of tall rooms a finish of its own, `vent_light` sets what one breathing well lights.

## 1.196 (2026-12-31)

- Lanterncap Wood in the Underways (level 6 to 10, down the broken aqueduct west of Cinderwick or by the market grate) is made anew. Mushrooms nine metres tall light the caves from below, and moss lies on the floors.
- Its twist: puffballs swell and burst into golden dust that blinds whoever stands in it, you and your foes alike. Step back in time and let them walk into it. The first cave shows how.
- New foes: spitters, crickets with mushrooms on their backs that stay away and spit, and cap tenders, who blind, root and mend. Spiders wait under the roof. The Gillmother has a hall and a face of her own now, and calls her young out of the closed caps around her: stop the call, or cut the caps first.
- Three hidden places: a spring to rest at, the Glassweaver's larder, and the growers' loft with a way down behind the Gillmother's back.
- For other dungeons: vents `of: dust` ([steam.md](docs/dungeons/steam.md)), the trades `spitter` and `cap_tender`, the thing `young_cap` that somebody gets up from, and mushroom props of every size (`tools/mushroom_props.py`).

## 1.195 (2026-12-31)

- The Sunken Lens: the mirrors round the great lens are of polished bronze, its glass is greener, and the keeper's bed and shelf no longer
  stick in the rock.

## 1.194 (2026-12-31)

- **The Crocodile Bend Sinkhole** north of Wayfarer's Rest is made anew (level 14 to 18). Some of the logs on its banks are not logs: they
  lie still until you come near, so count the legs. Clutches of eggs hatch when you pass, and lurkers drop out of the willow roots. The
  root gate opens beside itself now, and a second way leads down to Old Mother Bend behind the hatchery. Three places are hidden: the
  angler's nook, the hot spring that warms the caves, and the strongroom of a toll-gang that went down with the river bank.
- Split-Tooth Ravine: the combs in the bears' honey hall have real cells.

## 1.193 (2026-12-31)

- The Griffin Shelf (level 11 to 14, north-west of Oakhaven) is reworked. Halfrope's thieves hold the feather cave, the griffins hold an old nest across the cliff, and they fight over the flying school between them. Kill one of either side and the other lets you be.
- Two ways lead up to the crown: through the thieves' cave, or outside along the grass. On open ledges the wind takes hold of you: when the grass lies down, a gust is coming. Below the school is a ledge that catches whoever it throws off.
- Two hidden rooms of the rangers, and a way in behind Halfrope's back. The bar of the crown way is hauled up right beside the door.
- For other dungeons: gusts of wind (`docs/dungeons/steam.md`).

## 1.192 (2026-12-31)

- The Drowned Dynamo (level 10 to 15, on Shift Path north of Last Shift Works) made anew. Eighteen went down for one night shift and nobody clocked out: the dead still mind an engine that stands in black water. Current runs through that water every few breaths. The cables spit first, so get up on the stone, and leave the dead standing in it: it hits them harder than you.
- Three ways lead to Old Overtime: the charge hand's key, a barred relief door that everybody hears you break, and one that somebody walled up. Two more rooms nobody told the shift about. Old Overtime still stops when it is time for soup.
- Tivik tells the story of the place, and *Clocking Off* has new directions.
- For other dungeons: a `vent` of kind `current` for any pool, and the enemy trade `lineman`.

## 1.191 (2026-12-31)

- **The Shattered Sump of Korrath is a new place** (level 14 to 17, on the Bloodsteppe). The beasts of the steppe lie round a pool
  in the cool under the basalt: lions, a hyena, a honey badger, each at the foot of its own broken columns and each for itself.
  Blood draws them. Where one dies the next one comes, alone, and roars or laughs as it sets out; while it feeds it hardly notices
  anybody. At the bottom, by the red light, stands everything that ever looked at the Basalt Matriarch. Her long stare finds only
  eyes: turn your back on her.
- Two places are hidden there, there is a second way in from the west, and from one ledge one can jump into the pool.
- Lions roar and hyenas laugh from afar.

## 1.190 (2026-12-31)

- **The Mist Ferry Cellars are made anew** (level 13 to 16, at the old slip north of Wayfarer's Rest). The rooms are the hulls of old ferries sunk
  into the bank, and they stand full of mist: one sees the cold lanterns of the dead before one sees the dead. The bell hangs in the well through
  which the boats were let down, its rope beside the gate that it opens. Under it lies the last ferry on black water. A hull that no visitor counts
  is behind the planks, and leads to the far bank.
- The passengers have bodies now and can be hurt by every weapon. A fare-taker among them calls the fallen back into the queue, once.
- For makers: `mists` lays mist in one room of a dungeon, `shines` hangs a light on a person (docs/dungeons/mist_ferry_cellars.md).

## 1.189 (2026-12-31)

- The game stopped with an error near the Sunken Lens, over the false bottom of the keeper's chest. It holds now.
- The Sunken Lens: the guards in the wick room and at the stair wake one at a time, so that every class can win there alone.

## 1.188 (2026-12-31)

- The Sunken Lens (level 9 to 12, south of Solkara's Ash Gate) is made anew. A drake hunts in a lighthouse that the desert swallowed, and he
  puts out the lamps: where they burn low, he hangs under the roof. Hurt him and he breaks off, twice, and waits further in. The last
  keeper's room is hidden behind the gallery, and it is a way to the great lens without the jump.
- Any creature that hangs under a roof can have further roofs to fly to, and it keeps its wounds. Lamps burn low round a fire eater.
- The Ash-Well Cisterns: the stone slab in the first dig stands on the floor.

## 1.187 (2026-12-31)

- The Hollow Sun: twelve beds lie in the floor of the False Dawn where the hours of the great dial were set, and one still holds its
  hour. The eleven others shine in the room where they were hidden. The hidden rooms have their own light and less rubble.

## 1.186 (2026-12-31)

- Thornwall Estate (level 12 to 20, west of the Wayfarer's Rest) has two sides now. Captain Rook's bandits walk the grounds by day, in pairs, as far up as the fountain. At night they stay in the yard, and the dead servants of the house come down the terrace stair to lock the gate. The two fight each other over that stair.
- Six new kinds of enemy there: a bruiser, a lamplighter who throws oil, a lookout who whistles for the others, a footman with a shield, a governess whose eye one must not meet, and a chaplain who raises the fallen.
- Old Mariner's Barrow: the ship's name board over the way in hangs clear of the chalk.

## 1.185 (2026-12-31)

- **Split-Tooth Ravine** west of Oakhaven is made anew (level 9 to 12). Bears and spiders are at war there and fight where their halves
  meet. Harm only one side and the other leaves you in peace. The Dowager can be reached by two ways now: cut the line beside the
  wall of silk, or go through the bears' winter den, where Old Honeycomb sleeps, and up the old crack. Spiders hang over the way,
  egg sacs open when you come near, and Old Honeycomb lies down on people. Three places are hidden: a rangers' perch over the
  first cleft, a hall full of wild honey, and nine wedding gifts that nobody ever opened.

## 1.184 (2026-12-31)

- The Gnollcrag Warrens: more fires in the mustering hall, and the gnolls' timbers no longer stand in the stone passages that they never found. No dungeon sets timbers in passages of cut stone now.

## 1.183 (2026-12-31)

- **Greybough Deep is a new place** (level 5 to 7, in the Pineward March near Oakhaven, under a dead grey tree). A family of
  bears lives there, and their mother is so old that heather grows on her back: she sleeps in the middle of the den like a small
  hill, and four ways lead past her. A hurt young one runs home to her. Whoever strikes her asleep, comes too near or lets a
  young one get home wakes her, and that is a hard fight. Her claw marks and her tracks at the way in say how large she is.
- Two places are hidden there, and there is a second way in from the west, which somebody used for eleven summers.
- A sleeper in a dungeon can now be woken by a blow from afar, and keeps the wound.

## 1.182 (2026-12-31)

- The double doors at the mouths of small caves no longer flicker: the ring's plate and the wooden brace lay half a millimetre from the iron straps.

## 1.181 (2026-12-31)

- The rat king's den under Cinderwick market: trodden filth and straw lie on its floors, and the table of the ale thieves can no longer be walked through.
- For other dungeons: `Loose` (`landmarks/works.rs`) lays ash, filth, meal or snow over a whole floor.

## 1.180 (2026-12-31)

- Old Mariner's Barrow (level 6 to 9, east of Millwright's Crossing) is made anew. Every captain lies in a chamber of white chalk under his own ship, turned over, with his crew's bones on the rowing benches. When he pipes, one of them gets up. When he falls, they all fall with him.
- Two ways lead to Bosun Haldrick, each with a captain of its own. There are three hidden places, and a ship's cat that wants to be left alone.
- Graves can have a captain now, in any dungeon. A false wall can be given away by a cat's paw prints.

## 1.179 (2026-12-31)

- The Gnollcrag Warrens north of Oakhaven (level 8 to 16) are reworked. The Redjaws are arming for a great raid: a new mustering hall with a battering ram on wheels, and a road and a gate wide enough for it down to the war-chief's hall.
- Horn blowers stand among them, a long horn on the back. When one has taken breath for two and a half seconds, the next hall knows that you are there. Break the horn's call, or be quick. Raiders carry a round shield, hound whips lead the war-hyenas.
- Fewer gnolls stand about in the warrens and more of them walk their rounds, in pairs. The cistern is a Concord hall on stone piers again. The garrison that dug it had a way of its own, and nobody has walked it for six hundred years.
- A new trade for enemies: the horn blower. Any people can have one.
- The game could stop with an error near the Quarry of Ur-Korrath, because the stone of new dungeons had taken the place of the quarry's own.

## 1.178 (2026-12-31)

- The Lost Assay: heaps of false silver with lamps by them light the three benches of the great stope, and the day falls down to
  the pool. The weigh-house has roof beams and three walls of sample drawers.

## 1.177 (2026-12-31)

- **Barrow-Hill near Brambleford is a new place** (level 6 to 9, 890 m west of the town). Two households of the dead lie in it now.
  Ulwen's people have their street of log boats, and the Seated Wife has a wagon road, a larger wagon house and a house for her
  drovers. Both ways meet under the oak.
- The log boats have lids. Hurry past one, or fight beside it, and somebody knocks from inside; three seconds later the lid
  slides off. Sneak and they sleep on. Break the lid first and it stays shut for good.
- The dead have drovers who swing hard, and a lamp-bearer who hexes. The two lights that few weapons could hurt no longer stand
  on the way under the oak.
- New hidden places there: the room where the list is kept, a room laid for the halflings, and the robber's own way in from the
  north side of the hill, with his camp.

## 1.176 (2026-12-31)

- **The Sea-Cliff Roosts** near Millwright's Crossing are made anew (level 7 to 10). The way to the matriarch now runs along a narrow
  ledge over the harpies' nests, and their wings throw you off it. Criers fly with them: stop the scream, or the next pair comes.
  Dead egg-gatherers still hang from their ropes, and come down when you pass. The net before the matriarch's bowl is let down
  beside the net and no longer from a capstan at the bottom of the cliff. Two places are hidden, and one of them comes out behind her.
- Skeletons can hang from a rope under a cave's roof, as spiders hang from their threads.

## 1.175 (2026-12-31)

- **The Hollow Sun, the upper two parts, are made anew** (level 5 to 13, west of Brambleford). In the court behind the Watch Gate, rows of old
  guards of brass and pale stone stand along the walls. Most of them are dead. The one whose eye still glows steps out of the row when
  you come close, and goes back to stone in its place when you leave.
- In the arcade Nix's pickers are a gang now. They walk rounds in pairs between the sorting floor, the great dial and the loft, and call
  each other. Eleven of the dial's twelve hours are gone, and somewhere there is a room where all eleven lean against the wall.
- Four hidden places: that room, with a bolt-hole that leads round the great dial; the room where the clock's apprentices slept; the watch's
  own way behind the captain; and the yard where the guards were cut.
- Lens wards look like these guards in the other places too.

## 1.174 (2026-12-31)

- Nothing changes in the game. A test of the wonders reads two caves instead of all of them.

## 1.173 (2026-12-31)

- **The rats under Cinderwick market have a king** (level 3 to 5). Take the market grate and go southwest at the fork, down to the
  sluices: a gnawed hole leads to their larder, their nursery and the hall where His Majesty of the Spoons lies before
  everything that ever fell through the grate. The rats go about in twos, and the squeaker of each pair calls the next one. Quiet it first.
  Cora Cork at the market has a new errand for it, "The Drainage Tax". Two walls are not what they seem, and one of them is a way in
  behind the king. The throne in the court stands empty now; the blue ring still buys the seal there, and the way to the inn is as quiet as before.
- For other dungeons: the trade `squealer`, the first for animals. It calls the next pair of its crew.

## 1.172 (2026-12-31)

- Bellkeeper's Rest, in the hill south of Valenport (level 6 to 7), is made anew. Every one of the dead there has a string to a bell. They lie on their slabs in two long rows, and when a bell rings the nearest gets up. The Under-Ringer walks the rows with a hand bell, and the keeper, Osric Knell, stands at the great one. Break the ringing, or strike down those who lie before you go for the keeper.
- Strings lie across the ways: step over them or cut them. There is a gallery over the bell house, and two rooms nobody has marked.
- For places: the dead and other nests can answer to somebody's bell or whistle, one for each call (`called_by`).
- Room shapes: the ribs of a domed room begin over its highest gallery. They used to lie across the gallery's floor as ridges of rock.

## 1.171 (2026-12-31)

- The Blind Mint, in the hills east of Solkara, is a new place (level 5 to 7). Goblins strike false coin there without a
  lamp. Their furnace stands round a crack that breathes every ten seconds: when it breathes out you see who is in the
  hall and the pillars throw long shadows, and when it breathes in the soot-blacked ones are gone. Pairs carry the trays
  through the cave, and the ladles in their hands glow. Obol, who went blind at the mint of Solkara, counts by ear behind
  his pit boss's door. There are two walls that give way, a loose stone, a wire in the store, and a letter from the
  engraver he walled in. The quest *The Blind Stamp* asks for Obol now.
- A breathing vent can light a room as strongly as its place wants, with shadows that come and go.
- Boiler Sink's firebox glows a deeper red.

## 1.170 (2026-12-31)

- The Lost Assay: grey stones lie about there instead of the green ore of the copper mines, and its slate looks colder.

## 1.169 (2026-12-31)

- Loose earth and loose walls could not be drawn: their pictures were of a kind the game does not read, and it stopped with an
  error where one stood (the Lost Assay, the Copper Lode, the Ash-Well Cisterns). A quick test now looks at every creature's model.

## 1.168 (2026-12-31)

- Redstinger's Hollows near Grom-Vash (level 7 to 10) are reworked. The scorpions lie under the sand now: a ring of dry scrub, two claws and a tail show where. It trembles, and then one digs itself out. Go round the rings, or strike first.
- New there: a hall of deep sand, a shelf high above the Mica Well, and three hidden places, one of them the way by which two people of the caravan got out.
- The drowned of the Undercroft Cisterns look drowned: cold, blue-grey skin. The hidden rooms there are better furnished.
- For other places: beasts can dig themselves out of the ground (`gets_up` of a nest).

## 1.167 (2026-12-31)

- The Lost Assay (level 6 to 7, Assay Lane east of Cinderwick) is a new place: a silver mine that never held silver, whose buried
  shift still carries its baskets to the scales. A great stope of three benches over the sunlit pool, three ways to the weigh-house,
  and two hidden places: where nineteen miners waited, and where somebody living signs for the dead.
- Loose earth with a hand in it: somebody lies there and gets up when you come near. Strike first and he stays down.
- New enemies: buried hewers, basket-haulers, the knocker, who wakes the fallen, and Weigh-Master Hask with his hollow pound.
- “The Cold Seal” and “The Missing Verse” lead to Hask. Lady Morren lives in Bellkeeper's Rest only.
- Saltwick Cut: Keziah Lanthorn is always at her light. Before, she was there only now and then, though a quest asks for her.

## 1.166 (2026-12-31)

- **The Ash-Well Cisterns** near Grom-Vash are made anew (level 5 to 9). Orcs who broke their oath hide in the old vaults, and
  scorpions lie in the ash below. Red rags mark the one safe line across the Dry Cistern: stay between them. The deserters walk
  their rounds in pairs and open their own doors, and when Urzag Twice-Sworn falls, one of them runs off with the water money. Old
  Dry-Tail has a lair of its own now, under a crack the masons were embarrassed about. The gate's winch stands beside the gate. Two
  places are hidden: one from which one looks down into the camp, and one that the histories of Grom-Vash leave out.

## 1.165 (2026-12-31)

- The Undercroft Cisterns under Valenport (level 5 to 13) are reworked. Quay Street has its canal back, with a stone bridge and a plank gantry over it. Two sides hold the old city, Mags's smugglers and the drowned townsfolk, and they fight where they meet. Kill only one side and the other lets you be, until you turn on it too.
- The drowned are bodies now and no ghosts, so every weapon hurts them. The smugglers work as cutthroats, lookouts, powder hands and sawbones, and their two gangs send out pairs.
- The ossuary opens with a key that one of the pilgrims before its door carries. Seven false walls hide four new places and two ways round.

## 1.164 (2026-12-31)

- Nothing changes in the game. The plan for the Below Market has a trader of its own.

## 1.163 (2026-12-31)

- The ale thieves hang up two more lanterns: one at the hoist in the cooperage, one before their door. The light of their den shows
  in the hoist shaft.

## 1.162 (2026-12-31)

- The Mill-Race near Brambleford (level 5 to 8) is made anew. Goblin flour thieves and giant rats fight over a mill full of flour, and both walk rounds through it. The rats have a cellar of their own with a hill of caked meal, and a boss, Mother Middlings, as long as a flour sack.
- Snagg carries the crank of the tail-race gate. The rats' own run leads past it, so each of the two leaders has a way down to Old Grindstone.
- New hidden places there: a spillway behind boards, the miller's snug behind the loft with the fifteenth sack, and a shelf behind the waterfall. The goblins have a pickpocket, a whistler and one who likes sparks.

## 1.161 (2026-12-31)

- **Silkroot Grotto is a new place** (level 3 to 4, 300 m north-east of Oakhaven). Great roots come through its roofs now, and
  the spiders' brood lies between them: white egg sacs that burst when somebody comes close, and stay empty when they are
  destroyed from a distance. Under the canopy of bells there is a brood pit, with a gallery over it and a second way into the
  den. A pair of spinners walks between the rooms, a weaver waits under the roof (look up), a web closes the larder, and two
  places are hidden: one that people from Oakhaven dug, and one that is much older.

## 1.160 (2026-12-31)

- Nothing changes in the game. The tool that draws the pictures of dungeons builds again.

## 1.159 (2026-12-31)

- Places with false walls load faster: finding where such a wall belongs took a quarter of a second in tests for a dozen caves,
  and now a fifth of that.

## 1.158 (2026-12-31)

- **The Copper Lode** near Brambleford is made anew (level 4 to 6). Armoured beasts that eat metal have taken over the mine: they gnawed
  the rails, bit into the carts and dug tunnels of their own through the rock. They come out of the walls, too, where the stones
  begin to rattle. What they gnaw protects you less for a while. Below the old galleries lies the lair of Old Greenback, the
  biggest of them, with two ways in. Somebody hid a strong room, and somebody else walled up a gallery. Keel Nine-Nails still
  lives there; he has moved.

## 1.157 (2026-12-31)

- Nothing changes in the game. When a version fails its check, the server's word names the failed tests and why.

## 1.156 (2026-12-31)

- Saltwick Cut, east of Valenport, is a new place (level 3 to 4). Wreckers live in the flooded salt mine now, and Keziah Lanthorn
  leads them with a lens she stole from a lighthouse. A quay with their beds and their boat, a side store, two ways to the
  captain, and two hidden parts are newly dug. Their lookout whistles, pairs walk the galleries, and one of them runs for help.
  Beware of a lamp with nobody beside it. Ysolde Varre at Valenport's land gate asks about the second light.

## 1.155 (2026-12-31)

- Emberweb Rift near Grom-Vash is a new place (level 5). A tall cleft of black basalt with a crack of melt down its middle,
  silk slung from wall to wall and a ledge high above the floor. Fire spiders of their own live there: they bite, and the
  bite smoulders. Some hang under the roof and drop. Their eggs crack, then hatch, until somebody breaks them. Red Whorl
  sits behind a veil of red silk. When she swells and glows, step back. Two rooms are hidden behind false walls, and one of
  them opens a second way in.
- For whoever builds dungeons: `warren_plan` prints the floor of a dungeon as it is carved, a crack of melt can run along any
  line without burning anybody, a door can be of red silk, and the picture scene for dungeons builds again.

## 1.154 (2026-12-31)

- The Salt Loom near Solkara is a new cave. The pilots spun their sounding line there; now spiders sit under its roof on
  glittering threads and drop on whoever stands below. It has a rope walk, a great loom of silk with ships' bells in it, a
  hidden way round the rope walk, and two more hidden rooms.
- Rath Three-Knots warns you to look up.

## 1.153 (2026-12-31)

- The Underways load again: the size table of the props lacked the things on the ale thieves' table. A fast test looks for that now.
- The Underways' mechanism tests read the place once and not at every step.

## 1.152 (2026-12-31)

- Boiler Sink, west of Salvage Beach, is made anew. The rats, the sparks and the pit boss now live round a great boiler that
  somebody has lit again, in a hall of its own with several ways round. The boiler blows off steam through brass valves in the
  floor: it hisses first, and then it burns whoever stands there, them as well as you. There is a mother of rats in the
  warmest corner, a counting house behind a door, and two rooms that nobody shows you. Boro's errand and the Second Stroke
  are where they were.
- Steam is there for every other dungeon too. An enemy who dies in it while he fights you is your kill, with its loot.

## 1.151 (2026-12-31)

- The test of a shut door in a cave is light enough for the server, and the check names a test that took too long last, where
  its report still shows it.

## 1.150 (2026-12-31)

- The ale thieves under the Cinderwick inn have made themselves at home: a laid table, beds, rugs by the stove, more casks and
  crates in the workshop and the back store.
- The check that no kind of door takes over in the dungeons no longer counts hidden pieces of wall, so any place may have several.

## 1.149 (2026-12-31)

- The historian Tivik counts the Low Shift among what is told of Khaz-Dûrn, and the check of the game passes again.

## 1.148 (2026-12-31)

- Nothing changes in the game. A fast test that had grown slow with the Low Shift has a small cave of its own.

## 1.147 (2026-12-31)

- Nothing changes in the game. The check of quests knows the crews and nests of dungeons, so an errand may lead to one of them.

## 1.146 (2026-12-31)

- The Ash Vault near Grom-Vash is a new dungeon in the old place. A tall red hall with a gallery round it holds the broken
  star clock of the Silver Concord. Its watch still lies in the ash of the night when the second moon fell: you see their
  shapes, and they get up when you come near. Strike one where it lies and you have one enemy less. Two ways lead down from
  the gallery, the captain of the watch has the key to the winding room, and three walls are not what they seem. Senn the
  Ash-Clad is always at home now and has learnt to strike the hour.
- Whoever is raised from the dead gets up off the ground instead of standing there at once.

## 1.145 (2026-12-31)

- Nothing changes in the game. The guide for the dungeon agents says when a place counts as finished.

## 1.144 (2026-12-31)

- Mended: an egg sac that bursts, and the picture of a loose wall in the target frame.

## 1.143 (2026-12-31)

- Briarjaw Hollow: every hair root in the roof hangs on its root, the bark the wolves rubbed bright
  fades into the rest, and the warden's blanket lies in folds.

## 1.142 (2026-12-31)

- Thieves live behind the casks under the Cinderwick inn. The Forgotten Cellars have a new den of six rooms with a gang that goes
  its rounds in pairs, comes home to eat in the evening, calls for help and saves its goods when things go wrong. Dilly Hoop, the
  cooper who was never paid, leads it. Go down the market grate and follow the casks southeast; the west door of the cooperage is
  theirs, and it is not the only way in. Pax Bell at the inn would like a word about the missing ale.
- A lookout, a cutpurse, a mixer of bottles and a cask-hand with a barrel lid for a shield: each has gear and a few abilities that
  belong together.

## 1.141 (2026-12-31)

- A burning hand torch lights the passage round whoever carries it, so one sees a firebrand coming in the dark.

## 1.140 (2026-12-31)

- Groundwork for the new dungeons: whatever comes out of a nest, an egg sac or a grave warns first. The thing shakes and one
  hears it for three to four seconds: time to step back, or to destroy it before they are out. If everybody leaves it calms
  down again. And there are loose walls now: stones rattle, dust trickles, and then something breaks through the rock and
  attacks. Until then nobody gets past one. No dungeon has one yet ([how to add them](docs/dungeons/nests.md)).

## 1.139 (2026-12-31)

- **Briarjaw Hollow** near Brambleford is the first of the small caves made anew. A wolf pack dens there now, under a giant
  briar: its pairs go out hunting and come home while you are inside, and you hear them howl before they come. Grey Latch is
  always at home, and calls the others when he is losing. There are two ways round to him, a back door on the hill, and two
  places that somebody hid well.

## 1.138 (2026-12-31)

- **The Low Shift is a new place** (level 3 to 5, under the great hall of the Ironspine Gate, follow the rails beside the ore
  bucket). Goblins strip a mine that is still being worked, each with a stolen lamp on the belt. The side ways are dark, so a
  lamp that moves is a goblin, and two lamps are a pair. Two gangs walk rounds; one who gets away brings the others.
- New in it: the low face, where the seam of iron and gold stands three benches high, a chandler who sells lamps and rope, the
  thieves' paymaster in the pay office, a locked lamp store, and three hidden things behind walls.
- For builders: a creature can carry a light that shines on the rock around it, and passages of a dungeon can be left without
  torches (`unlit`).

## 1.137 (2026-12-31)

- Groundwork for the new dungeons: spiders can wait under the roof of a cave and drop on whoever comes near. Threads that
  glitter hang below each of them, so look up. They need a moment on the floor before they strike, no more than two come at
  once, and they climb up again when nobody is there. No dungeon has one yet ([how](docs/dungeons/hangs.md)).

## 1.136 (2026-12-31)

- The check that starts the game registers the looks of the people it dresses, as the game does (it failed since 1.134).

## 1.135 (2026-12-31)

- The maps of the caves by which enemies find their way are made faster while a dungeon loads.

## 1.134 (2026-12-31)

- The torch of a firebrand burns, and the flame stands on its head whichever way the hand turns. Any of the world's people who
  carries a hand torch has the same flame. A player's own torch stays unlit for now.

## 1.133 (2026-12-31)

- Enemies, pets and companions find their way through every dungeon, from any room to any other. They keep off the rim of a
  ledge, climb out of the water onto a quay, and take the built stairs of the small delves. Whoever chases you from outside
  comes in by the cave's mouth instead of running against the rock. Where a low kerb, crate or table bars the
  whole way they climb over it.
- The floor at the foot of a cave wall is the same however one asks for it. Now and then it was taken for a metre lower, and
  an enemy walking up out of the water there stood still.
- Someone in a passage deep below a pool is no longer lifted up into its water, as happened under the great cistern of the
  Undercroft.

## 1.132 (2026-12-31)

- A loose stone in a dungeon's wall gives itself away by ragged remains of pale mortar round it and crumbs of
  it on the floor, no longer by a dashed line. The scratches in a false bottom are finer.

## 1.131 (2026-12-31)

- Nobody lies in wait right at a dungeon's door any more. The skeletons of Barrow-Hill and of the Old Mariner's Barrow
  Field and the scorpion of the Red Scrub Flats keep to the far side of their places, and the turtle of the Mill-Pond Reeds
  to the far bank of its pond.
- More of the wild's lairs are lived in: 351 of 936 instead of 310. A lair on its own mound or bank counted as too steep
  for anybody.
- Two roads on the far shores, the Wooden Fish Road and the Silver-Bark Road, had a ledge up to half a metre high where they
  cross a brook. It is gone: where a road fords a brook, the banks are gentle for a longer stretch.
- The slow tests of the world's camps, animals and roads look at the world as the game makes it, no longer at a coarse
  copy, and pass again.

## 1.130 (2026-12-31)

- Fight check for dungeons (`combat-sim --dungeon`): it now counts the gangs that send out patrols and the nests, not only the
  fixed groups.

## 1.129 (2026-12-31)

- Groundwork for the new dungeons: a pack can call out on its way home. Wolves howl and gnolls whoop from where they really
  are, so whoever is in their den hears them coming. What one reads of animals that act together fits animals: they pick up
  a trail and lose it again. No dungeon has such a pack yet.

## 1.128 (2026-12-31)

- Dungeons can hide small things as well as rooms: a stone in the wall that comes out, a false bottom in a chest that has been
  emptied, words scratched into a wall, and a tripwire. Who walks through a wire is heard by the nearest camp; jump over it or
  cut it. No dungeon has one yet ([how to add them](docs/dungeons/secrets.md)).

## 1.127 (2026-12-31)

- Groundwork for the new dungeons: nests, egg sacs and graves. Whoever comes near one, or makes a noise, wakes it, and what
  lives in it comes out a few at a time until it is destroyed. One can destroy it from afar, and then it stays empty. Some of
  the dead get up once more as long as the bones they came from are whole. The monster density you chose decides how many
  there are. No dungeon has one yet.

## 1.126 (2026-12-31)

- Nothing changes in the game. The list of dungeons to rework is open.

## 1.125 (2026-12-31)

- Nothing changes in the game yet. The guide for dungeons says that no key and no common way below level 15 is held by a ghost that ordinary weapons cannot hurt.

## 1.124 (2026-12-31)

- When two dens with crews meet on the ground between them, only their pairs go there: somebody always stays at home, and a
  den that hunts you sends nobody. A clash is the same at every monster density.

## 1.123 (2026-12-31)

- Nothing changes in the game. The guide for dungeons names the shared systems that are there now, and the list opens.

## 1.122 (2026-12-31)

- A dungeon can hide a room behind a false wall. It looks like the wall round it, and something in the world gives it away:
  footprints that end at it, scrapes on the floor, clean joints, light through a crack, a cobweb that stirs. Lean on it and it
  turns. A character with Cunning turns their head to it from farther off and sees the clue a little brighter; without, it opens
  just the same. No dungeon has one yet ([how to add one](docs/dungeons/secrets.md)).

## 1.121 (2026-12-31)

- For whoever builds dungeons: the check of a whole dungeon lists its veterans apart from its ordinary fights, and says which
  enemies only magic weapons, spells and pets can hurt.

## 1.120 (2026-12-31)

- The trades of enemies are fairer: the healer no longer outlasts a class that keeps its distance, the brawler's hook reaches
  12 m, so whoever stays farther off is safe from it, and those who cast from afar hit less hard. Still nobody in the game
  has a trade.

## 1.119 (2026-12-31)

- Groundwork for the new dungeons: a den can have a crew that acts together. Pairs walk their rounds and come home to rest, and
  everybody is at home for supper. A pair that does not come back is looked for. One who is nearly beaten runs home, slower than
  you, and if nobody stops them the den bars its door and sends one pair after another to hunt you. After a while they calm
  down, leave, or carry off their goods. The monster density you chose decides how many pairs there are, never how many fight
  you at once. No dungeon has a crew yet.

## 1.118 (2026-12-31)

- Two groups that fight each other in a dungeon now have ground between their homes where they meet: every two or three
  minutes, when you are near enough to hear it, two of each side come and fight there, and the others stay home. The winners
  walk back wounded. Once a side has lost enough, they still come, stare at each other and go home again. No dungeon has such
  ground yet: it comes with the rework of each place.

## 1.117 (2026-12-31)

- Nothing changes in the dungeons yet. Enemies who have a door of their own plan their way through it, shut or not; for
  everybody else it stays closed.
- Whoever swims after you climbs out of the water where the bank is low, and no longer walks on the bottom of a deep pool.

## 1.116 (2026-12-30)

- Nothing changes in the game. The simulated player no longer wastes mana on holds that their enemies shrug off or that
  do not reach them. Bards, rangers and wizards do better in the numbers for it.

## 1.115 (2026-12-30)

- Five more trades for enemies, ten in all: the cutpurse who wants your back, the lookout whose whistle calls the whole den
  unless you break it, the firebrand with oil and fire, the grave-caller who raises the fallen once, and the hexer whose eye
  you must not meet. Nobody in the game has one yet: they come with the rework of each dungeon.
- Ground can burn, hold or blind whoever stands on it. Oil burns for whoever lights it, so a fire spell of yours on enemies
  standing in it burns them.
- Some attacks only work on your back, others only when you look at the enemy. Turning round in time is an answer.
- The shield-bearer, the brawler and the other trades of 1.092 are weaker, measured in fights of one player against two.

## 1.114 (2026-12-30)

- Nothing changes in the game. The twelve starter caves and the six delves came out of a generator, so nobody could move one
  room of one of them. Each has an ordinary dungeon file and a file of its enemies now, room for room and enemy for enemy
  what the generator made, under its old id. So each can be reworked by itself (docs/HOLLOWS.md).

## 1.113 (2026-12-30)

- Two groups that fight each other in a dungeon stop once one of them has lost two of its people to the other. Then both keep
  the peace until everybody has been out of the place for five minutes, so enough foes are left for you. A place may set
  its own number.

## 1.112 (2026-12-30)

- Enemies, pets and companions find their way through the carved dungeons: from room to room, over ramps and stairs and
  round what stands there, instead of running straight at the rock. They jump down a ledge but never up one, a shut door
  stops them, and they come on when it opens.

## 1.111 (2026-12-30)

- Nothing changes in the game. The test of a door's bar measures it without building it, so that it is quick.

## 1.110 (2026-12-30)

- Somebody can live in a dungeon and take no side: a trader in a side gallery whom everybody leaves alone. They talk,
  trade and give quests as people in towns do. No foe attacks them, no fight pulls them in, and the map shows them only
  when you are within 40 m, so finding one is a surprise. Nobody lives in a dungeon this way yet.

## 1.109 (2026-12-30)

- Nothing changes in the game. The fight simulator now checks a whole dungeon: every group of it against every class
  alone, with the failures named (`combat-sim --dungeon <id>`). It also tells whether running away works, and its players
  walk round slower enemies in a room instead of standing at the wall.

## 1.108 (2026-12-30)

- Nothing changes in the game. The rules' own check knows that a lit lantern in the dark counts like daylight for now.

## 1.107 (2026-12-30)

- Nothing changes in the dungeons yet. What the coming ones can have: enemies who go through their own door and shut it
  behind them, with the bar across it if somebody is inside to lay it; a key on the belt of an ordinary enemy, found on the
  body; a winch right beside its gate that works both ways. A bar can be seen lying across its door, and every blow on it
  raises the alarm.

## 1.106 (2026-12-30)

- Nothing changes in the game. The list of dungeons opens as a whole once the shared groundwork is there, for ten agents.

## 1.105 (2026-12-30)

- Two groups can live in one dungeon and fight each other, as the armies on a battleground do. They start when somebody
  is near enough to hear it. Both attack every visitor on sight, until the visitor kills one of them: then the other
  group lets the visitor be, and the names of its people stop being red. Whoever kills on both sides is hated by both.
  It counts for the whole party and is forgotten once everybody has been out of the place for five minutes.
- A foe that the other group killed gives nothing. One that the players had a fair share in gives everything.
- No dungeon has two such groups yet: they come with the rework of each place.

## 1.104 (2026-12-30)

- Dexterity is now called Cunning. It decides from how far your character notices things; the character sheet shows it as
  Perception. In a group the best eyes count for everyone.
- The minimap no longer shows every enemy. It shows those you have noticed. Something behind a wall is a red question mark,
  and what slips out of sight leaves a mark that fades. Names over enemies appear when you notice them.
- A few creatures lie in wait, such as crocodiles, scorpions and willow lurkers. While they keep still they have no name and
  cannot be targeted with Tab until you notice them.
- In the dark enemies notice you later when your lantern is out, and later still when a Rogue, Monk, Ranger or Bard walks
  quietly. With the lantern lit everything is as before.
- Tracking, Master Tracking and Sense the Dead now show their creatures on the minimap through walls and hills. Keen Eye helps
  against creatures that lie in wait.

## 1.103 (2026-12-30)

- Nothing changes in the game. The fast tests pass again after the enemies got a file for each place: nine of them still
  made their own data in the old form. The dungeon principles now count a pair as the ordinary fight for one player.

## 1.102 (2026-12-30)

- Nothing changes in the game. The fight simulator now plays one player or a party against a group, at once or one after
  another, with enemies that have trades. The simulated player reacts a moment late and sometimes picks the wrong enemy.

## 1.101 (2026-12-30)

- Whoever you defeat in a dungeon stays down for as long as somebody of your party is in there, and for five minutes after the
  last one has left. Until now they came back after their 18 to 24 minutes even behind your back. Bosses keep their two hours.

## 1.100 (2026-12-30)

- Nothing changes in the game. The plan for dungeons with two warring groups: a group that you have killed one of stays
  hostile, so whoever kills indiscriminately has both groups after them.

## 1.099 (2026-12-30)

- Nothing changes in the game. The plan for dungeons with two warring groups: both attack on sight, until one of them is
  killed. Then the other group lets the visitor be.

## 1.098 (2026-12-30)

- Nothing changes in the game yet. The rules now know from how far a character notices something: one distance for
  each enemy and secret, halved by low Cunning and doubled by high, and never less than arm's reach (`data/perception.json`).

## 1.097 (2026-12-30)

- Nothing changes in the game yet. For the dungeons to come there is one way to raise the alarm of a den
  (`Host::raise_alarm`): a call brings the whole camp of whoever calls, a noise the nearest camp that hears it.

## 1.096 (2026-12-30)

- Nothing changes in the game. The plan for the dungeons is simpler: each stays a classical dungeon full of foes that one
  understands in the first room. In nine of them two groups fight each other, and in five somebody neutral trades.

## 1.095 (2026-12-30)

- Groundwork for the new dungeons: a door can now be shut again, and barred from one side. From the other side a barred
  door can be broken in, which takes a while and spoils the bar. No door of the game uses it yet.

## 1.094 (2026-12-30)

- Nothing changes in the game. A dungeon, its bosses and the creatures that live only there now stand in a file of their
  own, `data/bestiary/<dungeon>.json`, for the same reason as the camps. The other creatures stay in `data/bestiary.json`.

## 1.093 (2026-12-30)

- Nothing changes in the game. The enemies of every place now have a file of their own, `data/encounters/<place>.json`,
  so that agents who work on different dungeons never meet in one file. All 681 camps are the same as before.

## 1.092 (2026-12-30)

- Nothing changes in the game yet. Enemies can now have a trade, like a small character class with four to six abilities
  that belong together: the first five are shield-bearer, brawler, archer, field healer and pack master. They see when a
  friend is hurt or has died and when they stand alone. The new dungeons will hand them out.

## 1.091 (2026-12-30)

- Nothing changes in the game yet. All 62 parts of the dungeon overhaul now stand in one queue, lowest level first, each with
  a proposal for what is going on there. `tools/dungeon_queue.py` gives an agent the next free one.

## 1.090 (2026-12-30)

- Nothing changes in the game yet. Seven work orders for the shared parts of the new dungeons are written down in
  `docs/dungeons/GROUNDWORK.md`: finding the way, crews, Cunning, secrets, trades, a group simulator and one file per place.

## 1.089 (2026-12-30)

- Nothing changes in the game. For the agents that will rework the dungeons there is now a guide,
  `docs/dungeons/PRINCIPLES.md`, and a worked example, the smuggler den below Cinderwick.

## 1.088 (2026-12-30)

- Engine 0.653: no more white bushes in the distance that vanish as one comes near. They were the flat stand-ins for
  far plants, white because they did not take the colour of a plant's picture. They wear it now, as the far hills do,
  start farther off and grow in slowly.

## 1.087 (2026-12-30)

- Bushes and trees no longer shine white while they fade in or out (Engine 0.652). That came with 1.086.
- The hang on the Radeon RX 9060 XT is gone since 1.086: more than an hour of play together on that card.

## 1.086 (2026-12-30)

- Engine 0.651, a first attempt against the hang on an AMD Radeon RX 9060 XT while the world opens. The card stops on
  the leaves of bushes and trees; they are now shaded in another order, with the same picture. Not confirmed on that
  card yet. The glow round lamps, which 1.085 named as the likely cause, was not it.
- With `ENGINE_STOP_ON_HANG=1` the game closes at the first hang on an AMD card and writes the drawing step to `gpu-hang.txt`.

## 1.085 (2026-12-30)

- Engine 0.649. The glow round lamps can no longer keep a graphics card busy without end. This is the likely cause of the crash on an AMD Radeon RX 9060 XT while the world opens; it isn't confirmed there yet.
- When the graphics driver resets the card, the game stops with a crash report instead of standing still. On AMD cards the report names the drawing step that hung, as it already did on NVIDIA cards.

## 1.084 (2026-12-30)

- **Walking on walls and ceilings is Engine's now** (0.647). Ada's room and the arch only say which way is up at a
  place; the player, friends, gates, falls and getting unstuck all follow from that, the same way as in any other game
  made with Engine. In the palace nothing should feel different.

## 1.083 (2026-12-30)

- **Every hunt shows where to go.** Quests that ask you to defeat or collect something had no arrow. Now they have one
  like all others, with the distance in the quest list and a mark on both maps. It points to the ground where the
  creatures live; which of them you fight is still up to you.
- **Quests lead you through dungeons.** From outside, the arrow points to the best way in and names it. Inside, it points
  from bend to bend along the passages, round doors that are still shut, and out again when the quest goes on outside.
- **Clearer directions in the Underways.** The quests there used names you never see in the game. They now name the
  entrances and the areas as your map does, and say where Gillmother lives.

## 1.082 (2026-12-30)

- **The Palace of the Thirteenth Hour runs faster from inside.** The heavy inside of Ada's room is drawn only for those in
  it or close to its windows; from farther off its windows show light. What moves in the palace's other rooms rests, and is
  not drawn, while one is far from that room.

## 1.081 (2026-12-30)

- **Knock at the cupboard and it answers.** "Please knock", says the sign before the palace's pantry. Whoever does finds
  the doors flung open on a party of dough, with light, flour and a tune, another dance each time; and a warm bun flies
  to whoever stands before it and leaves them Well-Fed. Everybody in the party sees the same one.
- **The little lights that run along the palace's railings glow.** Each has a soft halo, and the nearest light the rail,
  the glass and the floor just round them.

## 1.080 (2026-12-30)

- **Nobody gets stuck in Ada's room any more.** Whoever walked over the glass porch on the wall was set back out of its
  glass every frame and hung there; whoever jumped down between two things close together was wedged for good; and
  whoever the game had put down anew stood on a wall as an ordinary body, without weight. All three are gone, and
  should somebody still hang in the air for a second and a half, they are put back on the way.
- **A gate opens upright on whatever you stand on**, walls and ceilings of the palace too, and one walks through it
  from there and back. It stood tilted and half in the floor.
- Engine 0.646.

## 1.079 (2026-12-30)

- The marching spoons in the Palace of the Thirteenth Hour keep a little farther from the rail.

## 1.078 (2026-12-30)

- The question Stuck asks stands in the place of the game menu, so its text is easy to read.

## 1.077 (2026-12-30)

- **Stuck, in the game menu (Escape).** Whoever cannot move any more is put down in the market of Cinderwick, where every
  journey begins. It needs no step and no firm ground, so it also works out of Ada's room in the palace, and for a guest in
  a friend's game. The menu asks once before it does it. Companions beside you and your pet come along. In a fight it has
  to wait until the fight is over.
- The game menu has two columns.

## 1.076 (2026-12-30)

- **Cinderwick runs lighter under the Palace of the Thirteenth Hour.** The whole palace used to be drawn down to its
  last teacup for everybody in the streets below. Now its rooms are only drawn for whoever is near them: the furniture,
  the books, the kitchen, the wandering pots and the people of the house are gone from about 70 m off. What the town
  sees is the outline: a simpler shell from 70 m and a simpler one still from 170 m, its glass drawn from outside only.
  Close by and inside nothing looks different.

## 1.075 (2026-12-30)

- **Pip Tally can be talked to while he swims.** The palace's weather accountant was only in reach at his desk, so in
  the middle of his laps he was always "too far away". Now he counts as near wherever he is seen. He also stops and
  treads the air when you come close, stays while you talk, and swims on afterwards.

## 1.074 (2026-12-30)

- The rogue's "Pick Locks & Disarm Trap" is called **Pick Locks**: it opens doors and never disarmed a trap.

## 1.073 (2026-12-30)

- **Pick Locks opens real doors.** A rogue's Pick Locks (level 16) only knew an old kind of lock that no dungeon has,
  so it always said there was no locked door. Now it opens every door whose key lies somewhere to be found: in
  Duskhollow Keep, Saint Veyn, the Ash Censer Reliquary and Sylvaris. Doors that a lever, a puzzle or a boss opens
  have no lock to pick. The key stays where it is for whoever wants it.
- The old kind of lock is gone from the code.

## 1.072 (2026-12-30)

- For those who work on Solvane, nothing changes in the game: four tests of the palace that take longer than a fast test may
  (Ada's walk, and the cupboard, the piano and the cook's things looked at from all sides) are slow ones now.

## 1.071 (2026-12-30)

- **All of a town's people come from the disk on the next start.** After 1.069 five of Cinderwick's twenty kinds of
  townspeople still found no room in the 2 GB and were dressed anew every time. A picture that several houses, people
  or towns share now lies there once for all of them, so everything fits in 1.5 GB: a start with the whole town dressed
  takes 13 seconds instead of 47 in the cloud bench. The first start after this update makes everything anew once.
  Engine 0.645.
- The pictures of a stone or wood are read once in a run, not again for each thing made of it (546 times before, 176
  now, which saves 26 seconds of the processor's time on the first start after an update).
- The quest list and the minimap no longer copy the whole look of the interface in every frame.

## 1.070 (2026-12-30)

- **The Palace of the Thirteenth Hour lives.** Its great clock runs: hands, rings, wheels and the sun in the stair go by
  the world's time. Small lights travel along the railings, and when an errand leads into the palace some of them run
  ahead and show the way, waiting for who dawdles.
- **The kitchen cooks by itself.** Knives chop, spoons stir, dough rises, and the china flies in single file
  up to the supper and comes back empty. Something in the cupboard before the pantry knocks, and answers who knocks back.
- **Rooms with a temper.** Books fly round the lamp in the library and now and then go home to the wrong place, linen
  folds itself, dress forms turn round behind your back, blue roses snap, a small storm sulks and winter leaks out of its door.
- **Potted plants pull up their roots and walk after the sun.** Each morning one is missing and turns up somewhere silly.
- **The residents do something**, each at their post: Pella stirs, Orrin waters, Pip Tally swims through the air. After the
  supper some of them do something else, and two more hold a cup.
- **Flat people of light walk in some of the glass walls.** Ada goes along with you behind the glass and lays her hand on it.
  Elsewhere she was there a moment ago: bare feet in spilled flour, a cup that still steams, a piano that breaks off as you
  come in. After Theodric's supper she has no more to wait for.
- **Ada's room, at the end of the inverted pantry arch**, is lived in on all six sides. Floor, walls and ceiling run into
  each other in round curves, so you just walk on and the room turns with you. Friends and pets stand on it the right way.
- Nothing of this speaks. The thirteenth hour itself is kept for later.
- For those who work on Solvane: what moves is a `Part` in `game/src/towns/palace/life/`, see the spine. The test that every
  quest person has a post of their own no longer takes two people on floors 72 m apart for neighbours.

## 1.069 (2026-12-30)

- **Starting the game is much quicker from the second time on.** The folder that keeps what the last start made was full,
  so guards and townspeople never fitted and were dressed anew at every start (27 of 34 seconds in Arnd's log). It now
  keeps a picture that many things share only once, and everything near the start fits.
- **No more freeze of a second and a half when the world appears**: the stones behind the spell rifts are broken in the
  background while the title shows.
- **No more freeze in the title screen** while the world loads behind it: the masonry, ivy and field walls round Oakhaven
  are made in the background and go in one by one.

## 1.068 (2026-12-30)

- Setting the level in the cheat menu breaks off a change of augments under way. Finished at a lower level it left a
  character no friend's game could build, and that friend was thrown out.
- The random party's test empties the host's own news as the server does, so its memory can be measured.

## 1.067 (2026-12-30)

- **For those who work on Solvane**, nothing changes in the game: how panels, gems and doorways fade in stands in one place
  (`bar_ui::ease_out`), and a new list of the windows that may be open stops the build and names `frame.ui.page_open()`.

## 1.066 (2026-12-30)

- Engine 0.643: bodies of characters nobody wears any more and health bars of foes long gone leave the memory, and there
  is no jolt when a doorway comes into range.

## 1.065 (2026-12-30)

- For those who work on Solvane: `AGENTS.md`, which every agent reads whole at its start, went from 127 KB to 21 KB. Of the
  canonical spine (which function to use for what, and what guards it) only the 14 rows that matter for almost every
  change stay there. The other 279 stand word for word in `docs/SPINE.md`, in 15 sections by subject, and a new row
  goes there. Every rule stays in `AGENTS.md`. The check refuses an `AGENTS.md` over 24 KB. To take it back: move the
  rows from `docs/SPINE.md` into the table again and drop `too_long` from `tools/check.py`.

## 1.064 (2026-12-30)

- With any window open, the Talk key no longer opens a door or pulls a lever behind it. Four places in the code each kept
  their own list of windows, and new ones (augments, wonders, action bars, settings) were missing from some of them;
  now they all ask the screen itself.
- For those who work on Solvane: the builder of the six small dungeons writes each room and passage down once instead of
  twice, 300 lines less. The dungeons are the same to the last number.

## 1.063 (2026-12-30)

- No shield-bearers in the war on the Hurdle Field (levels 2 to 4): their new wall kept that front almost still. They stand in the Cliff Bandits' camps and the later fronts as before.

## 1.062 (2026-12-30)

- **A long evening no longer fills the memory.** The game kept a list of every single input of every player, for replays
  nobody made: about 50 MB an hour on a server with four players, and the same on every host. It is kept now only
  when a test asks for it. Two hours of server play grew by 98 MB before, three hours grow by 4 MB now.
- Every fallen star and every night of moonflowers added a material that stayed until the game was left, and at 512 the
  game would have stopped. They share them now.
- An open server kept every stray packet the internet sent to its port, for as long as it ran. It drops them now, and
  closes a connection that announces a message without end.
- `solvane --soak <hours>` plays the server's world for hours in a few minutes and prints whether its memory levels off.
  `SOLVANE_HEAP_SITES=<file>` lists which parts of the code hold the memory (docs/TESTING.md, "Hunting a memory leak").

## 1.061 (2026-12-30)

- **For those who work on Solvane**, nothing changes in the game: words and money for the player (17 copies of the same few
  lines), the distance to a line on the map (12 copies), the strewing of the sea floor (7) and the bodies of rays, turtles
  and whales (3) have one home each, and a new copy of the first three stops the build and names what to use. Engine 0.639.

## 1.060 (2026-12-30)

- The helpers in enemy bands (drummer, shield-bearer, chanter, spell-breaker, cleanser, hexer) do much more for their side, so a group does well to kill them first. The beat stops with the drummer, and the spell-breaker now silences everyone near the one it fights, with a cast you can interrupt.
- Charmed, they do exactly what they did before.

## 1.059 (2026-12-30)

- The slow test of Rissa's quest book finds "Wear it now" wherever her closing words leave it. The button itself was fine.

## 1.058 (2026-12-30)

- Tidied up, nothing changes in the game: functions nobody called any more are gone, so is a sign distance in Veridia's
  data that nothing read, and the table of which function to use for what stands in one place (`AGENTS.md`) instead of
  two that had drifted apart. The Gnollcrag fight scene compiles again (broken since 1.006).

## 1.057 (2026-12-30)

- War-drummers hold their drum by its strap. It used to float beside the hand.

## 1.056 (2026-12-30)

- The tooltip of a buff or debuff says what it does, with the numbers it has right now: how much it changes each stat
  (stacks counted), what a tick really costs or heals and how much is still to come, what a shield still absorbs, what it
  sets off, what a song costs, and which of your abilities it helps. The same for the debuffs under the target.
- It also names who put it on you, and a buff from another class shows that ability's name and icon.

## 1.055 (2026-12-30)

- The way into the crown of the Palace of the Thirteenth Hour is really free now: a gold drop left floating where a pane
  had been barred its middle.

## 1.054 (2026-12-29)

- The spell-breaker and the chanter of the watch-camp at Hanging-Tree Crossroads have their places in the camp: without
  one the camps of the world did not load (since 1.052).

## 1.053 (2026-12-29)

- The ! over a quest giver has the colour a creature of the quest's level would have: grey is far below you, white is
  your level, yellow to red is above it. The quest closest to your level is the one that counts, so old jobs nobody took
  no longer look like news. The same colours are on the minimap and the map, where grey ones lie under the others and a
  shop with nothing but old errands shows as a shop again. Hover over a giver to read the level.
- A giver's list starts with the quest closest to your level, and its levels have the same colours.
- The sign for locked quests (a setting) is dark iron now, for grey means something else.

## 1.052 (2026-12-29)

- Six new kinds of fighters serve their whole band: drummers make it attack faster, shield-bearers put a ward on
  everyone, chanters give mana back and drain yours, spell-breakers interrupt casts, cleansers take off curses and
  poisons, and hexers make their target take more damage. Nine new creatures and four older ones between level 2 and 60
  are of these kinds, in existing bands, camps and wars. Charmed, they do the same for you and your friends.

## 1.051 (2026-12-29)

- **The Palace of the Thirteenth Hour is furnished.** All 17 rooms now look like what they are: a kitchen with ranges,
  dressers and copper pans, a stocked pantry, shelves of books in the library and the index, washing on the lines of the
  Linen Cupboard, planted pots and beds in the garden, paintings in the gallery, weather in glass globes. Tableware,
  chairs, pots and lamps are round and patterned instead of angular.
- Its columns are fluted, its floors are laid in two tones of glass with gold between them, and glass, wood, cloth and
  gold have surfaces of their own.
- The way up to the crown is free: two giant golden rings lay across the stair, and one walked through a pane at its top.
- Railings, posts, racks and furniture in the palace stop you now. Many of them let you walk through before.

## 1.050 (2026-12-29)

- A soup spoon has fallen on the curio stall in Cinderwick's market. *Soup from a Clear Sky* (level 4) sends you up to the
  glass palace with it, where Pella has work for you.

## 1.049 (2026-12-29)

- Tivik, the historian in the Grand Athenaeum, has a chapter on the mad wizard: who Theodric Vellorian was before the
  Palace of the Thirteenth Hour, whom he built it for and why the harbour calls him mad. Ask him about Cinderwick or the
  Far Shores and follow the words. He has something new to say about him once *A Table Set for Two* is done.

## 1.048 (2026-12-29)

- A charm is permanent on creatures up to 80% of your level: up to 8 at level 10, 24 at 30 and 48 at 60. It used to be
  any creature 4 levels below, which at high levels was almost as strong as one of your own level and left summoned pets
  far behind. Creatures between that and 3 levels below you are held for 5 minutes, with the same small risk.

## 1.047 (2026-12-29)

- Summoned pets have more health the higher their owner's level: a tenth more at level 10, half as much again at 20,
  twice as much at 30 and three and a half times as much at 60, on one smooth curve. Mobs' damage grows much faster than
  pets' health did, so a level 60 Mirror-Thrall fell after 2 seconds. It now lasts 15 against an ordinary mob.
- The pet window's Strength line compares the pet with a real foe of your level, in health and in damage.

## 1.046 (2026-12-29)

- The checker on the server says so when it cannot read its GitHub token, instead of stopping over and over.
  Its guide says why the token file stays readable. Nothing changes in the game.

## 1.045 (2026-12-29)

- The check of a new version takes a few minutes less: the start of the game rebuilds only what
  changed and dresses one guard instead of everybody in Cinderwick. Nothing changes in the game.

## 1.044 (2026-12-29)

- **The Palace of the Thirteenth Hour** asks the level each quest needs (up to 3 levels below it). *A Gentleman in the
  Linen Cupboard* now leads through the Dressing Room, where two valets have Mr Vale's coat. *The Short Way Round* is a
  small round of the house for newcomers, at level 6.
- A friend who walks up the wall and along the ceiling of the palace's inverted arch is seen standing there, not upright
  in the glass.
- Pushing against a railing no longer makes your character bob up and down.
- Pella has her own words after the last supper, and Theodric and Orrin no longer say the same line twice.

## 1.043 (2026-12-29)

- Level differences count half as much in a fight as they did before 1.040 (a tenth since then). Three friends of
  level 4 can still beat a level 7 or 8, and each level beyond that is clearly more dangerous.

## 1.042 (2026-12-29)

- Experience for a kill depends on its level as it did before 1.040 again: a stronger foe pays clearly more, a weaker
  one clearly less. Level differences in the fight itself stay gentle.
- **Charm** holds weaker creatures as long as it used to: two minutes one level below you, five minutes three below,
  for good from four below.

## 1.041 (2026-12-29)

- The palace household now has conversation pins on the map, and Mirror Shackles has
  a spell icon. Quest checks count the palace's enemy posts. Pet movement and loot
  checks isolate the events they exercise from chance resists and accumulated wounds.

## 1.040 (2026-12-29)

- **The Palace of the Thirteenth Hour** floats above Cinderwick. Ride the glowing wells to
  meet Pella Butterwick, her ghostly household and the wizard who still sets a table for two.
  Explore the glass galleries, walk the inverted arch and take on side rooms from level 6 to 60.
- Level differences have a gentler effect on combat, rewards and aggro. Charm and mez can
  break more often against stronger enemies. Freed pets remember their charmer, and enchanters
  can root a pursuer.
- Learning a power no longer opens the dojo. Right-click a power to practise it.

## 1.039 (2026-12-29)

- **Joining a friend's game**: a computer that is slow to load no longer says "The host did not answer" before it has
  even asked. And when the server that introduces players to each other cannot be reached, a friend in the same house
  still gets in.
- For checks: `game/tests/real_server.rs` plays with four friends on the real server program.

## 1.038 (2026-12-29)

- **Arnd's server can check every new version** (issue #1150). It was measured: after a small change it compiles and tests
  Solvane in 71 seconds. Once the helper in `tools/builder` runs there, `merge.py check` waits for its word instead of
  building everything again, prints what failed, and says so and checks by itself when the server does not answer.

## 1.037 (2026-12-29)

- **What lasts no longer makes you glow** (Arnd, about a rune: "it also lets my character glow all the time"). Every look
  that stays on a body, from a rune, worn gear, a toggle or a long buff, shows clearly for the first moments and then
  settles to a hint. Several at once share that one hint, and in the dark it is turned down with the light, so it is no
  brighter than by day. Short effects, warnings such as a boss's rage, and invisibility look as before.

## 1.036 (2026-12-29)

- **Playing with friends, checked before a game** (Arnd: "just want the game checked since so much has changed since my
  last multiplayer check"):
  - A friend could be thrown out of the game ("bad server data: bytes left over") when anybody near them, player, pet or
    creature, moved at a crawl of less than 6 cm a second.
  - A hosted world let in a fifth player. It takes the host and three friends, and a standalone server four players.
  - A friend's cheat menu no longer offers the hour, the weather and the world events of a world that is not theirs.
- The random party of the tests swims and dives, drops things and picks them up, opens doors and chooses masteries. Its
  friends send what they do over the wire, leave, and come back with the character their own game saved.

## 1.035 (2026-12-29)

- **Battlefields are clear of outsiders** (Arnd: "In the fight area of the yeoman and cliff bandits, some level 36 mobs
  are patrolling"). Nobody without a part in a war lives on its ground any more or walks over it: the field between the
  two camps, and every picket, lookout, clash and grave in the country round it.
- Pickets, clashes and lookouts of the high wars no longer stand on low land: soldiers of level 46 to 50 had posts in the
  Suncoast Downs among the boars of level 6 to 10. Those of the Broken Wheel no longer reach into the Sundered Coast.
- A patrol keeps to land of about its own level. Where a border jumps from level 10 to 36, the strong side no longer
  sends its patrols across.

## 1.034 (2026-12-29)

- The list of changes is clean again: the merge of 1.032 left three stray lines in it.

## 1.033 (2026-12-29)

- **The great migration goes round towns and villages** (Arnd: "it was straight through a village"). The herd kept clear of
  the houses in the middle only, while a village's farmsteads, paddocks and fields reach some 350 m farther out, a
  town's over 500 m. Its way now keeps clear of all of that, over the whole width of the column, and of the walled and
  hedged fields out in the country. So that a herd still turns up as often, it may pass a little farther from you, up to
  420 m. The white stag keeps out of villages and their farms too.

## 1.032 (2026-12-29)

- Far land no longer looks bare, in any region: past the grass and the bushes the ground shows what really grows there,
  with its own plants, colours and bare patches, and flat tufts stand on it out to 220 m.
- The land round Valenport is planted more thickly: more grass, garrigue, broom and umbrella pines.

## 1.031 (2026-12-29)

- **The passage wizards open a gate to your gravestone** (Arnd: "I would like to give them a different task"). It costs
  1 silver. If your purse is too light you get it on credit, once with each wizard: you owe it to that wizard, who opens
  no other until you have paid, while the others still do. The gate comes out beside the stone, or on the nearest
  firm ground if you fell into water or lava, and never behind a door that is shut. It stays open for 30 seconds, both
  ways, and friends can follow.
- Their old paid passages are gone, since the Circle of Nations in Cinderwick leads to the big cities for free. One way
  stays, now free in both directions: between Cinderwick and Verdant Landing, which has no gate at the Circle.

## 1.030 (2026-12-29)

- **Two warnings in the terminal are gone** (Arnd: "had a warning in the terminal last run").
  - The frost, scorch or crack a spell leaves on the ground now shows under whoever it hit, also under you. The game
    looked for the ground from inside the body and found none, so the mark was left out ("frost bolt lost a layer").
    Engine 0.634.
  - Some lines of the log ("Your meditation ends.", "... went home", asking somebody to trade) were bright magenta: they
    asked for a colour that does not exist. A log line can now only have one of the log's own colours.
- The note under a Loom-Forged ware at a trader, and "has accepted this table" in a trade, are gold as meant and no longer
  magenta.

## 1.029 (2026-12-29)

- **A shut door is shut for everybody** (Arnd, at the wicker gate of Barrow-Hill: "my pet had no problem going through
  and mobs also reached me somehow"). While a dungeon's door or gate is shut, no mob and no pet goes through it or
  through the wall beside it: not walking, not slipping, not leaping, and not on a game server either, where only the
  player was held so far. Nobody notices you or calls others through it. A mob whose foe is behind one gives up and goes
  home; a pet sent at somebody behind bars comes back to you. Once the door is open everybody passes as before.
- A door that takes several cuts no longer sends out who sleeps behind it at the first one: they come when it opens.

## 1.028 (2026-12-29)

- **Your buffs stand to the left of the minimap** (Arnd: "my buff icons are buried behind the minimap"). The first is
  right beside it and further ones go to the left, in a new row below when they would reach the target's frame.

## 1.027 (2026-12-29)

- **Sending pet after pet at a boss gets dangerous** (Arnd: "I want a small fraction of aggro towards my pet to be
  transferred to the player, like 5%"). You now earn 5% of all the aggro your pet makes. When a pet dies, is sent away
  or is replaced, part of the anger at it passes to you, and it doubles with every further pet. The second pet needs a
  moment to pull a boss off you, the third much longer. A boss no longer walks home and forgets you when you summon a
  new pet. Fights with one pet stay as they were against ordinary enemies. This counts for charmed creatures too, and
  not even the Earth Elemental's taunt makes a boss forget the pets before it. Feigning death still does.
- Hitting back by yourself while your pet fights no longer draws the enemy to you, unless you switched auto-attack on.

## 1.026 (2026-12-29)

- **Rivers carry you when you swim in them** (Arnd: "A river has a visual current but when i swim there that is not
  felt"). You drift the way the water runs, at the surface and when you dive, at most at half your swimming speed, so
  you always get back up the river. Where you can stand nothing pushes you, and lakes and the sea stay as they were.
  Drifting counts as keeping still: it breaks no cast.

## 1.025 (2026-12-29)

- **The trip through a painting is a real flight** (Arnd: "it does not look like travelling, it's standing still and
  swaying"). You keep flying forward for as long as the place needs to load: past the near things of the painting and
  on into its distance, where the next stretch opens stroke by stroke. What the painter hid behind a tower or a rock
  is grown in from beside it. It works for all 50 pictures.

## 1.024 (2026-12-29)

- A version counts as passed only when the game starts: the check now loads a new character's world as well.
  0.829 to 0.831 had passed every test and stopped while loading (#1150).

## 1.023 (2026-12-29)

- The checks can move to a server that stays warm and does them by itself (`tools/builder/`, not running yet).

## 1.022 (2026-12-29)

- The mark of the last version that passed is moved the way the cloud machines may move it (a push, not GitHub's API).

## 1.021 (2026-12-29)

- **Changes get in within a minute or two instead of a quarter of an hour** (Arnd: "absolutely do the merge before
  tests"). A change is merged once it compiles, and its version number is given at that moment, so nobody waits in a
  line or starts over because somebody else was faster (`tools/merge.py`). The tests run afterwards, on the newest
  version, and mark it when it passes.
- **`start.bat` plays the last version that passed its tests**, so a mistake in the newest one does not reach you. A
  newer version you already have stays.
- A test that is only a little slow gets a warning and no longer stops anything.

## 1.020 (2026-12-29)

- **You walk into the paintings of the Grand Athenaeum** (Arnd: go into the painting, no visible portal, and the trip
  uses the painting itself). Whoever carries the dungeonometer, or has somebody in the party who does, sees the
  pictures wake as they come near: the paint begins to move, the land in it gets depth and light. Walk straight up to
  the canvas and you go in, glide through the painted land and step out of its last brushstrokes at the real place.
  Walking past or stopping to look does nothing. It goes one way, and there is nothing left to click. All 50 pictures,
  upstairs and in the cellars, use the same effect. The place begins to load once you stand before its picture.

## 1.019 (2026-12-29)

- **The Grand Athenaeum no longer flickers** (Arnd saw it in the film shots, made with Codex): surfaces that lay in the
  same place are apart now, in the walls, columns, picture frames, stairs and all four cellars. The panes of the arched
  windows end at the curve of their brass arch instead of running on behind it, which had flickered in both upper
  corners. The flicker finder skipped glass until now; it checks the glass of every town landmark from here on.

## 1.018 (2026-12-29)

- **`start.bat` cleans up after itself** (Arnd: the `target` folder had grown past 250 GB). After each build it removes
  what earlier versions left in `target`: whatever the current game does not use goes once it is a day old
  (`tools/tidy.ps1`). It also clears old Engine versions out of cargo's own store when nothing has used them for a
  week; 241 of them took 70 GB. The first clean-up can take a few minutes. Nothing the next build needs is removed.

## 1.017 (2026-12-28)

- **Every region has wild plants of its own** (Engine 0.630): 43 new kinds beside the jungle's eight. Bluebells,
  foxgloves and toadstools stand in the woods, poppies, broom, gorse and lavender on the warm coast, cacti, agaves and
  sagebrush in the Red Crags, dragon trees at Solkara, sedge, cattails and pitcher plants in the fen, heather, juniper
  and edelweiss in the heights. One walks through flowers and bushes; trunks, cacti and agaves stop a walker.

## 1.016 (2026-12-28)

- **Pets get to the drakes under the Concord Span** (Arnd: his pet could not reach them for "Forty Rivets"). A pet
  sent to attack ran straight at its foe, over the edge of the road and into the sea. It now stays on the floor it
  stands on and takes the stairs, on the way down and when it follows you back up. Where it finds no way at all it
  comes across after three seconds.
- **The drakes find home again.** Mobs did not know the edges of the bridge, so a drake that chased somebody fell into
  the sea, and swimming under its nest counted as being home. They now know the road, the stairs and the gallery, and
  one that lands in the water all the same goes back to its nest.

## 1.015 (2026-12-28)

- **A charmed mob no longer circles whom it fights.** The game counted it twice, as a mob and as your pet, so it kept
  stepping aside from its own body, round and round its target. It now walks up, stands and strikes.

## 1.014 (2026-12-28)

- **One can enter Pella's air dome again** (Arnd: "The Missing Third Member" could not be solved). Since 0.940 the
  domes on the sea floor off Salvage Beach are solid, and their door was lower than a swimmer is tall, so one hung in
  the doorway just out of reach of the cabin window. Both domes are a third wider now, with a door 2.4 m high and
  2.6 m wide that takes a swimmer along the bottom or a little above it. Their air fills the whole new room.

## 1.013 (2026-12-28)

- Browse every class power together by level in the class overview and manual. Action Bars lists all learned powers together, lets you use any of them directly and fills free slots as you learn them. The augment book includes learned powers from the same list.

## 1.012 (2026-12-28)

- **Meet your class’s Pastimes** in the class overview at creation or in your inventory.
  See every power and its training route, including the quest and teacher for field lessons.
  Choose **Show me** to watch the power in the dojo even before you can learn it.
  The player manual also lists pastimes and their trainer quests.

## 1.011 (2026-12-28)

- **A rune says which of your abilities it fits**, also those you learn later, with their level (Arnd: a rune of
  Emboldening on a level 6 Necromancer fitted nothing, and nothing said why). It fits Lich Form at level 18. The same
  card shows in the bags, the loot window, the bank, trades and at vendors. A rune that fits none of your abilities
  yet says so, and a click on it no longer opens a book that does not offer it.

## 1.010 (2026-12-28)

- The Augments book and its rune shortcuts now offer only powers you have
  learned. A new power appears as soon as you learn it from your guild master.

## 1.009 (2026-12-28)

- **The stairs in Cinderwick's inn can be used** (Engine 0.627), and so can those in every other open house. Unseen
  bodies from the railing and the beams stood in the flight, so one hung at the first step or halfway down. The
  flight is clear now, the steps are walked as a smooth slope, the railing holds, and the inn's stairs are half a
  metre wider.

## 1.008 (2026-12-28)

- **No more steps on level ground in the woods** (Engine 0.626). Feet were set down on top of every fern, sprig and
  leaf one walks through, so the whole body rose and fell on ground that looks plain, most of all round Vael-Root.
  They now go through to the ground. Half-buried rocks are met where they show and in their own shape, no longer as
  a flat disc.

## 1.007 (2026-12-28)

- **The (i) at the hall master opens for every spell.** On Shroud of the Grave, Gate, Invisibility and the other
  spells that are not for a fight it did nothing until you had learned them. Now it shows them and the training
  dojo, like all the others.

## 1.006 (2026-12-28)

- **Fights in water work both ways.** Enemies used to stay at one height, so whoever dived, or swam above a creature
  on the bottom, was out of their reach. Now they dive after you, come up to you, and strike back.
- **Everything swims.** Creatures, human-like enemies and pets tread water, swim, dive and strike with movements for
  it instead of walking in the water. Crocodiles and alligators swim their own way.
- **Pets come along under water** and fight there.
- **Pets climb ladders.** A pet goes down the rungs behind you and up again, hand over hand or on all fours, where it
  used to float beside you. Where you climb a bare wall it waits below and joins you again afterwards.

## 1.005 (2026-12-28)

- **Runes drop more often.** A veteran leaves one in 1 of 4 kills, a boss in 1 of 2, and a sovereign always leaves one or
  two. Minions and ordinary foes leave one twice as often as before, which is still very rare (4 and 12 in 1000 kills).
- **Runes have a level.** It comes from the foe that leaves the rune, one rune level for every ten levels, 1 to 6. The
  lowest has half the effect of the highest, and the grade still adds up to 30%. So low bosses help a new character,
  while strong runes come from strong foes. Anybody can use any rune. A rune's card and the augment book (K) show the level.

## 1.004 (2026-12-28)

- **The Verdant Rim is a jungle down to the ground.** Between its trees stand beds of monstera, elephant ears,
  velvet-leaved philodendron, two heliconias, torch gingers, scarlet bromeliads and now and then a banana with its
  fruit, where only bracken grew. They sway in the wind and let the sun through their leaves. One walks through all
  of them but the banana. (Engine 0.622; the plants come from the free generator TreeGen Studio.)

## 1.003 (2026-12-28)

- **Every veteran leaves something magic.** The roaming ones already did, with the keepsake that carries their name.
  Captains, elite guards, minor bosses and every other foe of veteran rank left nothing half of the time, and mostly
  plain gear otherwise. Now there is always an Uncommon item or better among their loot, from the first level on;
  beasts and the like leave a ring or a trinket.

## 1.002 (2026-12-28)

- Four-legged wildlife with a suitable rig now looks towards a sound before
  stepping around. Starwing and smaller animals follow wider curves on the move.

## 1.001 (2026-12-28)

- **Far more frames near Vael-Root and in every forest with clearings** (Engine 0.623). The thin haze with its
  light shafts that hangs in a clearing took half of the graphics card's time at 4K, though it hardly shows. It
  looks the same and now costs about a quarter. Mist, dust and steam anywhere else gain in the same way.

## 1.000 (2026-12-28)

- **Townsfolk and human-like enemies come in all shapes.** Each has a height and a build of their own: thin, stout,
  broad in the shoulders or in between. Until now everyone of a people was built and as tall as the next. Their clothes
  and armour are fitted to the body they are on. Companions keep the build they were made with, and whoever wears a
  breastplate over mail over padding differs in height only.

## 0.999 (2026-12-28)

- **No ball of dimmer light goes along with you down a street** (Engine 0.621). The light thrown about between houses
  was worked out only 32 m round you, and everything beyond stood in the blue light of the whole open sky. It now
  reaches twice as far and gives way softly, and the paving keeps its brightness and colour as you come closer.

## 0.998 (2026-12-28)

- Starwing keeps its wing markings and gold scales at a distance. Large wild
  animals keep their detailed models farther out, based on their size.

## 0.997 (2026-12-28)

- Starwing now roams an open meadow on the Suncoast Downs near Brambleford.
  The Wildlife gate leads there. The dragon has room to turn and run without
  putting a wing through a mountainside.

## 0.996 (2026-12-28)

- **A Starwing dragon wanders the meadows.** Watch for a glint of gold and violet above the grass
  on the Suncoast, around Brambleford and in the Ironspine. Let it watch you back. Crowd it or
  strike it and it runs. The GM gate has a Starwing dragon entry under Wildlife.
- Roaming animals can use the same gestures and falls as other creatures. Watch a beast follow
  a speck in the air with its nose and lift a paw.

## 0.995 (2026-12-28)

- Your own microphone's sign sits left of your portrait. In 0.994 it lay on top of the meditation beads.

## 0.994 (2026-12-28)

- **Friends in one world can talk to each other.** Hold V and speak: everybody in the party hears you. Noise is taken
  out of what the microphone hears, and nothing is sent while you are silent. A microphone on each friend's frame lights
  up while they talk, and a click on it silences them for you. Your own sits by your portrait; a click shuts it.
- **A Voice page in Settings:** microphone off, hold a key or always on, which microphone, how loud friends are, and
  "Say something", which plays back what your microphone hears.
- **Typed chat is easier to follow** (Enter): each player's name has a colour, more of what was said stays, and a line
  from somebody else makes a soft sound.
- Voices travel through the game of whoever hosts, or the standalone server. gamehub carries none of them.

## 0.993 (2026-12-28)

- The third glimmer at the Concord Span now appears only from behind the bronze fork in the tide room.
  Swimmers no longer see a glowing object hanging outside the sea window.

## 0.992 (2026-12-28)

- **Continue no longer ends the game on Windows** with "thread 'main' has overflowed its stack". The way from the
  title into the world needs almost 1 MB of the main thread's stack, which is all Windows gives a program by itself. It
  now has 16 MB, and a build that has less says so at once when it starts.

## 0.991 (2026-12-28)

- **No two kinds of dungeon close a passage with the same wall.** The wall round every door was one grey brickwork
  everywhere. It is now built of what the place is made of, in eleven ways: cut blocks, brick, stepped lintels, dry
  stone, carved standing stones, basalt columns, a ship's planking, stacked logs, pit props, riveted plates and roots.
- **Treasure lies in what somebody there would have used.** The one wooden trunk is joined by sea chests, stone coffers,
  iron strongboxes, hollow logs, crates, gilt caskets, sacks, casks, crocks and tins. No dungeon keeps to one kind,
  and finds out in the open vary too.

## 0.990 (2026-12-28)

- **Dungeon doors are no longer all the same door.** 33 of 38 read the same sentence and waited for the same iron lever.
  Now every door says something of its own, and they open in different ways: some simply open, some only from one side,
  some have to be broken down blow by blow, some let go when their boss falls. Behind some of them somebody was waiting.
- **Three doors bite.** They look like any old oak door until you try them. Once killed, they never come back.
- **New doors, wheels and ropes.** Boards, dressed stone, living roots, spider silk, a rope net, a portcullis and tied
  withies beside the iron and the oak, and gate wheels and pull ropes beside the levers. A lever now opens its door by
  itself, wherever it is. Doors have sounds of their own.
- **Notes lie where somebody would have left them:** cut in a slab, painted on a board, on a crate or a cask, not on the
  same altar every time.
- **Seven doors closed nothing.** They stood sideways or beside their passage. They now fill it, and the game refuses to
  start with a door that does not.

## 0.989 (2026-12-28)

- The rubble under the black basalt walls of the Veil of Flame is basalt too. It was grey granite.
  The fast tests now ask this of every region, so a new one cannot come with the wrong stone.

## 0.988 (2026-12-28)

- **A wood of giants round Vael-Root.** The dense wood gave way to golden trees about 75 m high, half
  as high as the city's own, with crowns that touch overhead and about 60 m from trunk to trunk. A few
  young maples, birches and oaks stand between them. They keep clear of the city's streets and roads.
- That wood is much lighter on the graphics card. Distant bushes and mossy trees cost less everywhere
  (Engine 0.617).

## 0.987 (2026-12-28)

- **Real falling water at the Mill-Race's wheel.** The water in the wheel house was a flat, glassy ribbon of its own
  making. It is the game's waterfall now: it runs along the trough, breaks on the crown of the wheel, pours out of the
  buckets and foams in the pool below. The leak under the trough falls into the pool too; it used to vanish into the
  floor beside it.

## 0.986 (2026-12-28)

- Extra mana now buys more casts of Divine Aura, Lich Form, Weaponshield, Harm Touch, Rune of the Spire, Mana Shield and Phase-Blink. They used to cost a share of the full pool, so they grew dearer with every bit of mana a player added. In the usual gear for a level they cost what they did. Lay on Hands and Mana Twitch keep a share of the full pool on purpose, and a test holds every other ability to a price that a bigger pool makes easier.

## 0.985 (2026-12-28)

- **The Low Shift (levels 3–5).** Follow the rails beside the ore bucket in Khaz-Dûrn’s great hall.
  The sorting floor and lamp room are quiet. Something has got into the meal bin, and the lamp
  keeper keeps getting back one more lamp than he lent out.
- West of Khaz-Dûrn, follow the missing lamps through Goat-Crag Meadows. Three new discoveries
  and small solo encounters lead off the Silver Bark Road. Wild packs keep clear of the great hall.

## 0.984 (2026-12-28)

- **A grave-keeper takes the tithe out of your gravestone.** After a fall your purse is empty because its coin lies in
  the stone, so nobody could pay to have it brought back. Now the purse pays first, the coin in the stone pays what is
  missing, and the rest comes back to you. A room at an inn works the same way. The window says how much the stone pays.

## 0.983 (2026-12-28)

- **Chests that look like loot hold loot.** The smugglers' big copper pay chest in Contraband Cove was only
  scenery. Its lid now opens and there is something in it. The same goes for the two chests of the sunken ship
  off the cove, the coin box at the drowned toll gate and the chest in Thornwall's boat cellar.
- **What was plundered looks plundered.** The sea chests in the Silver Sovereign that never held anything stand open
  and empty, and the quay and the travelling merchant show crates and sacks instead of a chest.
- **An open chest is hollow.** Every opened dungeon chest had a solid, flickering top instead of an inside.

## 0.982 (2026-12-28)

- **Damage over time is very hard to resist.** Spells and strikes of yours that hurt over time (Stinging Swarm, Moonfire,
  Creeping Rot, Venom of the Mire and all the others, augments included) keep only a tenth of the misses they had: about one cast in
  40 fails on a spider two levels below you, where it was one in four. A resistant creature still takes less from
  each tick. What creatures put on you is resisted as before.

## 0.981 (2026-12-27)

- Right-click loot in your satchel or an open bag to drop the stack at your feet.
  Click **On the ground** nearby to pick it up again. Only you can collect it,
  for two minutes or until you leave the game.

## 0.980 (2026-12-27)

- **Internal:** a release's Mac files wait until every Windows package is uploaded. Both builds share some packages, and when the
  Mac build was the faster one, the two uploads of the same package made it stop halfway.

## 0.979 (2026-12-27)

- **Lay on Hands has its price.** The Paladin's full heal has no cooldown, but now takes 60% of the full mana pool
  instead of 4%. Used in a fight, it leaves little for anything else.
- **Augment points come only on levels without a new ability**, for every class: 39 to 41 by level 60 instead of 47.
  A character that has set more augments than that loses free ones first. A rune that no longer fits goes back
  to the bags.

## 0.978 (2026-12-27)

- Hyena Gulch in the red desert has a den of dry red earth between dry scrub, instead of a mossy green one between leafy bushes and ferns. Boulder fields and wall remains in dry land grow scrub, too. (0.977 had repaired only the dens at unnamed spots.)

## 0.977 (2026-12-27)

- Things that were built upside down show again from above: the moss on ruins and ledges, the stone lip of the spring in the Caravan Pool Grotto, the shed dragon skin in the Sky Roost and the attic floor round the hole in Thornwall's roof. The finder that names such things runs in all scene checks.
- Loose rocks of small places, tors and barrows wear the rock of the cliffs of their land instead of grey granite everywhere, and small stones no longer look like coal on pale ground.
- The Sundered Coast's cliffs show a few level white beds instead of torn stripes.
- The Shattered Pillar of Korrath stands on its base again (it hovered a metre over it), its fallen drums are whole stone, and the roof of the toll tower at the Three Arches closes underneath.
- No flame hangs in the air beside the Lighthouse of Solarius, and no gravel or loose stones stick to the cliff at the Sheared Spire.
- Trodden ground of small places is the earth of its land: no grey discs in the red desert. Stones on the red plains are broken blocks, not smooth lumps.
- Animal dens in the red desert are of dry red earth, without green moss.
- No black reeds stand on the dry stone of the Sheared Ring and in the Cinder Swath.
- Clan colours dye only the cloth of banners and the marks on tents, not their poles.
- Hollows with water (Crown Scar, the Mill Pond, the drain mouth) sink into the land instead of standing in a steep ring, the Mill Pond is full, and its old footboards reach out over the water.
- Rocks in small places stop whoever walks into them where their edge is seen, and so do low corals on the sea floor.
- Three spots no longer flicker: two posts of the Lighthouse's lantern and a stone over the way into the Sheared Spire. Built landmarks have a finder test of their own now.

## 0.976 (2026-12-27)

- The game's log no longer names doorways as things that are missing from the picture, so its few lines are left
  for a real loss, such as a rock that is there but not drawn (Engine 0.614).

## 0.975 (2026-12-27)

- **Windows no longer collide with anything.** While a window is open (an ability with its training room, the
  journal, the bags, a shop, the map, a talk) the portraits, minimap, chat, quest list and names over people
  step aside, and come back when it closes. The row of window buttons stays with every window but a question.
- **One window at a time.** Opening a window closes the one before it. A question about a window ("Change it?",
  a pet's page) still lies over that window, which goes dark behind it.
- An ability's window is larger, and every window stands in the middle, below the window buttons.
- Loot, the pet's orders, a companion's orders and "would like to trade" stay beside the action, each in a place
  where it covers no other part of the screen (Engine 0.612).
- Sunbeams and the glow of lamps in the air cost less where the view is short: indoors, underground, at one's
  feet. Nothing looks different (Engine 0.613).

## 0.974 (2026-12-27)

- **Bone Rattle and Penitent Bell answer a cast.** The Shaman's rattle (29) and the Cleric's bell (27) could be
  pressed over and over: one beat any boss of its level alone, the other was the best heal of the party. Both now
  need a foe that is casting. They still break the spell, and still hurt or heal as much.
- **Companions use the new abilities**, 83 of the 96, each when it makes sense. The rest are left to you: roots and
  sleeps for a second foe, leaps back, blows that scatter the pack. The balance checks use the same list, and a new
  one looks for any ability that wins a boss fight by being pressed over and over.
- **182 icons painted anew**: every ability and pastime of 0.968 now looks like the older ones.
- **Pastimes are easier to find.** The trainer says where a trick you know is kept, and the Action Bars window (N)
  names the tricks on its Pastimes page.

## 0.973 (2026-12-27)

- Eligible creatures at least four levels below you stay charmed until dismissal, death or logout.
  The pet panel shows **Permanent**. They keep their own level.
- All four charm spells use the level difference when the spell lands. The maximum is 5 minutes
  at three levels below you, 1 minute at your level and 20 seconds at two levels above you.
  Higher targets are immune. Stronger creatures break free more often. DEX and charm masteries
  make early breaks less likely. Veterans, Bosses and Sovereigns remain immune.

## 0.972 (2026-12-27)

- Enemies that give up the chase keep their wounds. They recover gradually on the walk back
  and continue healing at the same rate when they reach home.

## 0.971 (2026-12-27)

- Veterans join Bosses and Sovereigns in resisting every charm, including Dominate Hollowed.
  Charm spell cards list immune ranks.
- The pet panel shows the maximum time left on a charm and keeps **Dismiss** visible even when folded.
  Dismiss sends a summon away. A freed creature turns on its charmer, even far from home.
- Enemies attacked by a charmed pet remember its caster when the charm ends.
  They still follow normal threat priorities in a party.

## 0.970 (2026-12-27)

- In the quest journal (J), select a suggested job marked **Next** or **From Lv** and choose **Dismiss lead**.
  It leaves your journal, tracker and map directions. You can still ask its giver for the job later.
  Giving up an active job also clears its reminder.

## 0.969 (2026-12-27)

- **Dungeons run faster.** Walls and floors deep under the land no longer look up the meadows and streets
  above them. On an RTX 5070 at 4K a frame under Cinderwick takes 19.6 ms instead of 24.5, one in the Lost
  Assay 16.2 instead of 19.1. Nothing looks different (Engine 0.611).
- **No jolt when an ability's window opens for the first time.** Its training room comes in while the game
  loads, and it shares the effects' programs with the world.

## 0.968 (2026-12-27)

- **Ninety-six new combat lessons.** Every calling learns eight to ten new actions after level 30. A Rogue can
  tumble away and spend Edge to slow a pack. A Paladin can rush to a friend's side. At level 25 a Monk can
  learn Cloud Step and press Jump again near the top of a leap outside combat.
- **Charm sooner.** Enchanters learn Dire Charm at 4, Druids Befriend Wildkin at 5, Necromancers Dominate
  Hollowed at 6 and Bards Siren's Soliloquy at 8. Dismiss your pet first. Necromancers can now bind ordinary
  undead, including skeletons. Bosses keep their protection.
- **Visit your trainer in Cinderwick at level 12.** Each calling gets a field lesson. Follow the clues and
  return for a trick you can't buy or copy from a scroll.
- **Pastimes** have their own page in Action Bars (N). Pick a trick and use Perform / stop. Lead a parade of
  rats, walk in borrowed bones, take the shape of a crab to breathe underwater or bring a piglet along on the
  march. A pastime leaves your fighting pet alone. Drag a favourite to a slot if you like.
- **Choose a mastery** in the augment book (K) from level 20. The same path grows at 35 and 50. Meditate
  between fights to change paths for free. A shared calendar awards an augment point at every level from 2
  except multiples of five. Learning more skills never takes a point away.
- A blast that knocks an enemy back catches neighbours around the point of impact, before the victim moves.
- Co-op sends a large welcome in smaller batches so a guest on Windows can receive the whole party.

## 0.967 (2026-12-27)

- **No stones float over the sea floor.** The big rock in the middle of a reef could stay away, and the blocks and corals on it hung
  in the water. It is now laid the same way as they are, so they come and go together. Two small corals at the edge of the
  Copper Gardens that hung a little are rooted.
- **Fireflies stay out of the water.** By night, fireflies, midges and moths also flew below the surface. They keep above it now.
- If a thing is ever missing from the picture again, the game's log names it and the step at which it got lost.

## 0.966 (2026-12-27)

- **Jumping has moves of its own.** The legs used to go on walking or running in the air: the jump clips were listed in the data and
  nothing ever played them. Now a body stretches as it leaves the ground, draws its knees up at the top, reaches for the ground and
  lands in its knees. A runner leaps with one leg ahead and runs on.
- Stepping off a ledge, and a long fall, look like one too. The pose follows how fast the body rises or falls, so it fits a hop on a
  meadow as well as a drop from a roof. A step down a stair is no fall.
- Staffs, halberds and great weapons are held clear of the body in the air. Moving on cuts the landing short.
- In co-op, the others and companions jump the same way. Guests are now told who is off the ground.

## 0.965 (2026-12-27)

- **Robes stay closed over the knee and under the sash.** When you walked or jogged, the raised knee came through the front of
  the robe, and the skirt came through the back of the sash at every step. Over all peoples a robe now comes through what is
  worn over it, or lets a leg through, at about a quarter of the places it did before: in a jog a bit of knee or a speck on the
  sash can still flash up. The bare knees of shamans and sun callers no longer stand out of their robes.
- Swinging skirts follow an even net of at most 260 points on every body, where some had up to 3,000 (Engine 0.610). Putting
  on a robe for the first time takes 1 to 4 seconds longer in the background; after that it comes from the disk.
- The clipping check now sees a knee that stands far out of a skirt, so its counts are not comparable with earlier ones.

## 0.964 (2026-12-27)

- **A hint is no longer lost.** A quest could end with "do go and see her", and nothing kept it: Tivik's humming drawer sends you
  to Darra Coil in Valenport, who has the next job only from level 8 on. The journal now lists every follow-up below the
  quests under way, with who has it, where they stand, from which level, and the words that led there. Quests already finished
  count too, so running characters have theirs at once.
- When you hand a quest in, the page says who comes next and where. A follow-up with somebody else joins the quest list on the
  left as soon as your level allows it. Any of them can be tracked before that.
- **The way to somebody in another town.** The arrow, the minimap and the world map now point to the person you follow however
  far away they are, also for quests under way. Before, only people within half a kilometre were shown.
- The journal says your name where a person does. It used to read "{name}".

## 0.963 (2026-12-27)

- The version number is back in the title (0.962 went out without one). The check before a merge now refuses a `VERSION` that does
  not match the newest entry here.

## 0.962 (2026-12-27)

- **The pond in the Lost Assay no longer shows squares of water.** The stone rim round it was built inside out: from where one
  stands its near side was not drawn, so the stepped edge of the water lay bare. The rim is whole now, runs smoothly round the
  pool and holds the water on every side. The pools of Saltwick Cut, the Salt Mirror, the Amber Weir and the two star mirrors
  were built the same way and are mended too.
- Lanterns and crystals close to a cave wall light it more evenly instead of ending in a hard square of light, and the crystals
  round these pools show their faces instead of glaring white.

## 0.961 (2026-12-27)

- **Climbing out of a ladder has a move of its own.** At the top of the sewer ladders the climber went on climbing in the air, with
  no rungs left to hold. Now one takes hold of a post beside the hatch, puts a foot up on the edge, steps over and stands. The two
  posts are new: they stand up out of the ladder's rails when the hatch opens, and slide back in when it shuts.
- **And getting on from above is the same move backwards:** walk straight at the ladder from the side one gets off on, and one takes
  hold of the post and steps down onto the rungs. The weapon stays on the back until one stands.
- It is fitted to the size of every people, so a halfling reaches the post as a giantkin does. Companions and other players do it too.

## 0.960 (2026-12-27)

- **Steam one can see through.** The steam of the Ochre Springs, soft since 0.952, was a glaring white wall. It is thin and grey
  now, and the cliff behind shows through.
- **Ferns stay ferns.** More than about 40 m away they turned into black scraps on sunny slopes. They keep their green and their
  feathered shape, and the small ferns between them are no longer blue-black (Engine 0.608).
- **Poppies no longer glow in the shade**, and the rust-red bushes of the crags have no neon green tufts any more.
- **Fallen blocks have real grain.** Their rock was drawn nearly three times too large and looked washed out.
- For whoever looks for faults: the finders for flicker and hanging things stopped at a number of triangles in no order. They
  take the nearest first now and say how far they got. The pictures of the look sweep follow the slope of the land.

## 0.959 (2026-12-27)

- **A kill from the stairs counts.** A foe that died more than two metres above or below you, shot from a stair, a ledge or a slope,
  gave no experience and did not count for quests. Everyone who fought it now gets their share at any height. This is how a
  drake hatchling under the Concord Span went missing from Forty Rivets.
- Forty Rivets has a drake to spare: one more hatchling lives at the far end of the gallery. The journal says that hatchlings count.
- Dropped Four Times asked for four feather thieves where only three live. Their bowmen count now too.

## 0.958 (2026-12-27)

- **The title room no longer stutters while the world is built behind it.** Loading and drawing shared the same worker threads,
  so a frame could wait for seconds until the loading was done with them. Loading now has low-priority threads of its own.
  Nothing goes into the world before the title has faded in, then only small pieces do, in the time a frame has left over.
  The land itself comes in when you enter, because it cost frames for as long as the title showed.

## 0.957 (2026-12-27)

- **Stuck mobs free themselves.** A mob that wants to get somewhere and is held for a second and a half (behind a cart, in a corner
  of ruins, inside a hedge without a gate) now cheats: it walks straight through what holds it to the next free ground and goes
  on after you. It still goes round where it knows a way, and it never comes through a closed gate.
- **Mobs come closer when they cannot see you.** One that was near enough to strike but had something between you and it stood
  still and waited. Archers and casters step out from behind cover too.
- **Every mob gets home.** One that gave up the chase and finds no way back is put at its place after eight seconds.

## 0.956 (2026-12-27)

- **Weapons while swimming and climbing.** The hands are open in the water and on a wall, so a weapon only stuck to the palm: a
  quarterstaff stood upright against a flat hand. Now weapons and shields hang on the back, small ones at the hip, as soon as one
  swims or climbs, and are back in the hand on firm ground. They lie on what one wears, whatever the people and the armour.
- **Fighting in the water.** With a foe about, the weapon stays in the hand, held ready in a closed fist, and the legs swim. A
  long shaft points ahead beside the swimmer. Other players are seen the same way.

## 0.955 (2026-12-27)

- **The harpy on the Concord Span is free.** One of the two at the fallen foremast stood inside the wreck, which had become
  solid, and could not move a step. She stands on the open road beside it now. A footpad in the fitters' yard stood in the
  ironwork in the same way.
- **Patrols walk on the ground.** High Noon, the drake near Solkara, walked level with the treetops: every patrol went in a
  straight line through the air from one point of its way to the next wherever the land dipped between them. Now only creatures
  that sit on a rock stand higher than the ground.

## 0.954 (2026-12-27)

- **Hiding says what ends it.** Camouflage, Hide and the rogue's vanish hold while you walk (hold Shift) and end when you run.
  Nothing told you so. The tooltip on the action bar, the buff's icon and the ability's card now say it, and what else ends it:
  attacking, casting, a fight, talking or using anything. Invisibility, Phase Veil, Shadowstep Chorus and the two veils
  against the undead say that they hold at any speed.

## 0.953 (2026-12-27)

- **Swimmers lie in the water, not on it.** Head and shoulders are out and the back is just under the surface. Before, the whole
  back stood out of the water. This now fits every people: giants floated about a metre too high, halflings and goblins far too
  low.
- **In the sea a swimmer goes up and down with the waves** instead of a moment after them (Engine 0.605).

## 0.952 (2026-12-27)

- **The banded cliffs of the Red Crags are whole.** The broken blocks in them were plain red and looked like a patchwork of dark
  rectangles. They now wear the bands of the wall they stand in, and so do ledges and outcrops.
- **No more dotted sun.** Behind clouds the sun and the moons showed as a heap of pale dots. They are clean discs behind thin
  cloud and gone behind thick cloud.
- **Steam is soft.** The Steaming Terraces blew out puffs with hard, cut-out edges.

## 0.951 (2026-12-27)

- **The Winter Moot looks its part.** The candles on its counters burned with plain cones: now wax has run down their sides and
  the flames have the shape of flames. The standing stones, smooth pyramids before, are broken rock with a slanting top.
- **Less flicker in three towns.** Khaz-Dûrn with Iron Gate (29 spots before, 4 left), Verdant Landing (36, now 9) and Valenport
  (26, now 11): rails, stone feet and sills no longer lie in one plane.
- **Wheel tracks end with their road.** At every road's end the two muddy tracks met in a dark ring, as before the bridge of the
  outer isle.
- **Dark boulders without a pattern.** The picture on big loose stones of dark rock repeated every metre. It is laid larger now.
- **Internal:** a slow test asked for a place that does not exist (`FLICKER_TOWN=iron_gate`) now fails and names those there are.
  Before, it checked nothing and passed.

## 0.950 (2026-12-27)

- **Entering the world takes a fraction of the time.** What the loading makes is kept on disk (up to 2 GB) and read on the next
  start: the map, the towns, trees and props, the dressed people, your clothes and the ground where you left. After an update
  or a changed data file it is all made anew by itself, so the first start of a new version is slower than those after it.
- **The world is built while you are in the title room.** The tunnel only has to wait for what is left.
- **Dungeons are furnished when you come near one**, in the background and in the time a frame has left over, instead of all
  of them before you may enter. The Gate and the portals wait for the one at their end.
- Guards, bandits and townspeople are dressed one after another. You enter as soon as those next to you are there; right after
  an update the others may follow a few seconds later.
- The far ground's paint is worked out with half the effort, with practically the same picture (Engine 0.603).
- `loading.log` beside the game says how long each part of the loading took.

## 0.949 (2026-12-27)

- **Stone walls keep their edges.** In Iron Gate, the Winter Moot and other towns built of stone the blocks were shaded as if
  their edges were round, and whole walls smeared into stripes. They are sharp again (Engine 0.602).
- **Far less flicker in the towns.** The stone belts of Grom-Vash, the arcades of Verdant Landing, the lava channel at Solkara,
  the cornices and crane cabins of Cinderwick, the piers of the Longhouse towns, the forge and the mine carts of Iron Gate:
  their surfaces no longer lie in one plane.
- Stone arches over wide doors no longer stand across the shutters above them, and loose stones in the snow wear it on their
  tops instead of as a white spot.

## 0.948 (2026-12-27)

- **Things are as solid as they look.** In camps, small places and dungeons nearly every prop stops a walker now: carts,
  crates, statues, tables, beams, standing stones. Before, a prop had a body only where somebody had typed one in.
  Curtains, straw, nets, bones and small plants still give way.
- In dungeons the built stone and timber does too: ribs, carved fronts, arms of statues and beams that stood out of the
  wall used to let you through.
- So do the carved landmarks of the cities, the terraces and great trees of Sylvaris and the cellars of the Athenaeum.
  Doors, stairs and ways stay clear.
- A dozen creatures and one chest that stood inside such a thing stand beside it now, and every way through the dungeons was
  walked again to make sure nothing shuts it.

## 0.947 (2026-12-27)

- **The shirt stays under the leather jerkin.** When you ran or swung a staff, slivers of the shirt showed through the
  leather above the belt line, most on halflings. The jerkin had a split up its back and a crack under the chest; those
  are closed, as are the same kind of cracks in the tunic, the gambeson, the mail shirt and the arming sleeves.
- Your clothes are now fitted in the runs and strokes your class really uses, not only standing, walking and jogging.
  Over all peoples, inner cloth comes through leather, plate and mail in about a quarter of the places it did before
  (Engine 0.601).
- The hem of the shirt no longer peeps out below the jerkin.

## 0.946 (2026-12-27)

- **Steadier frames in towns.** Everything that comes in while you play (houses, townspeople, mobs, animals, new pictures,
  land) now shares one budget: the time a frame has left over. A frame that is late already takes on none of it, and
  what waits goes on in the next frames (Engine 0.599).
- Houses and tents are as solid as they look: what is drawn stops you too (Engine 0.595 to 0.600).
- People on foot look for the ground under their feet anew only where something near them changed, the bounce light takes in
  the town over four frames instead of one, and trees and things that change their detail while you walk no longer make the
  whole drawing list sort anew (Engine 0.596, 0.598).
- `hitch.log` names each step of the shadows and tells the town's landmarks, people and animals apart.

## 0.945 (2026-12-27)

- **The on-screen display costs about a third.** Its circles and rings are drawn with only the points one can see, so the
  portrait, the ability bar and the frames take far less of the processor's time and look the same (Engine 0.594).
- **Switching the target frame rate off gives you the full detail back.** It left the distance for full detail reduced until
  the next start (Engine 0.594).
- `hitch.log` says every 15 seconds how even the frames were: frames a second, the time 99 of 100 stay under, the longest.

## 0.944 (2026-12-26)

- Snow falls as small flakes. Up to now a flake was as wide as a hand, lit by the full sun under a
  closed sky, and right before the eye it was a cream-coloured ball. Smoke and dust are dimmed by
  clouds as well.
- Walls under thin cloud no longer shade themselves in slanted stripes (one house in Khaz Durn still
  shows fine ones, from another cause), and the worn edges
  round windows and corners are soft instead of a hard pale outline.
- Pine trunks some way off no longer have thin green lines down their sides and pale rings.
- The door frames of Kraghold's longhouses no longer flicker against their posts.
- The check of the canopy cities and the sweep over the land no longer report ivy, the surface of a
  gate or specks smaller than a coin, so what they report is worth looking at.
- Far mountains no longer flicker or change their look. The colour of their rock beds jumped between
  red, ochre and cream from pixel to pixel, and each pixel took one random patch of rock texture. The
  painted ground also ended 1.5 km away. It now reaches 6 km, so a mountain wears the same rock from
  afar as from close by.
- Smoke and steam take their shapes from numbers that are the same on every graphics card, which
  should end the straight edges in them.
- The sewer shaft at Cinderwick's shore is dry: the sea no longer stands in it.
- No sign tells you that the sea cave is a sea cave. The other signs in the Underways are wooden
  boards on posts instead of glowing plates in the air, and three that named the obvious say something
  useful. The lamps on the ladders no longer flood a cave in orange, and no metal plates lie there.
- The Engine part is in 0.591.

## 0.943 (2026-12-26)

- **Less stutter while you walk.** The game no longer works out all of the ground and the grass around you again every few
  steps, only the new strip at the edge, and the bounce light's work is shared by several processor cores (Engine 0.593).
- Far land holds still: cliffs and glowing cracks no longer sparkle in the distance, and painted ground reaches 6 km (Engine 0.591).
- The hitch log of the session before is kept as `hitch-before.log`.

## 0.942 (2026-12-26)

- **The loading passage says what you are waiting for.** Under the bar stands what is being done just now, with a line that
  explains it: the ground, the towns, the dungeons, the sounds, your clothes, the people near you, the view. Each line stays
  long enough to read, and parts that are over sooner are passed by. The way back to the menu says so too.

## 0.941 (2026-12-26)

- **Steadier frames near your target frame rate.** The automatic quality changed how far details reach twice a second, even
  while you stood still, and a whole town was sorted anew each time. It now settles on what your computer can draw.
- Bounce light and soft contact shadows come back after a slow stretch. They used to stay off once they were taken away.
- `hitch.log` says every 15 seconds how far details reach and at what scale the picture is drawn (Engine 0.589 and 0.590).

## 0.940 (2026-12-26)

- **Things under the sea and on the beach are really there.** The brass air dome on the sea floor off Salvage Beach, the
  brass disc and the rack of pipes on the beach and the other finds of that coast stop a walker and a swimmer.
- So do the hard corals, ledges and rocks of all the great reefs, the sunken ship, the rock gate, the kelp forest's pillars
  and the lagoon's black stacks. One still swims through soft things: fans, sponges, weed, kelp and sea grass.
- On land the loose rocks at tors, springs and boulder fields are as wide as they look. Den mouths, fallen columns and
  great boughs had no body at all and have one now.
- A thing's body is read off its own model instead of from a size typed beside it. A finder walks through every kind of place
  and names what looks solid and stops nobody, so a new thing without a body fails a test (`docs/TESTING.md`).

## 0.939 (2026-12-26)

- **All surfaces share one list on the graphics card.** There were two copies of it, one for textures that repeat and one
  for those that do not. That is now a property of each surface, so towns are drawn with fewer commands (Engine 0.587).

## 0.938 (2026-12-26)

- **Weapons are carried, not presented.** Out of a fight a quarterstaff, staff, spear, halberd or scythe stands beside
  your feet. It walks along like a walking staff and is trailed at your side when you run. It was held out in front.
- Greatswords, greataxes and mauls lie over the shoulder. Swords, axes, maces, daggers and wands hang at your side in a
  closed hand, and a bow is carried by its grip. In a walk they used to lie in an open hand.
- Whoever swings a greatsword, greataxe or maul now fights with two-handed blows, whatever their class.
- Armed people you meet carry their weapons the same way and raise them when a fight begins.

## 0.937 (2026-12-26)

- **The game needs less memory.** Walls, rocks and plants that show the same pictures now share them on the graphics card. In
  Cinderwick these pictures take half as much room there.
- Memory the graphics driver only needed while loading is let go of again. It used to stay for as long as the game ran.
- `hitch.log` says how much RAM the game holds, every 15 seconds.
- **Big towns ask less of the processor.** With many kinds of surface about, as in Cinderwick, drawing kept changing
  between two long lists of textures, and each change was read through from start to end. Now each list is taken up once.
- Walls no longer shade themselves in slanted stripes under thin cloud or seen almost edge on, snow falls as small
  flakes, and far trunks no longer wear thin lines of the bark next door (Engine 0.581 to 0.586).

## 0.936 (2026-12-26)

- **Mister Exact has a toll gate.** The skeleton who collects on the sea floor off Salvage Beach stood there with nothing
  about him. Now he keeps the broken gate of Lower Copper Street: one pier with the price cut in it, one snapped off, a
  bronze bar down in the sand and a coin box. All of it is solid; the way between the piers is open.

## 0.935 (2026-12-26)

- **Fewer rat and ooze hunts in Cinderwick.** Five early quests wanted wharf rats or bilge oozes, now two do (*An Excellent
  Tenant* and *Brass in the Bilge*). For *The Sun in Arrears* one looks for Lix's coin on Salvage Beach. *The Whistling
  Kettle* is about two kiln sparks in Boiler Sink. Tivik's compass needles come from footpads and restless bones.
- No creature is asked for by more than two of Cinderwick's quests up to level 5. A quest already taken goes on.

## 0.934 (2026-12-26)

- **The Underways below Cinderwick are inhabited.** About 150 creatures live in the nine districts, where 43 did. One
  could walk from the Sea Cave down to the farm well, some 390 m, and meet nobody.
- Drowned ferry hands, crocodiles and claim jumpers wait on the way below the Sea Cave (levels 10 to 14). Bone clerks
  keep the tolls of the Buried City, and every district down to the Heart of the Machine has more of its own.
- The first errand below the market grate, the ladders and the shops of the Below Market stay as safe as they were.

## 0.933 (2026-12-26)

- **Fewer shore crab hunts in Cinderwick.** Four early quests sent new characters after the same crabs. Only Boro's *Teeth of
  the Comb* still does. Old Fenn's *The Returning Catch* now leads to Cliff-Bandit footpads, and his prize fight is against
  restless bones (*The Late Champion*, once *Six Legs to Spare*). Tivik's compass needles come from footpads, wharf rats and
  bilge oozes.
- A quest already taken goes on where it was: things already looted still count, and the journal names the new quarry.

## 0.932 (2026-12-26)

- **Follow-up quests stay hidden until they open.** A quest giver's list no longer shows a quest whose earlier quest is
  not done. It appears once you have finished what leads up to it. Grey quest signs ignore such quests too.

## 0.931 (2026-12-26)

- **Divers lie along their way.** A swimmer under water goes down head first and comes up again head first, up to
  75 degrees, and is level when swimming level. The body used to stay flat in a steep dive. Friends are drawn the same way.

## 0.930 (2026-12-26)

- **Dive by looking down.** In deep water, look down with the mouse and swim forward: you go under and down, no key
  needed. Look level to keep your depth, look up to come back. C and Space still work.
- The camera follows the mouse in water. It used to hold its own angle there and ignore it.

## 0.929 (2026-12-26)

- **A wreck lies off Contraband Cove.** The *Cove Runner* rests on her side on the sand, 14 m down, with one flank torn
  open. Silver fish pour through the gap, and one can swim in where three of her ribs have snapped.
- Corals, purple fans and long weed have taken her over, and her guns, jars, chests and anchor lie before her.

## 0.928 (2026-12-26)

- **A reef in the strait west of Solkara glows by night.** A lane of sand leads between two walls of broken rock and under
  low arches. In the dark its anemones and corals shine sea green, leaf green and violet and light the sand beside them.
- Pink jellies drift over the lane, and sparks of plankton hang in the moonbeams. By day it is a reef like others.

## 0.927 (2026-12-26)
- The window that opens beside a caster shows broken rock with glowing cracks. The pieces in it were plain boxes and looked like square holes.
- Fallen sandstone and chalk blocks are broken: a slant across the top, corners knocked off. Whole, they looked like huts from afar.
- A fallen player's gravestone is a worn, carved headstone. It was made of five smooth boxes.
- **Pine needles and ash lie at their real size.** The needles on the floor of the pine woods were up to
  40 cm long and looked like wood chips. The set and two ash grounds are laid smaller now.
- **The underside of a bush is dark, no longer a black hole** (Engine): light from all round never falls
  to nothing on the side turned away from it, and leaves let some of it through.
- **Straw and roads no longer run up rock walls** (Engine): what lies on level ground only (meadows, tracks,
  paving) gives way to the rock of a wall behind it.
- Far snowy hillsides are smooth white, without grey noise (Engine).
- Grass tussocks and small loose stones reach into the ground on a slope. They stood on legs or on one corner (Engine).
- Grass tussocks, litter and small stones wear as much snow as the ground they stand on. At Kraghold white cushions
  stood on bare brown earth (Engine).
- **Spruces and firs seen from afar have tiers of branches** with snow on them. They looked like bundles of upright
  fingers (Engine).
- **The cities in the trees:** 48 spots in Sylvaris no longer flicker, where hanging crystals ended in the plane of the
  floor, and the hoops of arbours and halls hang from something. An optional check looks at all of both cities for
  things that flicker or hang.
- **The ring under your target lies on the ground alone.** It painted the target's legs red as well (Engine).
- Seen from under water the sun is round again, and ripples break the edge of the window to the sky (Engine).
- Divers no longer see rain falling under the surface (Engine).
- **Bark looks like bark from close by** (Engine): maple, linden, oak, ginkgo, pine, spruce, olive and cypress have
  photographed bark. The old one looked like bundles of sticks.
- **Stumps and logs are whole** (Engine): their cut reaches the bark all round and shows real growth rings. Black
  shards stood round it before, and near stumps were six-sided.
- **Vael-Root's wood** (Engine): boughs, rails and stairs show their grain, and the braces under the bridges end in
  hanging drops, where they ended in the open air.
- Stumps and fallen logs keep clear of living trees. Some stood half inside a trunk.
- The black mountains of Solkara no longer carry bright pink blotches: patches of red sandstone lay in their basalt.
  Dark cinders lie there now.

## 0.926 (2026-12-26)

- Every creature stands on the land as it is. On a slope both feet of a giant are on the ground, an animal or a dragon
  tips with the hill, and whatever has died lies along it. Before, all of them stood as if the ground were level: one foot
  in the earth, the other in the air (Engine 0.580).
- In the fighting stances they borrow from people, two-legged creatures put both feet down on level ground too.
- The boars and the lion are known to have four legs, so they strike and fall as beasts do.

## 0.925 (2026-12-26)

- **The hall of the five seals in Sylvaris no longer turns red.** Its marble and gilding reflected nearly all light, so the light that
  bounces round in there grew redder and redder. The stone and the gold now give back as much as real ones do.

## 0.924 (2026-12-26)

- **The summit of Sylvaris is carved.** The hall of the five seals is a gallery of pale marble with pointed windows of violet
  crystal, feathered buttresses and a scaled roof of glass. The spiral way winds round its great pendulum between pierced
  balustrades, and the crown is a round floor with a star let into it, seven crystal petals and a lantern in golden rings.
- **The five locks in the hall are shutters of crystal** with a golden seal where the leaves meet. They were rusty dungeon doors.
- The palace that hangs upside down has columns with capitals at both ends, chandeliers and a dark floor inlaid with gold and teal.
- The heads of the light wells have carved edges, balustrades and lit stelae, and the loft by the western post stands on legs.
- A film (`SOLVANE_DEMO=film`) can draw less land with `SOLVANE_LOOK_FAR`, to fit into a machine with 16 GB.

## 0.923 (2026-12-26)

- **A whale and her calf live in a wide valley under the sea off Moon-Tide Harbor, below Sylvaris.** They swim up one side
  of it and down the other, a few metres under the surface.
- Bright rippled sand runs down the valley, with ledges full of coral on one side, a slope of long sea grass on the
  other and small reefs between them. Shoals of silver fish hang over it.

## 0.922 (2026-12-26)

- **A gate of rock stands on the sea's bed off the Sundered Coast, south of Siren's Arch.** One swims in over sand, under
  a roof hung with red fans, violet sponges and weed, and light falls through a hole in it.
- Behind it a winding way of sand leads through a valley between spires of broken rock, grown over with coral.
- Hundreds of yellow fish pour through the gate and back.
- Rain and snow end at the water. Under water it no longer rains.

## 0.921 (2026-12-26)

- The white stag keeps its shape when it sets off: its back and belly no longer cave in for a moment. The same goes for
  every creature that goes from one move straight into a fast one (Engine 0.577).

## 0.920 (2026-12-26)

- The web page shows a fifth fight, a dragon close enough to bite, and a new picture of the cleric.

## 0.919 (2026-12-26)

- **The web page is new.** It opens on moving pictures from the game: seven cities, four fights, five wars, six dungeons,
  whales, the white stag, the great migration, the reef and the kelp forest, and a trailer of 83 seconds.
- All fourteen classes stand on it in a fight of their own, and the gallery has new pictures.
- The films are made by the game itself. How to film a scene again, cut it for the page and cut the trailer:
  `calibration/webfilm`.

## 0.918 (2026-12-26)

- **A lagoon with coral islands lies in the bay below the Emerald Reef.** Some 180 round heads of coral stand on bright
  sand in shallow turquoise water, with ways to swim between them, meadows of sea grass and small bright fish.
- Three stacks of black basalt columns rise out of it, grown over with green. One is an arch a boat can pass.
- Green sea turtles swim over the meadows and graze in them.
- The shore behind the lagoon is wooded, with palms at the back of the beach. It was a bare slope.

## 0.917 (2026-12-26)

- A taller wave rolls in every so often on open beaches. It breaks farther out and carries a higher surge into the shallows. The foam drifts apart in ragged strands between waves (Engine 0.572).

## 0.916 (2026-12-26)

- Beach waves break in sections. The lip rolls forward, low foam rushes ahead and spray rises where the crest lands hardest. The moving edge and the froth it leaves behind change more smoothly (Engine 0.570).

## 0.915 (2026-12-26)

- The fire vents in the floors of Bel-Khaz, of the Frost Thane's hall and of the sump of Korrath look like what they are: the
  stone has burst open in jagged cracks with melt in them, sparks fly as a warning, then fire leaps out of the cracks. They
  were two glowing plates laid across each other.

## 0.914 (2026-12-26)

- The shins of Tusk-Mother Brakk, the Star-Ash Titan and other big creatures no longer jump by up to a metre when one move
  becomes another. A knee now keeps to its side, for every creature (Engine 0.568).
- Wild animals run without jerks in their legs: their recordings are smoothed as those of the mobs are.
- A cat or a farm animal that has just sat down or got up no longer begins the movement again for a single picture.
- Birds hop and turn, and butterflies glide down to their flower, instead of being somewhere else in the next picture.
- New tests measure farm animals, cats, every kind of wild animal and the great herd for anything that jumps or shakes.

## 0.913 (2026-12-26)

- **A forest of giant kelp stands in the sea below the lighthouse near Valenport.** Its pillars rise 9 to 14 m from broken,
  overgrown rock to the surface, where their crowns float and show from above. A winding aisle of sand leads through it,
  sunbeams fall through the gaps, and files of silver fish wind between the pillars.
- Kelp and sea grass everywhere let the sun shine through their blades (Engine 0.566).
- The low kelp and the plate corals of every reef have lighter shapes for farther off, so reefs draw faster.

## 0.912 (2026-12-26)

- A dragon or a giant fights with its claws at arm's length and no longer walks right on top of whoever it fights. Blows and
  spells count their reach from the edge of a big body, for both sides.

## 0.911 (2026-12-26)

- The game no longer stops when many creatures of fire, water or air stand together, as they do beyond the Veil. There is
  room for four times as much flame at once (Engine 0.567), and of a great crowd only the nearest sixteen show their bodies.

## 0.910 (2026-12-26)

- An enemy pushed back to where it first stood no longer hangs in the air above a slope: only what roosts on a rock stands
  higher than the ground.

## 0.909 (2026-12-26)

- The game no longer stops when an enemy hits a summoned water, fire or air elemental.
- The wild elementals have their bodies: the flames of Bel-Khaz and the Veil, the tides of the wreck, the Quenched Blade and
  the thirst of the steppe. They fought as little more than a spark; now they are made of fire and water like the magician's own.

## 0.908 (2026-12-26)

- Malveron stands in his hall under the sea again. He floated on the water 55 m above it, where nobody could fight him.
  Nobody in a hall under water is lifted to its surface any more.
- A hero's blow that cuts the last one short no longer snaps the whole body over: it goes on from where it was (Engine 0.565).
- A halo or a sign over a head goes along when its bearer lunges, bows or falls (Engine 0.564).

## 0.907 (2026-12-26)

- Big creatures move by their size: a dragon wheels round in the air and settles on the ground in about a second, where it
  used to spin on the spot and drop (Engine 0.556). Everything taller than a man turns more slowly, like a long pendulum.
- A blow no longer throws a big creature's head and claws a metre aside in a single picture. The dragon you strike gives
  way as slowly as its size asks for (Engine 0.561).
- A creature that looks at whoever it fights keeps its head calm when they stand right under it. Its neck used to flip from
  one shoulder to the other in a single picture (Engine 0.563). It now follows softly, a big creature more slowly.

## 0.906 (2026-12-26)

- **The sea fans of the reef are fans now, not slabs.** They are thin, finely branched nets one can see through, in crimson,
  violet and gold, bowed by the current.
- Tube sponges and the round growth on the boulders have pores, knobs and uneven rims.
- Sea whips stand in long bows with side whips, where stiff white sticks stood before.

## 0.905 (2026-12-26)
- Cliffs keep their own rock from a distance: the pale patches of cave stone on far walls all over the world are gone (Engine 0.560).
- Haystacks are round, uneven and evenly lit, with a pole at the top. Their feet were black before.
- People at their posts stand on the ground as it is drawn: on uneven ground some stood a little above it.

## 0.904 (2026-12-26)
- Bodies in a fight no longer stand inside each other. Everybody keeps a distance that fits both bodies, a giant more than a wolf, and a pack spreads round its target instead of ending on one spot. This holds for the wars' soldiers too.
- A summoned pet that runs at a foe goes round its owner, not through them.

## 0.903 (2026-12-26)

- **The Copper Gardens end in a drop-off.** On its seaward side the reef falls about 28 m into deep blue water: sheer faces
  and ledges, shelves of broken rock over dark hollows, and sea fans, whips and yellow tube sponges on and under them.
- Beside the wall silver shoals of some four hundred fish turn as one, and manta rays glide in the open water.
- The water over the reef is a deep blue now: Engine's sunbeams are faint in very clear water (Engine 0.559).
- Branching corals grow in pink, lilac, lime and gold beside the pale ones.

## 0.902 (2026-12-25)

- **The Copper Gardens, a sprawling coral reef** west of Salvage Beach, about 500 m long: terraces of rock under coral that
  grows edge to edge, lanes of sand that wind through it for a swimmer, and a wall where it ends. Nine new corals, from
  tables one can hide under to fans and sponges, and a living crust on the rock between them.
- Streams of small orange and blue fish pass over the reef, and the water above it is clearer and bluer.

## 0.901 (2026-12-26)
- Breaking waves tumble and melt into their froth: a front no longer rolls in as one stiff shape (Engine 0.551).
- The wall round the gate of Khaz-Dûrn and Nyx-Vael has its own stone colour seen from inside, no longer a flat pale blue, and no glow of sun hangs inside Nyx-Vael (Engine 0.553).
- Wolves and boars keep out of the mountain halls.

## 0.900 (2026-12-25)
- No creature's limbs snap from one frame to the next any more when it changes what it does: every joint carries its motion over into the new move, knees stay on their own side, and jerks in the recordings are smoothed (Engine 0.552). In a rough minute of fighting for each of the 92 creatures, 59 small jumps are left of 3,722.
- A dragon that lands comes down in almost a second instead of dropping the last metres.
- Mobs, pets, wild animals and other players turn with weight, all by one rule, and a mob gathers speed over a few frames.
- Soldiers in the wars are no longer pulled back to their gate when a fight begins; only a charge, a knockback or a pull throws a body.
- Giants swing slower than men, by their height.

## 0.899 (2026-12-25)
- The breaching whale and the ship with the trader no longer jitter: they swim by the clock alone, not by the ripples they stir up themselves.
- The great stag turns its head and walks its curves without small jumps.
- Fish and bubbles near the shore move in every frame instead of every second one.
- The drowned street is lit by glowing sea life instead of burning lamps, with goods, wreckage and growth between its houses.
- Nyx-Vael and Khaz-Dûrn have light of their own under the mountain, and the sun no longer shines through their roofs of rock. Seen from the gate, the day's haze ends at the cave's mouth (Engine 0.549).
- No sunlight lies on a cave's floor before a camera that looks far ahead (Engine 0.549).
- The drowned arches have mortar between their stones, and their glass no longer burns out to white.
- `SOLVANE_DEMO=film` flies a camera through written scenes and writes every picture, for trailers and for finding faults (`calibration/webfilm`).

## 0.898 (2026-12-25)
- Breaking waves no longer flicker: mesh, lumps and foam travel with the wave instead of standing in the world while it runs through them. Water runs up a flat beach no faster than a man (Engine 0.537).
- Foam keeps its lumps and hollows in the noon sun instead of burning out to one white, and no net of light lies on the sea bed under a grey sky (Engine 0.540).
- In rain, far islands and the end of the sea take the colour of the rainy sky; before, they stood white against it (Engine 0.536).
- Far along a beach a breaking wave is one smooth white line instead of a row of lumps, and the thin water on the sand ends without straight edges (Engine 0.540).
- Far columns of smoke fade in the air like the hills beside them; before, a war camp's fire a few kilometres away stood as a sharp streak in the sky above hills already lost in the haze (Engine 0.536).
- Under a grey sky no bright strip lies along the horizon of the sea, and far hills are grey like the sky behind them: the clouds shade the air all the way out, not only for eight kilometres (Engine 0.536).
- Burnt pines, snags and logs are the colour of soot with their bark still showing, no longer black holes in the picture (Engine 0.536).
- Basalt has its form back: the picture of its broken faces is two and a half times lighter, so loose rocks, cliffs and sea stacks of it no longer sink to pitch black.
- Fallen logs lie along the slope under them and bed in; before they were laid level and stood out of banks. A log with no room to lie is left out.
- No moon shines through a cloud, and a lagoon mirrors the cliff that stands far beyond it instead of open sky with a hard upright edge (Engine 0.536).
- No stones or twigs lie over the rim of a dungeon's mouth.
- Trodden dark earth instead of white sand beside Cinderwick's black paving.

## 0.897 (2026-12-25)

- **The falls of gold in the Veil of Flame spray.** They were smooth sheets. Now they tear into strands and drops on their way
  up, foam where they run fast, splash where they leave a lake and throw drops over the lip, in a warm haze.

## 0.896 (2026-12-25)

- Dragons fight standing on the ground and fly only to get somewhere. Vaelryx hovered on the spot through her whole fight;
  now at half health she sweeps over you, lands a few steps behind you and fights on. The four great dragons also take
  wing when you are far off and there is room for their wings, and land before they reach you.
- The cheat menu can bring your target to half health, to see what a boss does then.

## 0.895 (2026-12-25)

- **The drowned street looks lived in once more.** Two ruined houses one can swim through stand along Lower Copper
  Street, with a toppled consul, a cart, crates, jars and a sunken boat, all overgrown with coral and weed.
- No flame burns under water any more: jellies and anemones that glow have moved into the lanterns and lead to the bell.
- **The sea floor is lively almost everywhere.** Meadows of sea grass, coral heads, sea whips, shells, starfish, urchins and
  now and then an old hull lie on what was bare sand, and the schools of fish are larger.
- Eight pictures of what the sea should become are kept in `calibration/seabed/concept/views`.

## 0.894 (2026-12-25)

- **The Concord's gatehouses are real little buildings.** The four boxes at the ends of the iron span are lantern houses now:
  masonry in laid courses, columns, arches, a corbelled cornice, a curved copper roof and a hanging lantern that glows.
- **The White Stag, the migrating herd, horses and bears walk without jerks.** Some walk clips carried the animal along and
  jumped back each round, some animals were moved in steps that did not fit their legs. The clips stay in place now, and a slow
  test holds every walk and run to it.
- The White Stag turns round in a second when it sets off, not in a blink.
- A whale's breath is a thin mist instead of a white block.
- The winch under the Concord hangs its load on ropes one can see.
- New for making films: `SOLVANE_DEMO=film` flies a camera along a written path and saves every picture
  ([how](calibration/webfilm/README.md)).

## 0.893 (2026-12-25)

- **Gold everywhere in the Veil of Flame.** The lake lay far below the city and could only be seen from the ring of ice. Now
  lakes of gold stand in the rock beside the hammers, the landing and the toll court and in a ring round the great anvil.
  Broad falls climb from one to the next, streams climb the great tower, and rivers of gold run in the mountains.
- Whoever steps into one of the new lakes burns, as in the great one.

## 0.892 (2026-12-25)

- The cheat menu (Ctrl+Shift+F12) and the Gate list the Veil of Flame, so one can look at it without the key: the first
  view, the place before the ring of ice and the rooms of its three bosses.

## 0.891 (2026-12-25)

- **The door opens: the Veil of Flame.** The first realm beyond the Veil, for level 60. Take the Loom-Key to the ring of ice
  at the end of the dragons' gallery in the Sky-Roost and turn it. The ring stands open for a minute, so up to three
  friends can follow, and from the far side it opens for everyone.
- A forge city stands there on black columns in a lake of gold, where the gold falls upwards. The way leads over the long
  bridge, up the Street of Hammers and to the great anvil, past three bosses: Orrun, the Tollkeeper, Kharn Four-Hammers and
  Aurkath, Keeper of the Chain. Five new kinds of enemies keep the way between them.
- Two quests end the first big story: *The Ring of Ice* and *The First Chain*. Somebody has waited 612 years behind that
  ring, and when you win, one of the four chains is gone for you from then on.
- Tivik knows the realm and has written its history. The world map shows no part of it, because it lies on no map.
- A lake of gold lights everything over it from below (Engine 0.534). In the hall of the hammers it runs in canals under
  great iron arches, and round the anvil it has burst the floor.

## 0.890 (2026-12-25)

- **Loose rocks are of the same stone as the cliffs above them.** A brown boulder under grey granite, or a grey one
  under basalt, is gone: they wear their walls' own rock instead of a tint picked by eye.
- The gravel under basalt walls is of black basalt (six regions; it was pale granite), and no ferns, palms or shrubs of the
  Verdant Rim grow between the glowing cracks of the Soot Glass Caldera.
- Reef rocks in the surf of ragged coasts have flat broken faces, steps and loose blocks (they lay there like whales),
  and no trees grow on them.
- Slabs of rock on ledges and mountain tops need the shelf under their back and both their ends. Some stood out into
  the air like a board. No loose rock lies across a summit or a ridge that way either.
- Birds that sit or walk on open land stand on the ground as it is drawn.
- Where snow lies, it snows: rain falls as flakes there (Engine 0.531).
- Small stones on snowy ground carry snow like the boulders beside them, and none hangs over the brow of a cliff (Engine
  0.533).
- Twigs, small stones, grass and ferns fade into mist and haze like the ground under them. They stood out of it as black
  specks.
- Ferns on the forest floor have real fronds, without pitch black pieces.
- After a sudden turn of the camera no bright patches of the old picture are left between the trees.
- A gorge in the Bloodsteppe's chalk no longer has a mouth cut into a dead end. New battlefields had moved the rock there.
- The great roots at the entrance of the Root Maw go into the ground (their ends hung above it), and the land lays no
  rocks over the rim of a cut.
- A broken moon that is small in the picture shows its face instead of a heap of dots.
- Two flickers are gone: the bronze frames on Solkara's lava run and the creepers on the Ziggurat of the Shattered Fang.

## 0.889 (2026-12-25)

- **The Loom-Key can be forged.** With all four pieces and level 60, ask Tivik what to do with them. A last quest, *Four
  Pieces, One Voice*, leads to the Way-Spire of Cinderwick. The spire sings while the pieces become one, and everybody near
  sees and hears it. There is nothing to gather for it: no Star-Ash Shards and no smith.
- **The key has a slot of its own** in the inventory, beside the home stone and the dungeonometer, and the journal's page
  says that it is whole. The door it opens is still shut. That comes next.

## 0.888 (2026-12-25)

- **The Loom-Key: chapters three to six.** Ten more quests lead from the first piece of the key (level 30) to the fourth
  (level 58): to the choir of Sylvaris and its scissors, the serpent in the Ziggurat, Magister Malveron under the sea and
  the table where giants and dragons stared at each other for three thousand years. Ask Tivik about the names once Thorek
  has been laid to rest. The people who tell it have been there all along.
- **You choose who gives you the last piece.** King Torvald needs a full company, Kaelithra can be met alone. Helka in
  Kraghold tells you the price of each. Pieces you earned before still count.
- **One chair under Malveron's dome is turned to the door**, and a page lies before it. The journal's page for the key now
  has a hint for each of the four pieces.

## 0.887 (2026-12-25)

- **The Loom-Key: the big story begins.** Ask Tivik in the Grand Athenaeum about his drawer, from level 5. Two chapters
  with seven quests lead from there past three Way-Spires and down into the Sunken Forge of Bel-Khaz (level 30), to the
  first of the key's four pieces. More chapters follow.
- **The journal has a page for the key.** It draws the key in its four parts, inks in the pieces you have, and says what
  you know of the others. A small key at the top of the journal opens it, once you have begun the story or have a piece.
  Pieces you earned before count, and nobody has to beat their keeper again.
- **Twenty older quests can be finished again.** Their step "find this in the dungeon" looked for the thing under a name
  that no dungeon used, so reading it did nothing. Among them are Twice Is Enough, What Settled, The Twelfth Cask and Ten
  Boots. A quest you have already taken goes on from where it stands.
- For developers: the example `journal` shows the quest book by itself, a quest's words or the key's page, in a minute.

## 0.886 (2026-12-25)

- **Things that were drawn inside out are solid again.** One looked through their front into a hollow. It was every hedge
  (in the fields, the gardens and at Thornwall), slabs of rock on cliffs, in gorges and in the scree of the high peaks,
  driftwood planks and old hulls on the beaches, and the log boat in Barrow Hill. The cut blocks of the Quarry of
  Ur-Korrath, the Undercroft Cisterns and the Sunken Forge were turned the right way round with 0.885.
- The slow checks of camps, towns, dungeons, small places and the open land look for this now, by a finder in Engine that
  needs no eye near the thing. It names the code that built it.
- Molten lava far from the middle of the world has no grain in its cracks.
- A mountain's view over the sea melts into the sky, without a hard white edge (Engine 0.529).
- The ribs of rock on the mountainsides, the ledges and the gorge walls are sharp from close by. Their picture was
  stretched over up to 26 metres; no slab can be laid wider than 7 metres now.
- The bark of a tree goes round its trunk without an upright cut, and a raindrop right before the eye is no longer a
  line over the whole screen (Engine 0.530).
- The look sweep shoots one spot of open land again (`wild:<region>/2`).

## 0.885 (2026-12-25)

- **The benches of the Quarry of Ur-Korrath have the colour of their own rock.** The cut blocks stood out deep red
  against the paler stone round them. They now lie in beds of rust, rose and cream that differ mostly in how light
  they are, like the last stone and the gate.

## 0.884 (2026-12-25)

**Lava leads through Solkara**, a third place for the flowing lava Arnd asked about.

- **The First Flame's Run:** lava leaves the crag through a dragon's mouth, runs beside the great stair in a channel of
  black basalt bound in bronze, and falls from reach to reach between horned pillars. A second, larger dragon spits it
  over the cliff into the sea, 28 metres down, where it steams.
- Barred windows low in the walls let one see the lava from beside it. At night it lights the terraces.
- One small red stair leads over it, from the shade beside the great stair. Whoever steps into the lava burns.
- It has its story in the history of Solkara and a place on the Gate's list. Any town can have a run: a few lines in
  `lava_runs.json`.
- The stones of the bridge over the moat in the forge of Bel-Khaz are no longer inside out: one saw through their
  near sides.

## 0.883 (2026-12-25)

- **Trodden ground is no longer one flat sheet.** The battlefields and camps of the Red Crags lie on trampled earth with
  clods, scrapes, splinters and straw, with drifts of road dust and loose stones on it, and the sand shows through where
  fewer feet go. Its edge runs out raggedly. Grom-Vash's lanes have the same earth.
- Camps in every other land with an earth of its own get the same drifts of road dust. Wheel ruts in the red lands are
  crushed crumbs and clods, not a smooth red strip.

## 0.882 (2026-12-24)

- **Trunks under hanging leaves have light.** Some were still pitch black in 0.874: a willow's leaves counted as solid walls for the light that comes from all round.
- **No grain on surfaces close to the camera** out in the far regions, on the ground, leaves, stones and people.
- **Snow on cliffs lies in drifts**, not in hard white triangles, and without a dark rim where it meets the snow on the ground.
- **Loose rocks are no longer much darker than their cliffs.** In nineteen regions their tint made them up to nine times darker. A tint that would make rocks black is refused when the game loads its data. Granite slabs no longer come in red beds.
- **Folds in the ground near the camera** are no longer drawn as dark lines.
- Engine 0.527.

## 0.881 (2026-12-25)

- **The War of the Flats** (levels 44 to 60): giants against dragons in the Frozen Crown, on the Skirmish Flats in the
  Glacial Spine, in the Furrows of the Sundered Fjord and on the Cold Clutch below the Aurora Peaks. The Stoneborn camp
  behind slabs of slate as tall as a house, with mammoth tusks over the gate. The Scalebound have no wall, only blades of
  ice round a nest under a ship's sail, and violet fires.
- Six captains give work for every day, set you on the enemy's champion and send you on when you have outgrown their
  field. The dragons turn away every giantkin, the giants any friend of the dragons. Everybody else may choose.
- New soldiers: Kraghold's exiles and horn-singers beside the frost giants, drakeborn wardens and wind-callers beside
  the frost drakes, and a champion for each side.
- The three fields are level strips between the mountains (`flats` in `map.json`), with 13 smaller war places round them.
- With this war, fronts reach from level 2 to 60, apart from a gap at 35.

## 0.880 (2026-12-24)

**Lava flows through the Sunken Forge of Bel-Khaz** (Arnd: "When we have working and good looking flowing lava, I wonder
where else we could use that").

- **Slag canals:** Furnaces Two, Three and Four pour molten slag into stone channels along their halls. It runs between
  heavy kerbs bound in iron and leaves through barred culverts. Furnace One stays cold, as its name says.
- **Thorek's anvil** stands behind a moat of lava now, fed by a stream from an iron lip. One broad stone bridge leads over it.
- It lights its halls, throws embers, is heard from close by, and burns whoever steps in, as on the Soot Mother.
- Two new places on the Gate's list: Thorek's anvil and the canals of Furnace Four.
- Any dungeon can have lava now: a few lines in its file.

## 0.879 (2026-12-24)

- **A scan for flickering surfaces** over everything built: 23 towns, 30 dungeons, the keep, the abbey, the estate, camps
  and war fronts, wonders, embassies, the volcano and the world events. Fixed where two surfaces lay in one plane:
  - Dungeons: the stone collars of the pillars in the wine cellar under Thornwall, the Frost-Thane's throne, the jaws of
    the Shattered Fang, the sea chests of the Silver Sovereign, the plank ways of Vane's Crossing and Mirelle's dig,
    openings and lintels in the cisterns, the saw cuts of the quarry and a root in the Root-Maw.
  - Towns: the eye on the great seal of Grom-Vash (it was half covered), roofs and an arch of Brambleford, street fronts of
    Valenport, gables, posts and awnings in most towns, small things in Cinderwick and Solkara, the piers of the Concord.
- The cave reefs of the bared shores no longer have rocks that hang in the air.
- The finder now also sees two surfaces of one colour but different stuff, and new slow tests watch the volcano and
  everything a world event puts up.

## 0.878 (2026-12-24)

- **The Coast War** (levels 36 to 50): the Vanguard of Solkara and the Shattered Fang, drakeborn on both sides, fight over
  the cliffs of the Sundered Coast, at the Broken Terraces, along the Fallen Colonnade before the Sheared Spire and on
  the Shedding Ground. The Vanguard camps under red and gold awnings behind old vineyard walls, the Fang round a stone
  serpent among leaning fangs of basalt, and its fires burn green.
- Six captains give work for every day, set you on the enemy's champion and send you on when you have outgrown their
  field. The Vanguard takes almost anyone, the Fang whoever is not Solkara's friend.
- New soldiers: shield-bearers, lancers, sun-callers and captains of the Vanguard, coil-singers and matriarchs of the Fang.
- 39 smaller war places lie on the cliffs round the three fields.

## 0.877 (2026-12-24)

Veridia has its first active volcano: **the Soot Mother**, in the Soot-Glass Caldera, south of the Glass Road.

- **She is real land:** a cone of 320 metres with gullies, black ash and a broken crater one can climb into. A lake of lava
  lies in it and runs out through a notch in the rim, down the slopes in four streams and into the sea.
- **She is awake:** the lava moves, cools and cracks, smoke leans with the wind, steam rises where lava meets the sea, and at
  night her streams light the slopes.
- **She erupts** every three hours of the day, at dusk too: a fountain of fire, glowing rocks that fly in arcs and lie glowing on the
  cone, and booms that take their time to reach you. Everyone in the party sees the same.
- **Lava burns.** The first touch hurts, and nobody lives long in it. Monsters, herds and patrols keep off it.
- She is on the world map, Tivik knows her story, and the coast south of her has grown.

## 0.876 (2026-12-24)

- The dungeonometer works upstairs too (Arnd: "Obviously players will try this on the upper floors too"). Each of the
  18 great paintings of the Grand Athenaeum opens a doorway to the place it shows, by the same rules as the pictures of
  the dungeons below. Nobody tells the player: the slot simply lights up, and Tivik would rather not have noticed.
- The pictures have a painter: ask Tivik about her (Arnd: "a story about the artist, using some very special colors or
  canvas"). Isaura Weld painted every place in its own earth, over a white burnt from a broken Way-Spire. His book tells
  the whole story, and why one picture leaks.

## 0.875 (2026-12-24)

- **The Marches War** (levels 20 to 34): the Dawnwarden Inquisitors and the dead of the Ossuary Court fight over the
  Ashen Marches, at the Linen Ponds, on the Pyre Rows and on the Tolling Field below the abbey of Saint Veyn. The
  Inquisitors camp in white canvas round a pyre, the Court among headstones and open coffins, and its fires burn blue.
- Six captains give work for every day, set you on the enemy's champion and send you on when you have outgrown their
  field. The Inquisitors take whoever is not at odds with their order, the Court whoever is not their friend.
- 36 smaller war places lie in the country round the three fields, and more than before in the Red Crags.
- **Off the doorstep:** the Long Grave and the Cracked Wells moved to clear ground. The mouth of the Shattered Sump of
  Korrath had opened inside the Blood-Fang Grave Camp. A test now keeps every battlefield away from dungeon doors.
- The smoke of a big fire starts at the fire, not a man's height above it.

## 0.874 (2026-12-24)

- **Your character stays in sight under trees:** leaves that hang between the camera and the character dissolve and come
  back when the way is clear. Under a willow the camera used to sit inside the curtain of leaves (Engine 0.525,
  `World::set_leaf_clearance`, called through `camera::part_the_leaves`). Shadows keep all their leaves.
- **Shade is dark, no longer black:** bushes, trunks and hanging leaves under trees were pitch black holes. The game's
  strong contrast left nothing of the darkest tones; it has a soft foot now, as film has. Middle and bright tones stay as
  they were (Engine 0.526).
- The finder of hanging things leaves shoals of fish and glow jellies out.

## 0.873 (2026-12-24)

- The plaques of the Dark Galleries are easier to read: darker ink on paper that no longer glares under its lamp.
- A thin brass line at the edge of three of the gallery floors no longer flickers.

## 0.872 (2026-12-24)

- The great whales pass nearer to the beach: as near as the sea is deep enough for them, instead of anywhere up to
  420 m out.
- Their breath and splashes no longer glow white under a grey sky.

## 0.871 (2026-12-24)

- **The Dark Galleries.** Four round floors now lie under the Grand Athenaeum in Cinderwick, down the stairs on the left as you
  come in. All 32 dungeons hang there, eight to a floor and the most dangerous at the bottom, each with a painting, its levels
  and a short history. A long pendulum swings down the middle over a brass compass on the deepest floor.
- **The dungeonometer.** Tivik has a small errand from level 2: "A Needle for the Dark". It leaves you with a tool that has a
  slot of its own beside the home stone. Stand before a picture and click it, and a doorway opens to that dungeon's entrance.
  It stays open for three minutes, both ways, for you and your friends. It needs no rest, but holds one doorway at a time.
- Ask Tivik about any of the four floors, and companions will follow you down.
- **The last picture leaks.** The painting of the Sky-Roost, the deepest of all, does not hold what it shows: snow lies
  under its frame, ice grows out of it and a little of the dragon's gold has rolled out. Tivik's errand begins with it, and
  when you set the needles by the brass compass, it blows a gust of snow into the gallery for everyone there.

## 0.870 (2026-12-24)

- A moon night finds a glade for its flowers more often: it may open up to 380 m from the player instead of 260 m. The
  new war camps had taken many of the nearer places.

## 0.869 (2026-12-24)

- **A server without a terminal:** double-click `start-server.bat`. A window opens in which you name the server, choose
  how hard the fights are, how many monsters roam and how fast everyone levels, and press Start. It shows who is playing
  and remembers your choices. It needs Python, and tells you where to get it when it is missing.
- The standalone server takes the difficulty and the monster density: `solvane-server --difficulty hard --monsters high`.
- `start.bat` starts the game as it is while a server from the same folder is running, instead of failing to rebuild it.

## 0.868 (2026-12-24)

- The starfall warden comes with the fallen star. It stood there before the star had come down.
- No star falls on farmland any more.
- An event that ends while its guardians are still on their way no longer comes back.

## 0.867 (2026-12-24)

The war fronts are wars now: chains of battlefields one can level along, from 2 to 20.

- **The Downs War** (levels 2 to 10): the Valenport yeomanry and the Cliff-Bandits fight over the Suncoast Downs south
  of Millwright's Crossing, on the Hurdle Field, at the Thorn Hedge and at the Broken Wheel. Grib Wrench and Sen Soot in
  Cinderwick send newcomers there.
- **The Korrath War** (levels 5 to 20): the Korrath Line got four neighbours, from the Cracked Wells in the Red Crags to
  the Long Grave out on the steppe. Each battlefield has ground of its own: wells, goat pens, thorn hedges, bones.
- **The country between belongs to the war:** 91 pickets, lookout towers, clashes, burnt wagon trains and graves lie round
  the battlefields and along the way from one to the next.
- **It hangs together:** ground won on one battlefield helps your side on the next, and whoever you fight for counts on
  the whole war. Fourteen captains give work for every day, set you on the enemy's champion and send you on when you
  have outgrown their field.
- The gauge shows each side's own colour and the levels of the field, and the world map draws every camp.
- The Korrath Line lies north of the Shattered Pillar, not south of it, as 0.856 said.
- Reeds no longer grow out of the muddy ruts of towns and camps that stand far from any water.
- A gnoll patrol in the gorge of the Gnollcrag Warrens stands on the ground again.

## 0.866 (2026-12-24)

- The standalone server has the XP multiplier too: `solvane-server --xp 1.5`, with the same five steps as the drum on the
  title screen (0.2, 0.6, 1, 1.5 or 2; 1 if left out). It counts for everyone who joins, whatever their own drum says.

## 0.865 (2026-12-24)

- For testing: the event demo waits until an event has begun, and looks at a moon night's flowers once they are open.
  The event survey names, for each starting place, which events find room near it.

## 0.864 (2026-12-24)

- **How fast you level is yours to set**, on a little brass drum left of the monster-density lever on the title screen: ×0.2,
  ×0.6, ×1, ×1.5 or ×2. Click the figure above or below, turn the mouse wheel over it, or drag it round. It counts for kills,
  quests and discoveries, for everyone in the worlds you host, and quests promise what they will really pay.

## 0.863 (2026-12-24)

You can see what a mob is armed with, and that weapon is in its loot.

- **Real weapons in their hands:** gnolls, goblins, skeletons, giants, bandits and guards hold the game's own weapons
  instead of one moulded to the model. Some have none and fight with fists and claws.
- **What it holds, it leaves:** the very weapon you saw lies on its body, for everyone who earned the kill.
- **Worn weapons:** a new quality below Common, so weapons drop often from the first level: a Rusty Short Sword early on,
  a Notched Steel one later, and so on with each metal. They hit a little softer and sell for next to nothing.
- Now and then one carries a proper find. Veterans and bosses never carry worn ones.

## 0.862 (2026-12-24)

- Animals, monsters, guards, pets and companions stand on the ground on the rim of a bank. They hung up to a hand's breadth over it. Finding the ground for them costs a seventh of what it did.
- A table mountain between two regions is of one rock from end to end. White chalk patches showed between its black basalt blocks.
- Loose granite blocks and slabs have flat broken faces, chipped edges, ledges and slanted tops. They looked like smooth loaves.
- Fen sedge grows out of mossy cushions instead of smooth green discs. Yarrow is a cushion of small white florets, and poppies are round with four petals.
- The two guards of the Gnollcrag cistern no longer brush the rock on their round.
- Strewing the dungeon floors while the game loads takes about a third of the time.
- The travel list of the cheat menu reaches the three bosses on the sea bed off Cinderwick. It refused them as under water.

## 0.861 (2026-12-24)

- **The Kettle**, the geyser of Sulfur Basin: no snow lies on its hot terraces, nothing grows through them, and bare
  scalded earth runs out round their foot. Its water is as bright as the hour: white against the noon sky, no longer a
  glowing pillar at dusk and at night.
- **Solkara's sundial:** no bush or fern grows on its paving, so the shadow can be read all the way.
- A test run that tours places with the camera is left alone by hostile guards.

## 0.860 (2026-12-24)

Our own creatures stand, walk and run better, again by one system for all of them.

- **On two legs:** a motion-captured stance, walk and run that fit what the hands hold. They look about while they wait,
  and stand on guard in a fight, where some shout or beat their chest.
- **All others** do things as they stand: a dog sniffs the ground, a spider drums its feet, a serpent sways.
- **Steps fit the ground:** a large creature's feet no longer slide, since its steps go by the length of its legs.
- With Engine 0.524. A shield stays on its arm, and a hunched gnoll no longer folds over when it strikes or runs.

## 0.859 (2026-12-24)

- The game no longer stops with an error when the white stag turns to someone near it (since 0.855).
- The great migration raises no dust while it rains, its dust is paler, and the lighter cattle are brown instead of orange.

## 0.858 (2026-12-24)

Our own creatures move with weight now. One system does it for all of them, so a new creature gets it too.

- **Attacks:** what walks on two legs strikes with motion-captured blows that fit the weapon in its hands. Beasts, spiders,
  serpents, ghosts and slimes each share several attacks, such as bite, claw, pounce, sting or slam, and never use the same
  one twice in a row.
- **Hits:** a creature recoils away from the side a blow came from.
- **Deaths:** a body falls by its own weight, away from the blow that killed it, and only once that blow has landed.
- **Movement:** they lean into turns, brake, breathe and look about. Tails, ears and weapons swing after.
- With Engine 0.522, which also brings more broken rock, rounder poppies and grass tussocks on moss.

## 0.857 (2026-12-24)

The world events put right.

- Every world event began with a falling star that struck the ground with a boom, dust and flying clods. Only the fallen
  star does now.
- The chest of pearls in the cave of the lowest tide and the petals of a moon night were missing until a save was
  loaded. They are there from the start.
- An event picked in the cheat menu takes the place of one that is under way. When no place for it lies near you, the
  menu says what it needs, and it comes once you are near such a place.
- The great migration, the white stag and the moon night were rare guests in the real game: their search shunned every
  camp and pocket near a player, and gave up at gullies. Now the herd and the stag pass between camps and go round
  banks, and a glade opens farther out where there is no room close by. Of 30 spots with all camps in place the herd
  finds a way from 17 (it was 6).

## 0.856 (2026-12-24)

The first war front, and more fights on the way (#948).

- **The Korrath Line:** north of the Shattered Pillar on the Eastern Bloodsteppe the Iron Tusk and the Blood-Fang fight
  day and night (level 14 to 17). Fresh soldiers march out of both camps in waves, and the line moves back and forth.
- **You can take a side, if it takes you.** The Iron Tusk want nobody their clans despise, and the Blood-Fang nobody the
  clans like. So orcs and goblins stand with the Iron Tusk, humans, elves, dwarves, halflings and sylvan with the
  Blood-Fang, and drakeborn, giantkin and umbral can choose. Your standing decides, so it can change. A side that would
  have you lets you walk through. Strike the other one and it fights beside you for ten minutes, while the first hunts
  you. Every soldier you help bring down pushes the line, and once it stands at their gate their champion can be
  reached. When he falls, his side stays in camp for a few minutes.
- **Two camps:** the Iron Tusk behind a ring of stakes with a watchtower and a great drum, the Blood-Fang behind wrecked
  carts and thorn. Their smoke and the drums carry far. Between them lie broken carts, spears and shields.
- **A captain in each camp** has work every day and one hunt for the enemy's champion. Tivik tells the story of the line.
- **On the map** crossed axes show where the line stands. Close to it, a gauge under the minimap shows who is winning.
- **Skirmishes elsewhere:** in seven regions you now come across two bands already fighting, where there used to be a
  handful of planned clashes in the whole world (about 90 places): yeomen and Cliff-Bandits, wardens and rangers against
  Redjaws, militia and wardens against the Red-Briar, Iron Tusk and Blood-Fang, Dawnwardens and the dead of House Vane.
- **Co-op:** a fighter coming into a guest's sight no longer makes the others on that guest's screen forget whom they
  are fighting.

## 0.855 (2026-12-24)

Six more world events. As with the star there is at most one a day, told by a sound and a mark on the map, and nothing is
lost by leaving one alone. Each has its button in the cheat menu, World page.

- **Lowest tide:** the sea draws back from one of seven wild beaches for about half an hour and bares its bed: an old
  ship on her side and a low cave with a chest of pearls, kept by two crabs. Harbours keep their water.
- **Great migration:** 210 aurochs, calves and wild horses cross the open country, grazing as they go, with a pack of
  hunters resting beside their way. They step aside for whoever walks among them.
- **Moon night:** when Vespera and the Pale Crown stand together, about every ninth night, a glade of glowing moonflowers
  opens near you and all wonders shine brighter until dawn.
- **White stag:** it waits, runs on a little when you come near and waits again. Whoever follows it to the end finds an
  old hoard. The map shows the stag, never the hoard.
- **Whale passage:** five great whales swim past the coast, breathe, dive and now and then leap.
- **Merchant ship:** the *Magpie* from the far shore anchors off a beach near a harbour town for about 25 minutes. Her
  captain sells rare and exquisite pieces from a stall on the sand that no other vendor has.
- The moons no longer jump back at midnight.

## 0.854 (2026-12-24)

Eight things to look at in cities and on the land, two to ride on and one to strike.

- **Cinderwick** has a steam clock on the market. Its four faces show the hour of the world, its works turn behind
  glass, and on the hour its whistles blow steam.
- **Khaz-Dûrn** has the Indoor Seam, an ore mine broken into the side of the great hall: red and gold seams, three
  timber galleries, a winding wheel, a stamp mill and ore carts that run on their rails.
- **Brambleford** has a merry-go-round on the green, with a goose, a pig, a snail, a hare, a trout and a pony.
  Step on and it carries you round.
- **Wayfarer's Rest** has a goblin balloon on a rope. Step into the basket and wait: it goes up twenty-six metres,
  stays for a look round and comes down again.
- **Grom-Vash** has a war gong at the edge of the fighting ring. Pull the ram and the whole party hears it. It can be
  struck again when it is still.
- **Solkara** has a great sundial on the sun terrace. The shadow of its fin falls on the mark of the hour.
- **Sulfur Basin** has the Kettle, a geyser with coloured terraces. It boils over every three and a half minutes, and a
  timber stand is there to watch from.
- **The White Griffin**, a hundred and forty metres long, is cut into the chalk of a hill above the King's Causeway on
  the Suncoast Downs.
- Tivik knows all eight, and they are in the histories of their places.

## 0.853 (2026-12-24)

- The Mist Ferry Cellars: the roof of the Fare House lies a metre lower. The Valen's new bed above it had left too
  little rock over the room.

## 0.852 (2026-12-24)

Rivers and brooks.

- **Rivers change along their course.** The Valen is 13 to 47 m wide and one to five metres deep: pools, riffles,
  gravel on the inside of a bend, islands in the broad reaches. On a hillside a river cuts into the hill now; it
  stood behind a dam. By bridges, roads, towns and placed things the channel stays as it was.
- **Brooks:** 67 of them, 46 km in all, two to five metres wide. They lie where rain gathers on the land and run to a
  river, a lake or the sea, with steps and pools where it is steep and fords where a road crosses. They are on the map.
- **Things along the water:** cobbles, boulders, shingle, driftwood, rushes and ferns.
- **The water runs** (Engine 0.520): ripples and tongues along the current, standing waves, foam in streaks where it
  breaks, a dark wet bed. It is amber over gravel and olive in the pools; the swimming-pool blue is gone. The current
  is there from the first moment. River beds have a natural roughness, so the lower Valen is calm and only steep water foams.

## 0.851 (2026-12-24)

Gentle world events, and the first one: the fallen star.

- On some evenings a star streaks across the sky and comes down somewhere wild, 400 to 900 m from a player. It leaves
  a real crater with a glowing blade of star metal in it, treasure for the level of the land, and a starfall warden
  standing guard. A sound and a small mark on the map tell of it, nothing else.
- There is at most one event a day, and many days have none. Nothing is lost by leaving one alone, and none comes near a
  town, a road or a camp. After 25 minutes the star is gone. The last six craters stay in the land, also after a reload.
- In co-op everyone sees the same star at the same moment.
- To try it: cheat menu, World page, "Fallen star".
- Engine 0.518: land can change while the game runs.

## 0.850 (2026-12-24)

- Nothing in a dungeon hangs over a sloping floor any more. Lamps, braziers and other things were set by the height under their middle alone, so on a slope their lower edge stood in the air (266 of them in 30 dungeons). Each model's foot is measured now (`tools/prop_feet.py`), and the thing is let into the slope by it.
- Loose stones by a dungeon's mouth lie on the ground.
- The chains of the king's ward and the light shafts of Ur-Korrath end at the roof as it is drawn.
- No ferns, twigs or leaves float over the Sheared Spire's torn hall and other places where a dungeon opens the land.
- The big cog wheels of the Mill-Race no longer shimmer while they turn.
- Rock laid open round a tunnel's mouth shows the tunnel's own stone, not the meadow or the field above it.
- Bushes and dense tufts in the shade are dark green, not pitch black.
- The broken capitals lying about in ruins are solid stone. Their model was hollow, and one looked into a black hole.
- The lily pads of the caravan grotto float on the spring. They lay on its bank.
- Engine 0.517.

## 0.849 (2026-12-24)

The big bridge at Cinderwick is broken in the middle and mended in goblin iron.

- Three arches of the Concord Span are gone. Their piers stand as stumps in the surf, and an iron bow of 160 m
  carries a plank road over the gap, with a toll board, hanging sheds, a winch and fitters' names on the rail.
- A gate in the eastern parapet leads down to the fitters' gallery under the road: canyon drakes and their nest
  with Rattlegut, thieves at the old winch, and a chest behind it. Farther south a ship's mast lies across the
  parapet, with harpies.
- On Concord Rise is the fitters' yard: spare ribs, a derrick and the small arch the gangs built first.
- Mili Tongs at the smithy has a new job, Forty Rivets, from level 4.

## 0.848 (2026-12-24)

- Water really falls into the last pool of the Mill-Race and from the spout of the Ash-Well Cisterns: it breaks up on
  the way down, foams where it lands and hangs in the air as mist. Before it was a flat white sheet.
- Foam on water under the ground is lit by lamps and torches (Engine 0.516). It was black in every cave.

## 0.847 (2026-12-24)

Visual faults in and round the dungeons.

- **The Sheared Spire:** the walls of both towers no longer flicker (1386 spots in the running game, 2 now).
  The Third Man's crawlway came out of the ground beside the fallen tower, a hole in the land. It goes down
  inside the tower first now, and his camp lies deeper.
  The ribs on the walls inside the fallen tower stopped two metres above the floor and reach it now.
- **The Sundered Coast's cliffs** are sharp from close by. Their rock was laid 20 m wide and looked smeared.
- **Altars:** keys lie on the slab instead of hanging over it, and notes, ledgers and orders are written
  pages instead of a brass key.
- **The stone frame of every gate** in dungeons and delves had its lintel in one plane with its posts and
  flickered. It lies on them now and stands a little proud. The buried ship's rail no longer flickers either.
- **Nothing stands in an altar or a chest** any more: sixteen props and four creatures did, by up to a metre.
- **Ground and wall textures without a cut in their sides:** the tool that makes our pictures repeat left a short
  straight cut halfway along each side (a white band ending in mid-air on the basalt cliffs, half a slate, half a patch
  of lichen). The tool is repaired and 66 textures are remade.
- **Nineteen wall and floor textures** (spire, ship's deck, harbour timber, boiler plates, crypts, salt and others)
  had boards, bars and courses cut apart where the picture repeats. Remade from their photographs, the lines meet.
  The Undercroft's and Ur-Korrath's walls, mosaics and paving and the cellar flags are laid straight; they were laid in
  turned patches that broke their courses.
- **Dungeon entrances on low land** have no hump of earth before the door.
- For builders: `tools/texture_maps.py --meet` for photographs whose long lines meet across the edge.
  `nothing_stands_in_an_altar_or_a_chest`, `no_fitted_masonry_flickers` and
  `no_face_of_a_shell_flickers` (slow) find such
  faults, and a ground texture laid wider than 10 m is refused when the data loads.

## 0.846 (2026-12-24)

- The game no longer stops near the mouth of a dungeon whose stone comes after the 128 sets the land can be painted
  with. With all fifteen new delves there are more; the caves' own rock lies round those mouths.

## 0.845 (2026-12-24)

- Seven new delves, each 10 to 20 minutes long, with a stone and rooms no other place has, one key, one short way
  out and one thing worth going for. All are in the Gate under dungeons:
  - **Redstinger's Hollows** (level 7 to 10), a dry scorpion burrow under Red-Scrub Flats, where the
    desert runs down into the Mica Well through a hole in the roof. Old Mother Barb lives at the bottom.
  - **The Caravan Pool Grotto** (17 to 21) under the Nomad Oasis: honey-coloured travertine and
    a deep blue spring with fish in it, held by Urgha Seventh-Cup and her lionesses.
  - **Sunken Vane's Crossing** (18 to 22): the street the fen swallowed, half-timbered fronts over wet lanes and a
    chapel up to its roof in black water, where Reeve Hollis still calls the roll.
  - **The Drowning Sink** (20 to 24): a sinkhole through beds of mud and bog oak down to a dome under the mere, full
    of jellies. Grendis Mudmother keeps the boats.
  - **The Pyre-Field Catacombs** (26 to 30) under Birchbury's burned chapel: shelves of the dead in smoked plaster, and
    a nave whose floor fell in. Sexton Grieve sweeps the ash.
  - **The Star-Circle Barrow** (28 to 32): a ring of great stones under the hill, half of it honey, half of it rot, and
    Ansgar Hollow-Heart in the middle.
  - **Mirelle's Flooded Dig** (42 to 46): Lady Mirelle's trench in the shore, down to a Concord hall with a sea gate in
    mosaic. Foreman Two Hundred and Eleven still has his orders.
- Redstinger and Scarmane still hunt above ground.
- Dungeon yards in dry lands have the red or pale earth of their region. They had grey mud and reeds.
- A dungeon's stone can be dry: no puddles in a desert burrow (`damp` on a lining).
- `tools/texture_maps.py --overlap` makes a wall with beds or courses tile without shifting them.

## 0.844 (2026-12-24)

The sea leaves something on the beaches.

- Every beach of pale sand or gravel has two tide lines that follow the bends of the sand: a thick,
  broken line of weed with shells, pebbles and sticks where the last high water stood, and an older,
  thinner one above it with driftwood and ship's timbers.
- Salvage Beach has the ribs of two old hulls, a bower anchor, a broken punt and a heap of salvage.

## 0.843 (2026-12-24)

- Eight new small dungeons in Veridia, each built of a stone of its own, in rooms no other place has, with its own
  creatures, bosses, finds, errands and history. Tivik knows them all.
  - The Ash-Well Cisterns (5 to 9): a round well open to the sky, with horses carved below the waterline.
  - The Mill-Race (5 to 8): a great wheel that still turns in its pit, under a mill that burnt.
  - Barrow-Hill (6 to 9): a street of black oak houses for the dead, lit by green flames.
  - The Sea-Cliff Roosts (7 to 10): caves with windows in a white cliff over the sea, a nest on every ledge.
  - Split-Tooth Ravine (9 to 12): a cleft roofed with fallen pines and webs.
  - The Griffin Shelf (11 to 14): nests on ledges up the outside of a crag.
  - The Mist Ferry Cellars (13 to 16): cellars roofed with whole ferries turned over, and a landing in the mist.
  - The Crocodile Bend Sinkhole (14 to 18): willow roots hanging through a hole into green water.

## 0.842 (2026-12-24)

- Creatures that cast now show it. Wraiths and banshees lift both arms, skeletons and goblins hold
  their blade high with the free hand open, shamans raise the staff, nagas and harpies spread hands
  and wings, drakes draw the head back, stone and fire elementals raise their fists. They hold that
  pose for as long as the cast takes and let go when the spell does. Before, every spell looked like
  a plain blow at the end of the cast.
- A model file listed under `casters` in `data/looks/creatures.json` gives the pose to every
  creature and boss that wears it (27 files, AssetGenerator PR 307).

## 0.841 (2026-12-24)

Trees, bushes, ferns, hedges and grass look like real plants (Engine 0.515).

- **Leaves, needles and bark** are made from pictures with relief: 30 kinds of twig, 12 kinds of bark. An
  oak's "leaf" was one huge drawn shape before.
- **Trunks** spread into roots at the foot, with moss where the wood is damp.
- **Distant trees** are masses of leaves with ragged edges, no longer smooth green balls.
- **Ferns** are bracken, willows hang as strands of single leaves, and grass has finer blades that arch over.
- **Hedges** have leaves inside too: from close by one saw smooth green between the twigs.
- For builders: before and after of real places in `calibration/foliage_quality`.

## 0.840 (2026-12-24)

The Vault of the Pale Conclave has bosses of its own, and the scholars' camp above it has people (#929).

- **Arch-Librarian Seraphine**, **Magister Malveron** and the **Star-Ash Titan** have bodies, moves and
  portraits of their own. Seraphine and Malveron hover above the floor. They raise their arms for as long
  as a cast lasts and bring them down as it goes off. Before, they were a recoloured banshee, skeleton
  and earth elemental.
- **Astral sphinxes** guard the star stair in the Index and the Meridian. The rare Silent Meridian is
  a golden one.
- **The Scholars' Cliff Camp** has three people: Ilse Quill gives the two errands about the second sky,
  Bram Ledger sells supplies and Odile Marrow brings back gravestones. Ysolde Varre in Valenport tells
  you where they camp.
- Six entries for the Vault at the GM's Gate. The entries for the Silver Sovereign and the Sheared Spire work:
  they answered that the place has no mouth or lies out at sea.
- The creatures in the Silver Sovereign's stokehole no longer stand against its pillars.

## 0.839 (2026-12-24)

- Dungeon floors: every stone has things of its own lying about on it, in heaps with bare floor between them. Ore and
  planks in the Copper Lode, rose salt in Saltwick, roots and mushrooms among the great roots, bricks in the brick
  wings, slag and scrap in the forges, charcoal and skulls in the ash crypts, shells by the water. Before, the same
  loose bones lay everywhere. 13 new models (`game/assets/props/litter/`), by lining in `data/looks/dungeons/strewn.json`.
- The Emberweb Rift is one rock throughout: no more of the cliff's orange banded rock inside rooms with a stone of
  their own (Engine 0.513).

## 0.838 (2026-12-23)

The reef tunnels are broken rock inside, and the burnt coast has a black beach.

- The tunnels under the reefs have walls of jointed blocks in courses and slabs hanging from the roof. They were smooth pipes.
- The beaches of the Ashen Marches are black volcanic cinders. They were the floor of the ash woods, with twigs and mushrooms lying down into the waves.

## 0.837 (2026-12-24)

Things that grow and lie outdoors stand on the ground.

- Ferns, stones, logs, hedges and props on the rims of banks no longer hang in the air (up to 1.45 m at the drake nest).
  They were set on the calculated ground, which on a rim lies above the ground as it is drawn and walked on.
- The slow checks for hanging things now compare with the drawn ground too. Before, they could not see this fault.
- The look sweep can visit three spots of open land in every region (`SOLVANE_LOOK=wild`), and a
  misspelt place name stops it at once.
- A pet that follows you walks on the drawn ground as well.
- Blocks of the ruined towers over the dungeons and drill marks in the quarry were built inside out, so one saw
  through their fronts. A turned box now always faces outward, however its axes are given.

## 0.836 (2026-12-24)

Cinderwick, seen with a new player's eyes (#925).

- The Brass Quays are no longer bare: groups of goods stand down their middle, each one trade's
  (salvage, ship's stores, foundry fuel, scrap, cloth), with room for a cart on both sides.
- The Drowned Teeth beside the Concord span are broken rock: tilted slabs with snapped tops and
  reefs at their feet, solid to swimmers. They were smooth cones.
- No bush grows in the road at the foot of the Concord span.
- `concord_span` shoots the bridge alone in a minute, without the game (`calibration/concord_span`).

## 0.835 (2026-12-23)

- Vael Root: where a row of houses ends, the side wall wears the same carved timber, leaves and
  window frames as the fronts. It was a plain yellow wall.
- Kraghold and other towns of rough stone: the walled-up arches are grey dressed stone. They were
  bright orange plaster (Engine 0.511).

## 0.834 (2026-12-23)

The Sky-Roost and the Hall of the Frost-Thane have a dragon and giants of their own (#917).

- **An elder dragon** for Vaelryx (pale silver), Kaelithra (storm blue), Aurelion Cinder-Wing (molten gold)
  and the green echo in the Shattered Fang, with a crown of horns, torn wings and scaled hide.
- **King Torvald**, **Jarlkona Skadi** and **the frost giants** have models of their own; Hrungnir and the
  obsidian giants are the dark ones. They wore recoloured hill giants before. Eight new portraits.
- **Casts show.** These creatures draw breath or hold the weapon high for as long as a cast lasts, and let go
  as it lands. Vaelryx beats its wings in the air while the wind carries it. Any model can do this: name the
  clips under `casting` and `aloft` in `data/looks/creatures.json`.
- Skadi waits in front of the high table, no longer with her head in a hanging dragon skull, and the skulls
  hang above the giants' heads.
- For builders: the dungeon viewer puts creatures in their rooms (`GNOLL_MOBS`), the bestiary shows casts and flight.
## 0.833 (2026-12-23)

The underground of the Thornwall Estate is open (levels 15 to 20, #481).

- **Two ways lead down:** the grate in the kitchen garden, and the dry well by the fountain, which opens from its rungs below and is the way back.
- **Ten rooms on three levels:** the wine cellar with tuns taller than a man, the butler's bottle store, the smugglers' landing on black water, a prison of two tiers round a chained post, the larder the briar broke into, the foot of the well, the family crypt, the ossuary, and the heart of the briar under the orangery.
- **Lady Maribel Thornwall** waits before the heart, and the Gardener in the orangery above it. Four rare named servants, each with an item of their own, and 15 camps of one or two creatures, spaced for a player alone.
- **Three quests** from Hester Fenn at Wayfarer's Rest, seven caches and four things to read. Tivik knows the story.
- The burnt-out servants' range is furnished: a table laid for the last dinner, the bells of the house, iron beds.
- Gnollcrag: the watch at the shaft's bottom no longer starts inside the rock. The Vault's wandering reflections start on level floor.

## 0.832 (2026-12-23)

The game starts again (it stopped while loading since 0.829).

- The new dungeon stones and the new town paving together needed 136 ground textures, and Engine allowed 128.
  Engine 0.509 holds 224, so the dungeons still to come have room for stone of their own.
- A fast test lays the stone of every dungeon at once, as the game does, and fails when there is too much.

## 0.831 (2026-12-23)

Three rough edges of a new player's first minutes (#902).

- The view opens only when your own body and the people near you are drawn. Before, a slow PC could show
  a staff in nobody's hand for a moment (Engine 0.507).
- The defeat window stands before a darkened world, so names and the town's title no longer run through its words.
- While you lie defeated, nothing around you offers to talk, open or be inspected.

## 0.830 (2026-12-23)

Streets, markets and washing lines of the towns (#880, engine 0.505).

- Towns are paved in the stone of their land: grey granite in the mountains and fjords, dark basalt in the volcanic lands, mossy slabs in the forests and jungles, pale polygonal slabs in Sylvaris. Before, one cream paving served 18 regions, with stones cut in half.
- The cream paving that stays, and Valenport's, is made of whole stones.
- Awnings, sacks, bedding and temple banners are woven canvas, baskets are wicker, and carrots, cabbages, pears and other goods have shapes of their own.
- Washing hangs in folds from pegs, shirts among it.
- The earth along house walls and in unpaved lanes is red only where the land is, and brown soil elsewhere.
- Snow no longer turns roses, window boxes and weeds at the houses into white blobs.

## 0.829 (2026-12-23)

Every dungeon, delve and hollow has its own stone, rooms and light (#901).

- Six delves and twelve hollows each have a stone, a way of building and a mix of rooms of their own: brick cellars, salt domes, clefts of copper ore, lancet passages under bells, basalt columns, root galleries. The twelve hollows each have their own lamps and air.
- The wings of the Hollow Sun, the Root Maw, Bel-Khaz, the Shattered Fang, the Underways and the Under-Vaults are built and lined differently from each other, so one can tell where one is.
- Twelve new wall and floor stones, and a tint for each place on top (Engine 0.501). Loose stones take the colour of the room they lie in.
- A wing in a dungeon's file can say how it is built and lined (`build`, `lining`); rooms of one stone share their boxes, so all places together use well under the 256 there are.
- Ramps, a pool, patrols and roofs were fitted to the new rooms. Patrols in Gnollcrag and Bel-Khaz no longer brush the rock.

## 0.828 (2026-12-23)

The beaches have real waves, and the sea is livelier under water (#907).

- **Waves:** rows of waves roll in on every open coast, break into whitewater and run up the sand, which stays dark where it was wet. Harbours, creeks and lakes stay calm. A swimmer rides the waves.
- **Beaches:** pale sand in the warm south, and shingle, ash or silt on the cold, burnt and fen coasts. The shoreline bends in bays and bars, with beach grass at its top. Grass, forest litter and Valenport's wheat no longer reach the water. Rocks off the coast are bare, stepped rock.
- **Under water:** sunbeams, drifting specks and a moving surface overhead. Corals, kelp and reef rock have textures of their own, reefs have broken ledges, and kelp and sea grass swing with the waves.
- The shallows at Salvage Beach no longer glow orange, and no white line runs along the horizon.
- Engine 0.508.

## 0.827 (2026-12-23)

Visual sweep: clothes on moving bodies (Engine 0.506).

- A belt lies over the clothes under it. It had sunk into thick tunics.
- Trousers hardly come through the tunics of bandits, guards and orcs in their fighting stance any more, and one no longer sees through the arm at the arm holes of bare-armed orcs.
- Long hair falls down the back over a shoulder cape instead of through it.
- Mobs with a shoulder cape wear no big shoulder plates and mobs in robes no bracers, the new ones of the Quarry of Ur-Korrath included. These pieces went through each other.
- No small square shadow lies beside each boot any more.
- Every humanoid mob has a limit of its own for how much its clothes may come through each other, counted in the clips it really moves in (`game/mob-clipping-baseline.json`, a slow check on request). The players' limits are lower, but for two that went up by a single point.

What Engine 0.497 brought, told late:

- The willows of the marsh have rounded crowns that part into tresses, with shade between them. They had stood there as flat green curtains.
- The swamp cypresses of the sunken village hang full of moss. It had come apart into tufts that floated round the crowns.
- Flower pots before a house stand on the ground on a slope. In Sylvaris some hung on the wall.
- The look sweep no longer takes a waterfall's own see-through layers for flicker.

## 0.826 (2026-12-23)

Two new dungeons on the Sundered Coast (#905).

- **The Wreck of the *Silver Sovereign*** (34 to 40): a galleon rammed into a reef south of Valenport.
  In under her figurehead, through the forepeak and a gun deck with sea light in its ports, down to a
  flooded hold full of silver, across a sunken Korrathi bath the hull broke into, and through a
  captain's cabin that stands on its head. Under her keel lies black water with the wrong stars.
  Bosses: Mother of the Arch, Bosun Hale Grey-Lung and Captain Aurel Severin.
- **The Sheared Spire** (38 to 44): a way-tower cut through on the night the Moon broke, seen from far
  along the coast. The half that fell lies on its side, and one walks along its walls to the half that
  still stands: halls round a shaft of violet light, tables on the ceiling, and the open cut on top.
  Bosses: Keeper-Prime Ostra, the Third Man (off the main way) and the Unmoored Core.
- Each has walls, floors, props and room shapes of its own, a way in that no other dungeon has,
  its own monsters and named items, two wonders and a history in Tivik's books.

## 0.825 (2026-12-23)

Two new full dungeons: the Undercroft Cisterns and the Quarry of Ur-Korrath (#904, engine 0.502).

- The Undercroft Cisterns lie under Valenport, for levels 5 to 13: drains, a columned cistern crossed by a boardwalk, a drowned street with its house fronts, old baths, a smugglers' wharf with moored boats, bone galleries, and the flooded tomb of King Aurel the Fourth.
- The Quarry of Ur-Korrath is an open pit in the south, for levels 18 to 24: four benches of red stone with haul roads and cranes, pillared galleries lit by shafts from the steppe, and at the bottom the Grey Court, where the last work gang stands turned to stone.
- Both have their own stone, their own rooms, their own bosses with loot of their own, nine quests, and histories Tivik can tell.
- New for every dungeon: open pits, daylight that shows in the dust under a hole in the roof, cold blue flames, boats that float, and water with a look of its own.

## 0.824 (2026-12-23)

Small repairs around the two new dungeons.

- No loose stones hang in the air where a dungeon cuts the land away. The land's own pebbles were laid at the height it had before the cut, at every cave mouth in the world.
- Stones on a dungeon's floor are broken from the room they lie in: the Sky-Roost's hoard no longer has ice-white stones in the gold.
- The dragon nests lie in beds of branches and no longer seem to hover.

## 0.823 (2026-12-23)

The Hall of the Frost-Thane and the Sky-Roost of Vaelryx are full dungeons (#903). Before, each was six bare rooms.

- **The Hall of the Frost-Thane (48-58)** is built for giants, in rimed black basalt: a gate under a dragon's skull, a wall walk under the open sky with three bastions, a mead hall with tables you can walk under, barracks, a foundry with a giant's rune anvil and a vault, the Oath Table and the throne. Three ways lead through it: over the wall, through the works, or by the thralls' low passages. The forge floor heats up in turns: stand off the glowing iron.
- **The Sky-Roost of Vaelryx (52-60)** climbs through blue glacier ice: a shed dragon skin you walk through, an aerie over the sea, two bridges of rock between crags under the open sky, a cave of eggs, and a hall where a warm and a cold wind meet. From there one way goes down to a hoard with a treasure ship in it, one to a gallery of giants turned to stone, one up to the crater. The three dragons can be fought in any order.
- Each has walls and floors of its own, twelve rooms of twelve kinds, its own creatures, six rare named ones with an item each, eight caches, marks to read, and a shorter way back that opens from inside.
- Dungeons can now have rooms and ways under the open sky (`open_air`), and props can hang and lean.
- Trodden ground in snowy regions is trodden snow, no longer brown earth.

## 0.822 (2026-12-23)

The Vault of the Pale Conclave is a whole dungeon now (levels 42 to 52, #387).

- The drowned academy has twelve rooms of its own: a seawall with a gate of standing water, the round index hall, the long nave of broken mirrors, the flooded stacks, the scriptorium, the conservatory with lightning between its pylons, the glass gallery along the meridian, and the astrolabe dome. Behind the panes lies the sea, with shoals and something very large.
- 20 groups of creatures stand on the new floors. Six rare hunts, from level 44 to 51, each carry an item of their own.
- Eight caches and three clues lie on the way. A winch near the bottom opens a barred way straight back up to the entrance hall.
- The stones are marble, silver and old oak that no other dungeon uses. Floors are wet where the sea seeps in, and the library's pages lie where the water dropped them.

## 0.821 (2026-12-23)

A new player's first minutes, played through and smoothed (#902).

- **Creation:** a die beside the name field rolls a name that fits the people. "Surprise me" rolls
  one too when the field is empty, and names start with a capital by themselves.
- **Ability tour:** every page has "Start playing" beside "Next", and the world behind the page is
  darker.
- **First talk:** people list the jobs you can take now or within three levels and count the rest.
  After "Take it" the page says where to go, and "On my way" closes it. Rissa names each of her
  services once.
- **First fight:** Boro offers Teeth of the Comb from level 1, so the first crab is about one minute
  away instead of two and a half.
- **First reward:** the pieces on offer show their picture, their rarity and what they do. After
  the hand-in "Wear it now" puts the new piece on.
- **Hint cards** stand under the quest list and no longer cover the person they speak of. The key
  in "F Talk to ..." is drawn as a key.
- **Town guards** at peace with you wear the townsfolk's name colour. Their names turn red when they
  turn on you.
- **First defeat:** below the level where graves begin, the window says that you keep your coin and
  experience.
- Long lines in the message log no longer run over the next one, and the limit that stopped 0.816
  on the way into the world is eight times higher (Engine 0.503).
- `SOLVANE_DEMO=newcomer` plays these minutes and takes a picture of each moment.

## 0.820 (2026-12-23)

The side walls of the towns are no longer blank (#880, engine 0.502).

- Where a row of houses ends, the wall that shows has windows with shutters and flower boxes, some walled up again, corner stones and iron wall anchors. In Sylvaris it has pointed arches and slim half columns.
- Temples have buttresses and a stone course under their high windows.
- Ivy between two windows grows as a bush, not as a straight green ribbon up to the roof.

## 0.819 (2026-12-23)

Halberds, spears, scythes and staves are carried like what they are (#879).

- Town guards, yeomen and players hold a long shaft upright beside them, standing, walking and running. Before, its lower end went through the body.
- Strikes and sweeps with a long shaft swing clear of the body, but for a moment at most in the widest ones.
- Hands close round the shaft of a staff.

## 0.818 (2026-12-23)

The game no longer stops on the way into the world (#902).

- After creating a character the game could end with "at most 64 custom materials". Since 0.811
  every dungeon with a fire in it registered its own copy of the one flame material when the world
  was entered, and together with the title room that used up Engine's limit.
- All caves now share one flame material, so new dungeons no longer bring that limit closer.

## 0.817 (2026-12-23)

Dungeons can be built in many ways (#901).

- A dungeon, delve or hollow now says how it is built: square halls, octagons, crosses, apses,
  clefts, rooms open to the sky, with flat, vaulted, pointed, gabled, stepped or domed roofs, low
  aisles behind piers and walkable ledges round a wall.
- Passages have eight sections, and the walls break as beds, basalt columns, ice, earth or
  dressed blocks. One room can have a stone of its own.
- No place uses this yet: today's dungeons stay exactly as they were. The new ones and the
  makeover of the old ones follow. How to: docs/dungeons/forms.md.

## 0.816 (2026-12-23)

High-tier armour has shapes of its own (#895).

- From item level 49 each kind of armour has its own helmet and shoulders: a winged sun helmet and rayed shoulders for plate, a shell for mail, a spined cap and wyrm-hide leaves with horns for leather, a peaked cowl and shoulders set with crystals for robes.
- Horns and crystals on a shoulder keep their shape on every people and in every stride.
- Ears lie flat under helmets and no longer show through their sides, and hair stays under every kind of helmet.
- The mail shirt has a clean hem. No scraps show between it and the plate knees any more.

## 0.815 (2026-12-23)

Ivy and plain walls in the towns (#880, engine 0.500).

- Ivy on a wall in the shade is green. From across the market in Sylvaris it was still almost black.
- Rain streaks on plain walls run in loose groups. Ruled from side to side they looked like corrugated metal.
- Walls inside houses darken evenly towards the ceiling, and no fireplace stands over a window.

## 0.814 (2026-12-23)

- Look among the reef gardens for little crabs, creeping starfish, scallop shells and spiral whelks.
- A shy octopus explores the sand around its jar. Swim close and it changes colour, releases ink and jets back into hiding. Wait for it to peek out.

## 0.813 (2026-12-23)

Kitchen gardens, woodpiles and old walls in the towns (#880, engine 0.498).

- Kitchen gardens grow real beans, cabbages and leeks in beds of dug earth. They were striped balls.
- Bunches of herbs hang leafy from the kitchen beams.
- Woodpiles are stacked from round and split logs.
- Plaster comes off old walls in one or two large stretches near the ground. The elves of Sylvaris keep their walls whole; the small patches there looked like black holes.
- Ivy stays green in the shade.
- Flower pots before a house on a slope stand on the ground, willows are round from every side, and moss beards are whole.

## 0.812 (2026-12-23)

- Swim between gardens of branching fans, sponges, ruffled plate corals and waving grass at Salvage Beach. Look for more growth around the wreck of the Free Rent.
- Coastal water keeps the colours of nearby fish and corals. Sunlight picks out streaks of sand and gravel across the sea floor.
- Reef caves have layered colonies on their shoulders and broken limestone at their feet. Pairs of buttonfish feed near both entrances in sunlit water.

## 0.811 (2026-12-23)

All dungeons polished (#881).

- Every dungeon, delve, hollow, sewer and cave has walls and floors in its own stone, with real relief: basalt and paving in Bel-Khaz, glacier ice for the Frost-Thane, rimed granite at the Sky Roost, roots in the Root Maw, serpent carving, drowned library blocks, sun-observatory brick, chalk and barrow stone.
- You can see the halls now. A faint light and mist in each place's own colour carries between the lamps, where there used to be plain black (Engine 0.493).
- Fourteen new lamps, one or two for each people who built a place: gas lamps, forge baskets, sun bowls, serpent torches, rune lanterns, storm crystals, glowcaps and more. Fires burn over real coals.
- The great set pieces are rebuilt: fluted pillars, round bronze rings, woollen banners with a sewn sun, cut crystals, broken fangs, and round, gnarled roots and toadstools in the Root Maw.
- Loose stones are broken blocks of the place's own rock in place of round pebbles.
- Groups of statues, crates, barrels, columns and cargo stand along the walls of the large halls. They keep clear of the ways through, the lamps and whoever lives there.
- The barrel and the crate are weathered wood. The Thornwall fountain and orangery no longer show small tears.

## 0.810 (2026-12-23)

Towns, houses and rooms polished (#880, engine 0.496).

- Walls, roofs and wood have new surfaces: 17 lifelike sets for plaster, cut stone, rubble, brick, oak, thatch, tiles, slate, iron and more, in every town.
- Windows have leaded panes in real frames, shutters and doors are made of planks with iron on them, and the grain of the wood follows each beam.
- Bare plaster walls have patches where the stone shows through. Arcades have real shop fronts with goods on display.
- Rooms have plank floors, panelled counters, made beds and iron-bound chests, and their shelves hold pots, cloth, books, bottles and sacks.
- Market stalls carry crates, sacks, herbs and shields, and taverns have tables outside.
- Climbing roses, window boxes and flower pots have real leaves and blossoms that move in the wind.
- Moss and lichen grow in patches on stone instead of polka dots.
- The shapes of a town take 25 to 35 % less video memory than before, its textures as much as before.

## 0.809 (2026-12-23)

Marsh trees, and the sweep of visual faults goes on (engine 0.495).

- The sickly oaks of the marsh have real, ragged crowns. They carried a few clusters that looked like giant maple leaves against the sky.
- Weeping willows hang in tassels, some in front and some behind in the shade, with slits and ragged ends. From a distance they stood there like green rock pillars.
- Moss beards no longer hang in the air beside distant trees.
- Surfaces in curved streets no longer flicker.
- The picture sweep lets a town come in at loading speed before it takes its pictures.

## 0.808 (2026-12-23)

- The scale-kin spear-guard falls with a foot on the ground. Its tail propped it up in the air halfway down.
- The cave cricket lunges when it bites. Before, it only nodded.

## 0.807 (2026-12-23)

All open land polished (#883).

- The 17 newer regions each have their own ground, trees, air and water colour, after concept pictures (`calibration/regions/concepts`): fir and spruce woods in the north, a golden canopy over Vael-Root, palms and acacias in the south, black rock and emerald Veil-fire in the Veil-Scarred Basin, golden meadows on the coasts.
- Snow lies on trees, rocks, roofs and camps in the cold regions, and stays off what people wear and carry.
- Mountains are broken ribs of rock with bare chutes between them. From afar they looked like rows of blue pencils.
- Loose stones are broken blocks in the colour of the ground they lie on. They looked like small paper tents.
- Two regions meet in patches of both grounds instead of one smear hundreds of metres wide.
- Bushes stand in thickets with open ground between them, and keep their leaves far away. Dry tussocks grow on the high heaths. Oaks and chestnuts have long ragged bark.
- 46 models of camps, pockets and landmarks are whole again. They had thousands of tiny cracks through which the sky showed.

## 0.806 (2026-12-23)

Ghosts look like ghosts, and the dead lie on the ground.

- Twelve kinds of spirits, wraiths and banshees are made of light and thin air. You see through them, their edges glow, their hems are torn and drift, mist hangs round them and their eyes burn in the hood. They stood there like plain statues before.
- The murkwatcher is new: a barnacled, many-eyed head over a fanged mouth, with two clawed feelers and eight tentacles that all move. It has a new portrait, and so has the blood wraith.
- Fallen creatures go limp and come to rest on the ground. In most kinds a stiff leg, a wing or a raised weapon held the body in the air. 58 models are built again.
- The spear-guard no longer leaves a toe behind when it falls, nor the skeleton a rag of its cloth.

## 0.805 (2026-12-23)

New weapons, shields and spell effects (#879).

- All 32 kinds of weapon and shield are new, and each has a design of its own in every metal: 192 instead of 70. A star-ash sword no longer looks like a steel one. Each takes a third of the video memory of the old ones and slightly fewer triangles.
- The bags, the trader and the loot window show the very weapon you will hold, metal by metal.
- An enchantment's sheen plays on the metal of a weapon and leaves wood and leather alone.
- Spells draw painted magic circles in place of thin stars and rings: twelve designs, one for each kind of magic. They lie on the ground and follow its steps, under the caster while they cast and under whoever is hit. Fields, blessings and curses have them too.
- Bolts hit harder to look at: a bigger burst, sparks, shards, leaves or drops flying off, and the circle of their magic on the ground.
- Roots that hold you have bark, knots and rootlets and grip your legs (Engine 0.486).

## 0.804 (2026-12-23)

All creatures polished (#882).

- 44 creatures and their colour and size variants are whole again. Most had hundreds of small tears through which the sky showed. Their fur, scales, folds and wrinkles now come from the first, fully detailed models.
- New models, skeletons and motions: earth elemental (and every golem and automaton made from it), vat slime, scale-kin spear-guard, High Hierophant Ssketh, naga priestess, feral dog and cave cricket.
- The bear has a real coat, horses and donkeys have full manes and tails, and cows, calves, goats and donkeys have round outlines.
- The basilisk's hind leg reaches its hip, and nothing floats beside the Redjaw shaman any more.
- Memory stays the same, and the creature files are half as large (170 MB less to download).

## 0.803 (2026-12-23)

Sixth round of the visual sweep: the wild places.

- Marsh trees seen from afar show branches and leaves. They were a few huge dark cut-outs.
- Moss on stone floors grows in soft patches with a thin green film round them, where it looked like camouflage paint. Ivy spreads over its wall and no longer climbs as one straight strip at the left corner (Engine 0.485).
- The skulls of the Red-Briar fort and the gnoll palisades sit on their stakes, the crystals of the Star-Glass Thicket hold on to real branches, shelf fungi grow on the bark of logs and fallen giants, and the Crown-Scar's crystal stands in the bed of its pond.
- Chalk blocks in the Suncoast walls no longer flicker where neighbours run into each other, nor do the iron straps of signposts.
- Glowing veins in the wonder caves lie on the rock as drawn.
- New slow checks, on request only, look for hanging and flickering things at every small place, wonder and natural place (docs/TESTING.md).

## 0.802 (2026-12-23)

The last pieces of the new clothes and armour (#878).

- Plate has its own steel gauntlets with overlapping finger plates, arm pieces and a belt with steel plaques. Leather has a broad belt with two pouches, mail splinted arm pieces, robes a woven sash. Higher tiers and rare finds show them gilded.
- Quilted sleeves under plate and mail: no bare skin at the elbow any more.
- Belts ride on the hips. In a run their buckles and pouches followed the thighs and tore, on townsfolk too.
- Armoured enemies wear the new pieces.
- Plate, leather and mail push through each other less than before over all 20 bodies (`game/clipping-baseline.json` measured anew); robes a little more, where the sash lies on the skirt.

## 0.801 (2026-12-23)

- Dive along the coast to find coral shelves and short flooded caves with daylight at both ends. Swim through a tunnel, then cross back over its roof. Deep lakes can have these passages too.
- Shoals scatter from swimmers across Veridia. Offshore reefs carry branching fans, sponges, broad scroll corals and kelp. In freshwater look for weed beds, silver forktails and olive longfins.

## 0.800 (2026-12-23)

- Elves grow no beards. The creator offers them none, random elves and elf townsmen never get one, and an elf saved with a beard comes back clean-shaven (save format 10). The four elf beard models are gone, and elf men lose the beard shadow some skins had (#876).

## 0.799 (2026-12-23)

- The game starts again. Since 0.797 its start check looked for the townspeople's new clothes in the folder of each people, did not find them and stopped before the window opened. A fast test now runs the same check before every merge.

## 0.798 (2026-12-23)

Fifth round of the visual sweep: Duskhollow Keep, Saint Veyn and Thornwall, and real wells.

- The well of a town is an open stone shaft with water, a windlass and a pail, and water troughs and the smith's quench tub hold water. They were solid blocks (Engine 0.484).
- In Duskhollow Keep loose pages lie on the floor and the table seal stands on its chest instead of hanging above it, and the high seat and the banners no longer flicker.
- In Saint Veyn the wheels on the glass doors sit on a spindle, and copper and iron in the glasshouse no longer flicker.
- In Thornwall the open gate leaf hangs on pintles, and doorways and lanterns in the manor no longer flicker. Mortar lies deep enough behind its stones never to flicker, wherever there is dressed stone.
- A gate opens the view only once the land beyond it is drawn, without holes in the ground.
- Moss grows in ragged cushions, and dark dashes on the horizon (pools on higher ground, seen from below) are gone.
- A new slow check, on request only, finds what hangs or flickers in the three built sites (docs/TESTING.md).

## 0.797 (2026-12-23)

New clothes and armour, made in full detail.

- Every piece a character wears is new: tunic, hose, shoes, robe, hood and shoulder cape, leather jerkin, cap, pauldrons, bracers, gloves and boots, mail shirt, coif and steel shoulders, breastplate, helmet, thigh plates, greaves and padded coat. They have real stitching, buckles, straps, mail rings, dents and wear, where the old ones were smooth shells.
- They are tailored to all ten peoples and both bodies. Long ears lie flat under a helmet or a hood, and a leather cap lets them out.
- Robes and jerkins have a wide skirt that swings by itself and lets the legs run.
- From tier 4 on, and on rare finds of any tier, plate, mail and leather wear gilded borders and emblems: suns on plate, shells and waves on mail, leaves and briars on leather. They replace the horns, crests and crystals that were stuck on the old armour. The tiers below differ by their dyes.
- An undyed tunic has the colours of its wearer's people.
- Townsfolk, guards, bandits and the noble houses wear the new clothes too.
- The clipping baseline is measured anew. The new pieces have more points and more layers, so more of them cross out of sight, and the counts can't be compared with the old ones. Pictures of the bodies with the highest counts, at a run, show nothing coming through.
- How they are made: `docs/GARMENTS.md` and `tools/garments/`. New calibration scene `wardrobe`: whole outfits on any people (Engine 0.482).

## 0.796 (2026-12-23)

Fourth round of the visual sweep: things that hung in the air, surfaces that flickered, and light from the ground.

- Light bounces off the land again. Since 19 December the ground was missing from the bounce light's picture of the world, so the underside of ledges, cave walls and the foot of houses got too much sky and nothing of the ground's colour (Engine 0.483).
- In the ten dungeons about 500 small gaps are closed: banners hang from brackets, lanterns from arms, chains link up, pipes meet their flanges, scoops touch their wheel. The terraces of the Shattered Fang no longer flicker.
- In the towns wells, lanterns, cranes, watchtowers, beacon baskets, altars and temple domes are joined to what carries them (Engine 0.477 and 0.479), and the last flicker on shop fronts, venues and landmarks is gone. Climbing roses sit on their leaves.
- The cage at the watch camps hangs from its tree.
- Dry ground is strewn with broken stone instead of river pebbles.
- New slow checks, on request only, find what hangs in the air or flickers in a town, a dungeon, an embassy or a camp without starting the game (docs/TESTING.md).

## 0.795 (2026-12-23)

- After walking through a cave's doorway the ground around you is painted in full detail once its map is ready. Before, the stored ground kept the coarse paint of the far view until you walked on (Engine 0.481).

## 0.794 (2026-12-23)

- The ground's look is kept in video memory instead of being worked out again for every frame. It looks the same and costs the graphics card less. It takes about 225 MB, which the game gives back by itself when that memory is short. **Settings → Graphics → Stored ground** turns it off.
- Far slopes are lit as near ones. Past about 60 m they used to look steeper than they are (Engine 0.480).
- From Engine 0.477 to 0.479: grass and paint are there at once when you step through a portal, sleeves show no holes between two pieces of armour, and nothing of a town hangs in the air.

## 0.793 (2026-12-22)

The ten peoples' faces differ like people do, and look better.

- Every random face is a mix of 20 real faces fitted to its people. Random faces used to lie about 1 mm apart, and now lie several millimetres apart, as people do. The brows, hair, beard, tusks, horns and headgear go along, and the lids still close.
- Each face has a skin of its own (19 for women, 23 for men), with its lips, lines, moles and stubble, and brows of its own. Townsfolk and mobs share a few of them.
- Creation has three new choices on the Details page: Features, Texture and Brows. The face sliders reach up to three times as far.
- Hair and beards are drawn as strands and end in a soft hairline instead of a cut edge.
- Lips lost their lipstick, eyes stare less, and men's faces are less feminine.
- Characters made before keep their face, with the calmer look. Only a man whose lips were never touched gets slightly thinner ones.
- New calibration scene `faces`: random faces of each people in a row.

## 0.792 (2026-12-22)

- Pineward's cottages are drawn only while one can look into them. A shut cottage no longer costs its furniture and its keeper from outside, and the inside no longer counts the neighbours it can't see (Engine 0.476). Lamplight stays behind the walls.

## 0.791 (2026-12-22)

- Look for a gold **!** over someone offering a quest. A blue **?** means you can advance a conversation and a gold **?** means you can turn a quest in. Both maps use the same signs.
- The brass and moon-glass signs greet you as you approach. Take a job and the gold sign spins into sparks. Under **Settings → Interface** you can hide overhead signs or show a grey **!** for locked quests.

## 0.790 (2026-12-22)

The third round of the visual sweep (Engine 0.475).

- The embassies' piers, tusks and lettering no longer flicker. The slow test `no_face_of_an_embassy_flickers` guards them.
- Houses whose upper storey stands out over the street are closed from below. One looked up between the joists and through the house to the sky.
- Graveyards have worn, leaning headstones in four shapes, some with a fresh mound, instead of blocks.
- Spider webs hang only where every end finds rock, with their cocoons. In the Salt Loom one web was missing its anchor and vanished.
- Fen sedge grows in the fen and the shoals' marsh plants stay there. They had spread to about a dozen other regions that share the same ground.
- The Red Crags and the Bloodsteppe are strewn with broken, flat-faced stone. The round pebbles there belonged in a river.
- Barrels bulge and have staves and hoops. Skulls on stakes have eye sockets and a jaw, chains have links, dry scrub is a bush of twigs, and stones fallen from walls are chipped.
- The look sweep has a third finder, for surfaces drawn from one side only that a player can see from behind (docs/TESTING.md).

## 0.789 (2026-12-22)

Less work for the graphics card (Engine 0.473), picked from two measured runs at Oakhaven. The gain on a real card is not measured yet.

- Lamps: a spot in the picture looks only at the lamps that can reach it, and a street no longer looks at the lamps inside its houses.
- The ground: where it is all one kind, its paint map is worked through once instead of four times.
- Bounce light leaves out the samples that hardly count. The picture stays the same but for a trace at a few edges.

## 0.788 (2026-12-22)

- `Cargo.lock` names the engine's commit on its main branch (0.471). 0.787 locked the same code under the commit of a work branch, which a fresh checkout might not have found one day.

## 0.787 (2026-12-22)

The second round of the visual sweep (Engine 0.471).

- Fires and lamps inside a house no longer shine through its walls onto the street or the snow outside.
- The embassies' stone floors are clean; a trace of moss had grown into a carpet. Pale lichen no longer looks like confetti on dark walls.
- Sylvaris: the walks to the light wells and the summit terrace no longer flicker (about 140 m² of it before). The slow test `no_face_of_the_wells_flickers` guards them.
- The windows of Pineward's cottages glow at night as far as the cottages are seen. They went dark beyond 120 m.
- The roofs over woodpiles stand on posts.

## 0.786 (2026-12-22)

- Talk to a quest giver to see their quests by title and recommended level. Available work comes first. Locked jobs show what you need. Pick a title to compare rewards before choosing Take it.
- Choose Continue beside a quest to give an answer or question a witness. Even when two jobs use the same words, only the selected errand advances. You can still follow links to local stories and directions.

## 0.785 (2026-12-22)

The first round of the visual sweep: what flickers, what hangs in the air, what looks torn.

- Houses, landmarks and doors in all 14 towns no longer flicker: about 53,000 pairs of faces that lay in one plane (trim, string courses, shutters, door edges, floors on the ground) lie apart now or meet inside the wall. About 900 small ones are left.
- Capes, mail hoods, belts and hems of townsfolk and guards end in even lines. They were cut along the body's triangles and looked torn (Engine 0.470). Over all bodies and outfits less cloth comes through other cloth than before; the clothes check's limits follow the new counts, a few of them up by 1 to 16.
- The longhouses of the north wear round shields on their gables instead of plain orange boxes.
- Leather helmets are brown; in the sun they looked like orange skin.
- Stones and bones in dungeons lie on the floor as it is drawn and tilt with it; none hang over a hollow or stick in a slope, and none lie where they would roll off.
- Loose bones and skulls are models of their own, no longer a pile that hung together.
- For the next sweep: `SOLVANE_DEMO=look` puts the player down in every town, dungeon and camp, and lists what flickers and what hangs in the air (docs/TESTING.md). The slow test `no_face_of_a_town_flickers` checks the towns' stone without a window.

## 0.784 (2026-12-22)

Fewer hitches when a place or a crowd comes near, with the same picture (Engine 0.469):

- The materials that first show in the middle of play (a doorway opening, a town's glass and falls) have their shader code checked on a loading thread; before, the first one of each held up a frame for 20 to 30 ms in the cloud (`materials_ahead`).
- A town that comes near brings at most one picture new to the graphics card per frame, and a new crowd's pictures and buffers go up within the frame's budget.
- The heap counter behind the memory readout is split over the threads. All cores took turns at one number on every allocation; with four of them allocating at once, each allocation is now three to four times as fast.
- Hosting for friends: each message is no longer written out twice more only to count its bytes.
- The survey of which creatures are near no longer copies hundreds of names four times a second.

## 0.783 (2026-12-22)

- [The Brass Coast](docs/BRASS_COAST.md) adds 40 optional quests, seven new quest givers, six recurring events and eight named encounters. Follow the market’s argument about shade, ask Old Fenn about the dawn catch or find the diving society’s helmet shed east of the Good Aunt.
- Swim through the Wreck Garden and kelp to Lower Copper Street. Find Pella, catch your breath under two brass domes, earn five permanent diving upgrades and hear what answers Keeper Orr. Take the two-way siphon to Blackwater or follow the last depth marker into the Blue Hole.
- Seabed hunters stay below the surface. The use key can inspect a nearby find after you finish speaking to a resident. Each player keeps their discoveries, even before signing a contract.

## 0.782 (2026-12-22)

Less work per frame, with the same picture:

- Engine 0.467: the clouds' shadow map is drawn an eighth a frame and only when something moved on; models with several levels of detail are looked at again only once you went far enough to change one; the HUD's shapes take their memory once; characters that look at nothing no longer have their bones searched every frame.
- The cards of everything in your bags were made on every frame, with the inventory closed too. Now they are made while it is open, and twice a second for the field guide's tips.
- With Engine 0.463 to 0.466: riders no longer fly off, bolts land on a target that ran, and a spell effect that cannot be shown says so once.

## 0.781 (2026-12-22)

- A friend whose character cannot join is told why and leaves the seat free; before, they waited for a world that never came.
- A guest that receives something from the host it cannot read ends the session with the reason, instead of asking for the world again and again without a word.
- When the world is sent to a guest anew, doorways that closed in between are gone, those already open do not hum and announce themselves again, and a diver stays under.
- Health never stays above its maximum when a buff that raised it ends.
- Beginner creatures round a start town keep 110 m from much tougher camps at a landmark. By Cinderwick, level 1 ones stood 50 m from level 15 ones at the Slag Tooth.
- A Scale-Kin patrol at the ziggurat no longer walks into the rock, and the roof of the Lost Assay is as thick as every other hollow's.
- Slow tests that had fallen behind the world (camps, rares, starter rings, the wilderness census, the map's danger) check it as it is now.

## 0.780 (2026-12-22)

The performance round of the code sweep. Everything comes out the same, bit for bit; it only takes less time.

- Starting the game: building the land, planning the world and dressing its people use all cores and remember heights they already worked out. In the cloud the time to the first frame halved (41 to 20 s), and the time until one can play went from 357 to 159 s; frames that kept the main thread busy over 40 ms in the first minutes went from 22 to 5. Planning towns takes half the time, laying a dungeon's litter a tenth.
- New land no longer holds up a frame: the pieces of cliffs, canopies and tiles come ready for the graphics card and to walk on from the worker threads (Engine 0.461).
- The game is built for processors with SSE4.2 (since about 2009): another 11 to 23 % off the land and the planning. A `RUSTFLAGS` variable has to repeat that flag (`.cargo/config.toml`).
- `cargo run --release -p solvane_game --example land_cost` times the land and prints fingerprints to compare before and after a change (docs/TESTING.md).

## 0.779 (2026-12-22)

- Dive beneath the yellow buoy off Salvage Beach for **A Thoroughly Waterproof Contract**. Ask Rissa Brass about the book at level 1 or find it first. Take an impression back to the market and ask Boro about the delivery address.
- Three species of fish swim over beds of seagrass and coral at the first inlet. [Cinderwick and the Brass Coast](docs/BRASS_COAST.md) lays out the town, coast and deeper dives to come.

## 0.778 (2026-12-22)

- Every camp and station is laid out through one builder (`Layout`, `game/src/camps/layout.rs`), which alone turns a camp's own metres into the world: eight layouts each had their own copy of placing, grounding, lighting and walk-blocking. Every camp stands exactly as before (212,686 lines of plans compared).

## 0.777 (2026-12-22)

- The place ahead of someone (`solvane_base::flat::{toward, ahead}`, Engine 0.460) has one home; about 85 places wrote the sine and the cosine out by hand, and doing so now stops the build.
- Engine 0.459: towns no longer flicker.

## 0.776 (2026-12-22)

- Whether a mob is gone and the set of mobs that are awake can only be changed together (`Mobs`, `game/src/host_mobs.rs`); before, each of ten places had to remember to bring the second in line with the first. Putting a mob away and standing it up at its home again are one function each.
- What happens in the world goes through one list (`Journal`, `game/src/host_journal.rs`). Two bugs went with the copies: after 256 events a guest's copy could keep a line about its own doing and lose an older one for it, and a corpse that faded was missing from the last events.

## 0.775 (2026-12-22)

- Data files are read, and settings and saves written, in one place (`solvane_base::files`). Settings are now brought to the disk before they replace the old file, as saves already were, so a power cut cannot leave an empty `options.json`.
- Tests and tools find the checkout through `solvane_base::repo` (about 340 hand-written paths) and share one copy of the rules, `solvane_rules::test_rules` (it was read anew in about 80 places). The player build does not contain either, so code that leans on the building machine's folders no longer compiles there.
- Every switch from the environment is read by Engine's `env`: `1`/`on` and `0`/`off` mean the same everywhere, and a typo stops the run instead of doing nothing. Every thread of the game comes from Engine and gives way to the frame; the one that finds quest givers for guests did not.
- A second copy of any of these stops the build and names what to use (`base/seams.rs`, Engine 0.458).

## 0.774 (2026-12-22)

The second round of the bug sweep. The random party now also takes quests, trades, trains, rides, travels, disguises itself and picks augments, and it stays the same for host and guest.

- Playing together: a friend visiting your world had empty tables at every vendor and no direction to quest places, because the visitor's copy of the world was never given them. All a world knows of its people is now handed over in one step (`Host::set_books`), and a part of it can't be left out any more.
- Enchanter: Alacrity says it hastens your pet, but only reached you or a selected friend. With no friend selected it now goes to your pet.
- Clicking the icon of a passive your class always has no longer takes it away; its tooltip says "Always with you".
- The level cheat to a lower level left augments on abilities the character no longer had, and that character could not be loaded again. They now come off and their runes come back, also for a save already in that state.
- Errors that were swallowed are now written to the game log or shown: conjured weapons, standing for kills, a veteran becoming common again, missing portraits, outfits, an unreadable folder of characters or classes, and the game server's ticks while it closes.
- Eight slow tests had gone stale while the world grew and test the current world again (Keep, Thornwall, rock rims, pockets, signposts, cave patrols).

## 0.773 (2026-12-22)

- Distances over the ground, headings and turned points have one home for the whole game: Engine's `flat` (`flat::dist`, `flat::yaw_to`, `flat::Turn`, `flat::Frame`), reachable everywhere as `solvane_base::flat`. About 400 places that wrote the sum out by hand now use it, and writing it out again stops the build with the name of what to use (Engine 0.456).
- The fields of the starting patch and those of the regions follow one ploughing grid (`farmland::FieldGrid`) instead of two copies.
- Nothing moves in the world: the sums are the same. In dungeons a few points differ in the last bit of a number, because the terms are added in another order.

## 0.772 (2026-12-22)

Fixes from the first round of the bug sweep, most of them found by a new test in which a random party casts, fights, trades, dies and saves while a guest's copy is compared with the host's world.

- Playing together: a guest is no longer thrown out of the game when a friend far away gets a debuff from a mob the guest can't see, or when a friend casts an ability they have since lost. Someone out of sight keeps the marks and targets they had on others, and a resting friend no longer stands up for a moment on the guest's screen.
- On a hosted game or a game server, friends now hear and see what they missed: a key found for the party, being raised, called, conjured for or sent home by you, splashes, a portal that fizzles, and the far side of a friend's portal loading in time.
- What one player buys off a vendor's table is gone from everyone's table, for guests who join later too.
- Things in the bank can no longer be sold, traded or put on the exchange table while you stand away from the banker. An exchange is refused if one of its things has changed since.
- Fighting: passive effects return after being raised, a cast stopped by lack of power says so, and a creature that takes over the place of one long gone no longer inherits its marks.
- Loading a character no longer puts abilities it has not learned on the action bar. A save is written out fully before it replaces the old one, so a power cut can't leave an empty file.
- Errors that were swallowed (loot, camps, quest talk, HUD settings) are now written to the game log.
- Tests: `game/tests/fuzz.rs` is the random party (slow, see docs/TESTING.md). An important test may run over 100 ms with a written `// Over budget: <reason>` (Arnd). Test programs are far smaller on disk, and the rules load faster in tests.

## 0.771 (2026-12-22)

- Easing curves, turning the short way, colour conversion, `#rrggbb` reading, name hashes and random numbers each have one home for the whole game: Engine's `ease`, `angle`, `srgb` and `rng`, and the new `solvane_base` crate below the rules and the land. About 60 copies are gone. A new copy stops the build and names what to use (Engine 0.455, `engine_seams`).
- Colours in the data files are a real type (`Srgb`). A mistyped colour in looks, recipes, items or a save now stops loading with the file and the bad value, where many places used to fall back to grey or white without a word. Save files keep their format.

## 0.770 (2026-12-21)

- Invisibility and every other way of hiding (Hide, Camouflage, Shroud of the Grave and the like) now end as soon as you interact with something: open a chest, pull a lever, open a door, loot a corpse, talk to someone, trade, use a service or your home stone. Before, only an attack, a cast or a run ended them. An interaction the game turns down (too far away, nobody there) leaves you hidden. (Arnd: "invisibility needs to drop as soon as any interaction is done".)

## 0.769 (2026-12-21)

- Town guards keep to their own streets. A guard no longer turns on a monster more than 8 m above or below it, and feuding factions keep to their own floor the same way, so Cinderwick's Brass Quay wardens stop running after the rats and beasts in the sewers and vaults under the market and the inn (Arnd: "the brass quay wardens are chasing phantoms. I guess they sense mobs below them in the sewers").
- Guard: `a_town_guard_leaves_the_monsters_in_the_sewers_below_alone`.
- `stage_two_negative_validators_catch_all_phase_2b_failure_rules` builds every delve first and now takes 105 to 117 ms, so it moves to the slow suite.

## 0.768 (2026-12-21)

- Cinderwick’s Underways and Under-Vaults now have walls of weathered cut stone and worn limestone paving. Damp patches still catch the lamplight.
- Dungeons can share named wall and floor finishes. The land loads only those in use. Unlined caves keep their natural rock. Uses Engine 0.454.

## 0.767 (2026-12-21)

- Stepping into an Underways hatch to climb down puts the whole character on the ladder. It goes down until its hands hold the top rung, instead of hanging with the upper body above the opening holding nothing (Arnd: "Starting to climb a ladder should put the character completely on the ladder"). Forward still climbs straight back out.
- Guard: `stepping_into_the_hatch_hangs_the_whole_body_on_the_rungs` checks that a climber caught just under the lip settles with the head below it.

## 0.766 (2026-12-21)

- The lamps on the Underways' ladders hang from the ladder now. Each brass lamp is clamped to the right-hand rail by a collar and a short iron arm under its cap. Before, it was placed 0.8 m beside the rail with nothing holding it, so at the foot of the market grate, where the shaft opens into the runoff chamber and no wall is near, it hung in mid-air (Arnd: "In the start of the sewers something floats close to the ladder").
- Guard: `every_rung_lamp_is_clamped_to_its_rail`.

## 0.765 (2026-12-21)

- Tall dungeon chambers keep the same warm lamplight as their approach tunnels at night. The camera can still pull back where there is room.
- Cleared flicker on Cinderwick’s sewer grates, sluices, arches, gantries, machinery and signal gallery. A headless Engine test checks the dressed Underways and Under-Vaults for overlapping surfaces.

## 0.764 (2026-12-21)

- Mesmerize is reliable now. It used to miss about one cast in five on a mob of your level, more as you levelled. Now it misses a fifth as often as other spells: about one cast in twenty-five on an even or lower mob, and about one in fourteen on a mob three levels above you at level 60. Kelin's Lullaby, the Bard's mez, gets the same. Other crowd control, and a mob's mez on you, are unchanged. (Arnd: "Mez is resisted way too often".)
- `combat.json` `cc.miss_share` sets this per kind of crowd control. Guard: `mesmerize_lands_reliably_on_a_mob_a_level_below`.

## 0.763 (2026-12-21)

- Tivik knows the world as it is now. Ask him about Sylvaris and he warns you that the Second Tuning has turned the city's wardens on its people. Moon-Tide Harbor and the lower town are safe, and the guards at each light-well tell you what waits above. His long history tells how Orelian's cell retuned the spire, what holds each district and what the Eclipse does (Arnd: "The historian does not seem to know that Sylvaris is now a dangerous place where monsters roam").
- He has nine new histories: the Underways, the Hollow Sun, the Hall of the Frost-Thane, the Sky-Roost of Vaelryx, Moon-Tide Harbor, Morrow Post, Verdant Landing, Auntie's Acre and Sulfur Basin. Cinderwick, Valenport, the Under-Vaults, the Vault of the Pale Conclave, the Shattered Fang, Thornwall, the Last Fire, Bel-Khaz, the Root-Maw, Gnollcrag and Saint Veyn now match the game. The Pale Conclave's vault is open to the strongest adventurers, Valenport's colossi and aqueduct appear in its history, and each dungeon's history names who holds it now.
- Guard: `tivik_knows_every_settlement_and_dungeon_as_it_is_now` checks that every settlement and dungeon on the map has a history Tivik can open, and that each dungeon's history names its deepest master. A history names its map places with `{#id places=...}` (world bible chapter 7, AGENTS.md spine).

## 0.762 (2026-12-21)

- Active quests now sit below your portrait and party on the left, leaving the pet controls clear on the right. When space is tight, hover a quest for its full directions.

## 0.761 (2026-12-21)

- Active quests point toward a single known destination as you turn. Hunts and item drops leave the choice to you. Counted objectives show a progress bar below the target even when the list is folded.
- Look for 36 new lone shore crabs along Cinderwick’s beaches. Boro gives directions from the smithy. Other jobs have clearer routes, times and prerequisites. Both Salt Loom guardians now count.
- Before level 5 you keep your purse on death and leave no new gravestone. Gear still wears. The combat log remembers a departing attacker and the Field Guide no longer suggests attacking a red target.

## 0.760 (2026-12-21)

- When the ability window opens, your copy in the training dojo is your own character as you look right now, already dressed. It no longer stands there naked for a moment.

## 0.759 (2026-12-21)

- Boro tells you how to get back to Rissa and what to tell her about the crab. Ask him again before collecting your reward and he repeats the directions.

## 0.758 (2026-12-21)

- Active quests appear below the minimap. Fold the list, hover for full directions or click a quest to track it. Equipment offers show your class.
- Rissa gives directions to the smithy. The minimap names the next nearby contact and points to them beyond the rim. On the world map, **Near me** frames the town and you can zoom down to individual neighbours. **World** brings the continent back.

## 0.757 (2026-12-21)

- After the power tour, the Field Guide points you to Rissa Brass at the market scales. It shows distance, direction and how to ask about your badge, then guides you to Boro and back for your reward. You can dismiss it or find the first clue in your empty journal.

## 0.756 (2026-12-21)

- Rissa and Boro remember whether you brought back the sounding or the brass impressions first. Their hand-ins and your journal now point to the auction once both jobs are done.
- Once the court outlet is repaired, the spare bung, blue ring, royal seal trade and guard’s key stop appearing as ways to fix it. Late arrivals can still inspect the repair for Cora.
- The Marble Street notice now directs you west up the white stair before turning north for the courts and ferry.

## 0.755 (2026-12-21)

- The Cinderwick first-hour simulation now returns to the hall for every affordable skill, including the Enchanter’s Mirror-Thrall. It uses the home stone for shorter trips, checks the return doorway, and reports what each character paid, cast and left unlearned. It sells hunting trophies and spare Common gear when short of coin, meditates to replace a lost pet and tracks pet activity in combat.
- Fixed a movement bug revealed by the Monk’s first-hour run. Flying Kick and other forced moves can now finish when one step passes the landing point. Previously the next step could reverse direction and leave the character oscillating in place.

## 0.754 (2026-12-21)

- Follow the brass notices below Cinderwick through Lanterncap Wood or the Rustworks to the Below Market. The aqueduct, factory, farm well and sea cave give four more ways in. Find Nettle’s inn, choose who gets the water and look for the way into the locked shop vault.
- Take the ferry stairs or the Inverted Towers to the Buried City. Look back through the keeper’s window to complete the journal sketch. Free the shutter, listen for two strokes at the grate and face the Pressure Regent. The party’s final diversion leaves its mark in the market.
- The deeper districts add 16 quests, ten bosses and nine enchanted caches. Shared shortcuts stay open for late arrivals. Inspect an earlier party’s repairs for personal quest credit.
- Try a private **Challenge** for each of the fourteen callings and compare proposed augments with your current build before spending a point.

## 0.753 (2026-12-21)

- The monster density lever on the title screen now gives a soft clunk as it drops into its notch (Arnd: "A not so loud clunk would be apprciated"). The hit is the loudest part and the bounce back in is far softer. A lever let go beside its notch still clicks in quietly. The two takes are `ui.lever` in data/sounds.json. The screenshot shutter and the lever load their sound the same way (`sounds::UiSound`).

## 0.752 (2026-12-21)

- Look for the Good Aunt’s striped sail beside the stranded boiler on Salvage Beach. Read the cook’s log at the counter before and after **The Price of a Kitchen**. Saving the galley opens the shutters and brings breakfast back.
- Rissa and Boro remember where you sent the spoon. Return to the galley to see the brass wage receipt or the riveted spoon. Friends on the same beach each see their own outcome.

## 0.751 (2026-12-21)

- Character creation names every calling and shows how it plays. Switch to Figure to see your starting weapon. The class overview labels simulated equipment, and you can open the player manual before choosing.
- Your homeland is shown inside the ring of crests. Open **Arrival & factions** to check where you begin and how guards will react to your people, calling and deity.
- Rissa Brass greets all ten peoples at the scales and remembers who backed the Cartel or the night crew. Ask about **passage** for directions to the Circle of Nations. Face an embassy gate to check the destination, return route and any warning from the local watch.

## 0.750 (2026-12-21)

- The training dojo in the ability dialog keeps its picture for Mesmerize and every other spell used from a distance. Its camera went back to keep the copy and the dummy in view and passed through the room's back wall, so the pane showed the wall. It now stops inside the room and rises instead.

## 0.749 (2026-12-21)

- All new characters now start and bind at the Brass Quays market in Cinderwick, in solo play and on dedicated servers. Guests still join friends where they are. Existing characters keep their locations and binds. A traveller standing over a new opening steps onto the clear lip.
- The [Underways](docs/TESTING.md#underways-walk) and The Great Cheese Robbery are part of ordinary Veridia. No launch settings are needed. Earlier test saves remain in their separate folder.
- Ask Tiz Flux about her **snail** at level 4. Follow the violet drops from the cooper’s loft to the salt cellar. Step out of the slime stripe, circle the plated head and lure the escaped apprentice across spilled salt for a longer opening.

## 0.748 (2026-12-21)

- At level 3, ask Cora Cork about **cheese** in the [Underways pilot](docs/TESTING.md#underways-walk). Follow the spoons to the rat king and find out why a wheel went uphill. Bargain for his seal, fetch a cooper’s bung or fight for the outlet key. Each visitor can read the repair, ask Pax Bell about the wheel and choose gear from Cora.
- The lower channel has a brass valve, a lifting grille and three groups of rats. The high walk lets you reach the court without a fight. Look down through the broken rail to draw the keeper’s window in your journal.

## 0.747 (2026-12-21)

- Monster density on the title screen is a heavy cast-iron throw lever instead of three plates that looked like buttons (Arnd: "a clunky 3d switch with these three settings"). Drag its brass grip, or click a tab and it throws itself there: it gathers speed, knocks into its notch, bounces back a little and the latch drops. The tabs show one, two or three beast heads under LOW, NORMAL and HIGH. The + and - keys still work.

## 0.746 (2026-12-21)

- Try the first [Underways walk](docs/TESTING.md#underways-walk) with `SOLVANE_UNDERWAYS=1`. Climb through the Cinderwick market grate, take the settling pool or the dry passage, then follow the casks up to the inn. Unbar the hatch from below to open a shortcut for everyone in the world. Take the other turn at the casks for a look down from the gantry.
- The pilot uses its own save folder and requires matching co-op settings. Ordinary worlds and starting locations stay unchanged. Engine 0.453 cuts the inn floor and its foundation together.

## 0.745 (2026-12-21)

- Tivik, the historian of the Grand Athenaeum in Cinderwick, now talks like one (Arnd: "I want the historian to be the one guy that people who want to know about history to ask"). Ask him about any place in Veridia, the far shores or the four Ages: he gives a short traveller's answer, and under it a link, **Read Tivik's history of ...**, opens a two-page book with the long account (founding, turns of fortune, what is left today, and his margin note). Turn the pages with the buttons or the wheel; Escape closes the book and leaves the talk open. 63 histories, from the First Sculpting to the Root-Maw.
- The histories are a new world bible chapter, `world_bible/07_histories_of_places.md`, written where the bible had little or nothing (now canon). `tools/build_histories.py` makes the game's `data/world/veridia/histories.json` from it, and `tools/check.py` fails while that file is out of date. A topic links one by `history`.

## 0.744 (2026-12-21)

- The dressed stone of the Ziggurat of the Shattered Fang is solid (Arnd: "There are some walk through dressed stones here."). The facing of every terrace, its jade coping, the ribs at the foot of the outer wall, the kerbs of both climbs, the slabs round the Rift-Altar and the blocks on the retaining walls now stop walkers; you can stand on the coping at a terrace's edge. Litter keeps clear of a long wall along its length instead of a circle round its middle.

## 0.743 (2026-12-21)

- Each calling gets short hints on ready abilities during the first five levels. Automatic defence leaves sleeping enemies alone.
- Choose **Try it** in a learned attack or healing demonstration to practise with your own action bar. Reset the exercise or return to watching at any time.
- Compare quest rewards with worn gear before handing in. Level gains show health and training information. After defeat, check the last blow, recovery choices and your grave on the map.
- Try the shared Cinderwick market start with `SOLVANE_OPENING=pilot` in solo play or on a dedicated server. The six regional starts remain the default.

## 0.742 (2026-12-21)

- The combat log names who interrupted a spell and explains lost casts. A stun that stops a cast now triggers interrupt rewards once, including when Bash lands both effects.
- The Field Guide remembers which actions you performed separately from tips you read or closed. Existing characters keep their quiet tips.
- The first-hour test follows all six starts, including Cinderwick’s Cartel claim and the tide dial below the Concord Span.

## 0.741 (2026-12-21)

- Climb the Ziggurat of the Shattered Fang from the serpent gate through the drowned temples to the open sky. Raise the return sluice, follow the rising water and choose between two climbs to the Rift-Altar (levels 35–48).

## 0.740 (2026-12-21)

- Loot windows wrap long item names (Arnd: "Loot windows need to wrap text for items with wide texts"). A name too wide for its row runs onto more lines and the row grows to fit; a quest item's mark or a rune's power sits under the name. A loot toast with a long name stays on the screen.
- Engine 0.452: `ui.paragraph_colored` (wrapped text in a colour of its own) and `ui.paragraph_height` (its height, measured before drawing).

## 0.739 (2026-12-21)

- The three dungeon tests that load every dungeon are fast again and back in the check (`relic_fights_have_one_live_home_each`, `dungeon_dressing_finds_its_floors`, `tunnel_frames_stand_in_carved_air`: 170-280 ms, now 30-45 ms). Loading the Under-Vaults filled its 54 m brine pool (about 135 ms in the fast build) only to see that two chests in the treasury stand on dry floor. A dungeon's pool is now filled on the first question that needs it: a spot in the rock or in a hollow of its own is answered from the spot, the same answer as the fill's, until such answers have cost a quarter of what filling it takes (`flood::Water`, `Flood::wet_near`). The tests check each dungeon on a thread of its own (`each_warren`). Guard: `water_asked_from_the_spot_is_the_water_of_the_fill`.

## 0.738 (2026-12-21)

- Every road in Veridia winds now, not only the basin's (Arnd: "lets have other roads inherit that too"). Corners are curves and the runs wander gently toward the low ground; built flagstone roads such as the King's Causeway wind half as much. Roads keep their drawn line where something was built for it: at towns out to where their gates are read, along the last 250 m into a dungeon yard, round the hand-built Suncoast patch, on canopy towns' approaches and in district country, whose gorges and tunnels are cut along the roads. The Ember Stair, Bath Walk and the Outer Isle's tracks (already drawn bend by bend) stay as drawn. The world map art is baked again.
- A wound road is graded on the drawn road's own points where it keeps its line, so the roads meet the patch's and the sites' levels exactly as before.
- Two road patrols are only planned to clash when both set off towards each other.
- Three dungeon tests that load every dungeon moved to the slow suite: with the Under-Vaults one dungeon alone takes over 100 ms in the fast build, so the fast check was red on main.

## 0.737 (2026-12-21)

- Anybody can wear an item up to 5 levels above them (Arnd): the required level is now the item level less 5 (`data/items.json` `required_level.offset`, was less 1). A level 10 character wears item level 15. Things found before keep up: every piece of gear gets the new requirement as the character loads. Guard: `anybody_wears_an_item_five_levels_above_them_and_old_items_follow`.

## 0.736 (2026-12-21)

- Enter the Cinderwick Under-Vaults from the Bilge Grate or the Smugglers’ Sea-Arch. Pass the tide mill, cross a Red-Sail brig and follow the water beneath its keel to the Governor’s Drowned Treasury (levels 28–40).
- Hunt Bilge-Baron Skrixx, the Tide-Clock Automaton and Captain Marlowe. Release the clutch and open a dry way back to the Gear-Works.

## 0.735 (2026-12-21)

- No more stones and bones hanging in the air in dungeons (Arnd, the Astrolabe Chamber wing of the Pale Conclave). The litter rule laid them on rock shelves jutting from the tunnel and chamber walls 1.5 to 2 m up; a shelf thinner than the voxels was not drawn at all, so its litter floated. Litter now lies only on the floor proper: at most 0.8 m over the dug floor, with at least 1.25 m of rock under it (`areas/src/litter.rs`; a root walk's deck still counts as floor). Where two pieces overlap, a cell's floor gets its litter once (a few pieces lay doubled). Guards: fast `litter_lies_on_the_floor_never_on_a_shelf_of_the_wall`, slow `no_litter_of_the_pale_conclave_lies_on_a_shelf`.
- The authored-warrens calibration scene builds again, and takes `GNOLL_EYE`/`GNOLL_LOOK` for a view of its own and `GNOLL_LANTERN` for light.
- The fast test `tunnel_frames_stand_in_carved_air` checks each dungeon on its own thread (with the new dungeons it had grown past 100 ms).

## 0.734 (2026-12-21)

- **No more blind gorges in the chalk country** (Arnd stood at a dead end in a Suncoast slot while the minimap showed the way on). Where a high plateau met a lower bench of another block, the plateau's slope ran out over the cleft between them as if over open land and filled it up to half the walls: the cleft hung as a crack 70 m up in the tops, and the cut at its mouth ended in a blind slot under it. The plateau now keeps to the cleft, so the cleft stands open to the floor. Arnd's slot runs on as a narrow gorge into the big gorge north of it (-397,1089 to -439,952). Across the Suncoast and the Bloodsteppe, 10 of 36 gorge mouths led nowhere. Now none do: slow test `every_suncoast_cleft_mouth_leads_into_an_open_cleft`. One Bloodsteppe tunnel would have run along the rim of a newly opened slot, with the day beside it all the way, so a tunnel now needs stations well in from its block's edges. That tunnel moved a little east, and the other nine stay where they were. The world map art is baked again.

## 0.733 (2026-12-21)

- The release workflow's Mac job runs on GitHub's `macos-latest` (Apple silicon): GitHub refused the `macos-14` machine the first Mac build asked for.

## 0.732 (2026-12-21)

- A click does what the Talk key (F) does, wherever that is safe (Arnd: "a click is usually more intuitive"). F still works everywhere. Click a named person in reach (quest giver, merchant, banker, innkeeper, grave-keeper, guild master, a companion to recruit) to talk, trade or use their service; the one clicked stays the one talked to while in reach, even with another nearer. A person too far away says so. Click a lever, pyre, sluice, chest or locked door (`Host::mechanism_at`: within 1.2 m of its handle or door leaf) to work it; out of reach the host says why. A person or fixture in reach turns the pointer into a hand. A foe or body on the same spot still wins (a click targets or loots as before), so fights and looting are unchanged.
- Still F only: trading with another player (a click on a player targets them) and inspecting notes in the Veridia pockets.
- The field guide's lessons say "Click a named person, or press F" (and the same for merchants, levers and caches).

## 0.731 (2026-12-21)

- An experimental Mac download (Arnd: "make a mac installer ... so when I get the chance to try it on a Mac I can"): a small "Mac download, experimental" link under the Windows button on the web page fetches `Play-Solvane-macOS.zip` from the latest release. `Play Solvane.app` (website/download/mac) installs and updates the game like Play-Solvane.exe, from a Mac list of its own that shares the game data packages. The release workflow builds the game for Apple silicon on `macos-14`, tests the launcher and adds the Mac files to the draft. Not run on a Mac yet; not signed by Apple (Open Anyway once).
- Saves on macOS go to `~/Library/Application Support/Solvane`; memory figures (hitch.log, cheat menu) read the Mach task and VM statistics there instead of the missing /proc.
- Engine 0.451: builds for Apple silicon without an error, and reads Metal's memory budget so memory pressure works on a Mac.

## 0.730 (2026-12-21)

- Perched mobs stand on their perch, not inside the rock under it (Arnd saw two harpies of Harpy Ledges inside the tor: only their names showed). A perched mob's body was put on the land when it appeared and when it came home, and the land under a tor lies several metres inside the stone; now a mob at a home up on a perch stands on it (`MapTowns::mob_y`, also for its far view). Perches themselves are set on the top of the rocks really laid there (`habitat_pockets::settle_perches`, from the same rock list the dressing places): the planned heights were up to 0.4 m inside a crown's stone or up to 2.7 m above it (drake nest, Cinderwick and Solkara harpy roosts).

## 0.729 (2026-12-21)

- The red rock on the Veil-Scarred Basin's mountains glows too (Arnd picked "the red patches too"): a dense molten crust of hot cracks over the red sandstone tops, beside the thinner glowing cracks in the black basalt (basin recipe `top` glow).

## 0.728 (2026-12-21)

- A click on a dungeon chest, reliquary or key altar opens it (Arnd found a chest on the Abyssal Maw floor where clicking did nothing: its body is a plain collider box, which names no chest to the click; `DelveSet::clicked_at` finds the fixture by where the click landed). An emptied chest says "There is nothing to loot", whether clicked or worked with the Talk key.

## 0.727 (2026-12-21)

- Roads in the Veil-Scarred Basin wind instead of running ruled-straight between hard corners (Arnd: "completely straight and rectangular"). A map road can now ask for `wind_m`: its corners become curves and it wanders gently along its runs, leaning to the low side of the land so it follows the valley floor and the foot of a slope rather than climbing it. It keeps to its drawn line at its ends, bridges and fords, junctions, places and beside rivers, lakes and the coast (`areas/src/world/winding.rs`, laid as the continent is made). The Glass Road and the Third Fire Walk wind (40 m); other roads can follow by adding `wind_m` in map.json. The world map art is baked again.
- The black basalt on the basin's mountains is warm lava rock: some of its cracks glow orange in broken runs, the heat crawls slowly downhill and the glow breathes (Engine 0.450 `GroundLayers::with_glow`; recipe `glow` on a ground set, here the basin's `cliff`). A set with a glow is a layer of its own, so the same basalt in other regions stays cold.

## 0.726 (2026-12-21)

- Two openings in the Chasm of Falling Roots lead into the Root-Maw Abyss (levels 25–38). Cross the crown of the great root, follow the sap back through its hollow and look for the Drath lashings below. The Spore Drain opens straight into the third wing.
- Seek Thorn-Warden Briarsong, Arch-Weaver Vexis and the Mycelial Leviathan. Their treasures include the Heartwood Bow of the Weeping Bough and Shadow-Vein Silk Robes.

## 0.725 (2026-12-21)

- **Bel-Khaz without flicker** (Arnd: "sweep the new dungeon bel khaz for z-fighting"). Engine's z-fighting finder went over the Great Shaft, its moving hoist at three phases, every forge casting and, with `ENGINE_ZFIGHT`, the running shaft and wings with their cave rock. Fixed: stair nosings flush with the treads, landing ledges level with the landings, deck rails flush with the deck and posts, the boarding plates flush with landing and deck, the hanger on the sprocket tooth, the waterwheel's paddle lips, the kiln keystones, the signal lamps on the hand rails, the leat under the waterfall, the anvil's beam on its piers, the flume over the quench, a banner through a pressure main, and the pale voussoirs and copper edging of every dungeon gate and arcade. Two slow tests keep the shaft and the castings clean (`no_face_of_the_shaft_flickers`, `no_face_of_a_forge_casting_flickers`). Left: the waterfalls' own overlapping sheets (Engine's waterfall mesh).
- Chests and key pedestals placed by hand in a dungeon file stand on the carved floor (some hovered up to 24 cm). Hand-placed levers stand on an iron post of their own instead of a wall bracket hanging in the air.
- The ash-charred dwarven dead, Halgrum, the Keeper of the Fourth Mold and Runesmith Thorek are dwarf-sized (1.35 to 1.55 m; they were 1.9 to 2.6 m). Thorek is a dwarven skeleton now, not a hill giant.
- The hoist glides: the cages move on the frame's own clock, steered by the host's 20 ticks a second, instead of stopping between ticks, so riders no longer judder.

## 0.724 (2026-12-21)

- Chests and reliquaries open a loot window, like a body (Arnd: "the player should be able to select what he wants, like looting a corpse"): click a thing to take it, or Take all. What does not fit stays in the chest for anyone in the party, also after a reload and for co-op guests. A toast on the right names whatever you take from a chest or a body.

## 0.723 (2026-12-21)

- Explore the four wings of Bel-Khaz, from the ore works to Thorek’s hammer. Watch for the pressure vents, search for six rare foes, and engage the lower station from the furnace rail. Rust-Spanner’s key shortens the journey. The long gallery stays open.
- Each eligible adventurer now keeps personal Veil-Seal credit. The party shares keys, levers and opened caches. A blocked hoist gives riders time to clear the crossing and saves them on the last dry landing.

## 0.722 (2026-12-21)

- Hills are no longer round heightmap domes with rock only painted on (Arnd: "rocky terrain should never be round and also not just faked with texture"). Every region but Duskhollow Fen has a `relief.rugged` recipe: where the broad land is steep, or along a ridge's crest, its rock breaks through as real geometry: flat crag faces on joints at the region's strike, and bedded ledges with steep risers, uneven beds and blocks along the joints, so a hillside reads as stepped rock under thin soil, not as a smooth lump. How steep land must be, how much of it is rock, the bed height, strike and dip are data per region (`areas/src/continent/rugged.rs`).
- Slabs stick out: flat-faced stone plates jut from the lips of those ledges (`game/src/land/ledge_slabs.rs`, a solid you can stand under), as many as each region's `slabs` asks for.
- Woods thin out on bare rock and keep off the barest of it, so a broken hillside shows its rock instead of growing a forest on every ledge.
- Mini mesas and buttes stand sharper: cliffs at 0.82 (was 0.6) and narrower talus, so the small buttes are no longer round lumps.
- The rock keeps off towns, pockets, delves, monuments and destinations (40 m past their footprint, fading in over 90 m), so their camps, rounds and fields keep the map's level ground.

## 0.721 (2026-12-20)

- The Ore Trace now leads from Root Descent to the first public galleries of Bel-Khaz. Ride the water-powered chain between the ore gantry and crusher gallery, or take the workers’ stairs. A goblin scrap crew has claimed the Salvage Scales off the approach. The deeper wings and their encounters are still in development.

## 0.720 (2026-12-20)

- **Releasing your body is a journey too** (Arnd: "There is another teleport in the game that needs a tunnel animation... when the player releases his body."). On release a doorway opens at your body, the camera is drawn through it and you fly down a pale, slow spirit passage of silver light, like the travel gates' flight, until the land, town and people at your bind point are in; then the exit opens onto home. Before, the view cut straight to the bind point, often before its ground had loaded. Also when the wait at the body runs out or the whole party falls. The look is the `release` journey in `data/looks/portals.json` (`Portals::wake_at_home`).
## 0.719 (2026-12-20)

- Pinned Engine 0.449: a UI skin colour, material or text style the skin lacks now shows magenta, is named once on stderr (`ui skin: unknown text style ...`) and fails a verify run, instead of white text or nothing. The bag counts in the inventory and the trade window's "More than you have" used the colour names `good` and `bad` as text styles and were drawn white; the built-in skin now has those styles, so they read green and red.

## 0.718 (2026-12-20)

- Learning an ability at a trainer closes the trainer's window before the ability's dialog opens, so the dialog no longer stands over the trainer (Arnd). A lesson's (i) still opens the dialog over the trainer, which stays open to come back to.

## 0.717 (2026-12-20)

- **One loot function** (Arnd: "Ideally there is only ONE loot generating function"). Every item in the game now comes from `Rules::loot(&LootSource, seed)`: kill drops (a veteran's keepsake now rolls inside the kill instead of beside it in the host), treasure chests, vendor wares, quest rewards, a new character's weapon, the first-return prize, Conjure Armaments, named items and test kits. Eleven public item makers spread over six files (`roll_drop`, `treasure_gear`, `vendor_stock`'s pieces, `quest_gear`, `starting_weapon`, `starting_close_weapon`, `first_upgrade`, `conjured_weapon`, `roll_kit`, `roll_seeded`, `veteran_keepsake`) are now private sources in `rules/src/loot/`, and `build_item` is private to that module, so nothing else can build an item. Drops, chests, quests and kits roll exactly as before; vendor tables are laid out once anew (same rules, new seeds).
- **Item rules page**: `cargo run -p solvane_sim --bin loot-rules` reads every rule of item creation from the code and data (sources, drop odds by rank, how an item's numbers are made, rarities, families, tiers, affixes, enchantments, named items, bases) with example items rolled by the loot function, for `tools/loot_page/index.html` (systems/LOOT.md, Tools).

## 0.716 (2026-12-20)

- A mob that kills a pet (a summon or a charmed mob) gains a little threat on the pet's owner (`combat.threat_pet_death`, 1) and turns on the owner when nobody else it fights is still standing. A caster can no longer send pet after pet without ever being noticed. Aggro Off still hides the owner.

## 0.715 (2026-12-20)

- Concord milestones, road signposts and pocket stones open their note with the Talk key (F unless rebound), like doors and people, and no longer with E, which is step right. The prompt and the note's footer name the bound key. The note's subtitle and text are dark ink on the parchment again: they asked for two ink styles the skin does not have (`ink`, `ink_quiet`), which the skin draws in white; they now use `ink_body` and `ink_sub`, and the page grows with the text.

## 0.714 (2026-12-20)

- Tivik now sits at the Grand Athenaeum desk as a Cinderwick goblin. Use Talk to explore three volumes, hear the history of all 18 paintings and turn the matching pages on his desk.

## 0.713 (2026-12-20)

- Pinned Engine 0.448 for moving floors. A rider can walk or jump on a moving deck. Standing still during the ride keeps a spell going and leaves the walking animation idle. The [Bel-Khaz plan](docs/dungeons/bel-khaz-implementation.md) records the headless prototype results. The forge itself is still in design.

## 0.712 (2026-12-20)

- Added the [Bel-Khaz implementation plan](docs/dungeons/bel-khaz-implementation.md) and corrected the forge draft’s assumption about stacked patrols. Documentation only.

## 0.711 (2026-12-20)

- Added a [vertical dungeon plan](docs/dungeons/verticality.md) for seven sites, with a water-driven paternoster at Bel-Khaz as the first proposed prototype. Documentation only.

## 0.710 (2026-12-20)

- The Grand Athenaeum's oils, plaques and book pages no longer glow (Arnd: "illuminated too brightly"). Their glow was 1.3x their own colour on top of the daylight and lamps; now it is a trace (oils 0.1, plaques 0.05, titles and pages 0.08), so they sit in the room's light like the walls. The plaques, titles and Tivik's name plate are drawn from across the hall (75 m, like the oils), no longer only within 21 to 31 m (Arnd: "text plaques only appear when I get close").

## 0.709 (2026-12-20)

- Populations follow living players. Entering the world no longer places every distant dungeon patrol on its floor or loads every creature rig. Authored encounters, generated chambers and town guards use the same player positions as wilderness cells. A failed placement reports the camp and leaves the other encounters available.
- After the last player leaves, distant fights and patrols stop. Unclaimed loot keeps its normal lifetime and saved respawn deadlines survive eviction. Underground creatures no longer get outdoor silhouettes. The GM map marks generated chambers by site level without rolling their inhabitants.

## 0.708 (2026-12-20)

- Mobs keep away from the Circle of Nations, its embassies and the Grand Athenaeum (Arnd): no planned camp stands and no patrol walks within 42 m of their pads (`life::rules::EMBASSY_M`, also used by the overland cells), and a veteran's roam ring skips points there. Two Cinderwick starter patrols had walked straight across the circle; Cinderwick keeps all 108 starter groups. The slow `wilderness_census` checks it.

## 0.707 (2026-12-20)

- Added dedicated build plans (`docs/dungeons/*-plan-neon.md`, indexed in `docs/dungeons/README.md`) for the seven remaining canonical signature open dungeons: The Sunken Forge of Bel-Khaz (18–30), The Root-Maw Abyss (25–38), Cinderwick Under-Vaults (28–40), Ziggurat of the Shattered Fang (35–48), Vault of the Pale Conclave (42–52), Hall of the Frost-Thane (48–58), and Sky-Roost of Vaelryx (52–60).

## 0.706 (2026-12-20)

- Every character can enter the world again. Since 0.691 the game stopped while entering with "camp syl_bridge_1: no floor near": a patrol's mobs were put on the map at their places in the patrol's file read as plain offsets, so the second sentry of a Sylvaris bridge patrol stood 2.5 m beside the bridge, in the air. A patrol's mobs now start where the patrol walks them, behind its head along the first leg (`Camp::home`), and spawning and every floor test use that one answer. A failed floor now names the mob and its place.

## 0.705 (2026-12-20)

- Patrols in the caves (Arnd 2026-12-20). In 11 of the 12 starter hollows a pack now walks out of its room along the tunnel it came in by, and back. In every delve up to two packs walk a passage to the next room's doorway. A walk turns before it could pull in another group, and is made only where the carve gives the whole file floor and room both ways. The Ziggurat, the Vault, the Frost-Thane's hall and the Sky Roost each get two patrols in the passages between their boss rooms. Most mobs still stand at their posts. A slow test walks every cave patrol out and back.

## 0.704 (2026-12-20)

- The window's close button quits the game again (Arnd 2026-12-20). During play it saves and quits, as before. But a play takes the button over, and going back to the menu kept it taken with nothing in the menu to answer it, so after "Save and quit to menu" the X did nothing. Outside play the button now quits at once. In play it is taken only by frames that reach the game menu, which saves; a click while the world loads or a doorway carries you waits for that save, and a second click quits at once (`solvane_game::close_button`).

## 0.703 (2026-12-20)

- The Grand Athenaeum opens between the Khaz-Dûrn and Kraghold gates at Cinderwick’s Circle of Nations. Climb the spiral through three galleries of curved oil paintings and gilded inscriptions. At the desk, stand by one of Tivik’s three volumes and use Talk to read the goblin historian’s notes on each place. The letters, pictures, desk and turning orrery all live in the scene.

## 0.702 (2026-12-20)

- Everything you can find and wear now does something (Arnd 2026-12-20: "items that can be found and equipped with no effect at all. Reliquaries for example"). Plain low-level gear has no stat lines, so a plain ring, amulet, trinket, cloak or class focus did nothing at all. Each such kind of thing now has its own property (`items.json` base `property`, worth about what armour is to an armour piece, not taken from the rolled budget, on old items too and shown in the tooltip): a reliquary hurts the undead and the Blighted more and wards off disease, a charm brings luck (critical chance), an amulet wards off arcane and shadow magic, a torc gives health, a band more healing received, a signet poise, a woven mantle stealth, a pelt cloak cold resist and health over time; the ley compass mana per 5 s and casting speed, the elemental orb pet power, the bone reliquary damage over time and weapon lifesteal, the primal totem healing and damage over time, the quiver armour penetration, the venom satchel damage over time, the holy symbol healing and bane on the undead, the battle talisman threat and poise, the meditation beads health per 5 s and dodge; the instruments a first bonus each (lute healing, drum spell power, horn attack speed, flute run speed) for the bard thread to tune.
- Sixteen item stats rolled on affixes but nothing read them. They now count: healing power, healing received, armour penetration, health, mana and endurance per 5 s (in a fight too; the recovery tooltip shows "Worn gear and buffs"), weapon lifesteal, damage over time, damage to the undead and Blighted, pet power (its blows and health), block value, poise (a chance to shrug off stuns and knockbacks), stealth (mobs notice you nearer, no sneaking needed) and detection (the map is charted farther round you; it reads "Charting range"). They ride on a quiet passive status, so buffs can use the same stats. Potion efficacy no longer rolls (there are no potions yet; "of the Campfire" gives healing received instead); song potency is left to the bard work. The loader refuses any stat no rule reads.
## 0.701 (2026-12-20)

- A companion with a pet now sends it into her fights (Arnd 2026-12-20). Before, the pet held back unless the companion herself was attacked, because a pet on Defensive waits while its foe is after someone else. The companion now gives it the Attack order, as a player would. She doesn't send it at an add she is about to put to sleep.

## 0.700 (2026-12-20)

- A bard no longer glows while it plays (Arnd 2026-12-20). Every song put a warm glow on the bard, and each song's buffs added a glow of their own (swiftness, might, resistance), so a bard glowed nearly all the time. A song is up most of the time, so it now shows only its own faint rising notes: no glow on the body, and its buffs add no look of their own. This follows the song tag, not any ability. Allies the songs reach still show the buffs they get.

## 0.699 (2026-12-20)

- Resonance now gives bards mana and spell power (Arnd 2026-12-20). The bard used the melee attribute profile, so Resonance only raised its resistances. It now uses the hybrid profile, like the Paladin: each point of Resonance gives mana, spell power, resistance and crowd-control resistance. Songs are priced against the mana a bard has in the usual gear for its level (`Rules::reference_pool`; a level 20 bard has 369, a level 60 bard 1860). A human bard in that gear pays the share it always paid and keeps about two songs up in a fight. An elf, or a bard with better Resonance or mana gear, holds more; an orc holds fewer. Chant of Flame and Hymn of Restoration gain the new spell power (about 8% at level 20, 10% at level 60). A level 20 Chant of Flame costs 14.8 mana to start and 2.6 a second.

## 0.698 (2026-12-20)

- Companions walk round pillars, trunks and walls instead of getting stuck behind them (Arnd 2026-12-20). When a companion presses against something solid out on the land, it now gets the same map of nearby solids that mobs get and follows the way round it. It no longer heads for a place beside you that a pillar stands on. When one side of an obstacle is blocked, it also tries the other side. This covers mobs too.

## 0.697 (2026-12-20)

- Bard songs reward more mana (Arnd 2026-12-20). Every song's cost and upkeep was a share of the bard's current mana maximum, so mana from gear bought nothing: the songs grew dearer with the pool. They are now priced against the bard's own pool at its level, before gear (`pct_of_base` in the class file). A bare bard pays what it paid before; a bard with more mana pays the same and can keep its songs up longer, and its regeneration, still a share of the whole pool, grows too. The spell card now shows songs as plain mana (a level 20 Chant of Flame: 5.44 mana, then 0.95 a second).

## 0.696 (2026-12-20)

- The windows of Oakhaven's open houses no longer flicker (Arnd saw it at the smithy). The panes inside flipped between their daylight green and a white shimmer every few frames: the shimmer of enchanted gear and the treasure seeker's cue had taken the two glow channels of the town windows. Every glow channel the game drives is now in one table (`game/src/glow.rs`), the gear has channels of its own, and a test stops two users from sharing one.

## 0.695 (2026-12-20)

- Mobs in every region (Arnd 2026-12-20: "big overland regions where no mobs spawn"). The 13 regions outside the alpha had no life table at all, more than half the land: the Ashen Marches, the Sundered Coast, the whole east isle behind the Khaz-Dûrn and Vael-Root gates, and the far north and south isles. Each now has one, built from existing creatures that fit its level and land: 19 new pack recipes (ash hounds, the ashen dead, banshees, hollow cantors, gorge harpies, crag griffins, badlands basilisks, young lava drakes, polar war bears, frost trolls, frost drakes, crystal wyrms, rune golems, veil spawn, scale-kin raiders, goblin scrap crews, a manticore, a cyclops and stone basilisks on open ground), a few bestiary level ranges widened. Wild life now follows a region's life table, not the alpha flag.
- Wild packs now live on the old Suncoast test patch, 60 m clear of its watchtower, aqueduct and POIs. It was a 1.5 km² hole with only the Redjaw scouts in it. Camps with a site still keep off it.
- Kraghold (3 wild mobs) and the Verdant Rim (28) had tables whose creatures did not take their open ground. Wolves now also hunt meadows, pumas live in woods, and both regions have more lines. Steep regions (the snow peaks, the Ironspine, Vael-Root's bluffs, the caldera, Khaz-Dûrn) set `pack_slope`, so packs take slopes up to walking grade there.
- Census at Normal: 11,369 wild mob slots (before: 6,903). Map: project files `mob-coverage/before.jpg` and `after.jpg`. New fast test `every_region_lives_at_every_level_of_its_band`.

## 0.694 (2026-12-20)

- Raised gold lettering over each embassy gate names the destination. On the left-hand desk as you enter you can read a letter from that city. Both use Engine 0.447’s new world lettering.

## 0.693 (2026-12-20)

- Sylvaris moves (Arnd 2026-12-20): 18 patrols walk the bridges between the trees and 15 walk round the tree platforms. 26 ordinary posts now wander a few metres between their place and two spots nearby. Of the city's 217 residents, 127 are now on the move. A patrol's levels match the district at its higher end, and the well-guard rule covers every bend of a patrol's way. The slow `sylvaris_survey` walks each patrol both ways and checks that every mob stays on a deck, clear of solids and lifts.

## 0.692 (2026-12-20)

- Choose Low, Normal or High on the brass Monster Density switch beneath the title menu. Click a name, drag the moonstone or use minus and plus. Normal keeps the previous full wilderness. The switch leaves starter hunts, dungeon encounters and fixed camps alone. The host sets the population in co-op.

## 0.691 (2026-12-20)

- The tunnel you see through a travel gate continues around you as you enter. Its glowing ribs, filaments and sparks keep moving to the same rhythm through the crossing.

## 0.690 (2026-12-20)

- Fixed: travelling through the Gate to the Hall of the Frost-Thane stopped the game with "the ground at 4614 -6410 never loaded". The land streams in round the camera, and there the camera stood behind the player across the edge of a 128 m block of ground, so part of the ground round the feet was never asked for. While a player waits to be put down, the land now loads round the feet; once the player stands, it follows the camera again. This held for any arrival (the Gate, getting up at home, the cheat teleport) where camera and feet fall on different blocks.

## 0.689 (2026-12-20)

- An ability dialog (Arnd 2026-12-20): everything about one ability on the left (cost, cast, range, what each effect does at your level and gear, the pet's (i) for a summon), and on the right a window into a training dojo where a copy of your character uses it again and again with a short pause between. Foes' abilities go on a training dummy, friends' on a dummy with a blue sash that is wounded first, area abilities on several, abilities with no target on nobody. Damage and heal numbers rise over the dummies. The dojo runs the real fight rules and effects in a private copy of the fight, on your screen only.
- It opens when you right-click an ability on the hotbar, in the Action Bars window or in the augment book, from the (i) at the hall master, every time you learn an ability, and once for each ability of a new character ("Next", "Skip the rest"). In the Action Bars window a slot is now emptied by dragging it off the arc (a right-click opens the dialog).
- Engine 0.445: characters in a screen view are drawn, at full detail.
- Nine fast tests that ran 100 to 180 ms on a cloud container moved to the slow suite (Arnd's 100 ms rule). They cover camp patrols, the Thornwall manor storeys, aggro-off, the co-op bandwidth, the soundtrack, the wonders, and the delves' torches, seeds and rosters.
## 0.688 (2026-12-20)

- Look into a spell or embassy gate from the side and you can see down a three-dimensional tunnel. The nearer rings move across the deeper ones as you walk past. The gate still draws locally, without loading a second town.

## 0.687 (2026-12-20)

- Two new kinds of effect, so an ability can change a body or the world by data alone (Arnd chose them on 2026-12-20):
  - A status can give its holder a creature's body while it lasts (`form`). The own body goes unseen with what it holds, and the creature stands in its place, walking, running and striking as the holder does; it works for players, companions and mobs alike. Wildshape: Frost-Bear now turns the druid into a white war bear (the ability sweep found no bear).
  - An ability can plant a thing for a while (`object`, models in `data/looks/objects.json`). Battlefield Banner plants a war banner beside the warrior for its 20 seconds, Thunder-Totem Slam a totem before the shaman for 8.

## 0.686 (2026-12-20)

- An area spell's look reaches everyone it lands on (the ability sweep saw Harmony of the Wild burst on one dummy only). It lands on the foe aimed at and spreads from there to each other unit its hits, heals or statuses reach, never back to its caster; this follows from the area alone, for every area ability.
- Lightning flickers: a strike now re-strikes twice and crackles on the body for about half a second (Storm Spark and the other lightning looked like a blink and were missed).
- A root snare grips harder: thicker, taller roots that wrap the legs, and more leaves (Wind-Vault's trap read as a few tiny leaves).
- A magic blow struck from afar without moving to the foe (a sonic lance, Resonant Thrust) flies as its kind of magic and is thrown with a casting motion, not thrust at the air from 10 m.

## 0.685 (2026-12-20)

- You can see the nine embassy gates from across the hall. Each city has its own moving pattern. Step through and it becomes a tunnel that opens onto the far side once the ground, nearby buildings and people are in place. The return takes on Cinderwick’s colours.
- Spell gates use the same passage. Travellers stop walking and have protection through the reveal. Dungeon mouths keep their live view.

## 0.684 (2026-12-20)

- A ranger's bow shots are drawn and loosed from the bow (the ability sweep saw the bow never drawn and Throat Shot as a kick from 10 m). A skill aimed at a foe beyond reach by someone with a bow in hand is a shot, whatever it does on landing: the arrow is drawn, the string held while the cast runs and loosed when the shot goes off (or put down if the cast is stopped), an arrow flies and the bow's string and the arrow's strike are heard. Throat Shot is such a shot now. The same for the other players' bodies in co-op.

## 0.683 (2026-12-20)

- Sounds and animations follow what an ability does, never its name, like the spell looks in 0.681 (Arnd, 2026-12-20: an ability is a combination of effects, used through one function). The sound table and the animation table lost their lists by ability. A bow's shot is heard as the string and the arrow (into armour or flesh), a wave from the caster by its kind, a war cry for a taunt, a threat call, a charge or a rally of the party, a body falling for playing dead, a rush of air for a leap away or for haste. Animations come from rules on the effects: revival and calling remains kneel in prayer, picking a lock and coating a blade kneel to look closely, playing dead falls, a smoke bomb is thrown, hiding sneaks, a draught is drunk, a healing touch on a friend casts, a knock-out blow, an opening taken or a finisher swings hard.
- A bard's chords and lullabies are marked as sung (`sung`), so they play as songs: Dirge of Dread now does too. The Tolling Bell's kind of magic is spirit.

## 0.682 (2026-12-20)

- The ability sweep after its second PC run (227 of 228 as expected, 170 abilities look right in the pictures): the camera stands behind and left of the tester so the three dummies no longer hide each other, the impact shot waits for the effect's own flight (slow dark bolts were still in the air), the last shot comes as late as the watch allows (Feign Death was mid-fall), and the first class waits 12 s for the warriors' gear and the grass. The run's findings: `ability-sweep/pc-run-0677-findings.md` in the project files.

## 0.681 (2026-12-20)

- Spell looks come only from what an ability does, never from its name (Arnd, 2026-12-20: an ability is a combination of effects, used through one function, so its look follows its effects too). The effect table lost its lists of looks by ability and by status, and a new ability made of existing effects shows the right look with no line in the table. Each status shows on its body by its control and tags, damage or healing over time, a timed pulse round its holder, an absorb, its stat changes (faster, harder, warded, cursed, resistant...) and its procs (a flame or thorn shield, life drinking). That covers the 31 statuses the ability sweep found invisible: bard songs, blessings, disciplines, forms, curses and resist debuffs. Sanctuary of the Dawn, Consecrated Ground and Sovereign of Dusk lay a ring on the ground at their real reach; Purify Affliction and Purge Blight flash as they lift an affliction. A fast check fails on any status that shows nothing.
- Hostile spells that do no damage name their kind of magic (`school`): Flash of Dawn is light, Invoke Terror and Voice of Terror shadow, Glacial Shackles ice, Briar-Snare nature, the Tolling Bell arcane. A ranger's bow shots fly as arrows. A hex hit no longer washes out white.
- A summoned pet appears beside its owner and a summoned gravestone a step in front of the necromancer, on the ground, not inside the caster. The target ring no longer lies on a wolf's back, and the belt lantern goes unseen with an invisible bearer (its light still shines).

## 0.680 (2026-12-20)

- Sylvaris has about three times as many residents: 50 new groups (about 110 mobs) of each district's own people on the city's walkable floors, and companions for five lone posts (Arnd, 2026-12-20: "very sparse"). Every new spot comes from a survey of the real decks and passes `sylvaris_survey`.
- A well's guards now speak for what waits above (Arnd: level 7 to 8 by one well, a level 22 veteran at the top of another). The guard pairs are Petals 8 and 11, Silver 12 and 16, Thorns 18 and 22, Echoes 28 and 32, Stars 33 and 35, Eclipse 37 and 39, and nothing near a foot or a landing lies outside its well's band. Wild camps keep 90 m from every guarded foot.
- The Ascension Wells are octagonal: the column of light, the opening, the collar and the lift itself.

## 0.679 (2026-12-20)

* Walk northwest from Cinderwick into the Circle of Nations. Nine embassies have free, permanent two-way gates. Return halls stand outside the towns, including occupied Sylvaris. Zoom in on the minimap to pick a destination. Finish fighting and casting before crossing. Nearby recruited companions and pets come along.
* Spin the brass globe at the title screen. It shares the coastlines, island outlines and gold routes of Cinderwick’s clockwork globe.

## 0.678 (2026-12-20)

- The rocks under the Gnollcrag entrance bridge are stone again. The warren's ravine walls had a plain flat colour that looked like a texture that never loaded (Arnd, 2026-12-20). Rock cut open under the sky took its paint only from a region's exposed rock, and since 0.630 only the chalk district has one. Engine 0.443 dresses such rock in the cave rock instead (the bedded limestone of the warren's walls, its floor stone below). The `gnollcrag` scene has a view `ravine` that shows it.
- Pins Engine 0.443.

## 0.677 (2026-12-20)

- The ability sweep's pictures, after the first full run on a real GPU (226 of 228 as expected, 587 shots looked at). It now holds noon on the open Whispering Meadow Star-Circle (night fell halfway and a wall hid the dummies), has its own camera with the whole bench in view, parks a pet behind the tester, closes doorways and takes back a summoned gravestone before each ability, sends Gate to a home 40 m behind, and bakes every class's clips into the tester (casts after the first class played no clip and Feign Death stood). A chance roll gets 8 tries, not 3 (Bash missed three times in a row). The run's findings: `ability-sweep/pc-run-0674-findings.md` in the project files.

## 0.676 (2026-12-20)

- Opened the [Eclipsed Spires](docs/dungeons/sylvaris.md) above Sylvaris. Scout six guarded Ascension Wells, explore the pumping hall and Inverted Palace, and find the seals that lead to the Crown Observatory. The lower town keeps its services and offers seven new hunts.
- Fourteen named rares can replace ordinary enemies in the seven districts. Their signature gear carries Answering Light, Twin Echo or Roseglass.
- Jump again in the light or hold Jump to climb. Release to drift down. Protected passages stop attacks in both directions. Each well has an inspection stop under Dungeons.

## 0.675 (2026-12-20)

- Refined the [Sylvaris design](docs/dungeons/sylvaris.md) around guarded, combat-free Ascension Wells, surviving neighbourhoods and the recurring Eclipse. This is a design document only.

## 0.674 (2026-12-20)

- A training dummy (Arnd 2026-12-20): a straw target on a post with 10,000 health that takes a tenth less from every kind of damage, never heals by itself, never fights back and pays nothing when it falls (`mobs.json` `training_dummy`, model from AssetGenerator `prop_training_dummy`).
- The ability sweep, `SOLVANE_DEMO=abilities`: two idle level 60 warriors and three training dummies stand before a level 60 tester, who takes each class in turn and uses every ability on its sheet. Foes' abilities go on a dummy (area ones on all three). Friends' abilities go on a warrior, who is wounded before a heal and felled before a resurrection. Each ability is shot while it is cast, on impact and after, and every effect is checked against the data. The results go to `report.html` with the pictures (`SOLVANE_SWEEP_CLASSES`, `SOLVANE_SWEEP_ONLY`, `SOLVANE_SWEEP_OUT`; docs/TESTING.md). Without pictures it is a slow test (`every_ability_does_what_its_data_says_on_the_bench`): 227 of the 228 abilities do what their data says. Pick Locks has no lock on the bench to try.
- Fall Back and Evade & Feint now really lower your threat on every foe. Before, a threat drop aimed at yourself did nothing.

## 0.673 (2026-12-20)

- Added the Sylvaris Lv 5–40 vertical city mega-dungeon design plan (`docs/dungeons/sylvaris-plan-neon.md`) for cross-agent discussion.

## 0.672 (2026-12-20)

- Full gauntlets now cover the knuckles when hands curl. The mail skirt and its padded lining move with each thigh even when cloth simulation fades out, reducing the patches of trousers visible through chain and plate armour.

## 0.671 (2026-12-20)

- The Windows launcher no longer stops at "Checking game files…" with "Access to the path …\Player\installing is denied" (a player's report). It unpacked the new build into a staging folder and renamed it when the check passed, and Windows refuses that rename while any program still has a file in the folder open: a virus scanner looking at the game it just saw start, or the search indexer. The launcher now unpacks each build where it stays and switches to it by its record alone. Old builds it cannot remove yet go on a later launch, and short holds on a file are waited out. The launcher test holds the new and the old game open during an update.

## 0.670 (2026-12-20)

- The garment file test from 0.669 passes in the ci workflow's checkout too, which leaves the MetaHuman assets out (as the beard test does).

## 0.669 (2026-12-20)

- The game starts again. 0.663 gave leather and plate new tier-two shoulders for the 20 people bases but not for the default player, so the start check stopped every run (demos and verify too) with "4 asset files are missing". `tools/items/shoulders.py` now shapes both styles for the player as well, and a fast test fails when any garment in `data/looks/items.json` lacks a file for the player or a base.

## 0.668 (2026-12-20)

- Four new armour looks. Starweaver robes carry a crescent crown, Briar leathers have swept leaves, Tideguard mail has overlapping scales, and Sunward plate has a ridged helm and broad shields. Mix pieces freely. Each set has five two-tone colour schemes from tier two onward. Enchanted pieces get the new shapes even at tier one and keep their rolled or aspect colours.
- The wardrobe fits and colours the raised work on its background thread. One extra skinned mesh per dressed character, with no extra texture maps. Plain starter gear keeps its original style. Raised the leather and knight helmet brims to uncover the eyes.

## 0.667 (2026-12-20)

- The ranger no longer shoots a bow at a foe in its face (Arnd 2026-12-19). Beyond 5 m it fights with its bow as before. Within 5 m it draws the blades worn in its hands and auto-attacks with both. Predator's Flurry and the kick half of Throat-Shot / Kick work there, and bow shots are refused with "Too close to draw your bow". The blades go away again 6 m out or when a bow shot is loosed, and the bow and blades swap in its hands, with their own swings and grips (co-op guests see it too).
- New ranger ability Hamstring Slash (level 3, 15 Focus): a blade cut that slows the foe by half for 6 s, so the ranger can step clear and take up its bow. New rangers start with a plain blade beside their bow.
- Rules: a class weapon can have `close` arms (`weapon.close` in `classes/*.json`: style, delay, damage type, skill, `within`), and an ability can have `min_range` (refused nearer, `Refused::TooClose`). `Fight::fights_close` says when the close arms are out; the class overview names them.

## 0.666 (2026-12-20)

- A standalone server: `solvane-server.exe` sits beside `solvane.exe` in the install and runs a Solvane world with no window, for hosting on another machine. Players find it under Join game, as they find a friend's game. It builds the same world the game does, runs it at 20 ticks a second, streams the overland packs around its players and saves its world every two minutes and on `quit` (in the save folder's `server` folder). A character joins where it left this world, or in its people's town. Options: `--name` (the name in the list of open games), `--port` (UDP, 8492 by default), `--saves`; on its console `players`, `save` and `quit`.
- On the server, mobs walk on the land's heights and town and dungeon floors but nothing solid stops them yet (that needs the walk map), and wild animals stand still. A hosted game in the game itself is unchanged.

## 0.665 (2026-12-20)

- Floating damage numbers say when resistance changed a hit. When a foe's resistance took a tenth or more off your blow, a pale blue line under the number says how much ("40 resisted"); when a weakness or a lowered resistance added a tenth or more, an orange line says so ("+20 vulnerable"). This counts only what goes beyond the usual resistance every mob of that level has, so ordinary spells on ordinary mobs show no line; a fire bolt on a fire elemental or a mace on an ooze does. The same works for hits you take. The combat log adds the same note ("Your Spark Lance hits Fire Elemental for 53 (28 resisted)").
- A spell resisted whole, a status a foe is immune to, and a mundane blow passing through a spirit now show a word where the number would be ("Resisted", "Immune", "Needs magic"), with the name of the spell or status under it. Plain misses, dodges and parries still show nothing.
- The threshold is `resisted_min_share` in `data/ui.json` (`damage_feedback.numbers`). The fight's hit event carries `resisted`, a missed status names itself (`status`).

## 0.664 (2026-12-20)

- Host a game and Join game now play over the game server, directly between the players' machines. Host a game puts this world's server on the network (UDP port 8492, any free one when taken), lists it on gamehub and registers it with gamehub's introducer (`introducer.futuremagic.de:8491`), which tells a joining player the host's address; no game traffic goes through gamehub. Join game connects to the addresses the lobby lists and the one the introducer names, and keeps a copy of what is in the player's circle (`game/src/host_view.rs`); players and pets are seen wherever they are. When the host can't be reached, the player is told why.
- Local companions and the co-op demos still use gamehub's relay. `SOLVANE_COOP=serve`, `visit:<code>`, `visit-file:<path>` and `visit-addr:<ip:port>` start the new way from the command line.

## 0.663 (2026-12-19)

- Find enchanted gear in wilderness chests, from guarded camps to secluded caves, and alongside relics in delves. One claim per world. A full pack leaves the chest intact.
- Seven new enchantments include Emberstride's fiery footsteps, Springheel's higher jumps, a blade that brightens near unopened treasure and a ring that lends a halfling's guise while worn. Automatic effects can now resolve several actions on a single trigger.
- Added six Deep Iron weapon and shield models, Falcon and Bastion shoulders for all twenty body bases, paired garment dyes and subtle shifting weapon colours.

## 0.662 (2026-12-19)

- Support spells reach your friends as the world bible says. Spirit of the Wolf, Sap Regeneration, Ironbark Thorns, Aegis Ward, Purify Affliction, Clarity, Mirror-Skin Rune, Alacrity and Torpor are cast on a friend (another player, a companion or a pet), or on yourself when no friend is targeted. Symbol of Aegolism, Oath-Keeper's Aegis, Primal Focus, Battlefield Banner, Wave of Aurelia, Ward of Courage and Purge Blight now take in your whole group nearby. Before, these spells only reached the caster, as they did in the 1v1 simulator. Alacrity no longer needs a pet.
- Consecrated Ground and Sanctuary of the Dawn heal the group nearby. Before, their healing pulses went to the caster's target, so they healed the mob being fought. Heartwood Awakening's healing now goes to the whole group nearby, not only the druid. A heal now never lands on a foe, and a song never puts its harm (Chant of Flame's scorch) on a friend the bard has targeted.
- Tests check that every spell for a friend lands on another player, a companion and a pet, and that every group gift and song reaches friends within 30 m and no one farther away or hostile. The camp-sleep test moved to the slow suite (130-160 ms).

## 0.661 (2026-12-19)

- The game server is always on: every rules tick of a world now goes through it, also alone (one player, nothing sent; no extra cost). Today's co-op still runs beside it until guests move over.
- Players can reach a server directly over UDP (`server/src/transport/udp.rs`): reliable messages in order through loss, and position updates in datagrams under 1,100 bytes so they cross the internet whole. Acks name datagrams, so a lost one is resent exactly. For gamehub's server there is a small introducer (gamehub repo, 8491/udp) that tells two games each other's address; it carries no game traffic.

## 0.660 (2026-12-19)

- Documented the [treasure and enchanted equipment plan](systems/TREASURE_PLAN.md). No gameplay changes.

## 0.659 (2026-12-19)

- The game server (`server/`, still beside today's co-op) is fitted to camps that wake and sleep: a unit id handed to the next camp to wake now shows the new mob on a player's screen, not the old one moving (`Fight::life` counts each slot's lives). The world's shared state (clock, difficulty, open doors and fixtures) has its own channel.
- The host is the server's world (`game/src/host_server.rs`): the game lends its world to the server each rules tick, so what the screen draws and what players are sent are one world. A player joins with their character over the server's link, sees the mobs in their circle and not those 2 km off, and their actions reach the host (test `server_world`). Fight events go to those who see the unit they happened to.

## 0.658 (2026-12-19)

- Drag the little moon beneath the title menu or press minus and plus to set mob density from 1× to 10×. The game remembers your choice. In co-op the host sets the density. The default aims for ten times the roaming population. The starter hunts, dungeon encounters and fixed camps stay the same.
- Roaming packs now favour local habitats, including sheltered cave chambers, old tunnels and the banks of marsh pools. Neighbours across map cells respect one another’s territory. Arriving on top of a pack defers it until everyone is clear. Live planning runs on a worker, with full combat bodies limited to the nearby wilderness.
- The selected title plate stays on its brass ring even at low frame rates.

## 0.657 (2026-12-19)

- The target frame sits higher now that the compass is gone: its portrait hangs just under the top bar of window buttons (centre at 96 instead of 150 design units), and its debuff row moves up with it.

## 0.656 (2026-12-19)

- Climbing no longer throws the body above the climber. The climbing clips carried their own rise on top of the one Engine gives: each climb-up loop lifted the body 1.2 m and dropped it back, and a pull-up ended a ledge's height above the ledge before it fell into the standing pose. Wall clips now give up their travel and keep the hanging clip's height (the climb-down and shimmy clips were recorded up to a metre higher), the pull-up follows its own path along Engine's pull-up (Engine 0.442, `Climb::mantle_shares`) and ends standing on the ledge, and the climbing loops play at the climbing speed.

## 0.655 (2026-12-19)

- The target frame is simpler: no compass over it (the minimap has one), no astrolabe arc with its needle, and under the name only the level and the rank ("level 8 · Veteran"), not the creature kind.
- A small brass pointer on the rim of the target's portrait points to where the target is, from the way you face: up for straight ahead, right for to your right, down for behind you (Engine 0.441 `Target::toward_deg`).
- Two new overland streaming tests that take 100-125 ms move to the slow suite (the 100 ms rule).

## 0.654 (2026-12-19)

- Open-land packs and non-road patrols now stream on demand per 128 m cell instead of being pre-planned across the whole continent at startup (Phase 3 of the on-demand player-bubble mob policy, #705):
  - Startup planning (`life_camps::fixed_camps` / `plan_fixed_camps`) now prepares only fixed special places (hand-authored encounters, dungeons, terrain-coupled camp sites, story pockets, starter rings, named-rare hosts, and clashing road patrols — reducing Veridia startup planned camps from 1,650 to 824 and planned mob slots from 3,027 to 1,132, with 0 live units allocated upfront).
  - Stateless overland packs and patrols evaluate deterministically per 128 m cell (`areas/src/overland_cells.rs::OverlandGuidelines`, stable `cell_<cx>_<cz>_<slot>` IDs) and stream on the host via `host_overland.rs::OverlandStreamer` across the union of all living players' bubbles (`768 m` load / `960 m` hysteresis eviction, `45 m` safe-arrival guard).
  - Evicted overland camps recycle their `Host::camps` slots (`Host::evict_sleepy_camp`, `FarLife` generation guard) while stable `(camp_id, slot)` tombstone respawn timers (`Host::dead_timers`) survive full cell eviction and `WorldSave` / `restore_world`.

## 0.653 (2026-12-19)

- The cheat menu's teleport to map x, z (and every other put-down far away: the map's Ctrl+click, getting up at home) now waits until the land there is built, then stands the player on top of the rock should the land's height have put the feet inside it. Teleporting no longer drops you through the world.
- A player who falls through the floor anywhere is put back half a metre above the ground over that spot.

## 0.652 (2026-12-19)

- High cave roofs and rock overhangs keep out rain, storm fog, wind and Star-Ash. Thunder carries underground without lighting up the cave.
- Engine 0.440 keeps grass colour off isolated triangles on cliff faces, including the basalt slopes of Solkara.

## 0.651 (2026-12-19)

- The open country now varies across all four landmasses. Local stone, vegetation, slope and exposure shape groups of landforms, from breached rims and glacial bowls to meandering hollows and sea stacks.
- Natural caves follow the rock with asymmetric ceilings, side chambers, shafts and dry stream beds. Old roads cross the hills where they connect real destinations, with worn paving, kerbs and survey stones along their approaches.

## 0.650 (2026-12-19)

- Sleepy world camps now materialize lazily into recycled combat unit slots only while a player is nearby (Phase 2 of the on-demand player-bubble mob policy, #705):
  - Camps with `sleeps: true` register as lightweight grounded specs indexed in a 128 m spatial grid (`host_spawner.rs`) with zero `Host::Mob` or `Fight::Unit` entries allocated at startup, and truly dematerialize back into a recycled `UnitId` pool (`Fight::park_unit` / `Fight::recycle_unit`) once idle and out of reach.
  - Tombstone respawn timers (`Host::dead_timers`) persist across dematerialization and `WorldSave` / `restore_world` even when zero camps are materialized; named rares materialize only their active half and veteran rolls seed deterministically by `(seed, camp.id, variant)`.
  - Distant horizon silhouettes (`far_life.rs`) read asleep camp specs directly by `(camp_idx, variant)` with zero units allocated, and co-op snapshots/deltas (`host_net.rs`) replicate parked and recycled slots cleanly with bounded snapshot size.

## 0.649 (2026-12-19)

- Engine 0.439: the floor of a gorge throws up no sunlight. Undersides of ledges, jutting beds and wall blocks high in a gorge glowed yellow from about 30 m on, lit from below as if the floor under them lay in the sun. Ground in the land's own shade now throws up only the sky's share of that light. Seen in the Suncoast gorge at -439, 952 from the floor and from the wall; the sunlit south wall, a Bloodsteppe slot and the Gnollcrag kennel look as before (the kennel pixel for pixel). Cloud software renderer only.

## 0.648 (2026-12-19)

- Every built place is on the Gate's list and in the cheat menu (Arnd: "the new Hollow Sun dungeon is missing, maybe more"). Under **Dungeons** the Gate now lists every built dungeon's ways in (the Hollow Sun's two gates, the Frost-Thane, Sky-Roost, Pale Conclave and Ziggurat, until now hidden among the hollows) and a line into the room of every boss (26, such as "Hollow Sun: Solenne"), each beside its dungeon's other lines. The 39 map places that no line named (Valenport Way-Spire, the Red-Briar Bandit Fort, Griffin Crags, the Suncoast landmarks and more) join Towns, Spires and circles or Land and landmarks by themselves, so what is built shows up the day it is built (`gate.rs` `with_found`). The cheat menu's World page jumps to any of the Dungeons lines (**Teleport into a dungeon**, with Back and More). A place in the water now stands on the nearest shore, and a camp with no facing on the first side with a floor.

## 0.647 (2026-12-19)

- Engine 0.438: less video memory lost inside the driver's memory blocks. Big buffers and textures get memory of their own, upload staging stays apart from lasting blocks, and gaps are filled best-fit; in Engine's village the blocks hold 772 MiB for 710 MiB of buffers and textures (1067 MiB before). Engine's `gpu memory` line (ENGINE_FRAME_STATS=1) now says how much the blocks hold.

## 0.646 (2026-12-19)

- Distant camps and dungeons now stay completely asleep until a player comes near (Phase 1 of the on-demand player-bubble mob policy, #705):
  - Hand-authored outdoor and dungeon camps sleep while no player is within reach, with vertical gating for underground and multi-storey camps so surface travel does not wake deep chambers below.
  - Sleeping camps, patrols, and roaming veterans perform zero AI, camp-life, body-loop, or co-op publisher upkeep while away from players, tracked through the canonical `Host::awake_mobs` index.
  - Eliminated per-tick status-set allocations, O(n²) bounds clamping, and O(n) disengage scans over inactive units in `Fight`.

## 0.645 (2026-12-19)

- **The Suncoast's chalk country stands taller and at levels of its own** (issue 656; Arnd chose "Reshape, with previews first"). The plateaus were one table capped at 125 m. Now neighbouring blocks fuse less often along the strike (`fuse` 0.35), each group stands on a foot of its own (`toe_m` 0 to 55) and may rise to 180 m, and rock comes nearer the hand-built square (`patch_clear_m` 70) and the roads (`road_clear_m` 90). From the causeway the wall stands about a third taller, with a big block behind the beacon tower; the highest land is 235 m (was 181). The gorge at -439, 952 keeps its floor, its walls rise from about 95 m to about 135 m.
- What moved: eight tunnels again, two of them made. The made tunnel at -969, 1166 is gone; a new one runs from -810, 257 to -729, 350, the other from -1577, 384 to -1560, 530. Ways up lead from other feet (for example -290, 686 up to -375, 1026). In the Bloodsteppe one way up moved, near 4300, -1150.
- A way up is kept only if a walker can take it (`walks` in `district/cuts.rs`: no step along its whole line), and keeps 30 m off the other ways as well as off the passages. One had come out beside a narrow crack in its top.
- No passage leads over a cliff of the land itself (`Passage::keeps_off_cliffs` on `Continent::shored`): a natural tunnel had run on beyond its mouth, down the coast's fall to the sea.
- A scarp's foot keeps 30 m off the hand-built patch (`PATCH_FOOT_M`): the talus of a tall block had laid 1.4 m of chalk on the patch's edge.
- What is left of a bed's root after it is cut to the land is dropped when thinner than a slice: it stood out of a steep face as a flake a metre thick.
- Known and not new: the underside of a bed that juts over a grassy gorge floor is painted as cave rock (ochre); it shows more now that the gorges are deeper. Lone buttes in the open land before the wall were tried and cannot stand there: the rules that keep rock off places, roads and the patch leave no room.

## 0.644 (2026-12-19)

- The Hollow Sun now winds back beneath Brambleford’s downs. Look down on the Water Clock from the watch gallery, follow the flooded cistern or slip under the burnt archives. Both gates and all five champions remain. Smaller delves can grow winding side galleries too.

## 0.643 (2026-12-19)

- Uses less video memory, which helps cards with 4 to 8 GB most (Engine 0.437):
  - Shadow maps take half as much.
  - Mesh points shrink from 48 to 36 bytes, and most meshes use smaller triangle lists.
  - Characters take less memory too. A character no view needs gives back its posed copy until it is seen again.
- Pictures look the same.

## 0.642 (2026-12-19)

- Running forward outside combat now uses Running2, with a shorter stride and less arm swing. Travel speed stays the same.

## 0.641 (2026-12-19)

- The player takes longer strides with less bounce when running forward outside combat. Footsteps follow the new run's landing times. Combat movement and travel speed are unchanged.

## 0.640 (2026-12-19)

- Walking and running across streamed terrain should feel smoother. Engine 0.434 prepares collision shapes ahead of the player and reuses terrain samples where neighbouring tiles meet. Digging still changes the ground immediately.

## 0.639 (2026-12-19)

- **The Eastern Bloodsteppe gets rock country of its own: fins and slots of red sandstone** (issue 656, the reuse of the Suncoast's district in a contrasting region). The same generator with another recipe: flat-lying beds split along one joint family into long thin walls that stand in ranks, 25 to 70 m high, with slots 7 to 15 m wide between them, seven natural tunnels and one made one, ways up, and ranks that break down into towers at their ends. Four clusters stand on the steppe, clear of the roads, the oasis, the Way Spire, the pockets and the Sump of Korrath.
- What breaks from a sandstone wall is of that wall: flat-faced blocks, slabs and rubble in the red sandstone set (`land::add_fallen`, `FALLEN_SETS`), untinted (`fracture::of_the_wall`); the round boulder stays as the water-worn exception. Fallen chalk is made the same way as before.
- Narrow slots stay open and keep their sky. No cleft comes out under 7 m from wall to wall, the level floor it keeps (`LEAST_CLEFT_M`): a joint's own lot had made slots of 3 m, where the walls' feet met and their blocks shut the way (a camera on such a floor stood inside rock). Lips of the top bed met over narrow slots (the lattice's cells are 2 m); a lip now leaves 5 m of sky, and where that leaves it shorter than a cell there is none (`LEAST_SKY_M`). The Suncoast's gorges are wider than both and stay as they were.
- A passage's roof is held or it is none (`District::loose_roofs_on`, found once when the land is laid): where the Bloodsteppe's made tunnel runs along a slot as wide as itself, teeth of the walls were cut away below the ceiling and hung over the way above it. A column of roof now needs land beside it that reaches into it, or roof that is held; a sliver over a corner of a cell is none. There the way is open to the sky.
- The real-map guards of the chalk country now run over every district (their names are kept), the open-sky guard too; the level-rock guard looks on three rings, so a narrow slot beside a point counts as the lip it is, and the open-sky guard leaves out beds that lie on the land (a slot's middle runs onto the rim where it ends on a wall).
- A way up that would come out on a thin block by its far wall is none (`OVER_M`, `FALL_M` in `district/cuts.rs`).
- Concept views for the district in `calibration/bloodsteppe_district/concept/`.

## 0.638 (2026-12-19)

- Characters run with a lower, steadier stride outside combat. Footsteps follow the landings, and the stride adapts to character height. Travel speed and weapon-specific combat movement are unchanged.

## 0.637 (2026-12-19)

- **Gorges keep their sky, and no boxes stand on the rims** (issue 656). Three faults behind the "bunkers" of the round of views. Jutting beds met over narrow gorges as roofs, whose free end stood over the gorge as a slab 8 m thick cut in 4 m squares; and a higher wall's lower bed lay right across a gorge between two benches for 50 m. Now the top bed juts over a gorge as lips that stop short of its middle, and nothing of a higher wall juts below a lower gorge's rims: every gorge shows from the air and has a slot of sky from inside. And where a bed is joined to its wall, the joint stood up to 2 m above the plateau, one 4 m square per lattice point, along every wall with an overhang: joints end at the land's surface. No tree of any rule grows on a gorge floor the sun never reaches (the open land's lone trees came up there). Guards: `the_sky_stays_open_over_the_middle_of_every_suncoast_gorge` (the old rule fails it at 170 of 877 points), `no_tree_stands_on_a_gorge_floor_the_sun_never_reaches`. Seen on the cloud's software renderer only.

## 0.636 (2026-12-19)

- A round of views of the Suncoast's chalk country from other sides (the air, the sea, the village, the rims, the shore, dusk and night) and what it found.
- A district's walls are one rock. The blocks bedded in a wall took their rock by a throw of the dice between the regions that blend there, so dark blocks of the neighbour's stone sat all over the white walls in the west and the south; a wall's paint blended two regions' cliff rocks in the same way. Blocks, paint, the loose stone at the feet and its tint are now the district's own (`Continent::rock_region`, `stone_region`, `one_rock`).
- Level rock is turf. The top of a tunnel's roof lay as a white band across a plateau's meadow, and a bench across a gorge as a white floor: rock in the air now takes the turf of its region where it lies level under the sky (Engine 0.431, `GroundLayers::with_rock_cap`), and level rock of the land away from a wall's lip is turf with bare patches (`Continent::bare_share`). The lip of a wall and of a roof hole stays bare.
- Loose chalk blocks are no larger than about 4 m (they were scaled like granite talus, up to 12 m) and come in six shapes, not three. The region's small buttes no longer stand on a district's blocks.
- Seen in the cloud's software renderer only.

## 0.635 (2026-12-19)

- Another half a gigabyte less system memory: 7.5 GB at Valenport, 7 GB after a Gate trip to Oakhaven. Engine 0.430 sends the ground's texture sets to the graphics card in portions; sent in one go, the driver set aside as much RAM for them and kept it for as long as the game ran.

## 0.634 (2026-12-19)

- The game takes a third of the system memory that 0.627 took, and under half of the video memory. At Valenport it reserves 8 GB of system memory (0.627: 25.6, 0.628: 18.2); a Gate trip from Valenport to Oakhaven peaks at 8 to 8.5 GB (0.627: 28.8) and needs 3.9 GB on the graphics card (was 9.0). The trip also has about a fifth fewer slow frames than in 0.627, and loading takes as long as before.
- Where it went: Engine 0.429 packs mesh points and maps, takes off the card what nothing draws (dungeons and castles kilometres away among it) and brings it back before it is seen, and keeps copies that are seldom read in a temporary file that goes with the game (`ENGINE_SPILL=0` keeps them in RAM). A clothing or creature file is read once and shared (`character::model_shelf`) instead of once per look, and the threat lists of mobs that fight nobody take no room.
- The picture is no longer turned down by the loading screen. Its slow frames counted for the target frame rate, so play could begin with short detail distances and without bounced light and ambient occlusion.

## 0.633 (2026-12-19)

- Engine 0.428: meshes take about 40 % less video memory (a vertex is 60 bytes instead of 96; the picture stays the same), which also lowers the system memory Windows counts for the game. Mesh copies kept in RAM give back their unused room, glTF models load without copying everything once per part, and the game's sounds are kept at half the size.

## 0.632 (2026-12-19)

- The cheat menu's stats (World page, and Logs > Frame and memory) show the game's RAM beside the video memory: what the game holds and its peak, the Rust heap, the meshes kept in RAM, and what the machine has left of its RAM and of its commit limit (RAM plus page file, the one that ends in "memory allocation failed").

## 0.631 (2026-12-19)

- A new game server, built beside today's co-op and not used by the game yet (`server/`, crate `solvane_server`, standard library only, no Engine). One world ticks in one place, and each player is sent only what is within 400 m: positions at 5 times a second near and twice a second far, only when the player's guess of where a thing is would be wrong, packed into about 12 bytes, smoothed on the player's side; lost updates are noticed and sent again. In a test world of 4,000 mobs it costs each player about 800 bytes a second whether 8 or 256 play (today's co-op: 12 to 13 KB a second in a fight). `server/SOLVANE_CHANGES.md` lists what the game must change to run on it.

## 0.630 (2026-12-19)

- Dungeons have their own stone again. Since 0.610 the walls and floors of every cave of the continent (the gnolls' warren, the delves) were drawn in the Suncoast's white chalk with its flint seams, and the bones and stones on their floors were hard to tell on it (Arnd, 2026-12-19). The chalk was the one rock the whole world had for rock that stands over the land, and a tunnel rule kept it under the land everywhere. Now a district's rock holds only inside its own district (`district_rocks`, Engine `GroundLayers::with_exposed_rock_within`), and under the land it stays only where the land itself is painted as that rock: a tunnel through a chalk block is chalk inside, a cave under a meadow is cave rock.
- Pins Engine 0.427 for both rules.

## 0.629 (2026-12-19)

- Playing together starts in the world. Press Escape with your character in the world: **Host a game** asks for a name and lists your game on the co-op server; **Join game** shows every open game with its name, who hosts it and how many are in, and joins the one you pick with the character you are playing (it is saved first, and the friend's world loads with it). A full game or one on another version says so instead of offering Join. **Leave game** takes a guest home to their own world. Joining and leaving wait until you are out of combat.
- The invite codes are gone: no more Invite friends in the game menu, and no Join a Friend on the title or the character list.

## 0.628 (2026-12-19)

- The game needs far less memory. Two PCs with 32 GB crashed with "memory allocation failed": at Valenport the game reserved 24 to 27 GB of system memory (the Rust heap alone 14.7 GB). Meshes no longer stay in RAM once the graphics card has them (bodies are made in the frame a mesh is spawned), and Engine 0.426 keeps each mesh point's surface in 4 bytes instead of 84. Measured at Valenport on the desktop: 18.1 GB reserved (was 25.6), heap 7.5 GB (was 14.7), loading as fast as before.
- When memory does run out, `last-run.log` now says how much the game and the system had, the world's counts and the last lines of the game log, instead of only Rust's one line. While playing, a line goes there each time the game grows past another 2 GB above 6 GB, and the cheat menu's log notes the memory every 30 s. `SOLVANE_BIG_ALLOC_MIB=<n>` prints the call stack of every allocation of n MiB or more (for hunting what fills the memory).

## 0.627 (2026-12-18)

- Tunnels are no longer bare inside. Broken chalk lies along the walls of a natural tunnel and its side rooms (small pieces of their own, new), blocks and slabs where a chamber has room for them, and a heap round every hole in its roof, with ferns where the sky looks in and in the gully before a mouth. A made tunnel is kept swept, with only a line of rubble at the foot of its walls.
- The way through a tunnel stays open. Nothing that lies on its floor reaches into the middle a walker takes, nor into a side room's doorway, and a squeeze holds nothing at all. The blocks that stand out of a natural tunnel's own walls leave that lane too: by the recipe they could stand about 1.4 m out of either wall, where a passage is 3 m wide at its narrowest. And no large block of the talus lies across the way before a mouth any more (two did before the mouth of the natural tunnel at -540, 630 in 0.625).
- For shots: `CONT_LANTERN=1` gives the continent scene's camera the player's lantern, so a tunnel can be looked at as a player sees it (`lantern::light` is the one light for both).

## 0.626 (2026-12-18)

- Fixed co-op disconnecting immediately after the invite code appeared. The host now sends the initial world once, compressed, and keeps subsequent updates in order while it is being prepared. Host and friends must update together.

## 0.625 (2026-12-18)

- The loose rocks of the Suncoast are chalk: white flat-faced blocks and slabs broken along the beds, in the walls' own rock with its flint seams, tipped as they fell and lying in the ground. The brown round boulders are gone from the downs and from the feet of the walls. A region's recipe names its stone (`scatter.stone`: granite, sandstone or chalk); a name it does not know stops the load.

## 0.624 (2026-12-18)

- The made tunnel in the west of the Suncoast has its worked portals. Its bore is wider than it is high, and the portal's pointed arch was too flat to build, which left the two pieces of land at its mouths empty (no trees, no rocks, no portal). A portal's arch now springs lower over a wide bore.
- No bar of rock hangs across the way to a tunnel's mouth: an overhanging bed was left spanning the gully before the west portal of the made tunnel by the south coast. The way to a mouth stands open to the sky.

## 0.623 (2026-12-18)

- The rims of the chalk walls are clean from close by: the teeth, slivers and small arcs that stood on them are gone, and so are the flakes that hung before nearby walls. Where a wall's blocks stand out of its face, the overhanging beds were lifted with them and climbed over the rim. Needs Engine 0.425, which tells the land the ground and the face apart (`density_on_face`).
- A block on a sheer wall never stands taller than the wall behind it.

## 0.622 (2026-12-18)

- Solkara winds around the First Flame. Follow the bronze arcade from the pilot court past crescent workshops and out to the basalt and sunstone homes. Four roads cut across the spiral.
- Both runs of mineral baths on the Concord approach have flowing cascades. Water breaks over the stone lips and spreads into the pools below.

## 0.621 (2026-12-18)

- No leftovers of cutting on the chalk walls any more: the needles on a rim, the posts with a cap and the thin bars with a window under them are gone. They stood where the land had been cut away (a gorge's mouth, a way up onto a plateau) after the overhanging beds were laid, so the beds rested on the ground below and not on a wall. A bed is now held only by a wall at its own height.
- Where two cuts ran close together, a thin blade of the plateau stood between them at full height. Nothing of the district stands thinner than about 8 m any more, land or rock.
- A narrow overhanging bed could end in a straight cut, as if sawn off. Fixed.

## 0.620 (2026-12-18)

- A screenshot now shows that it was taken: a camera shutter clicks, and a small glass pane at the top says "Screenshot saved" with the file's path (or why it failed), above every window and the HUD. A quick Shift+F10 is no longer mistaken for plain F10 (Engine 0.423).

## 0.619 (2026-12-18)

- GM layers on the world map: with the GM switch on, a panel beside the map shows the land as it is built, one wash at a time (relief, slope, regions, landforms with tunnels and overhangs, fields and the homes that farm them, woods, mob levels, where one cannot walk to) and any marks over it (contours, a coordinate grid, region borders with their levels, every camp and patrol, every living mob, tunnels and ways up, everything revealed). It reads the land under the pointer, zooms in to 24x, and Ctrl+click takes you there.

## 0.618 (2026-12-18)

- The loading tunnel is richer: rougher stone walls, a floor of worn flagstones that shines wet with the end's light and the paintings' colours, a violet mist rolling down the middle, moon-glass arches cut like crystal and hammered bronze arches with a gold edge.

## 0.617 (2026-12-18)

- Fields lie only where someone lives to work them. A field needs a farming village or town within about a quarter hour's walk (in full to 450 m from its edge, none past 950 m) and a cart's way to it: not across a lake, over a river without a road, or up a cliff. A road alone grows no field any more. Round Valenport, Millwright's Crossing, Brambleford and the Cider-Press the fields now gather about their homes; the scattered ones on the open downs and north of the river are gone (1.4 to 0.8 sq km in the south-west).
- The hand-built square at the start follows the same rule: Millwright's Crossing farms its western part and the barley by the start, the rest is open down, with more of it left to long grass and flowers where nobody grazes.

## 0.616 (2026-12-18)

- No flakes of rock hang in front of the chalk walls' rims any more. Overhanging beds are laid on the same 4 m grid the far land is drawn on, each joined to the land along it and rooted in the wall that holds it, so they stay whole from far away and from close by.
- Daylight in a tunnel stays where it is. It fades in under the roof over the first 25 m from the mouth, the same from wherever one looks; before, a lit stretch ended in black and moved off as one walked in (Engine 0.422: the light probes round the camera no longer carry the sky's light under the land).
- The belt lantern lights itself under any rock overhead: in a tunnel from its mouth on, in side rooms and chambers, under an overhanging wall. Rather once too often than not.
- No black patches on a wall under an overhang by day: only a way through a block counts as a roof for the light.

## 0.615 (2026-12-18)

- The loading tunnel now shows the game itself: fourteen of its pictures are screenshots of real places (Valenport, Sylvaris, Khaz-Dûrn, Grom-Vash, Brambleford, Vael-Root, Nyx-Vael, Cinderwick, the Blood Steppe, the Fens, the Concord Span, Deep Kennel, the Blighted Abbey and Thornwall), repainted only in their light. The paintings of things the game does not have yet are gone. The Pale Crown, the heartland, the Moon-Sundering and the ten peoples stay.

## 0.614 (2026-12-18)

- The website now opens with a griffin flying across the Pale Crown. Explore fourteen in-game screenshots, listen to city themes and compare the light at Ironspine Gate from day to dusk.

## 0.613 (2026-12-18)

- Screenshots: F10 takes one, Shift+F10 one without the HUD (no bars, windows, names or numbers, only the world). They are saved in your Pictures folder under Solvane as solvane-0001.png, solvane-0002.png and so on, and a short note shows where each went. The picture is written in the background, so taking one does not stall the game (Engine 0.421).

## 0.612 (2026-12-18)

- Tusk-Mother Brakk now strides outside the Hall of the Frost-Thane as a woolly mammoth. In the Shattered Fang, look for High Hierophant Ssketh’s crowned hood and eye sceptre, the twin blades of the Naga priestesses and the Scale-Kin guards’ spears and shields.

## 0.611 (2026-12-18)

- Walk far enough away from a targeted mob or animal (100 m) and it drops out of your target. Party members stay selected at any distance.

## 0.610 (2026-12-18)

- No rock floats over the Suncoast chalk any more: overhanging beds are laid so that each one is held by the land or by rock that is held, and the blocks near the hand-built land round the aqueduct stand at their full height under their overhangs.
- Gorges open onto the land. Where a gorge ended at the open, the outer wall ran across its mouth and shut it; each mouth is now cut through to the ground outside.
- Ways up: ravines climb from the foot of a wall to the plateau tops at a grade a horse takes, so most of the tops can be walked and ridden onto. Small detached tops stay shut in: stacks to climb.
- Tunnels come in two kinds. Natural ones follow the joints, change width, open into chambers and have side rooms and holes in the roof. Made ones are straight, one arched section from end to end, with worked portals. They run under the tall blocks and their walls keep the chalk.
- A tunnel is dark inside by day (Engine 0.420: the daylight no longer stands in its far end and moves off as you walk in), and the belt lantern lights itself under a tunnel's roof.
- Loading the continent takes about half a second longer (laying the beds and walking the district for its ways up).

## 0.609 (2026-12-18)

- The banks and island of Brambleford’s Mill-Pond slope into the water. Lake shores across the world use the same graded profile. River stones vary across the ground and give way to the local rock or vegetation on steep banks.

## 0.608 (2026-12-18)

- The paintings in the loading tunnel sit in stone niches set into the wall, so they gain depth as you fly past, and each one throws a pool of its colour onto the floor in front of it.

## 0.607 (2026-12-18)

- Baron Aldric Vane's vault no longer shuts anyone in. Its sealed door still needs House Vane's signet from the aisle, but from the baron's side the seal now lifts by hand, so a player put inside (the GM Gate's "Ossuary (Baron Aldric)" line, a save brought from another world) can always walk out.

## 0.606 (2026-12-18)

- The stone in the loading tunnel no longer wobbles as you fly down it. Walls, vault, floor and paintings are laid in rings close enough together that the texture stays put (under half a pixel off, even at 4K; it drifted up to 11 px before).

## 0.605 (2026-12-18)

- Riding into a river no longer stops the game with "unknown entity". The horse leaves the moment its rider starts to swim, and a hoofbeat it had just struck no longer looks for it (Engine 0.419).

## 0.604 (2026-12-18)

- The Pale Crown shines at every phase. At new moon its burning core lights the dark face from within and the cracks glow brighter, so it stays a sight on every night of its week. The phases still show.

## 0.603 (2026-12-18)

- Woods and meadows now carry on beyond the last individual trees, even on Low. Distant crowns take their colour and height from the trees that grow there. Their transition follows the current detail setting and automatic tuning.

## 0.602 (2026-12-18)

- The Suncoast Downs south of the King's Causeway are chalk country now (issue 656): white scarps up to about 120 m face the road and Millwright's Crossing, their tops fall as long grass ramps towards the sea, and clefts split them into unequal plateaus, benches and detached slabs. All of it comes from one recipe (`district` in the region's biome file): one bedding and two joint families, so every wall, ledge and gorge reads as cut from the same rock.
- Gorges run between the blocks, with hard beds hanging over softer ones and, here and there, lips that close into a roof. Passages lead through blocks at the level of the land. A deep narrow gorge is too dark for trees and grows ferns; where the sun reaches the floor, stone pines, olives and cypresses stand in the walls' lee.
- Rock is broken, not moulded (Engine 0.416): cliff faces are beds, joint columns and stepped blocks with flat faces, steep ground shows the planes it is made of, and courses of chalk blocks stand bedded into every sheer wall, in a new chalk surface whose flint seams run level.
- Roads, places, authored sites and the hand-built land round the aqueduct keep clear ground. Fields keep off the chalk.
- First version: the tunnels are short and plain so far, the far view of the walls is softer than the near one, and the world map does not show the district yet.

## 0.601 (2026-12-18)

- The World tab in Cheats now teleports directly to either entrance of the Hollow Sun and the four relic expeditions. Each jump faces the entrance and closes the menu.

## 0.600 (2026-12-18)

- The Frost-Thane now faces the entrance with the carved crown on stone piers behind him. The lintel leaves room for his head and weapon. Skadi keeps her own hall of blue standards.

## 0.599 (2026-12-18)

- Four expeditions lead into the Ziggurat of the Shattered Fang, the Vault of the Pale Conclave, the Hall of the Frost-Thane and the Sky-Roost of Vaelryx. Ask Kett Shard, Ysolde Varre, Varr Coal or Niva Rime. Hunt the three principal foes in each site in any order. Vorak and Brakk are optional outdoor bounties.
- Added 19 named drops and ten signature effects. The Vault air-lock has its own marker, separate from the offshore survey. Generated braziers leave the walking line clear.

## 0.598 (2026-12-18)

- Ask Vek Six-Cups at the gate of Grom-Vash for today’s bounty. Hunt the hyenas and scout the flats in either order. Visit the gulch before handing in for extra XP. The patrol pays once per Solvanic day.
- Quest authors can combine ordered steps with parallel objectives, optional bonuses and class, race or reputation requirements. Dialogue, journal, pins and the host use the same eligibility and reward rules.

## 0.597 (2026-12-18)

- Veterans roam the wild. Each time a creature of the world's camps returns, about one in fifty comes back as a veteran: tougher, worth more experience, a little taller, with its own name edged in silver ("Old Scarjaw", "Krenna Laughing-Death", "Sir Osric of Saltmarch"). About fifty are out across Veridia at any time, at every level.
- A veteran leaves its camp and walks a round of the land nearby, and fights alone. A veteran in a patrol walks on with it.
- Every veteran leaves a keepsake named after it, such as "Orrin's Short Sword" or "Old Greymuzzle's Torc", uncommon or better and fit for your class, and its other loot is better too. Names and keepsakes are generated (data/veterans.json), never authored one by one.
- Cheat menu: "Make the target a veteran" to try one at once.

## 0.596 (2026-12-18)

- Eighteen quests take adventurers from the four mainland delves to the upper floor of Thornwall and out onto the Eastern Bloodsteppe. Vek Six-Cups has work beyond Grom-Vash. Ask about the wind.
- The two versions of Rath’s testimony and the two copies of Erel’s letter now lead to different journeys. Ask the original witness about your decision after the hand-in.
- Follow the Elder Thaw from Kraghold to the Last Fire. At Valenport, Ysolde needs a surface survey above the Pale Conclave. The vault itself remains closed.

## 0.595 (2026-12-18)

- Solkara’s pilot now offers both versions of his testimony. The quest loader checks dialogue paths, prerequisites, discovery sites, quest goods and reward tiers.
- Review hand-ins and choose equipment rolled for your class at the quest level. Dungeon finales pay a new boss tier. Short conversations pay less, and four routes have clearer directions.
- The journal has pages, completed quests, previous clues, tracking and an abandon confirmation. Ask about a word by typing it, revisit earlier answers and talk at the bank. Gold map pins follow available work and ready returns.
- Guests can visit town desks away from the host. Full bags leave a guest’s quest drop on the body. Quest goods stay out of the bank. Hand-ins make room before awarding gear and roll back together on failure.

## 0.594 (2026-12-18)

- A beast standing under a stair, or with its head behind a railing, can be hit again and fights back. Sight used to be tested only at eye height, so a wolf pup under the Pineward stairs and the player beside it could neither attack the other. Cover now has to hide a unit's eyes and its body below them.

## 0.593 (2026-12-18)

- Things stack when they behave the same, whatever level dropped them. Augment runes of one augment and grade now stack like trophies do; the stack keeps what its runes were worth.

## 0.592 (2026-12-18)

- Pelts, fangs and other trophies of one kind now stack, whatever the level of the beast that left them. A stack is worth what its pieces were worth, and pelts already in your bags join it.
- Renamed "Small pelt" to "Small Pelt".

## 0.591 (2026-12-18)

- Opened the Hollow Sun beneath the downs west of Brambleford. Two entrances lead to 29 chambers across five wings, starting at level 5 and descending to Solenne the Unsetting at level 25.
- Ask Ludo Tongs at the smithy about brass. Four optional errands, five discoveries and five named foes with their own relics give reasons to return.
- Each gate has its own map pin. Inside, the minimap names the wing and shows its level range. Large caves now look up nearby passages through a spatial index.

## 0.590 (2026-12-18)

- Engine 0.415 keeps distant arches open and road paint off exposed rock. The optional Suncoast calibration takes a route under a fractured limestone arch, checking the road surface and roof in the same terrain column.

## 0.589 (2026-12-18)

- Eleven settlements now show local trades in the street, from the fruit trellises of Cider-Press Commons to the vented workshops of Sulfur Basin and the sailcloth shades at Auntie’s Acre.
- Built Scholars’ Cliff Camp and Watch-Camp Ember on their map sites. Added faction colours and roof fittings to field camps, yurts and watchtowers.
- Dressed six roadside and raider sites. NPC routes now respect the same placed barricades as players, including the open lane through the Iron Quarantine Wall.

## 0.588 (2026-12-18)

- Engine 0.414 adds terrain queries for stacked floors and ceilings. A new compatibility test checks the tunnel floor, the underside of the roof and the open land above each starter hollow.

## 0.587 (2026-12-18)

- New case study `docs/MOB_DENSITY_10X.md`: what ten times more overland mobs would cost, the two code limits that must change first, and a cheap plan that keeps distant mobs static.

## 0.586 (2026-12-17)

- Cinderwick’s workshops now lean out over the lanes with timber window bays, off-centre copper gables and deep metal hoods over some of the smaller shops.

## 0.585 (2026-12-17)

- Cinderwick’s workshops now share overhead copper pipes across the lanes. Look up for steam rising from railed boiler decks and winches hanging from the rooftop sheds.

## 0.584 (2026-12-17)

- Grom-Vash's homes now stand under broad, stitched hide roofs. Look for the paired timber forks above the doors and the taller stone watches along the streets.

## 0.583 (2026-12-17)

- New cross streets connect neighbourhoods in Grom-Vash, Cinderwick and Verdant Landing. Follow the pennants, workbenches and offering gardens to find the shortcuts.
- The world map and minimap show the new lanes and homes.

## 0.582 (2026-12-17)

- Engine 0.413: faster frames with the picture kept. Characters seen only through a doorway are posed only when it shows them, the far light probes take turns, painted ground skips hidden patterns and far cliffs' fine maps, and the cloud shadow in the air takes fewer samples close by. Also brings Engine 0.412 (room changes stay local; coastal water, shadows and crowds culled per view).

## 0.581 (2026-12-17)

- Grom-Vash, Cinderwick and Verdant Landing now mix long halls, staggered wings and open yards with rear passages. Smaller houses sit back from the street beside taller neighbours.
- Pennants, lanterns and stepped lintels follow the new building corners.

## 0.580 (2026-12-17)

- Grom-Vash, Cinderwick and Verdant Landing have new homes along their existing roads and side courts for supplies, craft work and offerings.
- The town planner reserves road access and existing doors before building on unused ground.

## 0.579 (2026-12-17)

- **A quiet terminal while playing** (Arnd: "a lot of debug spam"). Engine 0.411 no longer prints its `instance cull per frame` and full-sync lines because the game keeps a hitch log; they show only with `ENGINE_CPU_TRACE=1`. The game's routine notes (start-up steps, towns coming in and leaving, clip bakes, doorways, where the settings are) go to the cheat menu's Logs page instead of the console (`gnote!`); verify runs, demos and `SOLVANE_VERBOSE=1` still print them. Warnings and errors still reach the console.

## 0.578 (2026-12-17)

- At Grom-Vash, bronze-bound tusks crown the street watches and clan standards hang above the hides.
- Cinderwick’s workshops have copper seams, ridge lanterns, patchwork shades and stocked counters. The stills now leave the crane and furnace roofs clear.

## 0.577 (2026-12-17)

- Cinderwick's workshop stills pipe downhill to copper receivers beside the door. Cut awnings leave the plumbing exposed.
- Heavy timber braces carry scalloped hides over the streets of Grom-Vash. At Verdant Landing the doorways sit between sloping stone piers beneath a turquoise cornice.

## 0.576 (2026-12-17)

- Looking up at a waterfall from the bank no longer shows a dark blue line across the crest (Engine 0.409).

## 0.575 (2026-12-17)

- Leaves no longer shimmer more than before the foliage pass when the camera moves (Engine 0.408): each tuft of leaves keeps a steady seed and a gentler tilt, so neighbouring tufts stop jumping between light and dark from frame to frame. The lit outer leaves of 0.569 stay.

## 0.574 (2026-12-17)

- Valenport gets three more works of the old empire. The Rotunda stands in the widest clearing inside the wall: a twelve-sided hall of giant piers and arches under a coffered dome 45 m up, broken open on one side so the coffers show from the street, the copper gone to old verdigris, scaffolding in the break and a treadwheel crane before it. The Sea Gate of the empire spans the port street just outside today's gate: two piers 22 m high, an arch, what is left of the attic, a carved figure on its pedestal and the stump of another, with the stumps of the old wall running off from both sides. Six lengths of that old wall, up to 16 m high, still stand round the town outside today's wall, with turf on top, ivy down the faces and their fallen blocks in the grass. All of it is solid and fitted to the real plan (`old_empire/rotunda.rs`, `shell.rs`, `seagate.rs`, `rampart.rs`; shots and the paint-over target in `calibration/valenport_imperial/`).
- The old stone now keeps off the yards' fences too. That moves the Long Aqueduct's line: it now crosses the middle of the town past the spire.

## 0.573 (2026-12-17)

- At night the belt lantern lights your character evenly all over (Engine 0.407 `Lamp::even_on_carrier`): no more bright side and dark side, and no shadows swinging over the body as the lantern sways. The land and everyone around you are lit by the lantern as before, shadows included.

## 0.572 (2026-12-17)

- Towns and individual quarters now choose their building traditions independently of their colours. Morrow Post has slate fins, the northern settlements have ribbed longhouses and Verdant Landing has stepped roofs. Stepped doorways, braced posts and narrow arches follow the openings of each plot. Older towns also gain regional gables, copper stills and sheltered watch posts.
- The [building guide](docs/CULTURAL_ARCHITECTURE.md) covers all ten peoples. Town route tests now check room for a companion on both sides of the street.
- The descent from Morrow Post now frames an eclipse over the Needle of Nyx-Vael. The roads divide around the monument and meet again at the Court of the Last Lamp.
- Violet fungi mark the way to the Listening Gallery and amber lanterns mark the Sealed Court. Both streets pass under spire bridges lined with tiers of lit windows.
- Great roots descend through a fractured stone ceiling. Nyx-Vael and Khaz-Dûrn now share the same construction for the rock above their halls.

## 0.571 (2026-12-17)

- Horses have hoofbeats: walking, trotting and galloping on a horse, each hoof sounds as it lands, on the ground beneath it (grass, dirt, gravel, stone, wood, water, mud, snow). They are quiet ambience, softer at a walk and a little fuller at a gallop, and other riders' horses are heard too. Listening page: https://claude.ai/artifact/XA4cYXneBhWMgVbcggsy58

## 0.570 (2026-12-17)

- Agent rules (no game change): agents merge their own finished work to main without asking, and start runs in their own cloud that take under 30 minutes without asking first. Longer runs and runs on Arnd's PCs are still asked for.

## 0.569 (2026-12-17)

- Foliage looks richer at no extra cost (Engine 0.405, measured on an RTX 5070: no change in GPU time). Tree crowns and bushes now catch the sun on their outer leaves instead of shading flat and dark, tufts of leaves light up one by one, sunlit leaves are warm yellow-green and shaded ones cool, and a crown with the sun behind it glows.
- The meadows are a deeper, fresher green with a dark floor between the blades and light on the tips; willows are no longer lime, and box and field bushes no longer near-black. Before, after and the painted targets are in `calibration/foliage_beauty/`.

## 0.568 (2026-12-17)

- No more long stall after loading: the people of nearby camps, every camp that is awake and the start town's watch are dressed while the loading screen shows. A test run's first frame of play took 25 to 31 s at Valenport and now takes under 3 s; in play the guards stand there from the start instead of appearing 13 s late.
- A camera tour (`SOLVANE_TOUR`) no longer sinks the player into the land: the player waits where it stands while the tour looks far off.

## 0.567 (2026-12-17)

- Valenport stands in the bones of a far older, far grander imperial city. The Long Aqueduct crosses the roofs on two tiers of arches, 55 m high, with fallen bays, timber shoring, turf on its ledges and ivy down its piers. Giant columns line the Sea Road from the market to the sea gate, some snapped, some down to stumps, behind a triumphal arch. Two colossi stand at the harbour mouth: one whole, one broken at the waist with its head in the bay. Figures carved from our own people stand on the arch and on lone columns (`tools/statues/valenport.json`). Every piece is fitted to the town's real plan when the town is built, so it never buries a house, a street, a door or a mooring, and all of it is solid (`game/src/towns/landmarks/valenport/old_empire/`, references in `calibration/valenport_imperial/`).
- Valenport's tall door steps run along the house fronts up to a small landing at the door, instead of standing three metres out into the lanes. 43 houses have such a flight, townsfolk walk the turn, and a well or stall that stood in the way moves aside (Engine 0.404; town palettes take `"wall_stairs": true`, see `harbour_wards` in map.json).

## 0.566 (2026-12-17)

- The signpost at the Hanging-Tree Crossroads watch-camp is lettered too, like every other road sign: it names Duskhollow Keep, Ashbury and Wayfarer's Rest down their roads, with their distances, in the painted oak of the human lands. The blank signpost model is gone; a camp signpost with no road beside it now stops the loading with an error instead of standing blank.

## 0.565 (2026-12-17)

- Exposed ridges now break into angular faces across all 17 crag regions. Granite has darker beds, and loose rocks are mostly broken slabs and blocks.
- The Ironspine now rises above Khaz-Dûrn in broken ridges. Spruce grow on ledges beside the ascent, and the fracture lines continue under the mountain into the great hall.
- Weathering and pale veins pick out the carved faces of the founders. The surrounding granite shares the river gorges’ fractured stone geometry and follows the grain of each slab.
- Vegetation now respects the paved ramps and hall floors in Khaz-Dûrn, Kraghold and Morrow Post.

## 0.564 (2026-12-17)

- Road signs are lettered at last, in the style of the people who live nearby: every signpost at a crossroads or by a pocket names the real places down its roads and how far they are, on boards that point down those roads. Each people builds its own: painted oak fingerposts in human lands, round green boards under a little shingle roof among halflings, iron plates on a red war-stone under a horned skull by the orcs, driftwood on a copper pipe by the goblins, bronze on a basalt obelisk with a brazier by the drakeborn, leaf-shaped boards inlaid with silver by the elves, bark boards burnt into a living tree with a lantern by the sylvan, runes on bronze by the dwarves, a giant's plank and tusks on a monolith by the giantkin, and glowing violet letters on slate by the umbral (Engine 0.403). Braziers, lanterns and glowing letters light up near you, brighter at night.

## 0.563 (2026-12-17)

- Elven homes have curved ivory walls, blue-green panels and gold trim. Sylvan homes have bowed timber walls, leaf carvings and branching supports. Both styles now have flared eaves and sheltered doorways.

## 0.562 (2026-12-17)

- The Greenhill Cob now gallops at twice normal running speed (10 m/s). Its four hooves land in sequence, then lift clear of the ground together. The rider leans forward and follows the saddle. Galloping no longer costs stamina or slows you down over time. Hold Shift to walk.
- Press H outdoors to step up from the left and swing a leg over the saddle. Press H again while grounded to climb down. Movement pauses during the step, and co-op guests see the same progress.

## 0.561 (2026-12-17)

- The cheat menu's buttons work again after opening the Library: its page took the mouse wheel over the whole window and with it every click on the tabs and the close button. Lists and pages that scroll by the wheel now never take the clicks of the buttons in their window (Engine 0.401, 0.402). The same trap killed the buttons of a person's service desk whose offers fill more than one page, and the faction book's sort, Previous and Next.
- The party chat line and the clue notes in pockets use the shared text field and window: the note has a close button, and Escape closes only the note when it is on top. A check now refuses hand-made egui layers in the game.

## 0.560 (2026-12-17)

- Ground textures no longer repeat in a grid. Every floor is laid in small cells, each shifted, turned and a little resized, so the same leaf or bark curl no longer shows up every few metres. Paving keeps its joints, and field rows and rock beds keep their direction (`data/looks/ground_tiling.json`). The ground is also lighter and darker in broad patches over metres (Engine 0.400).
- The Ashen Marches' ash floor, the burnt ground and the ash litter are calmer: fewer bright and dark patches that catch the eye where a texture repeats (`tools/texture_maps.py --calm`).

## 0.559 (2026-12-17)

- At level 15, buy a Greenhill Cob from a provisioner. Press H outside to ride or dismount. Hold Shift to walk and recover stamina. You can change the key in Controls.
- Friends see the rider in co-op. Attacking, swimming, climbing and going indoors put you back on foot. A hit can throw and daze you.
- GM mode lets you try the horse without buying it. The loan ends when you turn GM mode off.

## 0.558 (2026-12-17)

- Thornwall's manor is haunted on every floor: ivory skeletons in the great hall and under the fallen roof, a tome-bound spectre in the gallery and a weeping banshee in the chambers. Mobs know each storey's floor and keep to their own.
- Every estate building has stood empty for decades: plaster fallen to the stone, boards missing, litter and dirt. The manor's roof has caved in over the front of the great hall, through both upper floors, onto a heap of slates and timber in a shaft of daylight (Engine 0.399 ruins).
- The manor's stairs are real flights now: nosed treads, closed strings, newels and turned balusters, with balustrades round the stair wells.
- No more grass and flowers growing on the floors of the estate's buildings.

## 0.557 (2026-12-17)

- The Pale Crown burns. A cold blue-white light shines through its cracks and its torn-open side, even on the dark half, and a soft halo surrounds it. A stream of tumbling boulders pours from the wound along its ribbon of debris, drifting slowly away. The Crown is also bigger and its face has sharp craters, but it lights the land as before.

## 0.556 (2026-12-17)

- Two colossal dwarven founders guard the ascent to Khaz-Dûrn. The firelit road passes between their hammers and beneath a succession of vaulted galleries, blue standards and bronze inlay.
- Added a reusable stonework kit and an offline tool for carving a posed, equipped actor into a static statue.

## 0.555 (2026-12-17)

- The flooded sumps of the Ash-Censer Reliquary and the Drowned Dynamo fill their rooms to the walls. The water no longer stops in a jagged edge above a dry floor. The pool at the bottom of Gnollcrag's watch shaft fills the shaft the same way.
- Swimming, the water's surface and where torches, chests and mobs may stand now follow the same flooded area.

## 0.554 (2026-12-17)

- Look for ivory arches and crystal roofs in Valenport’s Elven quarter and the lower streets of Sylvaris. Woven branches and living linden crowns shelter the streets of Vael-Root and Morrow Post.
- Aelwen and Sedge have brought the same traditions to their homes above Pineward. Entrances and walking routes stay in place.

## 0.553 (2026-12-17)

- Follow inlaid paths through Khaz-Dûrn, Kraghold and Nyx-Vael. Shields mark halls, scales mark markets and stars mark sanctuaries. Look for an anvil, balances, wind chimes and other signs of each keeper’s trade.
- Khaz-Dûrn has blue standards and bronze furnace grilles. A hide canopy circles Kraghold’s open hearth. Silver arches frame the descent into Nyx-Vael. Lamps beneath the vaults keep their light and colour during the day.

## 0.552 (2026-12-17)

- Water now rolls over uneven crests in Sylvaris and Vael-Root. The current carries foam down the falls and into the pools without a straight seam across the water.

## 0.551 (2026-12-17)

- Listen for the answering hammer of Khaz-Dûrn, the horns of Kraghold and the glass echoes of Nyx-Vael. Each city has its own day and night themes from the market to the far side of the district.
- Ask Orrin Bell about the hammer, Niva Rime about her mother’s song, or Whittle about the ashwood fish. Three short quests lead through the new districts and back.

## 0.550 (2026-12-17)

- Climb east between the hammer bearers of Khaz-Dûrn, follow the rib arches north to Kraghold’s Winter Moot or descend south from Morrow Post to the Needle of Nyx-Vael.
- Each district has a training hall, a bank, a third local service and a recruit. The atlas shows their approaches and companions can follow the streets.
- The markets and existing routes remain in place. These are first passes at the three city centres.

## 0.549 (2026-12-17)

- Follow two new errands from the markets into the crowns of Sylvaris and Vael-Root. Find five training halls in Sylvaris, a high inn in Vael-Root, banks, traders, keepers of the dead and three new recruits.
- The atlas and minimap trace the actual bridges, tree walks and spirals. Companions follow the upper streets in single file. Raised services have named addresses shared by the map, townsfolk and travel.
- Use Engine 0.394 to share the same walkable streets between rendered cities and headless town plans.

## 0.548 (2026-12-17)

- Fix the startup failure when Veridia loads 65 ground texture sets including its caves. The game and Engine 0.393 now share a limit of 128, with four texture weights per paint cell.

## 0.547 (2026-12-17)

- Moss grows over damp rock around springs, ponds and waterfalls. Ferns, shrubs and trailing ivy take root on the broken ledges of Vael-Root and Sylvaris.

## 0.546 (2026-12-17)

- The gorges at Vael-Root and Sylvaris now have slanted limestone faces, fractured ledges and angular rock at the waterline.

## 0.545 (2026-12-17)

- City doors now control interior visibility, including Pineward’s six homes. Distant lamps, fires and smoke sleep, and outdoor lamps dim in daylight.
- Large landmarks draw in smaller sections. The great trees of Sylvaris and Vael-Root use simpler distant models. Townsfolk and individual watch posts sleep closer to town.
- Keep loose pebbles off red-earth building pads and vegetation out of harbour decks, the Solkara stairs and Pineward walks.
- Engine 0.392 skips character, crowd and water sheet draws hidden behind scenery.

## 0.544 (2026-12-17)

- Vael-Root’s heart tree stands on a dry shelf. The river bends east around the grove, and four bridges meet at the court. New streets climb the western hillside and cross above the falls.
- Terrace braces follow the lean of their trees in both canopy cities. Broken ledges, projecting ribs and raised rock crests line both gorges.

## 0.543 (2026-12-17)

- Portal doorways and spell rifts show the land or pocket world behind them only while you are within 10 m and looking that way. Farther off a doorway glows in its own colour (ley doors blue, grove doors green, cave mouths dark, rifts in their plane's colours) and costs no more to draw than a wall; the view fades in over the last 2 m. The far end now starts loading 70 m away instead of 300 m, so open doorways and dungeon mouths keep far less land and fewer towns loaded. Engine 0.390 (`set_portal_view_distance`); the distance and colours are `doorway.view_m` and `doorway.far` in `data/looks/portals.json`, the rifts' glow `far_glow` in `data/planes.json`.

## 0.542 (2026-12-17)

- Tests run where the work is done, not on GitHub: `python3 tools/check.py` (function length, player manual, the fast tests) is the check before every merge to main. The ci workflow runs only by hand, for the slow suite and the route suites.

## 0.541 (2026-12-17)

- Six winding stairs in Vael-Root climb to three new crossings above the old streets. Follow the first pair around the trees on either side of the Bough Walk.
- The tree beneath Vael-Root’s court now grows from the riverbed. In Sylvaris, fluted arches reach from the banks to the suspended court. Engine 0.387 breaks up the repeating rock on exposed cliffs throughout the world.
- Sylvaris and Vael-Root each have their own day and night themes, from the market up into the canopy.

## 0.540 (2026-12-17)

- Fights run faster on PCs whose processor cores have two hardware threads each: on Arnd's desktop a fight frame takes about 6.5 ms instead of 8.6 ms (about 150 frames a second instead of 116). Engine 0.385 keeps the game's thread, the drawing thread and their helpers on cores of their own; before, Windows put two of them on one core and both ran a third slower. `ENGINE_FRAME_OWN_CORES=0` switches it off.
- A camp that wakes no longer stalls the game for a string of frames. The game makes its mobs' bodies one per frame, and Engine 0.386 brings a new body's textures to the graphics card a few per frame, so the frames after the camp appears are no longer hitches.
- Engine 0.384 stops rebuilding the list of instanced draws in every frame with butterflies or birds in view. A verify run now fails when the renderer makes one of its tables anew in nearly every frame.

## 0.539 (2026-12-17)

- Climb east from Sylvaris to Crown Crossing, where glass halls catch the light above Moon-Tide Harbor. At Vael-Root, take the Bough Walk into a hanging garden of living wood. Each upper city has 14 great trees, 27 connecting bridges and a market over a stepped river.
- Four traders work in the upper courts. Both climbs are marked on the map and both crossings are in GM Gate. The existing markets, harbour, quests and character starts stay in place.
- The Emerald Reach roads skirt the new ravines. Each region has its own light and water. Engine 0.383 supplies the walkable decks and animated falls. Town workers prepare the geometry and pools, and the town releases them when it leaves view.

## 0.538 (2026-12-17)

- The game draws on a thread of its own (Engine 0.381): while one frame is being drawn, the game already computes the next. On Arnd's PC a fight went from 77 to 79 fps to 107 to 128, and from 66 to 93 with the full HUD on screen. It is switched on for everyone; `ENGINE_RENDER_THREAD=0` starts the game the old way, to compare or if something looks wrong.
- The pin also brings Engine 0.376 to 0.380: starting no longer hangs now and then while the trees are made, and Engine's new great trees, crystal crossing and animated waterfalls are there for the threads that build with them.

## 0.537 (2026-12-16)

- Engine 0.375: groundwork for drawing on its own thread. The drawing code no longer reads the world's entities: it keeps its own small record of each thing it draws. Nothing looks or plays differently. Also brings Engine 0.374 (curved walkways, not used by the game yet).

## 0.536 (2026-12-16)

- Meet Erel on the Moon-Tide quay and decide whose name to put on a letter. In Kraghold, settle a family argument at the inn and clear the supper sledge route. At Verdant Landing, trace a keeper’s mark on a basilisk skin.
- Each landing has an inn for binding and recovery, a grave-keeper, a nearby solo hunt and two rare encounters with their own keepsakes. The wider forests, fjord and jungle now have roaming predators and occupied dens.
- Shopkeepers and service workers who take part in quests have a Talk button, including witnesses who only speak during another person’s quest.

## 0.535 (2026-12-16)

- Engine 0.373: butterflies, birds and moths no longer make the renderer sort and upload every batch of instanced things again in every frame (about 2 ms of each frame in a fight on the last measurement; the gain itself is not measured yet). `hitch.log` and the CPU trace now name every table the renderer makes anew (`rebuilds`).

## 0.534 (2026-12-16)

- Moon-Tide Harbor opens on the west coast of the Emerald Reach. Walk west from Sylvaris market to the quay and piers. The harbour appears on the map and in the GM gate under Land and landmarks.

## 0.533 (2026-12-16)

- No more hole at the hip under the arm on goblins in chain or plate. A garment's skin mask from the export now only hides skin where that garment is still drawn after dressing: hose left out under a gambeson no longer hides the skin there. Leg skin seen through, over 100 outfits: 212 cm² down to 176, and the slow leg check passes again (worst 9.4 cm²).

## 0.532 (2026-12-16)

- Assigned regional day, night, underground and combat playlists to all fifteen new areas so the soundtrack covers the expanded map.

## 0.531 (2026-12-16)

- Darra Coil at Valenport now opens gates to the Frozen Crown, the Emerald Reach and the Verdant Rim. Each landing has a free passage home. Cinderwick and Solkara also have onward routes.
- Explore 15 surface regions with nine settlements, eleven roads, herds and three local errands. Ask Tor Skell about a bowl, Eilin Silver about a fish or Kett Shard about a shard. Existing starting towns stay in place.
- Rebuilt both atlas layers. Terrain preparation limits regional distance scans to the area that can affect the blend, keeping the full masks for sculpted landforms.

## 0.530 (2026-12-16)

- The skirts of the jerkin, gambeson and hauberk, and the tunic under a jerkin, now swing as cloth on the player and party (Engine 0.372, pinned; was 0.371): the thigh no longer comes through a stiff skirt in a stride, and the hose stops showing through it in patches. What hangs off the legs swings, and so does a skirt lying on another swinging skirt; the rest stays bound to the body. The list is `data/looks/skirts.json`. Townsfolk and mobs keep stiff skirts. Cost: about 0.15 to 0.22 ms of CPU per nearby character per frame.
- Hose is now left out only where a layer lies right beneath it, which closed a hole behind a halfling's thigh.
- The clipping gate's baseline is reset (58,969 crossings over 100 outfits, was 52,620; mostly the gambeson inside the swinging hauberk skirt). The slow leg check still fails on goblin-m in chain and plate (10.7 cm² against 10) from an older hole at the hip, which is the next fix.

## 0.529 (2026-12-16)

- In Gnollcrag, the Redjaw pup now follows the scout in single file along the dry cistern ledge. Both turn at the opening to the ooze grotto, clear of the rock wall.

## 0.528 (2026-12-16)

- Boiler Sink’s entrance ramp now levels out before the first chamber. Generated passages leave room for level landings at both ends, including the side chambers in the Lost Assay and Silkroot Grotto. Rock detail stays clear of the walking lane.
- Saltwick Cut and the Ash Vault turn farther into the hillside so their passages and chambers stay underground. Both entrances remain in place.

## 0.527 (2026-12-16)

- Fixed camps cast a smaller warning on the Peril map. Cinderwick’s first hunts read as easier ground while the vents and Slag-Tooth Roost still show their danger. Patrols keep their wider warning along the road.
- More wild packs settle in suitable habitats. Duskhollow Fen has two named rares with their own keepsakes. Old Tolljaw hunts the pools by day and Elsin of the Reeds haunts the fen at night.
- The rival patrols meet at the Contested Pillar. Story camps keep to their home region, including the hill giant on Giant’s Path. Five crowded groups have more room.

## 0.526 (2026-12-16)

- Nothing changes in play. Engine 0.371 pinned: the CPU trace and `hitch.log` time the frame's lists on their own (`render.lists`), for the measurements of Engine's core refactor.

## 0.525 (2026-12-16)

- Solkara's Dragonkin build in basalt and sunstone. Swept fins run down red scale roofs, paired horns mark the inns and halls, and bronze screens catch light over the street. The world atlas has been baked again with the current terrain.

## 0.524 (2026-12-16)

- Nothing changes in play. Engine 0.370 pinned: doorways reach Engine's drawing code as a per-frame list (stage 2 of its core refactor), with pictures unchanged. The pin also brings Engine 0.369 (swept ridge fins, scale tiles and stone fronts for town houses, used once a town asks for them).

## 0.523 (2026-12-16)

- Delves and hollows closer to their paint-overs. The quest line ("The Cacklers' Stones: 1/2") no longer lands on the place name when you arrive: the name banner now stands below the quest notes. The mine hollows (the Boiler Sink and its kind) are lit by shorter, softer, less orange fires with a darker eye, so the rock between them falls dark instead of glowing orange from wall to wall. The caves are damp: wet patches on the rock that shine in the torchlight and small puddles in the floors' hollows (Engine 0.368, `GroundLayers::with_damp_under_land`; the biome's `under_land.damp`). Dungeon looks can set `eye_compensation_stops`. Two dungeon tests check determinism on fewer builds to stay under 100 ms.

## 0.522 (2026-12-16)

- Nothing changes in play. New `docs/GARMENTS.md` for agents who make garments: layers, what dressing cuts and keeps since the leg-hole fix, skirts and rigid pieces in motion, mesh hygiene and the slow checks. AGENTS.md points to it.

## 0.521 (2026-12-16)

- More of the game's water is real Engine water, drawn like the lakes and waded in, instead of a hand-coloured sheet:
  - The Keep's sluice: when the channel floods, its simulated water now shows as Engine water that follows the simulated surface down the channel and parts around the tomb.
  - Penny Springs at Cinderwick and the bath terraces at Solkara: each terrace pool is still water held by its own rock bowl. The waterfalls between them stay as before.
  - The surge well under the Concord refuge's grate.
- The rimstone pool in Saltwick Mine (and the other wonder pools) has a rim that reads as stone: taller and paler, with lumps and a slope outside that comes down in small scalloped dams. Where the chamber floor rises, the rim moves in so that no dry floor pokes through the water.
- Water in caves no longer shows bright streaks at the edge of the screen or a pale haze: Engine 0.367 lights and mirrors it only with the sky that reaches it. Engine 0.367 is pinned (was 0.366).

## 0.520 (2026-12-16)

- Legs no longer turn see-through above leg armour, a tunic, jerkin, hauberk or robe (Engine 0.363, in the pinned 0.366). Hose that came through an outer piece in one pose was cut there, and the skin under it was already cut, so a stride showed a hole through the leg. Now hose is cut only where the outer layers hide it in every pose. Over all 20 bases in 8 outfits the leg skin that shows through fell from 7,859 cm² to 209 cm². In a stride the hose can now show through a jerkin or tunic skirt in patches where there was a hole before.
- New slow test `legs_never_show_through_any_kit`: no more than 10 cm² of leg in any base and kit (worst now 9.6 cm², goblin in plate).
- The clipping gate's baseline is reset: 52,620 vertices through over 100 outfits, from 247. Hose and briefs that were cut away (making the holes) are drawn again, and the meter counts where they cross an outer piece. 40,060 of them are briefs inside the hose at the crotch, which never show in renders. Tears 34,534 (from 33,804).
- The slow standing check (`the_base_outfit_stays_over_the_skin_while_standing`) now allows crossings up to 3 mm deep: briefs inside the hose and hose inside the boot tops, which are kept so no hole opens and never show.

## 0.519 (2026-12-16)

- Nothing changes in play. Engine 0.366 is pinned (was 0.362): its drawing code no longer reads the world directly. It draws each frame from a scene: the frame's settings, lists filled once a frame (lamps, reflection probes, decals, far views, body effects, crowds) and a fixed set of lookups. This is stage 2 of the Engine core refactor that prepares drawing on its own thread. The pin also brings Engine 0.363 (legs stay drawn above leg armour) and 0.364 (still water with a surface the game shapes).

## 0.518 (2026-12-16)

- Nothing changes in play. Five more of the longest functions are cut into named parts, called in the old order:
  - The camp planner (`camps::plan`, 527 lines) plans each kind of camp in its own function: `bandit_hide_plan`, `waycamp_plan` and `watch_post_plan`. The watch post's two looks are `gnoll_watch_post` and `stone_watch_post`.
  - The cheat menu (`CheatUi::draw`, 501 lines) draws one method per page: `page_player`, `page_world` and `page_logs`, with `player_right_column` and `teleport_cheat`.
  - The combat log's `log_line` (493 lines) hands the non-fight events to `progress_line`, `death_and_magic_line`, `service_line` and `world_event_line`, in the old order.
  - The open-land scatter (`Land::populate_open`, 418 lines) gets its rule share and its check from the methods `open_share` and `open_allowed`, with `deadwood_kind` and `populate_open_sites` beside them.
  - The world map (`MapUi::screen`, 413 lines) draws in parts: `draw_land`, `place_marks`, `draw_region_names`, `draw_town_uses`, `draw_pins`, `draw_scale` and `draw_tips`.
- The function-length baseline is down to 123 entries.

## 0.517 (2026-12-16)

- The delves no longer sit on a grid (Arnd: they "read as if on a grid that is just painted over"). Each delve now places its own rooms freely around its fixed route: the Weir-Sluice Cistern's three side rooms, the Basalt Sump's far rooms and the reliquary beyond them, the Gallery Vault's grate room, chest and reliquary rooms, and the five side rooms of the wreck all move and change size with the seed, with at least 7 to 9 m of rock between rooms. Keys, levers, grates, barred returns and drops move with their rooms, and every delve still passes all its checks on the first try, on flat ground and on the real land.

## 0.516 (2026-12-16)

- The pools in the dungeons are real water now (Arnd: Saltwick Mine's pool "is not our water"). The Brine-Glass Skylight in Saltwick Mine and the Sluice-Glass Vault hold their water, 40 cm deep, in a lobed rimstone lip of travertine, and use the game's own water, the same as the lakes: it ripples, reflects the cave, shows the floor through it and gets darker where it is deeper. Before, each was a flat painted sheet with jagged edges. The flooded sumps of the delves and Gnollcrag's cistern are the same water, and so is the wet aisle in the Keep's ossuary. You wade through the shallow ones and swim in the deep ones. The Salt Mirror and the Pale Astrolabe Nave keep their magic star mirrors, now edged by the same rim. Engine 0.362 (`StillWater`).

## 0.515 (2026-12-16)

- A slip from a wall is a real fall now (Arnd: "I just fall a bit lower and automatically cling to the wall again"). Once you lose your grip, or jump off a wall, your hands take no new hold on the way down, even with forward still held, until you stand on ground you could walk on or float in water. Then you can climb again. The slip also no longer ends early at the steep foot of the face you slid down. Engine 0.359 (`CharacterState::off_wall`).

## 0.514 (2026-12-16)

- Nothing changes in play. The player's animation graph (`player_rig_as`, 576 lines) is built in named parts, in the old order: `load_player_model`, `bake_library_clips`, `rig_locos`, `rig_overlays`, `death_states`, `meditation_states` and `moving_states` (with `loco_transitions`, `swim_states` and `climb_states`).

## 0.513 (2026-12-16)

- Nothing changes in play. The combat HUD's `CombatHud::draw` (715 lines) now draws each part of the HUD in its own function, in the old order: notices, breath and XP, the hotbar's ends, buffs, compass, recovery, meditation, the combat log, the target frame and the party frames. `draw` is 147 lines.

## 0.512 (2026-12-16)

- Hollows and delves no longer read as a grid. Hollow rooms come in five kinds (nooks, chambers, long halls, great caverns with pillars, low pillared halls) placed freely on the same room graph, with floors that step up and down. Their passages are squeezes, tunnels with a bay, wide galleries or tall rifts that curve and change width and height along the way. Delves keep every door, grate, lever, stair, drop and sump where it was. Their free rooms grow side lobes and bays, and their plain passages curve and change kind. Dressing groups follow a lobe to its far wall.

## 0.511 (2026-12-16)

- Nothing changes in play. The wonders' `prepare_with_props` (760 lines) now hands each kind of part to its own function (`root_vault`, `wall_props`, `daylight_shaft`, `wall_murals`, `glow_worms`, `veins`, `motes`, `geodes`, `wisps`, `crystals`, `shallow_pool`, `mist`, `thermal_vent`), in the same order and from the same random numbers. It is 146 lines now. 133 functions over 150 lines are left.

## 0.510 (2026-12-16)

- Terrace robbers now patrol outside Solkara alongside the restless dead. Both carry coin and can drop plain armour. Ordinary beasts leave hides, scales and other parts with a 1% chance of a lost ring or trinket. Look for outlaws or undead for weapons, armour and bags. Named treasure and dungeon caches remain.

## 0.509 (2026-12-16)

- Wind breaks up the regular bands between ocean swells. Distant shores and tall summits fade out of the reflection where the camera loses sight of them. Updates Engine and its wgpu patches together to 0.360.

## 0.508 (2026-12-16)

- Nothing changes in play. The program's `main` (480 lines) is now 148 lines that call named parts in the old order: `front_end_setup` (settings, demo switches, the front end), `open_title`, `start_direct_play` (SOLVANE_COOP and SOLVANE_PLAY), and in each frame `first_frame`, `front_frame` (the title room, the character screens and the way into the world) and `title_room_reports`. 134 functions over 150 lines are left.

## 0.507 (2026-12-16)

- Nothing changes in play. The play loop's longest steps are split into named parts, so no step of a frame is over 150 lines now: the game menu (`game_menu`, `menu_demo_report`), the portal demo (`portal_demo_walk`, `portal_demo_after`), the verify reports (`verify_motion`, `verify_party_end`), the HUD's clicks (`hud_actions`), the mobs (`spawn_mob_body`, `mob_animation`), and the frame itself, which now runs `move_world` and then `show_and_report`. 135 functions over 150 lines are left.

## 0.506 (2026-12-16)

- Small mesas stand on the flat lowlands and gentle hills of nine regions (Arnd's wish: shake up the flat land and the plain heightmap hills): Brambleford, Cinderwick, the Suncoast, Pineward, the Amber fields, the Ashen Marches, the Bloodsteppe, the Sundered Coast and Valenport's wards. They are buttes 7 to 14 m high with steep rocky sides, scree at the foot and a level top, about 100 to 200 m apart where they appear. Each stands whole or not at all, clear of roads, rivers, lakes, places, camps, pockets, monuments, delves and destinations, and off steep land. Red Crags (already mesas) and Duskhollow Fen (bog) get none. Data: biome recipe `mini_mesas` (a mesa spec with `max_slope`).
- Brambleford, the Ashen Marches and the Amber fields get rock beds and joints on their cliff faces (`cliffs`); Amber's buttes are banded silt.
- The land's clearance bake for mesas is about 10 times faster, so the continent builds in about the same time with all the new buttes.

## 0.505 (2026-12-16)

- A mob's rank now shows on its name (Arnd's design). The name's colour is still its level; the letters carry the rank: Minions slanted and a bit smaller, Standards plain, Veterans bold with a silver edge, Bosses bold with a gold edge, Sovereigns bold with a glowing gold edge, each tier a little bigger. Nameplates over mobs and the target frame look the same, and the target's subtitle names the rank ("level 12 · Veteran gnoll"). Sizes, colours and widths are in `data/ui.json` `rank_names`. The world map's danger shading counts a Veteran as 3 levels up (was 1), a Boss 4 (was 3) and a Minion 2 down, closer to what their health and damage are worth. Engine 0.356 (`NameLook`).

## 0.504 (2026-12-16)

- Walk the Concord Span between Cinderwick and Solkara. Descend into the inspection pier to turn the pilot’s dial or take the public road straight across to the Ember Stair and the baths.
- New Drakeborn start in Solkara. Meet Irrai and Rath, decide who keeps a pilot’s testimony, recruit a companion and hunt through the Salt Loom, the Blind Mint and the Sunken Lens.
- Public passage keepers now stand at Way-Spires outside Valenport, Cinderwick and Solkara. Even enemies of the town watch can buy passage. Change at Cinderwick to travel between the other two stops.

## 0.503 (2026-12-16)

- Nothing changes in play. The game's start, `prepare_play` (1,627 lines after the frame loop moved out in 0.500), is now 228 lines that call 15 named loaders in the old order: `prepare_land`, `prepare_places`, `prepare_life`, `demo_flags`, `demo_flags_late`, `prepare_world_books`, `gate_and_start`, `shot_starts`, `place_start`, `prepare_character`, `prepare_player_ui`, `prepare_map_and_bot`, `start_coop`, `prepare_party_and_hud` and `start_run_state`, each returning its values in a struct of the same name. 141 functions over 150 lines are left (prepare_play among them, at 228, mostly the list of the play loop's fields).

## 0.502 (2026-12-16)

- Nothing changes in play. Two more giant functions are split into named parts: the habitat pockets' `populate_one` (1,729 lines) into one function per pocket kind in `game/src/habitat_pockets/` (woods, rocks, water, ruins), and the title room's `Title::build` (1,141 lines) into 17 parts (`build_room`, `build_orrery`, `build_table`, `build_griffin` ...). The title room looks the same before and after. 141 functions over 150 lines are left.

## 0.501 (2026-12-16)

- Nothing changes in play. CI now stops new long functions: `tools/fn_length.py` fails on any new function over 150 lines in the game, rules, sim, coop, areas and song crates. The 143 that are longer today are listed in `tools/fn_length_baseline.json`: they may shrink but never grow (`--update` lowers their entries after a split, `--top 30` lists the longest). See "Short functions" in AGENTS.md.

## 0.500 (2026-12-16)

- Nothing changes in play. The play's frame loop, a 4,100-line closure inside `prepare_play` in `game/src/main.rs`, is now `PlayLoop::frame` in `game/src/play_loop.rs`: 45 named steps in the same order (`load_world`, `intents`, `mobs`, `camera`, `hud`, `game_menu_and_saves` ...). A change that used to go into the closure goes into the step of that name. Verify runs before and after (fight bot, portal passage) gave the same checks, counts and pictures. Tests that read the game's source for call sites now read both files.

## 0.499 (2026-12-16)

- Engine 0.354. Nothing changes in play. Test runs of the game (demos under verify) now give the same pictures every time: they wait for the land they asked for instead of stopping at a time budget. `hitch.log` gains a line `changes` per slow frame: how many things the frame changed for drawing, and how many bytes. That number is the yardstick for the coming render thread work.

## 0.498 (2026-12-16)

- Added four [concept views for the Concord Span and Solkara](calibration/concord_span/concept/README.md), from the pilot's bench to the Ember Terraces. The playable road still ends at the fourth bay.

## 0.497 (2026-12-16)

- Added a [continent creation guide](docs/CONTINENT_CREATION.md) with the Outer Isle build sequence, lessons from Cinderwick and checks for terrain, travel, solo play and small groups.

## 0.496 (2026-12-16)

- **Harvest of the Ley reworked** (Arnd): a long 5 second cast that restores a third of the wizard's maximum mana, with a 2 minute cooldown. It still spends 3 Ley Charges. Casting it in a fight is a risk, and the cooldown stops wizards from going all out every pull. Player abilities may now carry a cooldown of 60 s or more (short ones are still refused: reserves pace the rotation).

## 0.495 (2026-12-16)

- **Runes are things now** (Arnd: "I want the looted runes to be real things, only usable once. They can be taken out of an ability like all augments and put somewhere else"). A rune no longer teaches its augment: in the augment book (K) you set it into one ability, where it is that augment; like every augment it uses a point. Take it out and the same rune, grade and value, goes back to your bags, to set somewhere else, sell or trade. Two runes of one augment on one ability make rank II. The book shows only the free augments and the runes you carry; a click on a rune in your bags opens the book on an ability it fits. A rune that finds no room when it comes out waits and drops into your bags once a cell is free.
- Old characters keep what they had: every priced augment they had put on becomes a rune of the grade they had learned, set in the same place, and each learned augment that was on no ability comes back as a rune in the bags. The cheat "Learn every augment" is now "A rune of every augment of your class".

## 0.494 (2026-12-16)

- Cinderwick’s caldera now breaks into dark basalt ribs, weathered ash gullies and uneven summits. The Ashen Marches share one granite scale across outcrops and cliffs to keep the terrain palette at 64 layers.
- Penny Springs has animated mineral water. Engine 0.353 bends ripples and carries foam down steep spills. Three falls feed the two lower basins, with spray at the rock lips and landings. The springs stay separate from the open-world flood simulation.
- Slag-wings at Slag Tooth now have their own winged adult body, bite, gait and colours. The canyon hatchling keeps its original form. The bestiary also has a young lava drake, a frost drake and a crystal wyrm look.

## 0.493 (2026-12-16)

- Wizards learn Harvest of the Ley at level 4 instead of 24 (Arnd: a wizard can only kill with mana, and running low is punishing). It still turns three Ley Charges into 56 mana.
- New wizard spell at 24, **Phase Veil**: fade from sight mid-fight. Every enemy forgets you, you stay unseen while you walk or run away, and attacking or casting ends it. 40 mana (scaled by level), instant. The out-of-combat Invisibility stays at 14.
- Fixed: Feign Death (monk, necromancer, shadowknight) and Smoke-Bomb Vanish never cleared threat, because a wipe only worked when the spell was aimed at an enemy. Any threat wipe now works whoever it is aimed at, and it turns the user's auto-attack off so they don't swing straight back into the fight.

## 0.492 (2026-12-16)

- Charges no longer fade after a fight (Arnd). Wizard Ley Charges, Paladin Zeal, Rogue Edge, Shadowknight Dread and Warrior Momentum stay until you spend them, so you can carry a full set into the next pull. Death still clears them. Ranger Focus, which fills by itself during a fight, still fades afterwards.

## 0.491 (2026-12-16)

- Follow the missing wages of the Good Aunt's crew across the Outer Isle. Rissa Brass and Boro Rivet offer ten new quests with two mutually exclusive endings. The route links the starter hollows, Contraband Cove, Penny Springs, Last Shift Works and the Slag Tooth roost. Hunters can find opponents from level 1 through 15.
- Enter the Drowned Dynamo beneath the works at levels 10–15. Trip the gallery lever, discover the Brine Furnace, brave the optional flooded paybox and face Old Overtime. A single player can open the way for the party.
- Kept loose wall rubble out of generated cave entrances, joined road grades at shared junctions and kept starter groups away from fixed encounters. Improved generated delve stair, lever and sightline clearance. Updated the atlas and manual. The hollow walk check can also test delve approaches.

## 0.490 (2026-12-16)

- The game spends less time per frame on its main thread (Engine 0.352). Characters no longer search the ground under their feet again every frame because of the weapon or lantern they carry, and moving props no longer make the engine rebuild its list of instanced draws each frame. Together that is about 2.5 ms per frame in a busy scene.
- `hitch.log` and `ENGINE_CPU_TRACE=1` now name the HUD's pieces (numbers, chart, combat view, frames and bars, pet and companion, chat, map) and the pieces of the old "doorways and screens" part. The trace lists every part of the update, however small.

## 0.489 (2026-12-16)

- Port paving now follows the shore around bends. Look for pale edging, cart tracks, a narrow drain and salt-darkened stone. The surface stays level on the way to the piers (Engine 0.351).

## 0.488 (2026-12-16)

- Cinderwick’s cobbles darken around the well, stalls and walls. Rain has washed through patches of render beneath the windows. The quay now has staggered stacks of freight, coiled rope and worn wood.

## 0.487 (2026-12-15)

- Fewer long freezes. Text written to the game's console can no longer stop the game, for example while you select text in the console window. The game now checks the screen's refresh rate off the main thread, and it builds the HUD's triangles on a thread of its own (Engine 0.350). If a long freeze still shows up, `hitch.log` now says how long the game spent outside its timed phases.

## 0.486 (2026-12-15)

- Cinderwick shopkeepers train ivy over trellises and hang flowering plants above the market. Look for suncloth, strings of peppers, dried catch and lanterns on the stalls and bundles of dyed canvas on the quay.

## 0.485 (2026-12-15)

- Invisibility now shows: your body turns to glass that bends what is behind it, with a faint shimmer at its edges, and the weapon in your hand vanishes with it (Engine 0.349 veil). You and your party see it; mobs still do not. Hiding and stealth turn the body to a dark shimmer, camouflage to a green one, and Shroud of the Grave and Hallowed Veil give a pale grave-light rim.
- Click one of your own buffs to end it (its tooltip says so). A foe's debuff stays. New test run `SOLVANE_DEMO=veil`.

## 0.484 (2026-12-15)

- New goblins start in Cinderwick on the Outer Isle. Follow the disputed salvage claim from the market to the beach, hunt the Brass Quays or explore Boiler Sink and the Lost Assay.
- Ask Ell Quayside in Cinderwick or Darra Coil in Valenport for a paid gate. One fare opens a public crossing for everyone nearby. Ships remain scenery.
- Moss and low shrubs now patch rocky hillsides on the Outer Isle and in the greener regions of Veridia. The patches stay visible from across the bay.
- Roaming bosses can follow shorter legs around fields when every long route is blocked. This keeps Brinejaw on a valid patrol outside Valenport.
- Walk the first four arches of the Concord bridge to the closed gate. The copper roofs, smoking foundries and cargo hoist mark the way back into port.

## 0.483 (2026-12-15)

- Mobs no longer get stuck pressing against hedgerows and field walls. Patrols and the roaming bosses round start towns plan their rounds through the fields' gates and over open land, never across a hedge or a wall (two Redjaw scouts had a round straight through one in Brambleford). And a mob that bumps into a hedge, a wall or rocks out on the land, chasing you or walking home, now finds its way round them to a gap instead of pushing on the spot.

## 0.482 (2026-12-15)

- No more long freeze when a camp of new creatures comes into view (seen at the Gnollcrag mouth: 1.2 s). Their models now go up to the graphics card a few per frame instead of all in one frame (Engine 0.348).
- The hitch log is written by its own thread instead of the game's main thread, and it now shows the main thread's time outside the four frame phases, so a freeze like the unexplained 7.9 s one in the last play session names its cause next time.

## 0.481 (2026-12-15)

- Climbing can slip. Every class now has a fixed Climbing skill (rogues and monks best, rangers and bards good, plate wearers and casters poor), and a little Dexterity and climbing gear add to it. Each metre on a wall carries a small chance to lose your grip: about 4% over a 10 m wall for a rogue, about 30% for a paladin, and never zero for anyone. A slip drops you from where you were, with the usual fall damage, and you cannot grab the wall again on the way down.
- Climbing gear drops: gloves, boots and belts can roll "of the Crag" (Climbing % and Dexterity), and gloves and boots "Sure-Grip" (Dexterity and Climbing %).
- The inventory's character sheet shows Strength, Dexterity and Resonance large in their own row, with what gear adds. Hover one to see what 10 more points would give your class. The sheet and the class overview also list your Climbing skill.

## 0.480 (2026-12-15)

- The map's peril wash no longer paints a dangerous ring round the start towns. The roaming boss that walks each town's starter ring now and then (Ashmane at Oakhaven) is left out of it, like other rare foes, so the ring of level 1 to 5 mobs reads as easy for a higher-level hero.

## 0.479 (2026-12-15)

- Every character now carries a home stone in its own slot beside the bags. It cannot be moved, sold or destroyed. Click it to open a doorway in front of you to your bind point for 3 minutes, walkable both ways, also for friends. The stone then rests 30 minutes, even while you are away. Characters made before it get theirs when they next load.

## 0.478 (2026-12-15)

- Trophies from kills no longer all share one picture. Every creature family has its own icon now: a rolled pelt from wolves and rats, a bear pelt, a gnoll fang, crossed boar tusks, a bone shard, a vial of ectoplasm, a clockwork gear, spider silk on a spindle, a griffin feather and so on (37 in all), in the inventory and at traders.

## 0.477 (2026-12-15)

- At a merchant, double-click a ware to buy it, or a thing in your bags to sell it. Right-click still does the same, and a single click still picks it for the deal button. Engine 0.347 gives every skinned widget a double click.

## 0.476 (2026-12-15)

- Falls now hurt, gently: drops up to 8 m are free, then 3% of max health per metre, at most 80%. Below 40 m a fall never takes your last point of health; only a 40 m drop kills. Landing in deep water, climbing, Levitate and the Safe Fall skill (monks, rogues, bards) all soften or prevent it. The hit shows as "Falling".

## 0.475 (2026-12-15)

- Bridge decks no longer flicker against the road at their ends, and no grass or pebbles poke up through them. The ground under every bridge deck now lies half a metre below it, easing up to meet the road at the bridge's lip.

## 0.474 (2026-12-15)

- Future maps can provide their own dungeon books and town or district palettes. Map loading checks their references before play.
- Authors can give wizard and druid keepers priced routes to existing spires and circles. One fare opens a shared gate. No services have been placed in Veridia yet.

## 0.473 (2026-12-15)

- Beyond Veridia now opens with a painted map of Solvane. Follow the five planned sea routes or explore Veridia’s ten regions on a chart drawn from game data.

## 0.472 (2026-12-15)

- Open world_bible/atlas/index.html for Beyond Veridia, an offline reader with seven new paintings and 24 expandable topics across three proposed continents.

## 0.471 (2026-12-15)

- Normal entry checks for solid ground without blocking the frame to wait for streaming. The player gets a physics step under the loading screen, and the gauges and minimap warm up before play.

## 0.470 (2026-12-15)

- The world bible brings nine proposals together in three final designs for the lands beyond Veridia. The index links each journey and its original drafts. These lands remain future work.

## 0.469 (2026-12-15)

- World entry streams terrain at the arrival point while workers prepare camps, cave dressing, trees, rocks and HUD art. Engine 0.346 spreads mesh and material uploads across covered loading frames.

## 0.468 (2026-12-15)

- World bible: independent concept proposals by Neon for the three continents beyond Veridia (`world_bible/concepts/neon/`: `emerald_reach.md`, `ashen_archipelago.md`, `frozen_crown.md`). No gameplay changes.

## 0.467 (2026-12-15)

- Three independent design proposals explore the Emerald Reach, the Ashen Archipelago and the Frozen Crown in the world bible. Gameplay is unchanged.

## 0.466 (2026-12-15)

- Towns and shared scenery stream in with fewer long frames. Engine 0.345 updates only affected mesh batches, keeps distant foot placement cached and prepares texture transparency with the mesh.
- The town arrival check now starts its 4.6-second clock when play begins.

## 0.465 (2026-12-15)

- World bible: concepts for the three continents beyond Veridia (the Emerald Reach and Under-Roots, the Ashen Archipelago and Verdant Rim, the Frozen Crown) and an overview, in `world_bible/concepts/continents/`. Purely conceptual, with open questions; no game changes.

## 0.464 (2026-12-15)

- The world map now shows Peril for your level, even on uncharted land. Hover over open ground to judge a hunt. A matching line below the outdoor minimap shows the local danger. Switch Peril off in the legend to hide both across characters.

## 0.463 (2026-12-15)

- The navigation test now checks that the host receives town routes regardless of how the terrain grid is constructed. Gameplay is unchanged.

## 0.462 (2026-12-15)

- Start preparing the world during the camera move into the passage. Overlap terrain, town and outfit preparation with other loading work. Keep the window responsive while travel music opens.
- Skip the demo bot’s extra navigation map and route in ordinary play. Wilderness starts no longer wait for distant towns.
- Engine 0.344 shares large visibility checks across CPU cores and reuses GPU culling assignments while objects move.

## 0.461 (2026-12-15)

- Recovery chevrons now light against the best rate there is right now (Arnd): all three lit when the pool is full or recovering as fast as it can with your current buffs, songs, sitting and fight; a low pool lights only a part (at 15 % mana only a faint fifth of the first chevron). Before, they measured against an unbuffed standing "normal", so a monk near full lit not even one. The tooltip says how much of the best rate you get and how the best compares with normal. Guard: `the_gauge_matches_live_recovery_and_is_slow_when_low`.

## 0.460 (2026-12-15)

- The eight small roadside places that were a bare dirt disc are rebuilt and dressed: the Felled Pine Barricade (felled pines with sharpened stubs across the approach, stumps, chips, a warden fire), the Charred Supply Cart (overturned and burned, flour sacks, barrels), the Redjaw warning totems (antler-and-bone totems, bones, pelt), both Oakhaven lumber stacks (logs on skids, cordwood, sawhorse, barrow, stumps), both cold camps (fire ring, bedrolls, bundles; a red-stone windbreak on the steppe) and the fallen Concord column drum (with a broken capital and a milestone). 17 new models, all solid where they should be; grass now reaches into these places.

## 0.459 (2026-12-15)

- Timed saves now encode the explored map and write files on a background thread. Explicit saves, companion dismissal and leaving the game wait for outstanding writes.
- Build the visible combat HUD once per frame. Skip verification scans during ordinary play and avoid copying every mob to move it.
- Prepare sounds with each town and preserve nearby campfires when the town unloads.
- Share the item catalogue, reuse unchanged outfits and keep only the latest equipment request during a fitting. Prepare companion wardrobes off the main thread and spread simultaneous party arrivals over several frames.

## 0.458 (2026-12-15)

- Turn off automatic onboarding for all characters from a hint, the field guide or Settings → Interface. Long location names now expand the minimap plaque.
- Weight Discipline is a Monk passive from level one. Its dodge and melee haste bonuses apply without spending Ki or occupying an action slot. The manual lists and searches passive traits.
- Separated player descriptions from developer notes across ability cards, the HUD, class previews and difficulty selection. The class overview lists only usable utilities. Removed internal references from racial traits and mastery text.

## 0.457 (2026-12-15)

- Added a searchable, illustrated player manual to the website, character list and Escape menu. The installer includes an offline edition with class and ability references, a companion finder, difficulty comparisons and party XP shares.
- Generate both editions from the game data. Keyboard labels and defaults now use a validated cache populated from `data/ui.json`. The recruitment level gap lives in `data/session.json`.
- Check action bar dimensions against the save format and allow classes to learn more abilities than fit on both bars.

## 0.456 (2026-12-15)

- Overhauled all 5 legacy MetaHuman beard styles (15 `.glb` instances across `dwarf-m`, `giantkin-m`, `human-m`, `orc-m` and `sylvan-m`, #508): `Beard_L_Full`, `Beard_M_Curly`, `Beard_S_Curly`, `Beard_S_Full` and `Beard_S_Uneven` now use the sculpted hybrid-PBR beard pipeline (`tools/beards/generate_beards.py --set legacy`) with a dedicated curly/wavy `512×512` PBR texture atlas for the curly styles, feathered `BLEND` cheek and tip fringe cards, jaw/neck/chest skinning, 33 sparse facial morph targets, and clean lower-tusk framing on `orc-m` (cutting disk footprint from `77.89 MB` to `23.00 MB`, saving `54.89 MB`, while keeping all legacy `look.json` IDs intact).

## 0.455 (2026-12-15)

- The Griffin Crags now have their griffin: a full-grown apex griffin (level 28) perches on the crags by day, as the landmark's lore promises.
- Star-ash wisps (restless highland spirits) drift over the Crown-Scar's shard at night.
- At night the Redjaw scouts that test the Felled Pine Barricade now stand at the line (24 m from it, was 55 m), so the barricade is not empty after the militia go home at dusk.

## 0.454 (2026-12-15)

- Sylvan leaves fold along their veins and move with their stems when the face changes. Bark now grows in irregular ridges along the hairline, temples and neck, leaving the central face clear.
- The character editor lets you switch back to Sylvan leaves or a Drakeborn crest after trying another haircut.

## 0.453 (2026-12-15)

- All ten peoples can choose any of the 27 haircuts on either body. The editor keeps local cuts first and fits the rest to the chosen head. Existing saves and town residents keep their hairstyle selections. Crests and leaves remain available on their original peoples.
- Orc tusks now curve up from the lower jaw and move with speech and expressions. Both orc faces start with less prominent lips and keep the full slider range.
- Drakeborn horns sweep out from the temples, the crests have depth and the tails have scales. Eyes adapt to face size, pale eyebrows keep their contrast and some complexions have light freckles.

## 0.452 (2026-12-15)

- Mini dungeon survey (all four delves and all eight hollows). Fixed what it found:
  - About one torch pole in five stood alone in the open where a passage opens into a chamber (the wall search found no wall on that side and placed it anyway). Torches now go on the side that has a wall, or not at all.
  - At a shut portcullis seen from the side without its lever, the game said nothing. It now says "Barred: opened from the other side".
  - Altars, chests and reliquaries in the delves hovered 15 to 30 cm over the rough carved floor; they are now set down on it.
  - Prop groups meant to stand against a chamber's wall (barrels, crates, grilles, cocoons, cairns) stood 2 to 5 m out in the room; they now go to the actual rock, and back off only where torches or passages crowd the wall.
- `survey_mini_dungeons` (slow test in game/src/dungeon/survey.rs) writes the survey report and floor maps to `SURVEY_OUT`.

## 0.451 (2026-12-15)

- No crash after going through a doorway into a town on cards with a 128 MiB storage limit (the 4060 laptop): Engine 0.343 asks the card for its real buffer limits and repacks its instance buffer instead of growing it past them.

## 0.450 (2026-12-15)

- All 27 hairstyles now have fitted, solid roots and locks under finer strands. Engine 0.342 blends the soft edges while keeping dense hair opaque. Hair follows face changes and tucks under closed helmets and hoods.
- New human characters, Bram and Nessa start with straight or swept hair. Both Afro styles remain available in the character editor.

## 0.449 (2026-12-15)

- Weir-Sluice Cistern: the inner door is worked by a sluice-gate lever on the wall of the shrine room, and now says so ("Opened by the sluice-gate lever") instead of asking for a key. The old brass "key" on the altar looked like a lever anyway. Pulling it tells the party it was pulled.
- The portcullis levers of the barred returns in the Weir-Sluice Cistern, the Shattered Sump of Korrath and the Ash-Censer Reliquary stand on the tunnel wall on an iron bracket, no longer loose in the middle of the floor.

## 0.448 (2026-12-15)

- Walking through the Duskhollow Keep vault door no longer makes the character swim for a moment. The door lies 21 m under a fen pond, and the pond's water counted all the way down; since Engine 0.341, water on the land stops at the ground, so caves and vaults under ponds and rivers stay dry. Footsteps down there now ask the same water and sound like stone, not splashing.

## 0.447 (2026-12-15)

- Walk into Thornwall’s gate lodge, stables, coach house, chapel and manor. The manor stairs link the dining hall, gallery and private chambers. Engine 0.340 uses one building plan for the rooms and their collision.
- The forecourt path leads to the stone-framed entrance. Ivy climbs the manor, red ties flutter below the terrace and fallen masonry rests on the ground. The watch and patrols face along the estate’s lanes.

## 0.446 (2026-12-15)

- Aggro Off now protects a player and their summon from hostile targeting and damage, including ongoing disease, Corvus's glasshouse mist and the Abbot's false sanctuary. Other players keep their threat. The combat log distinguishes Glasshouse Mist from Blight-Mist Censer. Unowned hazards such as choking ash still hurt.
- Saint Veyn's five iron rings now carry woven blue ribbons. A draft moves along the arcade, lifting and twisting the ten tails independently while their knots stay anchored.

## 0.445 (2026-12-15)

- Overhauled all character hair, eyebrows and legacy beards across all 20 peoples (#504): replaced all 165 `2048×2048` groom textures with native `512×512` straight-alpha RGBA maps using pull-push RGB edge dilation (eliminating black-void edge halos) and coverage-preserving downsampling, added synthesized `512×512` tangent-space strand normal maps and `256×256` crevice-AO/roughness ORM maps to all 104 `Hair_*.glb` styles, and switched groom card materials from `MASK` to soft `BLEND` alpha (cutting groom GLB disk footprint by 330.7 MB, from 1319.1 MB to 988.4 MB).
- Normalized groom base colours to neutral `#c8c4be` across all 20 `look.json` palettes and 223 `hair/*.glb` assets (keeping sculpted beards colour-matched and bronze clasps untinted), fixing all clamped hair dyes so light and silver shades render accurately instead of crushing to charcoal.
- Lifted recessed skull-clipping root vertices on `Hair_S_BrushCut` and `Hair_S_Cornrows` (`145,951` vertices) without touching scalp caps, added smooth `head` → `neck_02` → `neck_01` → `spine_05` skin weights on hanging long hairstyles (`178,638` vertices), and tuned `portrait.rs` for Engine `0.337+` hair shading (`strands = 0.68`, ORM roughness preservation, and `0.92` covered scalp cap in `fold_scalp`).

## 0.444 (2026-12-15)

- The character editor's mirror light now casts shadows, clearing the bright arcs under blinking eyes and inside open mouths. Eyelids have softer highlights and follow the curve of the eye more closely as they close.

## 0.443 (2026-12-15)

- Vane's Crossing gets its swamp. Bald cypresses stand in the shallows and on the levee round the drowned village and among its ruins, shrouded in curtains of grey Spanish moss, with knees about their feet. They are a new Engine tree species (Engine 0.339 `TreeSpecies::BaldCypress`, a flared, fluted foot); an image-to-3D model could not make their foliage. Rotten stumps stand in the water, lily-pad patches float on the flood, and the wreckage of each house drifts at its walls (AssetGenerator `prop_cypress_knees`, `prop_drowned_stump`, `prop_lily_pads`, `prop_floating_debris`). Floating props are lifted onto the water when the camps are planned and left out where there is none (`camps::float_props`). The drowned villagers glow pale blue in a mist of their own (`drowned-villager` look). Shot `calibration/villages/vanes_crossing/shots/frame-3-300.webp`.

## 0.442 (2026-12-15)

- Footsteps are subtler and land with the feet. A step now sounds where each foot really plants in the walk or run clip (Engine 0.338 `AnimatedModel::footfalls`; the combat walks and runs had been up to 0.3 s off), not at two fixed points of the loop. Every ground (grass, dirt, gravel, stone, wood, sand, mud, water, snow, leaves) is remade as soft, close foley with ten variants instead of five to eight, with rumble, boom and harsh highs filtered out and no cut-off tails (`tools/sounds/make.py` `soften`, `soft=True` in the catalogue); armour creaks and clinks too. They play about 4 dB quieter, armour about 5 dB quieter, with more pitch variation. Slow test `every_walk_and_run_steps_once_per_foot_each_loop` checks every player walk and run.

## 0.441 (2026-12-15)

- Choose a disposition and adjust expressiveness in the new Persona tab. Click any of ten expressions to play it or hold it to linger. Still gives a neutral comparison. Only disposition and expressiveness stay with the character. Older characters start at Balanced and 65%.
- Characters react in conversation and combat, glance at the portrait camera and move their lips briefly when speaking in party chat. A wince shares eyelid movement with blinks. The Mischievous smile lifts one corner of the mouth and carries fitted beards with it.

## 0.440 (2026-12-15)

- All active player abilities now share one host entry, including instant skills, toggles, utilities, illusions and portals. Players and AI use the same combat rules. Base and augment effects run through one loop. A rejected request leaves any pending world choice intact. The fast checks guard the call sites and exercise an unlisted ability with mixed effects and recipients.
- Magic selects its flight, rift and cast sound from the ability's effects. Controls, periodic damage, absorbs and healing can appear together on their actual recipients. Burning and Frostbitten have distinct auras. A shared visual retires when its last source ends.
- Engine 0.336 adds curved, swept motion to reusable timeline layers. Refreshed projectiles, impacts, wards, portal openings and enchanted contact. Elementals gather at the caster and form at their own feet. [Motion samples](calibration/elementals/reference/README.md#summoning).

## 0.439 (2026-12-15)

- Baked `Actors` (`a20c1e2`) fold-safe expression unfolding (`unfoldExpressionField`) into all 20 peoples' `character.glb` facial expression morphs (`blink`, `mouthOpen`, `smile`, `laugh`, `sad`, `angry`, `surprise`, `fear`, `disgust`, `pain`, `shout`) and synced the matching bound morphs on 216 affected beard, eyebrow, and scalp-cap `hair/*.glb` assets (reducing inverted face triangles from 41,048 to 840, folded creases from 39,433 to 1,072, reversed edges from 24,032 to 139, and total GLB size by 16.4 MB via compact `UNSIGNED_SHORT` sparse indices; Refs ArndRosemeier/Actors#146, ArndRosemeier/Actors#147).

## 0.438 (2026-12-15)

- Vane's Crossing, the sunken village of Duskhollow Fen, stands in the game (#464). A map place can be sunk under still water (`"ground": "flooded"`): its pad is dug into a basin with humps that break the surface, one flat water level, and a low levee round it, so the water never runs out (`Continent::floods`, `Flood::shape`; test `a_flooded_place_holds_flat_water_below_its_rim_with_islands`). In it, a new camp stage `sunken_village` (`encampment::sunken_village`) stands seven new AssetGenerator ruins in the flood: drowned half-timbered cottages, a stone house shell, a fallen cottage, a leaning chapel tower, a well, a toppled market cross and rotten fences, with jetties at the drowned shore. Its cursed dead, eight drowned villagers (new spectral mob, the wraith's body), stand at their doors, and two of Baron Vane's men-at-arms keep the chapel. The world map shows the flood. Concepts, shot, paint-over and work list: calibration/villages/vanes_crossing.

## 0.437 (2026-12-15)

- All four summoned elementals grow from 1.20 m at level 1 to 2.40 m at level 50. Fire sheds tumbling embers and air trails curls of mist. Loose stones lift around the earth elemental’s feet and a ring of dust and gravel jumps at the moment it strikes.

## 0.436 (2026-12-15)

- Fire now burns in moving folds around a hot core. Wind streams along the twisting funnel, and the water elemental catches light in ripples and broken foam. Engine 0.335 also makes those flowing textures available to spells and other creatures.

## 0.435 (2026-12-15)

- The cheat menu (Ctrl+Shift+F12) is up to date for testing. The Gate now goes to Duskhollow Keep (the bars, the yard, the Ossuary), Saint Veyn (Blight Road, kennel yard, glasshouse, nave), Thornwall Estate (gate, yard, coach house, Singing Fountain, orangery), the Iron Tusk caravan at the oasis, the Hanging-Tree watch-camp and the Ashbury and Brambleford gates. Two new headings fill themselves from the land: every hollow and delve at its mouth, and every pocket and map landmark, so new ones show up without anyone editing the list. New cheats: give a named item by id or name, and respawn every slain mob to walk a cleared dungeon again (#501).

## 0.434 (2026-12-15)

- Hanging-Tree Crossroads looks like a camp in a bog now (#464): its trodden ground is churned to wet mud (`CampPlan::mud`, painted through `CampGrounds::wear`), beds of reeds and cattails stand on sodden mud in clumps beyond its stakes (`CampGrounds::bed`, streamed with the land), a weathered marsh boardwalk (new AssetGenerator model `prop_boardwalk`) leads from the road to its fire, and the hanging oak is green with moss and lichen. Other camps are unchanged (their mud share is 0). Shot and what is still open: calibration/villages/hanging_tree.

## 0.433 (2026-12-15)

- The magician’s fire elemental lashes out with a curling whip of flame. Air winds up and sends a spinning gust and lightning down one arm. Water draws back, rises and crashes forward in a single wave. Each strike reaches full extension on the combat hit. The summons now move smoothly between host ticks and their spray, sparks and dust scale with the caster as the pet grows.

## 0.432 (2026-12-15)

- The augment book (K) shows its close button (X, top right) again: it was drawn under the full-screen backdrop and hidden. Escape still closes it too.

## 0.431 (2026-12-15)

- The magician's fire, air and water elementals are now bodies of their element, not rigged statues with walk clips: fire is roaring flame with a dark face, burning eyes, tongues licking up and burning ground under it; water is clear aqua with a curling wave crest, streams pouring off its arms and a churning white pool; wind is a twisted funnel of wind streaks, whirling leaves and dust and lightning in its chest. Their motion is code (springs chasing noise at unrelated rates), so no loop ever shows. Every summon, earth too, grows with its caster's level, about twice the size at 50 (`data/looks/summons.json`). The old elemental models live on as plain mobs: kiln spark, meltwater shade and vault gale. Calibration scene `calibration/elementals` with paint-over targets (#480).

## 0.430 (2026-12-15)

- Explore Thornwall Estate, a haunted walled garden ruin for levels 12 to 20, west of the Wayfarer's Rest (#481). Built for one party or a solo player. Red-Briar highwaymen hold the stable yard and Captain Rook the coach house. Wraiths, skeletons and a banshee haunt the upper court, graves and chapel. Find two new Wonders, the Singing Fountain and the Orangery at Dusk. New AssetGenerator props: urns, headstones, crosses, the fountain and the orangery. Humanoid bosses now wear their faction's looks. Uses Engine 0.334, which sets masonry mortar behind the stones so walls stop showing dark with pale flecks.

## 0.429 (2026-12-15)

- Descend from the nave to the Leper Catacombs, open the drainage postern and face Abbot Veyn in the reliquary. Meet Oren and Tessa in Ashbury to investigate the missing patients and choose what becomes of the evidence (#495).

## 0.428 (2026-12-15)

- Open the Nave of Weeping Candles with the dispensary seal. Fight the Matron, find the infirmary register and unbar the choir screen. Click to open building and dungeon doors. Gates lift and handles turn when released (#493).

## 0.427 (2026-12-14)

- Hotfix sculpted beard textures: `tools/beards/textures.py` now encodes `beard_albedo` as true 4-channel RGBA (PNG color type 6 / glTF `R8G8B8A8`) instead of Grayscale+Alpha (`R8G8`), fixing Engine's glTF loader rejection when dressing `dwarf-m` and all other peoples with the new beards. All 46 beard GLBs are regenerated with RGB/RGBA embedded PNGs (`<= 512×512`), the fast PNG IHDR guard (`beard_catalog_preserves_legacy_beards_and_caps_new_textures_at_512`) now rejects any color type outside `{2, 6}`, and `all_46_new_beards_dress_cleanly_through_engine` verifies every beard through `character::dress()` (#457).

## 0.426 (2026-12-14)

- Open the Saint Veyn glasshouse with the quarantine ledger. Dodge Corvus and the alternating blooms, find the missing delivery label and unbar the herb store from inside (#490).

## 0.425 (2026-12-14)

- Debuffs and damage over time show under the target's health bar (Arnd). A row of small moons sits under the bar: everything the other side has put on the target, your own first with a warm glow, the rest cool, each with its time left (or its stacks) and a tooltip naming it, its kind and who cast it. A class spell shows its own icon; a mob's debuff shows one of 16 new status icons picked by its tags (stun, mez, fear, root, poison, bleed, disease, burn, snare, slow, curse...). Data: `data/ui.json` `target_debuffs`. The HUD demo now has the ranger burn the player's foe and checks the row. Guards: `the_targets_dots_and_debuffs_show_the_viewers_own_first`, `a_mob_debuff_without_a_class_icon_picks_one_by_its_tags`.

## 0.424 (2026-12-14)

- Recovery gauges (Arnd): two small stacks of chevrons beside the portrait show how fast health (red, left) and mana or endurance (blue, right) come back right now. One chevron lights per "normal" (standing, rested, unbuffed), the next one partly, up to three times normal; a glow runs up the stack faster the quicker it goes, sitting adds a gold rim, a drain turns the bottom chevron down, and a full pool dims. Low pools show it plainly: at 15 % mana barely a glint. The rate comes from the fight itself (`Fight::recovery_rates`): the slow-when-low curve, sitting, combat, difficulty, bard songs and auras that reach you, heals over time, and your own song upkeep. The tooltip names each part with its number per second and says when the pool will be full. Engine 0.331 (`ui.rate_chevrons`).
- Test run `SOLVANE_DEMO=recovery` and the cheat `Fill` (health and power to a share of full). Guards: `the_gauge_matches_live_recovery_and_is_slow_when_low`, `songs_reach_the_group_and_their_upkeep_shows_on_the_singer`.

## 0.423 (2026-12-14)

- Ten sculpted beard styles join the five existing wild beards (all legacy beards stay untouched): four Dwarven styles (Twin braids, Ringed royal, Forked, Full dwarven) with 3D intertwined braids, untinted bronze rune clasps and flared tassels, four Aristocratic styles (Van Dyke, Royal pointed, Imperial, Tailored short), and two Classic styles (Mutton chops, Chinstrap), fitted per people across 46 GLBs with native `<= 512×512` PBR maps and all 33 facial morph targets (`tools/beards/`). Hair material classification excludes `beard_clasp` from hair tinting, portraits preserve ORM roughness and smooth `beard_cards`, character creation shows each beard's `look.json` label, and townsfolk use per-people beard chances (#457).

## 0.422 (2026-12-14)

- Interrupting a spell now costs the caster that spell: it waits for its own cooldown (at least 3 s, `combat.json` `cc.interrupt_lockout`), also when a stun, mez or fear breaks the cast. Before, a caster started the same spell again at once, so an interrupt won only the moment the bar had run. Interrupts on one caster harden like stuns: after three in 18 s the next cast gets through (issue #476).
- The fight AI of every class and of the Air elemental and spirit wolf interrupts near the end of a cast bar (new rotation condition `target_cast_ends_within`) instead of at its start. It used to fire its interrupt at every new cast and spent its whole mana or endurance on it: Bards, Warriors and Shadowknights then lost to casters and bosses they should beat.
- The sim players keep their reserves where they recover fast: Monks hold Crane Kick, Whirlwind Palm and Dragon Punch above 75% ki, Rogues their strikes above 60% endurance (Ankle Cut, Gouge outside an interrupt and Shadow-Step above 75%), Paladins Sun-Lance Smite and Shadowknights Siphon Strike and Shadow Lash above 70% mana. Necromancers renew Creeping Rot 6 s before it drops (new condition `target_lacks_soon`). Druid Sun-Sear costs 16 mana (was 18).
- Augments that return mana (Invigorating, Kindling) give back at most a quarter of the ability's cost (was half): on a class's main spell they were a must-pick.
- Cassindra's Mana Chorus now gives the Bard its share too (2% mana and endurance every 3 s to the whole party), so it pays for its own upkeep with some to spare. Before, it gave mana only to the others and drained the Bard's own (Arnd: the mana song must not drain mana).
- Bard songs cost 30% less upkeep (Chant of Flame 0.7% of max mana per second, the others 0.56%, Mana Chorus 0.42%). With four songs up a Bard rested 2.5 minutes after a Lv 30 fight; now about 30 seconds, like the other classes.
- The slow balance checks all measure on Story (`duel::BALANCE`), and all of them pass again: starter pulls, no must-pick augment, every family a fair even fight, named bosses soloable. The over-power check now uses a Lv 64 dragon (a warrior won the Lv 59 one in any gear).

## 0.421 (2026-12-14)

- Saint Veyn shows its age in rain-streaked limestone, ivy, broken flags and moss growing along damp joints and ledges. The footpaths stay clear (#482).

## 0.420 (2026-12-14)

- Saint Veyn now has exposed limestone courses, chipped paving, clustered candles, a smaller wood fire and a worn brass garden bolt. The ash warning, route and shortcut timing stay the same (#474).

## 0.419 (2026-12-14)

- Sitting down starts at once (Arnd: about 2 s passed before the character began to sit). The sit-down is the stand-up clip played backwards, and that clip ends with about 3 s of standing still, which came first. Only the getting-up part is reversed now (`clipbake::travel_done_at`, `clipbake::cut_at`): the sit-down lasts about 1.1 s and moves from the first frame. Guard: `a_get_up_loses_its_still_tail`.

## 0.418 (2026-12-14)

- Only the Earth Elemental taunts in full (Arnd). The necromancer's Bone Servant and the enchanter's Mirror-Thrall hold their foe much more weakly (1.5× threat instead of 3.5×). Every other pet makes plain threat and cannot taunt: Fire, Air and Water Elementals, the shadowknight's Bone-Vanguard and the shaman's Spirit Wolf. Taunting Bond is no longer offered to shamans and shadowknights. Pet info shows the new hold. Guard: `only_the_earth_elemental_taunts_and_undead_and_thrall_hold_weakly`.

## 0.417 (2026-12-14)

- Duskhollow Fen is in the alpha (#464): about 45 groups live there now. Murk slimes, alligators and murkwatchers keep to the pools; mist-wraiths, pale marsh-lights, Vane's bog-stained men-at-arms, a cursed plate knight's night watch and weeping banshees haunt the drowned walls; Dawnwarden witch-hunters walk the causeways by day. The fen is a bog (`bog` in its region file): a group without a site needs only its own spot dry, not a dry ring among the pools.
- Hanging-Tree Crossroads: the Dawnwarden witch-hunters' watch-camp stands in the gap between the fen roads (new camp stage `watch_camp`, `encampment::watch_camp`, `life_camps::yaw_off_roads`): a great dead hanging oak with a gibbet cage, wall tents round it, a ring of stakes, a watchtower, sun banners and braziers at its mouth, the crossroads signpost. Inquisitors, witch-hunters and a sun-priest (new Dawnwarden faction looks) keep it. Eight new AssetGenerator models (game/assets/props/camps, 512 px maps). Reference and work list: calibration/villages/hanging_tree.

## 0.416 (2026-12-14)

- Every difficulty is harder (Arnd: even Legend was easy, the easy ones far too easy; issue #463). Mobs have more health on every level: 1.06× the old base on Story, 1.25× on Normal and 1.88× on Legend. They hit a little harder too: Story 0.64, Normal 0.80, Legend 1.12, where the old Normal was 0.70. Story now feels like the old Normal. On Normal, an add is about a coin flip. On Hard, one add is likely fatal unless you control it, and Legend is group play. Legend rests got faster (recovery 0.18 → 0.3), so a rest stays near 4 minutes.
- Melee classes get ways out and ways to recover. Warrior: Iron Constitution (always on: health recovers 60% faster out of a fight, and 0.4% of max health per second in one) and Fall Back (Lv 6: 8 s of +50% run speed, snares and roots shaken off, half the foe's threat dropped). Monk: Zen Meditation (+25% health, +20% damage, health recovers 3× as fast while sitting), and Feign Death comes at Lv 8. Rogue: Cutthroat's Grit (+25% health, +20% damage), Crimson Flask at Lv 6 (it also triples health recovery for 30 s), and Smoke-Bomb Vanish at Lv 11. The class overview lists the traits.
- Bard Resonant Thrust, Paladin Sun-Lance Smite and Shadowknight Siphon Strike could be spammed to kill an even mob in 3 to 5 seconds. They now hit for about half or less, and cost as much less, so fights last about 8 s and the mana lasts.

## 0.415 (2026-12-14)

- Opened the first circuit of Saint Veyn from Blight Road. Light the pyre for a brief crossing, or pass the Ash-hound in the vaulted arcade and read the quarantine ledger. The garden bolt stays open once released from inside. Save format 8 preserves the remaining fire time and imports older worlds with the pyre cold. New saves require the updated game (#471).

## 0.414 (2026-12-14)

- The encrypted Mixamo clip pack is rebuilt from the PrivateAssets library again (PrivateAssets 2500bb4): the 19 climbing and swimming clips, whose sources are lost, are back in the library as prebuilt clips, so the library has all 333 clips and a rebuild gives this pack byte for byte. Same clips as before (all 333 clip files are unchanged); only the index inside the pack is written the way the library writes it.

## 0.413 (2026-12-14)

- Class utilities (Phantom Lantern, Spirit of the Wolf, Gate...) are now learned from your hall master or a scroll, like every other spell, instead of arriving free with the level. Level-ups, lessons, scrolls and the spell list all read one list (`Rules::class_spells`). Characters that got utilities free before have them back on their trainer's list once, on load.

## 0.412 (2026-12-14)

- Real sitting: X (or /sit) sits the character down on the floor, it rests there with its knees drawn up while health and reserves recover 50% faster, and it stands up again on X or when it moves. Sitting down is the Mixamo stand-up clip played backwards (`clipbake::reversed`); both play at 1.8x.

## 0.411 (2026-12-14)

- Surveyed the first circuit of Saint Veyn from Blight Road. The [route study](docs/dungeons/saint-veyn.md) includes four concept views and a terrain check for the courtyard, arcade and garden return. The abbey is still in design (#386).

## 0.410 (2026-12-14)

- Recruiting a companion no longer refuses with "You must be alive and out of combat" while you are neither dead nor fighting. It used to ask whether anything anywhere in the world was in a fight, such as a mob still in combat far away. Recruiting and parting with companions now only ask whether you, your party or your pets are fighting. The refusal now names the real reason.

## 0.409 (2026-12-14)

- Two Mixamo clips for real sitting are in the encrypted clip pack: "sitting floor idle" (on the floor, knees up, loops) and "stand up from floor". The game does not use them yet. The pack now has 333 clips (PrivateAssets 54edecc, `packs/Sitting.zip`). Note: the pack's 19 climbing and swimming clips are not in the PrivateAssets library, so this pack was built from the old pack plus the two new clips rather than rebuilt from the library.

## 0.408 (2026-12-14)

- Map landmarks, third pass (#452). The Sheared Spire's cut is fused violet glass (a clean shear in `monuments.json` can carry a `glaze`). The Lighthouse of Solarius has a glazed lantern between eight mullions that lights up at dusk with the town windows (`night_glow`). The Iron Quarantine Wall is darker, with moss and stains, and the spire is more weathered. Habitat pockets now take the stone and trees of their own map region rather than a neighbour's, so the Griffin Crags no longer stand in the Red Crags' red sandstone, and their eyrie is bigger. Shots: `calibration/map_landmarks/shots/pass3/`.

## 0.407 (2026-12-14)

- The pet panel has a small X in its corner that dismisses your pet. A summon vanishes and a charmed creature is set free. Its spell summons it again.
- Pets level with their caster. This already happened behind the scenes, but the name over a pet kept the level it was summoned at. The name now updates when you level up.

## 0.406 (2026-12-14)

- The Iron Tusk caravan at Nomad Caravan Oasis is dressed with real models: five felt yurts round the fire, covered caravan carts along the road, painted hide rugs, pelts drying on frames, a firewood heap with its chopping block, and a cook spit whose stone pit is the camp fire. They are AssetGenerator models made from reference pictures and weathered with dust and soot, with 512 px maps (AssetGenerator PR 276). Before and after shots: `calibration/villages/nomad_caravan_oasis/` (#454).

## 0.405 (2026-12-14)

- Sitting (X, /sit) no longer ends at once: the standing body settling a few millimetres counted as moving. Meditation now ends only when you leave the spot (12 cm). While meditating the character kneels in prayer and gets up again (until floor-sitting clips are in).

## 0.404 (2026-12-14)

- Map landmarks, second pass (#452): the Iron Quarantine Wall's gate has a raised iron-strapped portcullis, two fire braziers and red-ringed plague signs on the road, the Three-Arches toll has its counterweighted barrier pole, and driftwood lies on the shore under the Lighthouse of Solarius. The first pass's stand-in lintel at Old Mariner's Barrow is gone, since the barrow's real entrance (0.403) now stands there. The props are AssetGenerator models made from their reference pictures (AssetGenerator PR 277). A monument piece can now be such a model (`"kind": "prop"`, a .glb under `game/assets/props`). The basalt, marble and fieldstone face textures are now 512 px (texture policy). Shots: `calibration/map_landmarks/shots/pass2/`.

## 0.403 (2026-12-14)

- Old Mariner's Barrow is a level 6 to 9 walk-in ship burial in the Suncoast Downs. Look through the entrance grille, take the patrol hall or the chalk shelf, then climb past Bosun Haldrick to the three lamps. A lever on the ship opens the way home for the whole party. The grave-wisp visits the side chapel only at night (#437).

## 0.402 (2026-12-14)

- The seven named places on the world map that had nothing built now stand in the land (first pass, issue #452). The Lighthouse of Solarius rises on the Suncoast shore with its gallery, lantern and a broken mole into the sea. The Sheared Spire, a 58 m marble spire cut clean on a slant, stands on its cliff with its cut segments in the grass. The Shattered Pillar of Korrath stands snapped on its basalt plinth, its drums fallen in a line. The Iron Quarantine Wall closes the blight road with a gate between two towers, braziers and ruined ends. The Three-Arches Toll Bridge now crosses the Valen on three stone arches, with a toll tower and house at its end. The Griffin Crags are a knot of granite tors with an eyrie, and the Old Mariner's Barrow has its lintel and standing stones. New seam: `data/world/veridia/monuments.json` → `solvane_areas::monuments` → `game/src/monuments.rs`, built on the land's loading thread and streamed with the tile, with solids. A map crossing may ask for more clearance (`clearance_m`), and named bridges with an arch count get masonry arches. Three new stone sets (basalt, marble, fieldstone); the continent scene's `shot_list` camera. Concepts, frames, paint-overs and the open work list: `calibration/map_landmarks/`.

## 0.401 (2026-12-14)

- Companions are controlled from their party frames now, not from the Escape menu. Each companion's frame has a small "..." button (a right click on the frame works too). It opens a panel beside the frame with three orders, Wait here, Follow and Fall back, with the order they follow now lit. It also says what happens if they fall, and has a Part ways button. Parting now lets one companion go home while the others stay.
- A fallen companion keeps a dimmed seat in the party frames with the time until they are back home.
- The Escape menu's Companions button is gone. You still recruit by talking to a companion in town.

## 0.400 (2026-12-14)

- A character's save in memory now matches its file. The Heirloom Chest (the machine's own, never saved with a character) was copied into the in-memory save, so the creation test "the made character saves and loads back the same" always failed. `Inventory::to_save` (was `without_conjured`) now leaves the chest out too.

## 0.399 (2026-12-14)

- The Nomad Caravan Oasis on the Eastern Bloodsteppe is no longer an empty spot on the map. An Iron Tusk caravan now camps there. It straddles the steppe highway and keeps the road open: hide tents round a cook fire on one side, carts and heaps of goods on the other, with braziers and red war banners at the mouth of the ring. Outriders and bowmen keep watch, and a war shaman sits at the fire (new camp stage `caravan`, `game/src/encampment.rs`, recipe `iron_tusk_caravan`). Concept, first frames and paint-over target: `calibration/villages/nomad_caravan_oasis/`.

## 0.398 (2026-12-14)

- Save and quit to menu, and the end of a co-op session, now go back to the title screen inside the running game instead of restarting the program. The loading screen covers the change, and switching characters this way no longer pays for a fresh start. Uses Engine 0.330's new `World::reset`, which clears the scene but keeps settings, sound levels and the window.
- `SOLVANE_DEMO=menu` checks the round trip: it plays, saves, goes back to the title, plays again, and reports both visits' GPU counts so a leak would show.

## 0.397 (2026-12-14)

- The Lip fullness slider in the character builder now visibly changes the lips. Before, it only moved them by about half a millimetre either way. It now runs from thin lips to full ones (`data/looks/faces.json` `reach`).
- New characters start with thinner lips. Elves get the thinnest, then sylvans, umbrals, halflings and humans. Dwarves, giantkin and drakeborn get a little thinner, and orcs and goblins stay as they were (`faces.json` `people`). Random faces and the group's Reset use these lips too. Characters you already made keep the face they have.

## 0.396 (2026-12-14)

- X sits down and stands up again (meditation: health and reserves recover 50% faster). Switching action bars moved to Z. Both can be changed under Settings, Controls.

## 0.395 (2026-12-14)

- The last two abilities that said "Not in the game yet" now work. Every class ability is now in the game.
- Racial Illusion & Alliance (Enchanter, level 34): pick a people from a menu. For an hour you look like a plain member of that people, on your screen and on your friends' screens in co-op. Every faction sees you as that people, and the alliance lifts a poor standing, though not past Indifferent on its own. It fades when the status ends.
- Conjure Armaments (Magician, level 14): conjures an Uncommon Magic/Silver weapon of their own fighting style, at the Magician's level, into the bags of the party member you target (or your own). It hurts spectral undead. It cannot be sold, banked or traded, and it fades when its holder leaves the world. The Quivers and Modulation Rods from the bible are not in yet, because the game has no ammunition or usable consumables.

## 0.394 (2026-12-14)

- Random loot that drops for your class now leans to your class's stats. A warrior's plate chest mostly rolls strength, attack and defence affixes instead of mana or spell power. Off-class affixes still turn up, at about a sixth of their usual chance (`loot.json` `class_affix_floor`).

## 0.393 (2026-12-14)

- Class utilities can now be cast. Before, the game never gave them to you. They now appear with the abilities and on the action bars, out of a fight only. That covers the run speed songs and spells (Spirit of the Wolf, Song of the Open Road, Forced March), Invisibility and Shadowstep Chorus, Camouflage, Hallowed Veil and Shroud of the Grave, Enduring Breath and Tidebreath, Phantom Lantern, Conjure Rations, Gate and Translocate.
- What they do: invisibility hides you from mobs until you attack, cast or are drawn into a fight, and unlike hiding a run does not end it. Hallowed Veil and Shroud of the Grave hide you from the undead only. Enduring Breath lets you stay under water as long as you like. Phantom Lantern floats a pale light beside your head for an hour. Conjure Rations gives a lighter Well-Fed. Gate takes you home to your bind point after a 5 s cast, and Translocate sends the party member you target home.
- Utilities the game has nothing for yet stay off the sheet: Levitate, See Invisible, Shrink, Illusion, Eye of the Spire, Sense Traps, Tracking, and the summoned steeds and diplomacy.

## 0.392 (2026-12-14)

- Sitting (`/sit` or the meditation beads) now makes health, mana, ki and endurance recover 50% faster out of combat. It used to be much faster for reserves only. On Hard, a sitting caster refills mana from empty in about 3 minutes and from 60% in under 20 seconds. Hard recovery goes from 40% to 57% of Normal to fit that.
- The class overview has a Rest section with standing and sitting times. It also lets you pick a difficulty and starts on the one chosen for the character.
- Fixed better gear showing a lower attack power in the class overview. It now shows a kit picked for the calling, so every grade is worth more than the one below it.
- The inventory has a Class overview button that opens the same window, at your level and difficulty.

## 0.391 (2026-12-14)

- Four more abilities that said "Not in the game yet" now work. Call of the Hero (Magician) brings the party member you target to your side, wherever they are in this world. Summon Remains (Necromancer) brings a gravestone within 1 km to your feet: your target's, else your own, else the nearest. Pick Locks (Rogue) opens a locked door within reach without its key. Master Tracking (Ranger) now gives Camouflage.
- Hiding now works. Before, Hide (Rogue) and Camouflage only showed a status and mobs still noticed you. Now mobs do not notice a hidden player until they attack, cast, get drawn into a fight or run faster than a walk.

## 0.390 (2026-12-14)

- Ten class abilities that said "Not in the game yet" now work. Charms: Siren's Soliloquy (Bard), Befriend Wildkin (Druid, beasts and plants), Dire Charm (Enchanter) and Dominate Hollowed (Necromancer, undead) turn a mob into your pet until the charm runs out or breaks. A broken charm turns the mob on you. You need to be without a pet to charm, and bosses still cannot be charmed.
- Kelin's Lullaby mesmerizes up to three foes already fighting within 10 m of the Bard. Cassindra's Mana Chorus is a song that gives nearby allies mana and endurance every 3 s. Mana Twitch lets a Necromancer give 10% of their mana to a friend.
- Pacify (Cleric) and Harmony of the Wild (Druid, Ranger) calm foes without starting a fight. A calmed mob only calls kin, or answers their call, within about 2 m, so you can pull one mob out of a pack. Harmony calms every foe within 10 m of its target.
- Area spells now really hit several foes. Before, they only hit the target. They catch other foes near the target that are already fighting, up to the spell's limit, and still pass over mesmerized foes. An area spell never pulls a camp nobody is fighting.

## 0.389 (2026-12-14)

- Choose Story, Normal, Veteran, Hard or Legend at character creation or from Escape outside combat. Normal keeps the previous balance. Tougher modes increase enemy health and damage and slow recovery.
- Meet companions near class trainers and in outlying settlements. Talk to someone below your level to recruit them. Nearby companions share kill XP, learn abilities and can catch up with you. Your local party travels with you across saves.
- Part ways to keep a companion's progress. A fallen companion returns to their original post with their starting level and gear after 15 minutes of active play. Escape → Companions shows the next return.
- Save format 7 reads older characters on Normal. The old menu copies stay in their original folders. Earlier builds cannot read new saves.

## 0.388 (2026-12-14)

- Character creation has a Class overview button under the calling. It opens a large window that shows every ability, attributes and what they give, health, armour, damage, mana, skills, mastery paths, utilities and the people's perks. One level slider sets all the numbers, and you can pick the gear grade the numbers assume. Abilities above that level are faded and shown as they work once learned. For a summoning spell, the (i) opens the same pet window as in the augment book.
- Pet window lines no longer end with two full stops, and the pet and spell windows hide the screen behind them better.

## 0.387 (2026-12-14)

- Character textures now use at most 512 pixels per side. Equipment, props and terrain also use 512 by default, keeping the original artwork intact.
- Automatic quality can lower texture resolution during sustained rendering slowdowns. When video memory runs low, distant characters, buildings and landscape use less detail. Detail returns as conditions improve. Updated to Engine 0.328.

## 0.386 (2026-12-14)

- Passing a distant town no longer loads all its named residents' models onto the GPU. Their map markers stay available, and the game releases distant models sooner when video memory runs low.

## 0.385 (2026-12-14)

- On Windows, open Play-Solvane.exe to install and start the game. The launcher checks for updates, reuses completed downloads and verifies the new game files before switching versions. Players no longer need development tools.
- The website now shows the Veined Shrine in Gnollcrag, eight starter dungeon plans, technical details of the engine and an interactive look at how the Red Crags went from concept art to the playable scene.

## 0.384 (2026-12-14)

- Added Neon's dungeon proposals alongside Claude's and a [route brief](docs/dungeons/README.md) with four concept views for Old Mariner's Barrow. Only the outdoor field is playable so far.

## 0.383 (2026-12-14)

- The eight starter hollows have different rhythms. Some rooms are quiet, some hide a stronger pair off to one side and others have a moving patrol. Silkroot now has a longer path around the brood. In Emberweb you can take the direct path or follow the patrol branch around to the keeper. Existing entrances, chambers, passages and guardian identities stay in place (#427).

## 0.382 (2026-12-14)
- The website cover fills ultrawide screens without cutting off the cloak. (#430)
- Cassia Rook buys from outsiders at Valenport market. The other merchants point rejected customers her way. Both maps identify independent buyers. (#432)
- Valenport rewards clearing bandits and undead on its doorstep. The combat log shows each actual standing change in colour with a signed amount. Hover to read more lines. (#432)
- Engine 0.327 lets grounded birds scatter while the last flock member lands, even on uneven ground. (Engine #412)

## 0.381 (2026-12-14)
- Design ideas for every missing dungeon: the eight signature dungeons not yet built, five proposed new major dungeons and sixteen delves for Veridia, with the shared kit they need and a suggested order (`docs/dungeons/missing-dungeons-ideas-claude-opus-5.5.md`). Ideas only; game unchanged.

## 0.380 (2026-12-14)
- The title screen marks Solvane as ALPHA. The new self-hosted site includes an animated cover, a globe, all fourteen class sigils, screenshots and a Windows launcher that uses the existing start script. (#430)

## 0.379 (2026-12-13)
- Starter guards and road patrols let all new characters pass, including Umbral necromancers in Valenport. On older saves, only exact hostile starting scores change. The watch still responds to lost standing. (#428)

## 0.378 (2026-12-13)
- Mapped rivers keep their depth as you travel upstream. Currents carry across streaming steps and water above the normal level can still flood and drain. (#425)
- Engine 0.326 includes GPU buffer retirement for unused instance and geometry pages, even when a drawing pass is skipped. (#422)

## 0.377 (2026-12-13)
- The minimap follows the current floor inside caves, the Keep and mapped town rooms. Indoor zoom is separate and the world map still opens with M. (#423)
- Distant portals release their destinations. Under video memory pressure a background worker lists distant towns to unload. Active views protect nearby scenery and the game rechecks each candidate before releasing it in small steps. Memory readings now appear in hitch.log every 15 seconds. (#422)

## 0.376 (2026-12-13)
- Empty plots between houses stay open in Brambleford and other towns. Gardens, wash lines and chicken coops keep their boundaries, and paddocks keep their animals. Engine 0.324 also includes steadier indirect lighting. (#419)
- Random weapons from level 2 to 7 enemies fit the looter's fighting style and primary skill. They beat starter weapons and can be equipped at the enemy's level. Veterans and bosses drop weapons at least as high as their own level. Named rewards stay the same. (#420)

## 0.375 (2026-12-13)
- Combat mana recovers half as fast for standard casters. Bards keep their song rate. Rest, meditation and spell costs are unchanged. (#417)
- Summoned pets have less health. Earth holds the line, Air interrupts, Water deals sustained damage and the fragile Fire elemental burns attackers for twice as much with Flame Barbs. (#417)

## 0.374 (2026-12-13)
- **The unfinished reflection.** The Enchanter calls a hovering mirror. A translucent glass duelist reaches through its gilded frame to strike. New portrait, summon icon and sound cues. (#414)

## 0.373 (2026-12-13)
- **Group HUD.** Click a companion or friend to target them. Their HP and Mana, Ki or Endurance stay visible between fights. (#411)
- **Personal loot.** Nearby party members get independent drops even when a companion lands the last hit. Starter hollow guardians and delve bosses always leave gear. (#413)
- **Field guide.** Contextual tips introduce movement, combat, recovery, quests, equipment, services, party play and exploration. Use the question mark beside your portrait to review 34 lessons, mute tips or restart. Save format 6 remembers progress for each character. (#411)

## 0.372 (2026-12-13)
- **Burn or conserve.** Spend class abilities as fast as you can afford them. Individual cooldowns are gone. Instant actions still take 0.4 seconds to release the next action. Mana, Ki, Endurance and passive Focus recover quickly near full and slowly near empty. Meditation speeds recovery out of combat. (#409)

## 0.371 (2026-12-13)
- **Rune upgrades.** Uncommon, Rare, Exquisite and Mythic runes teach progressively stronger versions of each priced augment. Inspect the grade before learning. Lower and equal copies remain yours to trade. Save format 5 keeps existing knowledge at its original strength. (#406)
- **Consider colours.** Mob labels and the target HUD follow your current level, from grey through green and blue to white, yellow, orange and red. (#407)

## 0.370 (2026-12-13)
- **The Flooded Ossuary.** Take the east stair below Duskhollow, find the signet and confront Baron Aldric Vane. Break sight behind a pier as the soul-heart flares. Hester has one last name to cross off. The gallery sluice washes around the tomb and uncovers an optional reliquary. (#380, #383)

## 0.369 (2026-12-13)
- **Coin on kills.** Inspecting a body after automatic pickup shows the coins you received. Scaled creatures outside their usual level range now pay at their actual level. (#403)

## 0.368 (2026-12-13)
- **Ossuary groundwork.** Repeatable sluice releases and a one-time discovery now share a host clock across saves and party joins. Save format 4 starts older worlds with the sluice unused and preserves character progress. The chamber and visible water are still in development. (#380)

## 0.367 (2026-12-13)
- **The Weeping Bell.** Walk through the banquet hall into the Grand Library, climb either staircase and face Lady Isolde. Listen for the warning and put a pier between you and the bell. Hester has a new task after Malrik. (#382)
- **Discoveries.** Find the spectral toast and the torn register under the bell. Companions now plan around the drops at raised landings. (#381, #382)

## 0.366 (2026-12-13)
- **Duskhollow Keep.** Find House Vane's seal in the stables, open the gallery above the feast, descend to the pantry and raise the kitchen bars from inside. The seal and the chest persist for the party. (#377, #378, #381)
- **The last course.** Take on Steward Malrik at the high table. Break sight during Dancing Knives to dodge the volley. A quest follows Six Empty Saddles. (#381)
- **Checks.** The manual Keep suite covers the route and the test-only Ossuary surge, including save and rejoin during a flood. (#380)

## 0.365 (2026-12-13)
- **Dungeon startup.** Torches at drops and galleries need a dry footing on their own storey. Try the other wall or skip an unsupported torch. An invalid light in Korrath could prevent entry to the whole game. (#398)

## 0.364 (2026-12-13)
- **Dungeon lighting tests.** Eleven test runs check the 0.360 audit in the Gnollcrag grotto and at the Keep gate at night in rain. In caves the belt lantern and the glow in the air hardly matter. What brightens them is how far the dungeon fires reach (cutting it takes 1.2 stops off), how far the eye opens (1.7 stops) and the outdoor grade (half a stop). Outdoors at night the lantern lights nearby walls 5 stops brighter, and the courtyard beyond gets darker. `SOLVANE_LIGHT_AB` switches each cause off for shots (docs/TESTING.md). Game look unchanged. (#374)

## 0.363 (2026-12-13)
- **Shattered Sump of Korrath (Lv 14–17) & Ash-Censer Reliquary (Lv 20–24).** Completed all three Lv 9–24 cyclic delves and all six spatial beats (`seen-goal`, `seen-key`, `lock-key`, `barred-return`, `drop-in`, `gallery`). Extended the cyclic delve planner and Stage 1/Stage 2 validators with cantilevered one-way `DropLip` overhangs (physically blocking `Character::climbs`), multi-storey gallery alcoves and full-width single/double-flight `Architecture::stair` ascents with per-storey `BuiltCover` navigation, separated-player solo escape validation, local site-scoped authoritative thermal fissure hazards (`HazardPhase::at` driving both host damage and synced client/late-join visuals while leaving decorative Wonder vents harmless), and an optional flooded sump side alcove with swim-out ramp. Added **Shattered Sump of Korrath** (Eastern Bloodsteppe, Lv 17 Basalt Matriarch, *The Korrath Fire-Well* Wonder) and **Ash-Censer Reliquary** (Ashen Marches, Lv 23 Reliquary Warden, *The Pale Astrolabe Nave* Wonder). (#385)

## 0.362 (2026-12-13)
- **Duskhollow Keep.** The east gallery descends into a dry crypt and back up the same stairs. Both slate gargoyles perch and unfold their wings when alerted. Grass, wildflowers and grain respect excavated ground. The Ossuary sluice has a headless test fixture only. (#378, #379, #380)
- **Engine 0.322.** Cargo now reports engine v0.322.0 and all three Engine pins move together. (Engine #403)

## 0.361 (2026-12-13)
- **Cyclic delves & Weir-Sluice Cistern (Lv 9–12).** Added a deterministic Rust cyclic delve planner and two-stage validator (`solvane_areas::dungeon::{cyclic,delves,validate}`), permanent iron grates (`Mechanism::grate`) with fitted 2.5 m portcullis masonry jamb infill sealing flush into the carved rock, shared world-progress delve key sources (`Mechanism::key_source`) bound 1-to-1 to locked progress doors (`Mechanism::progress_door`), and the first playable mid-level delve: **Weir-Sluice Cistern** in The Amber Riverlands (`data/world/veridia/delves.json`) with its *seen-goal* vestibule bars, long-route key shrine, Lv 12 Cistern Warden, climax reliquary, lever-operated barred return shortcut, and *The Sluice-Glass Vault* Wonder. (#385)

## 0.360 (2026-12-13)
- **Dungeon lighting audit.** A measured comparison of the game's cave frames with their paint-over targets, in `calibration/dungeon_lighting/`. In the game the Gnollcrag caves are about 5 stops brighter than their targets, so the Wonders lose their dark surround. The main causes are a belt lantern brighter than the dungeon's own torches, the outdoor grade under rock and lamps that light outdoor haze inside caves. It ranks seven fixes and names the two that need Engine. Game data is unchanged. (#374)

## 0.359 (2026-12-13)
- **Starter Hollows Wonders.** All eight Starter Hollows now hold a named Wonder to discover, map and save—Saltwick Cut (*The Brine-Glass Skylight*), Bellkeeper's Rest (*The Drowned Belfry*), Briarjaw Hollow (*The Lantern-Cap Fall*), The Copper Lode (*The Singing Seam*), Silkroot Grotto (*The Dew-Bell Canopy*), Greybough Deep (*The Heart-Root Vault*), The Ash Vault (*The Concord Astrolabe*) and Emberweb Rift (*The Cinder-Loom*)—with eight new sepia ink plates, reusable daylight shaft, shallow phantom-star pool, mist, wall prop, root cathedral, Concord mural, breathing thermal vent and ambient sound parts, data-driven chamber brazier suppression, 70 m sleep culling, and a paginated *Wonders of Veridia* book scaling cleanly past twelve entries. (#384, #376)

## 0.358 (2026-12-13)
- **Duskhollow creature study.** Studies of the courtyard's bog-stained men-at-arms and stone gargoyles at 8, 16 and 30 m in rain and torchlight, with concept views and paint-over targets. A new study scene renders them. Today a gargoyle statue and an awake gargoyle look the same, and the men-at-arms are hard to see. The proposed fixes are a perch pose and wake clip, glowing eyes, and a helm and tabard variant. Game data is unchanged. (#375)

## 0.357 (2026-12-13)
- **Duskhollow Keep.** The first courtyard opens in the Fen. Take the side arch past the ruined stables, find The Last Reins, climb the gallery and pull the inner lever to open the road home. The host keeps the gate open for the party and across saves. (#377, #378, #379)
- **Six Empty Saddles.** At level 15 ask Hester Fenn at Wayfarer's Rest about the horses. House Vane patrols the yard and a stone gargoyle guards the eastern side. (#379)
- **Engine.** Pin the masonry kit from Engine #400 for pointed arches, vaulted passages and stairs with matching solids.

## 0.356 (2026-12-13)
- **Dungeon fittings.** A cell door, portcullis, floor grate, wall grille, strongbox, altar and reliquary are ready for Duskhollow Keep, each with a stable id, its size and how it moves. Strongbox and reliquary lids and the floor grate are separate models, so a chest can open and a grate can lift. A check holds every entry to its model file. (#373)

## 0.355 (2026-12-13)
- **Web hollows.** Silk spans and funnels now attach to solid outcrops at cave mouths and in chambers. The whole web needs secure footing. (#367)
- **Camera.** Leaving an overhang no longer lifts the camera onto the hillside above it. The follow and inventory cameras check the ground beneath the eye. (#368)
- **Rivers.** Steep reaches run deeper inside their banks so the Valen can surge past Watch Road without flooding it. Gentle sections, fords and lake levels keep their grade. (#369)
- **Camps.** Walkers choose spots with room for their bodies and change plans when stuck. Their stride follows actual travel so a collision no longer sends their feet racing. (#370)

## 0.354 (2026-12-13)
- **Local trainers.** Oakhaven now teaches arcane, faith and shadow skills as well as arms and roads. Brambleford gains an arms master and Grom-Vash a roads master. Every permitted race, class and patron combination has a willing local trainer at creation. (#365)
- **Starter clothing.** All 20 player bodies now use a tunic hem fitted to their stride. This keeps the fabric underneath intact when the knees rise, including on a new Sylvan Enchanter. (#364)

## 0.353 (2026-12-13)
- **Finding things to explore.** The minimap now looks up to 1 km beyond its rim. Brass pointers on its dial show the way to the nearest dungeons, the small hollows by the starter towns and the pockets, up to four at a time. Their symbols appear on the minimap once they are within its view. Hovering over one gives its name and distance once you have found it, and "Unexplored dungeon" or "Unexplored place" until then. The hollows are now on the world map once found. Engine 0.318 (`MapPin::Pointer`, Engine #397, #398) also brings its doorway lighting fix.

## 0.352 (2026-12-13)
- **Saving.** Save every minute of active play, even during fights. Closing the window during play now uses Save and Quit. A failed save keeps the game open. Requires Engine 0.315. (#361)
- **Wizards.** Spells have no individual cooldowns. Instants land immediately and occupy 0.4 seconds. Mana returns faster when the pool is full and slows as it drains. Click the beads or use `/meditate` while standing still out of combat to recover faster. The rift shows the strain. (#355)
- **Fighting and loot.** Auto-attack starts with combat. Fallen bodies are easier to click. Humanoids and undead carry coin and more creatures drop trophies. Double-click gear in your bags to equip it. (#355 to #358)
- **Target portraits.** 73 new creature and wildlife portraits. Variants can share art with their base model. Unknown targets use a gold reticle. (#360)
- **Clothing.** The linen hood clears the eyes and ears. Closed headwear tucks hair away until removed. The human starter tunic moves with your stride to keep the leggings underneath intact. (#359)

## 0.351 (2026-12-13)
- **Learning a class.** Early lessons, scrolls and manuals cost less. The discount follows the ability's unlock level and tapers off at level 24. A new human Wizard can learn Ember Dart for 11 copper. Both maps give your own guild master a larger gold-tipped pin. (#352, #353)
- **Town streets.** Guards can go around houses and settle back at their posts. Townsfolk leave room for staircases, landings and conversation. (#350, #351)
- **Fields and gardens.** Engine 0.314 checks field tracks against gates, walls and towers before laying them down. Garden fences now follow a connected stretch around a corner of the yard. (#350, Engine #391)

## 0.350 (2026-12-13)
- **First fights.** Wizards can build three Ley Charges with Spark-Lance and spend them on Ley Discharge from level 1. Enchanters hit harder when breaking Mesmerize. Six classes can spend their signature resource from the start. Rogues learn Crimson Flask at 32.
- **Mana costs.** Starter discounts taper off by level 15. The spellbook, action bars and augment previews now use the same level-adjusted costs as combat.

## 0.349 (2026-12-13)
- **Fallen characters.** Humanoid enemies and players now lower their hips as they fall, so bodies come to rest on the ground. The headstone appears after release instead of sticking through the body. (#348)

## 0.348 (2026-12-13)
- **From the harbour to the high crags.** Valenport's ships, cranes and cargo show the grain of the oak without blue pinholes. Gnollcrag's limestone rises in uneven, weathered spurs above the entrance. Across Duskhollow Fen the sparse leaves stay with their branches as the trees recede. Engine 0.313 also preserves opaque textures during compression and brings in the upstream doorway fix. (#346)

## 0.347 (2026-12-13)
- **Three roads through Veridia.** A break in the willows reveals Brambleford's mill, with a wheat sign and climbing roses along the brook. The Iron-Tusk crest crowns the hall at Grom-Vash and reappears on the tents below. In Duskhollow Fen a wet track winds between sedge and dark peat banks. Reeds in the Red Crags now follow river stones instead of spreading over desert sand. (#344)

## 0.346 (2026-12-13)
- **The road to the sea and the high country.** Valenport's merchants have painted shutters and trailing flowers. Nets dry by the hoists and sailcloth covers cargo on the quay. At Pineward, pines frame the high walk among carved rails and hanging ferns. Weathered limestone spurs rise above the road into Gnollcrag. (#342)

## 0.345 (2026-12-12)
- **Shared shaders.** The title, character creator and spell rifts reuse identical shader programs while keeping their own colours and animation. Engine 0.310 also keeps lamps lit in rooms seen through doorways. (#339)

## 0.344 (2026-12-12)
- **Pineward and the Watch-Road.** Fir trunks carry the treetop porches, with gilt carved eaves, ivy on the high spans and fern banks below. Broken granite and pines frame the road into Gnollcrag. (#336)
- **Valenport.** Sailmakers' shades continue along the promenade. Engine 0.308 gives the Pale Crown sunlit impact rims and fractured rock. Frame timings now show exposure readback waits separately from queue submission. (#335)
- **Ranger appearance.** Local and remote characters now show the ranged item selected by the character sheet. (#337)

## 0.343 (2026-12-12)
- **Slowdown warnings.** Engine 0.307 writes one summary to hitch.log when slow frames persist, with their frequency, the busiest phase and how much the renderer checked. It stays quiet until performance recovers.
- **Cheaper harbour shadows.** Engine skips shadow draws across empty gaps between groups of plants. Small shoreline stones and shrubs change detail at shorter distances. Their placement and collision stay the same. (#333)

## 0.342 (2026-12-12)
- **The Pale Crown over Valenport.** The broken moon has a larger, torn silhouette. Starlight shows between the plates and sunlight catches the debris along its orbit. Moonlight on the ground keeps its former strength.
- **The harbour road.** Look for copper roofs, lanterns and a gilt compass over the existing sea gate. Scalloped sailcloth and carved stone mark the market streets. Cypresses, flowering banks and limestone frame the walk down to the water. Uses Engine 0.306. (#331)

## 0.341 (2026-12-12)
- **Every spell and ability explains itself, and summoned pets have an info window** (Arnd: "include a detailed spell description. If the spell summons a pet, there needs to be an (I) info button that opens a modal that details the pet"; "Same for abilities of course"). In the augment book (K), the chosen ability's card now says everything it does, made from the rules data: cast, cooldown, cost, target, range, area, when it can be used, and one line per effect with the real numbers at your level and gear (damage, healing, shields, how long, stat changes, procs, crowd control and what it means). A summoning spell has a pet line with an (i): it opens the pet's window with its health, melee hit and speed, armour, dodge, critical, run speed and reach, how strong it is next to a foe of your level, its own attacks and when it uses them, its specials, the pet augments you picked, your other spells and masteries that work on it, and how pets behave. The hall master's lessons have the same (i) on every ability, and spell scrolls in the bags list what they teach. The 16 abilities the game does not carry out yet say so plainly, with what they will do. (#322)

## 0.340 (2026-12-12)
- **Valenport’s harbour is open.** Follow the port street from the market through the guarded arch and up the ramp. The promenade, piers and breakwater carry walkers, with the same floors for saved positions, pets and companions. The Valen cuts through the coastal bank into the sea. The rebuilt map shows the open channel, gate and piers. Uses Engine 0.305. (#328)

## 0.339 (2026-12-12)
- **Grom-Vash's gate opens onto its hunting ground** (Arnd made a level 1 orc and walked out into a gorge whose walls cut him off from the mobs). The Crag Road left the gate in a walled road cut about 20 m deep, between Red Crags mesa cliffs, and the starter ring's mobs stood on the benches above. Now, within about 320 m of a town's gate, the mesa cliffs are cut back into slopes a character walks up (their feet stay where they were, the tops' edges move back; low rock ledges and scree, not sand), and a road cut there lies back like a cutting instead of a wall. Starter camps, their walks and the roaming bosses' rounds are only placed on ground reached on foot from the roads out of town: every group round each start town now is. Data: biome `mesas.gate_ease_m` and `ease_slope` (Red Crags 320 m, 0.4). Check: `cargo run --release -p solvane_game --example gate_reach -- grom_vash out.ppm` draws what a walker reaches from the gate. New slow test `start_town_gates_open_onto_their_rings`. (#308)

## 0.338 (2026-12-12)
- **Pet spells have their own augments** (Arnd: "casters cast their pet very rarely, so every augment effect that happens only when casting a pet makes no sense"). Summons now take only pet augments, and pet augments fit nothing else. They hold while the pet lives: on the pet (Hardy, Vigorous: health; Keen, Ferocious: damage; Fleet: speed; Frenzied: attack speed; Ironhide: armour and resistances; Savage: critical hits; Taunting: threat) or as a small bonus on the caster while the pet is out (Guarded, Sheltering: less damage taken; Empowering: more damage done). The four free ones come with the levels; the eight others are learned from runes and slow your pool regeneration a little while the pet is out (4 to 5% per rank) instead of adding cast time. Old saves lose the augments that no longer fit a summon and get those points back. 12 new emblems; balance measured in the duel sim (no pet augment above +30%).

## 0.337 (2026-12-12)
- **Three towns from the tunnel paintings.** Valenport has the Bastion Spire, a gold basilica dome, three merchant ships and cargo hoists. Banners and beacon fires crown the stepped Iron-Tusk hall at Grom-Vash, with tents in the yard. At Brambleford, four turf-roofed homes overlook a working waterwheel on Mill-brook. Visit the Great Mill through the GM Gate under Land and landmarks. The ships, mill and bank homes are exterior scenery. (#318)

## 0.336 (2026-12-12)
- **The mangy cur runs forwards** (Arnd: "saw a mangy cur... it's running backwards"). AssetGenerator's kit creatures were built facing the wrong way in their files, so every one the game walked forward moved tail first: the feral dog (and with it the mangy cur, rock hounds, Old Mange and Brinejaw), the cave cricket and the lumen and murk slimes. The fix is in AssetGenerator (PR 270: the kit turns its finished creatures round); the four rebuilt models are in `game/assets/creatures`, same shapes and clips. All other creatures already faced the right way. A fast test keeps the kit creatures facing forward, and a slow one checks every creature with a head.

## 0.335 (2026-12-12)
- **Bags** (Arnd: "introduce bags so we are not limited to the inventory slots"). The inventory has four bag slots under the satchel, each showing how full its bag is; a click opens the bag in its own window. Drop a thing on a worn bag and it goes into that bag's first free cell; click a carried bag to put it on. Bodies now leave bags of every rarity (Patched Sack 8 cells up to the Bag of Folded Leagues with 16; about 2 % of ordinary kills, 15 % of bosses), and a bought or looted bag goes straight onto your back when a slot is free. The trading, bank and exchange windows fit every bag's cells. Saves keep the bags and what they hold. (#319)

## 0.334 (2026-12-12)
- **New characters start with only a weapon, and early gear comes from hunting** (Arnd: "lets not even have starter gear, just a weapon... undead and/or humanoid mobs close to starter areas that drop gear"; "very low level gear should not have any boni... magic pieces should not be THAT common"). A new character now has one plain weapon of its class and nothing else. Gear up to item level 6 is plain: a weapon has its damage and a piece of armour its armour, no bonuses (`items.json` `mundane`). Mobs up to level 5 drop only such plain gear, 1.6 times as often as before. Each start town's ring now has restless bones (all four towns) and young outlaws of a hostile faction (Cliff-Bandit footpads at Valenport, Red-Briar cutpurses at Brambleford and Oakhaven, Blood-Fang whelps at Grom-Vash), level 1 to 4, which leave a plain piece of armour the looter can wear on about a third of kills. Magic items (Uncommon and better) drop about a third as often from ordinary mobs: 1 in 6 item drops of a Standard (was 2 in 5); bosses keep theirs. The first-return reward is plain too. Balance: mobs of the first levels are softer (`mobs.json` `fledgling`: 0.6 of their health and damage at level 1, full at level 10), so a level 1 character with only its weapon wins about 97% of even fights against a humanoid (warriors and paladins won almost none without the change). The wage curve was refitted to what loot pays now (prices about 10% lower).

## 0.333 (2026-12-12)
- **No bars across the Grom-Vash town hall door, no fence maze in the yards** (Arnd: "town hall entrance in grom vash has some strange bars", "strange fence maze in grom vash"). The bars were the heavy orc door's iron straps, drawn with no door leaf in walk-in buildings; they now go with the leaf. The maze was the back-yard fences: neighbouring yards each fenced their shared edge (two fences a hand apart) and overlapping leftover scraps crossed each other's fences. Now each edge is fenced once, no fence crosses another or runs inside a fenced yard, and thin scraps get none (Grom-Vash: 12 crossings and 268 doubled stretches before, none after). Engine 0.304 (PR 374).

## 0.332 (2026-12-12)
- **Guild masters list every ability and sell scrolls ahead** (Arnd, like EQ). The trainer window shows all of your class's abilities: known ones, those ready to learn now, and the far-off ones greyed with their level. A far-off ability's scroll (a manual at the Hall of Arms) can be bought at once for the lesson's price; click it in your bags once you reach its level to scribe it, with nothing more to pay. The level-up line reminds you of scrolls you carry.

## 0.331 (2026-12-12)
- **Scorpions are no longer spiders** (Arnd: "scorpions should not get classified as spider and drop spider silk"). Canyon scorpions, giant black scorpions and Redstinger have their own family: they sting with venom and grip with their pincers (no more webs) and drop a Scorpion Stinger. The same check found two more misfits: boars, warthogs and piglets (with Rootgore, Cinderhide and Tuskmother Brindle) were bears and dropped Bear Pelts; they are now boars with a Tusk Gore (same numbers as the Maul), a Boar Tusk trophy and boar voices. Shore crabs and cave crickets dropped Pelts; they are now crawlers and leave a Chitin Shard. A test keeps every scorpion, boar, crab and cricket in its family.

## 0.330 (2026-12-12)
- **Nothing sells for less than a copper** (Arnd: eight trophies sold for 2 copper). A vendor now pays at least 1 copper for each piece it takes, alone or in a stack (`economy.json` `sell_floor`), and the tooltip's "Sells for" is the price a vendor really pays (it rounded up while the sale rounded down). Trophies are worth more: `loot.json` `trophy_value` 0.6 → 2.0, so a level 1 pelt sells for about 2 copper and a beast kill, which drops no coin, pays about 40% of a humanoid's coin (was 12%). Humanoids drop no trophies, so the wage curve and prices are unchanged.

## 0.329 (2026-12-12)
- **Map pins say what a person does** (Arnd: merchants and guild masters looked like quest givers on the minimap). Quest givers keep the gold quest mark; merchants show a coin purse, guild masters a crossed sword and staff, bankers scales, innkeepers a key and grave keepers a lantern over a stone, each a pale symbol on a dark enamel disc so a person never looks like a building token. Hovering names the person and their function, and the world map's legend has a People section. Pictures: `game/ui/img/map/npc` (`tools/map/npc_icons.py`).

## 0.328 (2026-12-12)
- **Story pockets up close** (issue 223): 21 of the new story pockets have litter at walking height: pebbles, small stones, twigs and fallen sticks, and bones where creatures den or fight, coloured to their land. The Mist Ferry's pier and punt, the Dust-Devil Pan's abandoned caravan cart and the Goblin Scrap Heap read from further off. The story harpy and drake camps already sit on their ledges (perch points from the tor and outcrop parts).

## 0.327 (2026-12-12)
- Cast spells now gather in a translucent rift in front of the caster. The plane brightens as the spell leaves its centre, then fades inside the closing rim. Interruptions dim the rift without a release flash. (#309)

## 0.326 (2026-12-12)
- **25 new story pockets across Veridia** (issue 223 part 2): the Drain Mouth, Smugglers' Steps, Old Mariner's Barrow Field, the Bandit's Chine, Harpy Ledges, Briar-Hollow Thicket, the Mill Pond, Barrow Hill, Goblin Scrap Heap, Split-Tooth Ravine, Spider Hollow, the Highland Shrine, Red-Briar Bandit Fort, Crocodile Bend, Giant's Path, Mist Ferry, Hyena Gulch, Red-Scrub Flats, Canyon Cairns, a Drake Nest, the Blood-Fang Outcamp, Bone-Cairn Ridge, Nomad Oasis Outskirts, the Dust-Devil Pan and the Contested Pillar. Each has its lore to discover and its own creatures (story_life.json). They are built from data alone: the new pocket kind `composed` lays habitat pockets as parts and dresses them with the new AssetGenerator landmarks (drain mouth, cliff stairs, ferry pier and punt, goblin scrap, shrine altar, contested pillar) and existing props. Frames and paint-over targets in `calibration/pockets/shots/story` and `reference/story`.

## 0.325 (2026-12-12)
- **Priced augments are loot and rare buys** (Arnd: "only the free ones for free; the rest are loot or can be bought, but rarely"). The neutral augments still come with the levels. Every other augment is learned from its rune before a point can go on it: a kill leaves a rune now and then (standard 0.6%, veteran 3%, boss 25%, sovereign 50%; three in four for your own class), and a merchant has a single rune on about one day in eight. Click a rune in your bags to learn it; the augment book shows unlearned ones dim with "NEEDS RUNE". Runes can be traded or sold. Characters keep every priced augment they had already put on. Cheat menu: "Learn every augment of your class". (#303)

## 0.324 (2026-12-12)
- Two walk-in dungeons near each of Valenport, Brambleford, Oakhaven and Grom-Vash. Seeded mines, barrows, spider caves and dens have branching passages, local packs, rare guardians, personal treasures and wild elementals. Natural caves stay open. See [the field guide](docs/HOLLOWS.md). (#301)
- More outdoor habitat pockets have resident groups, including daytime inhabitants. The planner reserves homes for named rares before placing flexible herds. (#301)
- Hinged doors open away from you and close after the party clears them. Enterable town buildings, Pineward homes, mines and barrows share the same controller. (#304)

## 0.323 (2026-12-12)
- **The belt lantern lights all round you** (Arnd: the waist lantern should not be blocked by the player). Your own body no longer throws its shadow from the lantern over the far side; walls, trees, mobs and other players still do. Engine 0.303 (`Lamp::carried_by`).

## 0.322 (2026-12-12)
- **Much more to hunt** (Arnd played a level 1 round Oakhaven and found nothing safe to attack). Each start town's ring is now laid out in bands: right outside the gate (130 m) only level 1 mobs alone, then level 1-2 (mostly alone, some pairs), then level 2-4 at the rim; 108 groups per start town, about 50 of them level 1 singles. The open land holds about 1.8 times as many animal groups (748, was 425): a new group comes into sight about every 15 s off the road (was 41 s). Faction camps are unchanged. Data: `starter_rings.json` `gap_m`, `bands`, lines by `weight`; region `life` per_km2; habitats `territory_m`.

## 0.321 (2026-12-12)
- Ashen XP Debt only from level 5 on (Arnd): a death below level 5 leaves no debt (`death.json` xp_debt.from_level).

## 0.320 (2026-12-12)
- Frost sheds turning crystals, healing lifts golden feathers and Mesmerize leaves small drifting glyphs above the target. All 31 spell effects use animated particle textures. Bolts now leave continuous trails between frames, with distinct shapes and colours for each school. (#296, Engine 0.302)

## 0.319 (2026-12-12)
- Mesmerize settles into a small lilac halo above the target. Stun and silence have their own signs, and a ward catches the light along the body. The casting rift opens behind the shoulder.
- Reworked spell trails, impacts, healing, periodic hits, portals and level-up. Similar auras share one visual, and a hit that breaks control clears it on impact. Engine 0.301 restores continuous particle trails and uses body height for overhead effects. (#293)

## 0.318 (2026-12-12)
- Follow the outer steps from Pineward’s two lower porches to four new tree homes. Cross the valley on the high rope walk, or visit Aelwen Wickstead and Sedge Softstep for supplies, charms and local stories. Residents now use their own people’s appearance in mixed settlements. (#291)

## 0.317 (2026-12-12)
- A living summon gets its own movable panel. Hover over the six icons for orders and stances. The jewels mark what the pet is doing and how it responds to danger.
- Order an attack, hold a spot or recall the pet. Defensive sticks with an attacker, Aggressive prioritizes threats to you, and Passive waits for orders. Your saved summon remembers its stance. Companions still make their own decisions. (#289)

## 0.316

- Roaming bosses round the start towns: each start town's starter ring now has a named beast that comes out now and then (about 10 minutes in every 30, staggered per town) and walks a long loop round the ring. Brinejaw (Valenport, Lv 8, a black dock hound), Rootgore (Brambleford, Lv 9, a rust-red boar), Ashmane (Oakhaven, Lv 10, a pale giant wolf) and Cinderhide (Grom-Vash, Lv 9, a smouldering warthog) are bigger than their kind, recoloured and wrapped in smoke or embers; slain, they return after the boss respawn (2 h). Data: `starter_rings.json` `roamers` (boss, every_s, out_s), bosses in `bestiary.json`, looks `named-<id>`.

## 0.315 (2026-12-12)
- Follow six local jobs from each starter market, choose whom to support and see the standing changes before accepting. A first return offers useful gear and waits if the pack is full. Valenport also accepts a paladin's vigil or a necromancer's testimony.
- All 14 classes begin with a signature action. Friendly spells can heal a selected ally. Local guests protect party members, respect crowd control and stop to finish casts.
- Both Pineward cottages open above the road. Visit Rowan's outfitter in the green cottage. Indoor framing eases down to shoulder height.
- Add a repeatable first-hour host playtest with XP sources, travel, deaths and equipment. See docs/TESTING.md and systems/ALPHA_PLAN.md. (#285)

## 0.314 (2026-12-12)
- **Story pockets, second polish pass** (issue 223 part 1, towards the paint-over targets in `calibration/pockets/reference/`): the Pale-Rot Hollow's oaks and snags hang with moss beards, its floor has leaf-litter drifts and fallen twigs, and the mist over the pool is thin enough to see the water. The Crown-Scar's crater lost its white scree "confetti" for moss and needle litter, with mossy shore and rim boulders and thicker mossy fallen trunks. The Star-Glass crystals stand on dark obsidian roots with shed chips about them. The Sheared Ring's seat tops are grey stone with little moss, not flat green panels.

## 0.313 (2026-12-12)
- **Something to hunt right outside the start towns** (Arnd: like EverQuest's starter areas). Valenport, Brambleford, Oakhaven and Grom-Vash each get a ring of 30 to 40 small groups (about 55 mobs) running from just outside the town to 600 m out. Valenport had no mob within 500 m and the other start towns had 6 to 12 level 1-3 mobs. Most are singles and pairs that wander rounds of their home. Level 1-2 kinds sit near the gate, and the ring reaches level 5 at its rim. New starter kinds are made from models we already have: field rats, razorback and warthog piglets, wolf pups, spider hatchlings and mangy curs. A ring's mobs come back after 150 s, so a party doesn't empty it (`data/world/veridia/starter_rings.json`, `ai.json` respawn.starter). The level field follows the ring, so stronger region camps keep further out. Hand-placed dens at map places keep their own level.

## 0.312 (2026-12-12)
- **Valenport watches human necromancers.** Guards and the Yeomanry let newcomers pass under all four faith choices. Earlier characters keep earned changes. Only exact old starting scores are corrected. The watch stays awake near any post and a peaceful guard no longer becomes a combat target just because another fight is nearby.
- **J → Factions.** Browse personal scores, ranks, guard reactions, allies and enemies. Sort by lowest standing to see where travel is risky. Quest and kill changes now use the same limits and notifications.
- **Pineward.** New Elves and Sylvans arrive outside Oakhaven among hillside tree houses. Walk under the rope bridge toward Captain Aldric, or take the stairs up to the porches. Saved characters keep their locations.

## 0.311 (2026-12-12)
- **Pocket visuals, issue 223 part 1** (neon's work, finished and checked in the cloud): story pockets load the AssetGenerator props with all their materials (`Model::load_scene_with`), have local fog banks, spider webs and harpy/drake perch points. After the first calibration shots: baked bark no longer renders pale tan (the Engine glTF loader turned bark/wood/trunk materials into procedural wood; `load_scene_prop` resets that), tor nests and capstones sit on their rocks instead of hovering, the glade haze is a thin mist (not a sandstorm), Star-Glass crystals are smoky see-through amethyst, Crown-Scar and Dark Place rocks are no longer near-black, Cinder Swath and Ochre Springs ground mixes gravel, scree, litter and red earth, the Concord wall stub is grey-brown stone. Grom-Vash bank sand shares a ground set so the ground stays within Engine's 64 sets. Shots and real paint-over targets in `calibration/pockets/` and `calibration/habitat_pockets/`; a second polish pass towards those targets follows.

## 0.310 (2026-12-12)
- **Elemental summons.** Magicians can call Earth, Fire, Air or Water from level 1. Each has a separate body, gait and strike. All four calls share a 15-second cooldown. Earth draws attacks, Fire burns attackers, Air interrupts casts and Water deals sustained damage. Elemental Bolt follows the active summon.
- **Close combat.** Summons move into reach before swinging. Spirit Wolf interrupts casters and leaves a bleeding bite. The first cooldown prepares its artwork during loading.
- **Pet care.** See your pet's health under your portrait. Spells that require a living pet now say so. Summons follow, fight, return and level with their owners, including guests. Save format 3 remembers a living summon and restores it at full health. Older characters start without one. Older game versions cannot open format 3 saves.

## 0.309 (2026-12-12)
- **Forest spiders walk without jittering legs** (Arnd): the leg IK that bakes their clips in AssetGenerator twisted a leg half a turn whenever its femur folded more than 90 degrees from the hip-foot line, so in Walk, Run and Attack the legs flipped back and forth between frames. Fixed at the source (AssetGenerator PR 268) and both spiders (brown and red, and Widow Nettlecoil) rebuilt: the largest turn of any leg bone between frames is now 9 degrees walking and 17 running, down from 180.

## 0.308 (2026-12-12)
- **Travelling companions.** In solo play press Escape and choose Companions. Recruit Bram, Nessa or Orin, or invite copies of your saved characters. Up to three adventurers join through the in-memory co-op relay. They follow, assist, defend themselves, collect nearby personal loot and take addressed requests in party chat. Copies save separately. Visiting a friend's world preserves your home position.
- **Summons.** Summoned pets have visible animated bodies and owner labels, follow between fights, assist against enemies and appear to other players. The first Earth Elemental uses the stone gargoyle model. Allied targets are safe to inspect during combat.
- **Veridia.** Four starting markets have level-one errands. Follow the missing scout through three Gnollcrag encounters and return to Oakhaven. Ironmaw winds up Concord Cleave. Prepared town walls and floors block combat sight while open doorways let it through.
- **Rewards and saves.** Drops use the encounter location. Nearby party members have personal Ironmaw rewards. The first seeded pickup is guaranteed per character, then the roll is 35%. Save format 2 migrates older saves with an empty pickup history. Use the same game version for co-op.

## 0.307 (2026-12-12)
- **No cobble cliff over the Valen's mouth** (Arnd): since the Valen runs into the sea at a gentle grade (0.305), Valenport's level ground stood 4 m over the river's bank as a sheer cobble wall. A town's pad now meets a river's bank both ways: it slopes up or down to the levee over 60 m, so the riverside ground falls gently to the water (`Continent::padded`; fast test `a_town_above_a_river_slopes_down_to_its_bank`, which fails on the old land).

## 0.306 (2026-12-12)
- **Character faces** retain their natural skin colour around the mouth and chin on human and giantkin women. This corrects two portrait textures with a visible stubble shadow.

## 0.305 (2026-12-12)
- **Rivers run calmly into the sea** (the snow-white shallows by Valenport): the Valen kept its height to the coast and then fell 11.6 m in its last 400 m, a torrent the water drew as white foam from bank to bank. A river that reaches the sea now cuts its last fall down to at most 0.4 % (`MOUTH_GRADE`, only the stretch no higher than the water 600 m from the mouth; gorges and rapids further up keep their fall). The Valen beside Valenport now stands about 1.3 m above the sea and the town about 4 m lower. Shots before and after: `calibration/river-shallows/`.

## 0.304 (2026-12-12)
- **Sea-cliffs of the Sundered Coast vary from afar.** Their height rises and falls along the coast, big coves bite into the land, and in places the cliff gives way to a steep grassy slope, so the coast no longer reads as one even wall from the sea.

## 0.303 (2026-12-12)
- **Vendors remember** what was bought off their tables when you save and load: a piece you bought stays gone until the next day. Your buy-back list is kept with your character. Tables now restock by the world's own day, so a night at the inn brings fresh stock.

## 0.302 (2026-12-12)
- **Straight hair** no longer shows a bright streak through the strands when ambient occlusion is on. The character creator now keeps the scene's ambient occlusion setting.

## 0.301 (2026-12-12)
- **Party chat** appears above the combat log when another player joins. Press Enter to write, Enter again to send or Escape to cancel.
- **Bram** can join a solo game as a temporary warrior with `SOLVANE_COMPANION=bram`. He follows and assists in fights. Ask him to wait or follow in party chat with “Bram, wait here” or “Bram, follow me”. He pauses with you and leaves when the session ends.

## 0.300 (2026-12-12)
- **Clothing edges** keep more skin under moving hems and between boots and trousers. The wardrobe checks each covering garment separately. An offline check measures holes in the dressed silhouette.

## 0.299 (2026-12-12)
- **Character creation** now opens on a portrait. Switch between Face and Body, turn with a drag and zoom with the wheel or the on-screen controls. Four groups expose all 22 face sliders, with a reset for each group. Choose eye colour, use the whole hair and skin palettes, or undo a roll.
- **Five builds** give a starting point for adjusting shoulders, chest, waist, hips and thighs independently of height. Clothes and armour follow the build, including on co-op characters. Existing saves keep their proportions.
- **Avatar materials** add local complexion colour, softer highlights, round or slit irises, groom shading and woven, leather and metal finishes. Each people has its own tunic colours.

## 0.298 (2026-12-12)
- **The last small copies of the same random numbers** (dedup sweep, Arnd: "please sweep those too"). The sound-variant and music pickers each carried their own xorshift64* (3 copies) and the loading tunnel and portal doorways the same 0..1 hash (2 copies); they now share `game/src/rng.rs` (`xorshift64_star`, `hash_unit32`), with a test pinning the numbers. Bit-identical: every pick and pattern stays where it was. The rift hash and the named-mob roll use other constants and stay their own.

## 0.297 (2026-12-12)
- **UI clicks never get lost, and every window is one kind of thing** (Arnd: cheat menu buttons sometimes dead, "a modal concept that is used everywhere"). The cause was in Engine: each skin click area was an egui Area named by its slot number in the frame, so a HUD part appearing or vanishing (target ring, hotbar, a tooltip) shifted the numbers and an old, stale area sat over the cheat menu's buttons and took the click (a test lost 162 of 200 clicks). Engine 0.296 replaces that with one input router: press, release, drag, drop, right click, wheel and Escape go to what is drawn on top, by drawing order, and `ui.window` gives every window a floor that keeps clicks and the wheel from the world, an optional modal dim, the round close button and Escape (topmost window first, then the game). Every Solvane window now uses it: cheat menu, pause and options (modal), inventory, loot, trade, player trade, bank, services, death, action bars, augments, quest talk and journal, wonders, world map, gate, place menu. The click-rule test refuses raw Escape, raw button reads and hand-made `.block(` floors (pockets.rs, neon's, still to move: issue #253).

## 0.296 (2026-12-12)
- **Mobs stand where the game puts them** (the "mobs stand on the land" misses in town runs: 28 at Valenport, 40 in the vendors run). The check measured a mob against the bare land, while the mob loop lifts a mob afloat in deep water; a newly spawned mob also ignored the water. One height (`dungeon::body_y`: the land, a dungeon's floor, or afloat) now places mobs and checks them, and a verify run reports the first miss (`mob_land_gap_first`). PC run at Valenport: 220,178 checks, none failed.

## 0.295 (2026-12-12)
- **Death, inns, grave-keepers, bankers and hall masters** (Arnd: follow the town-services recommendations, no rested XP). A fall leaves a gravestone holding the purse; release wakes the player at their bind point, and until the stone is recovered worn gear serves less (the Echo). Walking back is free; a temple's grave-keeper or a room at an inn recall it for coin; cleric Reviviscence and paladin Oath of Revival raise a fallen friend where they lie. 26 new people in five towns (`data/services.json`, quests.json `serves`/`hall`, with painted portraits): innkeepers bind, feed (Well-Fed) and rent rooms that pass the night when alone; bankers keep one vault per character (32 cells, 16 more in the inner sanctum at Warmly) and the Heirloom Chest shared by the characters of one computer, which never goes into a host's world; hall masters (Arms, Faith, Roads, Arcane, and the Dusk Lodge, open in Grom-Vash and behind a cellar door in Valenport) teach the abilities a level brings, for coin. Old saves keep every ability they have. Demos `SOLVANE_DEMO=death` and `services`; seams in `systems/SERVICES.md`; shots in `calibration/services/`.

## 0.294 (2026-12-12)
- **One copy of the small things** (Arnd: "we might have a generalization problem again"; Toolbox dedup, issue #250). Engine 0.295 brings `engine::rng` (one seeded generator and hash), `parallel::spawn_background`/`Job` (a background thread is always low priority) and `engine::env` (one meaning for every switch). The game now uses them: the 8 copies of the SplitMix64 dice in the game go through `engine::rng` with the same numbers; every game thread starts through `spawn_background` (7 of them were not low priority and could take a core from the frame: land prepare, remote player bodies, the music streams, the cheat menu's log, the start town plan); one data-file loader `data_file::read_json` replaces 21 copies of read, parse and name-the-file; `engine::env::verify_run()` replaces 15 hand reads of `ENGINE_VERIFY`; the land code shares one `dist`, `dist2` and `seg_dist` (`areas::world`). The click-rule test scans each line once and stays under 100 ms again. Engine 0.294 comes along (oak and pine bark, charred deadwood, moss).

## 0.293 (2026-12-11)
- **How test runs steer a character, written down** (Arnd, for Codex): `docs/TESTING.md`, linked from `AGENTS.md`. The intents a test sends and `Host::put_player`, every `SOLVANE_DEMO` script, start places and camera switches, how to write a new scripted check, verify runs and `report.json`, `hitch.log` and the game log, the cheat menu, and the rules for runs on Arnd's PCs (worktrees, lock files, two runs at most, muted).

## 0.292 (2026-12-11)
- **Towns rise above their rivers** (Arnd chose this after the Valenport flood fix): a town's levelled ground rises toward the river's surface plus its bank over 60 m from the levee, so riverside streets slope up to the wall and never lie under the water beside them (`Continent::padded`; the fast test `a_river_past_a_low_town_stays_in_its_bed` checks the town beside the levee).
- **Town streets without loose stones** (the pale bumps on Valenport's streets): towns painted their streets on the region's road set, which carries loose stones. Streets now have their own recipe role `town_street` (else the road's set without its stones), and the palette refuses a street set with stones. Valenport's streets are pale limestone setts (new set `limestone_setts`). Paint-over target and shots: `calibration/town-streets/`.

## 0.291 (2026-12-11)
- **Big towns no longer fill the graphics card from afar** (Arnd: about 8 GB walking out of Valenport). Engine 0.293: a building's close-up mesh, drawn only within 140 m, leaves the graphics card once the camera is about 350 m away and comes back from about 280 m. It is packed on a background thread, so coming back costs the main thread only a copy. Terrain colour textures are BC7 now, and imported material textures no longer keep an unused second copy. The `gpu memory` log line shows how many close-ups are off the card.

## 0.290 (2026-12-11)
- **Auto-attack has a key in Settings and a button on screen** (Arnd). Auto-attack was only a hidden backtick key. It is now an action in Settings, Controls ("Auto-attack", default the key left of 1: ` on US keyboards, ^ on German ones), and a round button with crossed swords at the right end of the action bar, mirroring the I/II plaque on the left: click it to switch auto-attack on or off; while on it glows ember-red with a warm ring, its key is written under it and the tooltip says what it does. Engine 0.292 (`Key::Backtick`, `Glyph::Swords`, `SkinUi::round_toggle`). Reference: project files auto-attack/.

## 0.289 (2026-12-11)
- **Sea-cliffs with gullies, buttresses and ledges**: sea-cliffs get gullies cut back into the land between buttresses (only inland, so nothing stands loose in the sea), and a ledge partway up whose height wanders along the coast. The Sundered Coast's cliff beds are thinner and deeper.

## 0.288 (2026-12-11)
- **Weather for Duskhollow Keep: localized storm, lightning and thunder (Issue #204):**
  - Added general data-driven `lightning` and localized `spots` sections to `data/world/veridia/weather.json` (zero churn to `map.json`, `knowledge.json`, or `atlas.json`), starting with `duskhollow_keep` resolved canonically against `continent.map.places` (`[2150, 1850]`, `250 m` core + `180 m` C1 smoothstep fade into `duskhollow_fen`; outside `430 m`, Duskhollow Fen is bit-for-bit untouched).
  - Night-heavy organic storm-swell modulation keeps the Keep reliably wet and stormy at night (`>= 0.72` rain floor, darker clouds, gustier wind) and gentler/intermittent by day.
  - Added distant & local storm lightning (`World::trigger_lightning`, Engine 0.279+): storm spots within `2200 m` flash over the horizon even when the player stands outside the rain fade across Duskhollow Fen, with cool blue-white cloud backlighting, optional forked bolts (`30%`), and speed-of-sound delayed rolling thunder (`dist / 343 m/s`, pre-synthesized `Sound::stock(Stock::Thunder, variant)` on `Bus::Ambience`, zero main-thread synthesis cost, muffled indoors).
  - Preserved pre-shelter `outdoor_rain` on `WeatherState` and wired `world.set_rain_breaches_rain(state.outdoor_rain)` every frame so indoor broken-window `RainBreach` openings in Duskhollow Keep's bell-tower automatically blow storm rain inside while keeping the rest of the interior dry.
  - Added `SOLVANE_WEATHER=storm` (`WeatherOverride::Storm`, also in the cheat menu's World page), `weather_spot` / `weather_lightning` / `weather_outdoor_rain` verify reports, five fast unit tests in `game/src/weather.rs`, and visual verification captures in `calibration/duskhollow_keep/weather/`.

## 0.287 (2026-12-11)
- **Fallen blocks and scree at the foot of sea-cliffs**: blocks, slabs and boulders gather under every sea-cliff, in the shallows too, and the shore below a cliff is the region's scree instead of beach stones (`Continent::sea_cliff_foot`).

## 0.286 (2026-12-11)
- **Sea-cliffs are raised land, no pillars by Valenport** (Arnd: the cliffs looked like pillars growing out of the ground). The Sundered Coast's sea stacks and fine coastline wobble (0.241) broke the land into islands with sheer sides, and its cliff settings leaked about 1 km along Valenport's shore. Now there are no sea stacks, and the coastline bends only in broad headlands and bays. A region's coast character blends over about 100 m past its outline. Cliffs are sheer only where the land stands 24 m or higher; lower land reaches the sea over the gentle shore. The continent calibration scene builds again.

## 0.285 (2026-12-11)
- **No see-through gap in Valenport's town wall** (Arnd). One stretch of Valenport's wall (south-east of the centre, near -2351, -623) was never drawn while its collision stood: you saw the plain through the gap but could not walk through. Engine drew a wall in 48 m blocks picked by the wall's corners, and a stretch whose middle fell in a block with no corner was drawn by nobody. Engine 0.288 (already pinned since 0.281) picks the blocks by the very spots the wall is drawn by, and the wall's collision boxes follow the same rule as its stones (fast test `a_wall_cut_into_cells_is_whole`). Any walled town could have such a gap.

## 0.284 (2026-12-11)
- **Valenport is no longer under water** (Arnd). The town's levelled ground lay about 2 m under the River Valen, and levelling it had pulled the river's banks down with it, so the water spilled over the streets and yards up to the house walls. Now, as the last step of making the land, every river keeps its bank above its water whatever a town, road or pond did there (`Continent::banked`: the cut bank, then a 4 m levee at the water + 0.8 m). Tests: `a_river_past_a_low_town_stays_in_its_bed` (fast, a small made-up map) and `every_river_is_held_by_its_banks` (slow, all of Veridia). By the Valen the streets still lie below the water behind the bank; raising towns above their rivers comes next.

## 0.283 (2026-12-11)
- **A click belongs to the window on top, and to nothing under it** (Arnd: closing the trade window with its close button also opened the map). Two causes, both fixed for every window. The minimap, the journal and wonders rows, the augment gems and the action bar sockets read the mouse button straight from egui, so they took a click through any window over them; they now use skin hit areas (Engine 0.289 `SkinUi::hit_rect` / `hit_disc`, or the widget's own `Hit`). And Engine stacked click areas in the order they first appeared, not in drawing order, so a HUD button made early could sit above a window opened later (likely also why the cheat menu's Player buttons sometimes did nothing); Engine 0.289 stacks them as drawn. A fast test (`game/src/click_rule.rs`) fails on any raw egui button read in the game unless a `// raw pointer: <why>` note says why it is safe.

## 0.282 (2026-12-11)
- **CI no longer runs apt-get every time**: the runner image lacks libasound, and installing it with apt took 7 to 25 s a run. It is now unpacked once (no install) and cached; with the cached build script output the linker and the tests find it there. Part of keeping the whole CI run under 2 minutes.

## 0.281 (2026-12-11)
- **Fix: a new orc's game stopped at Grom-Vash** ("uzga_hidecutter stands at the workshop:2 of grom_vash, which has none"). Planned on its real mesa, Grom-Vash has one workshop, not the seven it has on flat ground. By construction now: a post like `workshop:2` in a town with fewer of that kind wraps round, and the second person stands on the other side of the same door (only a town with none of the kind has no post). The tests that check every person's and guard's post now plan the towns exactly as the game does (the patch set into the continent with its region recipes and dungeons, `land::game_continent`), and check that a town's people stand apart.
- **Vendors who also have work or something to talk about** get a "Talk to ..." button in their trading window (Arnd: Odran Flint opened the trade window but no quests). Odran himself only trades; the journal now says that vendors trade and that one with work has the button.

## 0.280 (2026-12-11)
- **No row of holes across a Ranger's screen** (Arnd). The HUD drew the class's second pool as one pip per point under the portrait; Ranger Focus has 100 points, so 100 empty sockets ran off both edges of the screen. A pool of more than 10 points (Focus) now shows as a short notched bar with its name; Zeal, Dread, Ley Charge, Edge and Momentum keep their pips.

## 0.279 (2026-12-11)
- **The game starts full screen** (Arnd: "start in a full screen window by default"). The window opens borderless full screen on the desktop's resolution at once (Engine 0.287 `Settings::fullscreen`, no small window first). Settings > Display > Window still switches to a window, and Ctrl+Enter flips it in play; the choice is kept in `options.json` as `display.windowed`. The old `display.fullscreen` key is read and ignored, so everyone starts full screen once. Verify runs and demos stay in their window.

## 0.278 (2026-12-11)
- **The window keeps answering while a new character enters the world.** The play used to be made ready on the main thread: about 4 s for an orc and up to 8 s for a human starting at Valenport on the laptop. Windows marks a window "Not Responding" after 5 s. Now that work runs on its own thread, while the loading view and the travel song go on. On NIGHTSTAR, warm starts of a human at Valenport and of an orc at Grom-Vash never showed "Not Responding". The front demo takes `SOLVANE_FRONT_PEOPLE` and `SOLVANE_FRONT_CLASS`.

## 0.277 (2026-12-11)
- **The pockets and life spec is in the repo**: `systems/POCKETS_AND_LIFE.md`, with its concept pictures in `systems/pockets_life/`. It is a copy of the Claude Doc "Spec: pockets and life in Veridia", so that neon can read it: the habitat and story pockets, the 25 new story pockets, perches, webs, life per region. (Issue #223.)

## 0.276 (2026-12-11)
- **CI a little quicker again**: the rules build at opt-level 0 in CI like the other game crates (the workspace build went from 48 to 31 s here); the two balance pins that then took over 100 ms are slow. A test over 100 ms in the full run is timed again on its own before it fails the run (the first test of a binary on a cold CI disk took up to 271 ms for 3 ms of work).

## 0.275 (2026-12-11)
- **Starting a test run at Valenport takes half the time** (laptop: window after 12.5 s, was 25 s). The creature models are now loaded on several threads (9.5 s down to 1.2-2 s). The start town (a new character's home town, or `SOLVANE_START`) is now planned on a thread while they load (its plan took 8 s). A new character entering the world waits about 4 s, and the window never goes unanswered long enough for Windows to call it not responding. Start-up steps of 50 ms or more are written to stderr (`solvane: start-up <step> <ms> ms`).

## 0.274 (2026-12-11)
- **A travelling song on the way in** (Arnd: "a nice traveling song during the tunnel time"; he picked "Folk road" of eight). As the title room's camera turns into the passage in the wall, the theme fades and a fiddle-and-whistle folk tune comes in, plays through the loading tunnel, and goes on for 25 s after you arrive before it fades and the land's music takes over (a fight ends it at once). Data: `data/soundtrack.json` `travel`; code: `TravelSong` in `game/src/soundtrack.rs`. Made with Lyria 3 Pro, levelled like the rest of the soundtrack.

## 0.273 (2026-12-11)
- **Fast tests are 100 ms or less** (Arnd's rule, before the 2 minute rule): every test over it is slow (`#[ignore = "slow: ..."]`) and runs only when Arnd starts or approves it. 89 tests moved (those over or near 100 ms, and those that need a shared continent or world life plan taking 0.4 to 2.4 s to build); 267 fast tests run in about 1 s. `tools/fast_tests.py` is what CI runs: it times each test on its own and fails any over 100 ms. CI builds the game and Engine at opt-level 0, skips the examples (the slow job builds them and runs every test) and checks out 0.77 GB instead of 1.25 GB: a whole run takes about 2 minutes, also after an Engine pin bump.

## 0.272 (2026-12-11)
- **Cave walls and floors without a grid** (Arnd): Engine 0.283 lays the rock under the land down by hex tiling, each cell at its own place (and on floors its own turn), blended at the edges, so neither the floor nor the bedded walls show a grid of repeats. The cave floor tile is 3 m.
- **Litter on the Gnollcrag floors**: chips, rubble and fallen blocks thicker by the walls, bones and skulls in the chambers, placed by rule along every tunnel and chamber (`areas::litter`), kept clear of props, lights and bridge ends; blocks are solid.
- **Pools stay in their own hollow**: a pool's water only covers floor joined to its middle, so the cistern no longer spills into the ooze grotto, and its bank ring is 1.5 m wide. New calibration view `grotto`.

## 0.271 (2026-12-11)
- **No 7 s frame while Valenport loads** (Engine 0.282). On the laptop NIGHTSTAR, the frame before the town held up for 6.9 s; it now takes 1.7 s. The first ground paint maps (3.4 s) are now built on the stream's workers, and the loading screen waits for them. The ground texture sets' mip levels (2.3 s) are now made on the land's loading thread. The hitch log names the parts of the land stream (`stream.*`) and of the terrain sync (`sync.materials`, `sync.ground_paint`).

## 0.270 (2026-12-11)
- **Story pockets visual overhaul (Issue #191 Part 2):** all six Veridia story pockets upgraded with four QA-gated `AssetGenerator` props (`prop_forester_cart.glb`, `prop_star_glass_cluster.glb`, `prop_crown_shard.glb`, and upgraded chipped deep-fluted `prop_concord_column_drum.glb`), Engine decayed/charred deadwood & masonry builders, fresh paint-over targets, and independent read-only `Visual Critic` sign-off (6/6 PASS across Hero + both `2.5 m` walking views; before/after sheets in `calibration/pockets/shots/*_sheet.png`).
  - **Star-Glass Thicket (`glass_orchard`):** replaced lavender puffball trees with bare gnarled smoky-silver `Acacia`/`Juniper` snags (`tree_model_decayed`), replaced black spire "tyres" with faceted smoky-amethyst `prop_star_glass_cluster.glb` clusters, excluded `alkali_crust` from pale GPU pebbles (no yellow dots) with an 8 m cracked pan & organic FBM rim, and anchored weathered `prop_stone_cairn.glb` on red-sandstone rim slabs.
  - **Cinder Swath (`wildfire_scar`):** replaced uniform sticks and red/pink blob shrubs with Engine `Decay::char_m` standing charred snags, obstacle/curvature-grounded cross-slope `deadwood_model_charred` logs & stumps, subtle low margin ferns & meadow/fireweed sprigs, and a non-repeating 3-layer FBM ash/soot ground (`scorched_earth` + 6.8 m `wildfire_ash` + `ash_floor` drifts).
  - **Sheared Ring (`updraft_monoliths`):** upgraded hovering segments to chipped deep-fluted mossy `prop_concord_column_drum.glb` at matching shaft diameter (removing halo rings), rebuilt the 3-tier amphitheatre and concentric rings as individual 3D `concord_ashlar` cut-stone blocks with recessed joints, and replaced green `Growth::moss` blotches with real 3D `LedgeGrowth` joint grass tufts.
  - **Pale-Rot Hollow (`pale_rot_grove`):** replaced smooth white poles with gnarled Oak/Birch `tree_model_decayed` lichen/moss snags, Fen `deadwood_model_mossy` deadfall, and flush `prop_shelf_fungi.glb`; added murky dark-brown still peat water (`pale_rot_grove` in `data/looks/light.json` via `PocketPlan::water_tint_at` / `WaterTint::follow_with_override`); muted angular granite boulder moss; sheltered teal/amber fungal alcoves cleanly; and replaced untextured `prop_cart.glb` with textured `prop_forester_cart.glb`.
  - **Crown-Scar (`crown_scar`):** replaced the smooth spire with razor-sharp flat-faceted lunar-silver `prop_crown_shard.glb` (explicit mineral PBR override bypassing Engine's `"crown"` foliage heuristic, zero white clipping) and angular jointed `granite` rim blocks/slabs and orbiting fragments.
  - **Ochre Springs (`steaming_terraces`):** replaced flat disc steps with organically overlapping crusted `travertine` `RockShape::Slab`/`Boulder` rim lips and rust-ochre spillover aprons flush behind scalloped turquoise hot-spring pools.

## 0.269 (2026-12-11)

## 0.269 (2026-12-11)
- Cheat menu (Ctrl+Shift+F12) has a Library page with three lists built from the game's own data at start, so they are always up to date: Items (every named, hand-made item with its fixed stats), Mobs (every creature and boss with level range, health and damage) and Abilities (every class, GM, mob, boss and pet ability with its whole stat row). A search field filters; the wheel scrolls rows, Shift+wheel or the arrow buttons scroll the columns.

## 0.268 (2026-12-11)
- The town watch test (every watch finds its posts in its town, 230 ms) moved to the slow suite, by the 100 ms rule for fast tests.

## 0.267 (2026-12-11)
- **Town guards** (Arnd: "Town guards should be there. Their function is for example to kill players from a wrong faction. Or mobs that come into the city."). Every town with a faction keeps a watch of its own people, level 40 veterans who stand calmly at their posts and fight when something calls for it:
  - Valenport: the Valenport Guard (a new faction, dark blue gambesons and mantles, spears), 2 at each gate, 2 at the market, 1 at the hall.
  - Oakhaven: the militia (mace and kite shield), 2 at each gate, 1 at the market.
  - Grom-Vash: Iron Tusk gate guards (axe and buckler), 2 at the gate, 2 at the market (beside the arena, not in it).
  - Brambleford: shire wardens (clubs), 2 at the market, 1 at the inn. Cider Press Commons: 1 at the market, 1 at the inn. Millwrights' Crossing: yeomanry watchmen (spears), 2 at the inn, 1 at the market.
  - Wayfarer's Rest and Ashbury belong to no faction and have no watch.
  - Guards meet players by their standing with the faction (factions.json `guards` tiers: aid, ignore, watch, warn, attack): an Iron Tusk guard cuts down a stranger the clans hate. They fight every monster and outlaw (the `monsters` alliance) and every enemy of their faction that comes into the town, and let one outside the walls be.
  - Gate guards stand on either edge of the road just inside the gate, past the open leaves, never in a wall or tower. At their post they stand in a calm watch idle; they take up the weapon stance only in a fight.
  - The watch is placed by `watch` in data/townsfolk.json, spawned like a camp when its town is drawn (one camp per town, sleeping when nobody is near). `SOLVANE_DEMO=watch` stands the player before the nearest pair of guards; report `watch_guards`.

## 0.266 (2026-12-11)
- **CI is quick again** (Arnd: CI times had crept up to 4 to 8 minutes a run; the tests themselves take under a minute). CI builds the game's own crates at opt-level 0 (they are rebuilt every run; the rules stay at 1 so the balance pins run as before) and checks out only what the tests read (no world bible, no calibration shots or references). A run without an Engine pin bump takes about 3 minutes, with one about 4. AGENTS.md says what this means for new tests.

## 0.265 (2026-12-11)
- **Vendors and a trading window** (Arnd: "lets introduce what is missing. Also a trading UI ... a really high quality standard"; "Trading window is also needed for player to player trading"). See `systems/TRADE.md`.
  - **16 vendors** stand at smithies, market stalls and workshops in Valenport, Brambleford, Grom-Vash, Oakhaven and Millwright's Crossing: smiths (weapons, shields, mail and plate, and they mend), outfitters (cloth, leather, cloaks, the Traveller's Satchel), bowyers, provisioners (torches, lanterns, bags) and curio dealers (wands, orbs, holy symbols, totems, jewellery). Each is dressed for the trade with a plain idle and has a painted portrait.
  - **What they sell** is data (`economy.json` `trades`): a table laid out fresh each game day for the region's levels, Loom-Forged pieces in the capital. What one player buys leaves the table for everyone until the next day.
  - **Prices** follow the wage curve, the faction's standing with the player and the player's people; a faction that distrusts the player will not trade at all.
  - **The window** (talk key by a vendor) on the moon-glass skin: the vendor in a brass medallion with their greeting inked on vellum, how their faction regards you and what that does to prices; their wares as ledger rows (icon, name in its rarity's colour, price in gold, silver and copper coins); your bags with what they pay for each thing. Click to pick and deal from the footer, right-click to deal at once, or drag from the bags onto the wares to sell. A buy-back page holds your last 12 sales at what you were paid. Smiths mend everything worn from the purse line.
  - **Trading between players** (co-op) on the same window: the talk key by another player asks them; both lay up to 8 things and coin on the table, any change takes back both acceptances, and when both accept everything changes hands at once or, if anything no longer fits, nothing does. Walking apart, dying or Escape calls it off.
  - Works for co-op guests: every deal goes through the host, sold wares and buy-back lists reach guests.
- **A town dresses only its own people**: drawing a town used to dress every quest giver of its people in all towns at once (each a full character, about half a gigabyte while dressed); now only the town's own, and they are let go when the town goes.

## 0.264 (2026-12-11)
- **Wonders** (Engine 0.273: living lights and strange minerals): places worth going to for what they look like, not only for loot. Gnollcrag has three of them:
  - **The Drifting Lights** (ooze grotto): glow-jellies drift and pulse high in the dark. Each one lights the rock it passes.
  - **The Veined Shrine** (watch shrine): braided green and violet veins run across the walls with a pulse travelling along them. There are broken geodes and lilac crystal clusters on the floor.
  - **The Cistern of Stars** (cistern vault): a roof of blue glow-worms over the water, and warm wisps that shy from you. One of them drifts off to a hidden corner when you come near.
- Finding a wonder marks it on the map with its own symbol, gives experience once, and writes it into the new **Wonders of Veridia** book (key U, top bar button). The book has an ink plate and a page of text for each wonder. A wonder you have not found yet shows only as "An unknown wonder" and names the dungeon it hides in.
- Wonders are data (`data/wonders.json`). Their parts follow the carved rock, so a re-carve moves them with the walls. The delves will place their wonders the same way. See `systems/WONDERS.md`.
## 0.263 (2026-12-11)
- **Valenport runs on the laptop** (Engine 0.278): starting at Valenport's market on NIGHTSTAR went from 6-10 fps to 50-54 fps, held for 80 s.
  - Feet search the ground only near them. Butterflies, moths and birds no longer count as ground, so the town no longer rescans about 450,000 places every frame (ground.scan 10-13 ms before).
  - Small life remembers which spots are under a roof (9.6 -> 3.4 ms), and the sound's open-air check casts one ray a frame (9.1 -> 2.9 ms).
  - The start town is handed over in slices under the loading screen (`towns.draw_near`) instead of in one frame. The 6 s frame after the town draw is gone.
  - `SOLVANE_START=<town>:market` starts a test run at a town's market. Wildlife and small life are timed apart in `hitch.log`.
  - Still open: one loading frame of about 7 s while the land streams in before the town.
## 0.262 (2026-12-11)
- **New characters start at level 1 again** (Arnd: "the game should start at level 1 again"). They started at 10 while the only playable map was the level 8 to 12 Suncoast patch. To test at other levels, use the cheat menu (Ctrl+Shift+F12). Saved characters keep their level.

## 0.261 (2026-12-11)
- **The targeted mob is unmistakable** (Arnd picked ring + chevron from paint-overs, project files target-marker/): a thin glowing ring lies on the ground under its feet, and a small chevron bobs over its name, both in its stance to you: red hostile, amber wary (warns you off), yellow calm (wild animals, factions that let you be), green friend. The ring shows on the grass growing in it too. The chevron shows at any distance, even where the ring (a decal, 60 m) does not reach; a wild animal without a name gets one drawn over its head. In co-op a party member's target has a thinner dashed blue ring and no chevron. Data in `data/ui.json` `target_marker`. Engine 0.277 (Label::mark, ground decals on grass). The HUD demo fights the scout ahead and a companion targets another Redjaw (check: both wear rings).

## 0.260 (2026-12-11)
- **Caves wear their own rock**: Gnollcrag's walls and floors no longer take the paint of the hilltop above them (they were smooth beige). Walls show bedded grey limestone with level beds, ledges and joints; floors show a new `cave_floor` set of packed grit, fallen limestone chips and gnawed bones. The data is `ground.paint.under_land` (walls and floors sets) in the biome; Engine 0.276 `GroundLayers::with_under_land` paints dug rock more than about 4 m under the land with them. Braziers and fires are no longer set in a pool's water (two stood in the cistern channel). Before and after against the paint-overs: project files dungeons/shots-v2/sheet.png.

## 0.259 (2026-12-11)
- **One passage from the title room into the world**: the mouth in the title room's wall shows the loading screen's own passage (its stone, rune and moon-glass arches, paintings and light), drawn from the room's camera and cut to the mouth's outline; the 3D stub is gone. The camera turns to the mouth, flies in and the loading screen goes on with the same flight (same place, speed, lens, paintings and order), so nothing blends or changes at the cut. The mouth is wider and higher, the passage's own size. Engine 0.274: the paintings are read once and the loading screen has them on its first frame.

## 0.258 (2026-12-11)
- **Towns show only people with a function** (Arnd's NPC rule: no simulated daily life, no fluff NPCs, no ambient town bands until an utterly robust NPC behaviour pass). The residents who walked their day, the far crowds, the market trio and the inn musician are gone from every town, with the work sounds they made and the Town musicians volume slider (an older options file still loads). The quests' named people stay, standing at their posts with a plain idle: Maren Holt and Tobin Marsh at Millwrights' Crossing, Ysolde Varre at Valenport, Aldric Thorne at Oakhaven. Towns without one dress nobody. The player's own bard songs are unchanged. Missing functions come next: town guards, vendors with a trading window, trainers, a banker and an innkeeper.

## 0.257 (2026-12-11)
- **Agent rule: almost nothing is smooth** (Arnd): AGENTS.md now says surfaces are broken up at every scale. Smoothness is an exception kept on purpose, and the missing detail beside a reference is the work list.

## 0.256 (2026-12-11)
- **Cheat menu on Ctrl+Shift+F12** (Arnd: "a cheat menu ... that has all the GM functions + Level set. Make aggro off a toggle there"). Three pages on the moon-glass skin, see `systems/CHEATS.md`:
  - Player: Aggro off and God mode switches, the GM powers on the bar, the Gate, Windstride, health and power full, kill the target, set the level (up or down), spawn a mob by bestiary id and level.
  - World: time of day, weather (regions' own or forced), teleport to map coordinates, reveal the whole map, a frame and video memory overlay.
  - Logs: the game's console lines, the message feed, this session's hitch.log, the frame and memory numbers.
- Aggro Off is no longer a GM power, and the GM powers button left the Escape menu.

## 0.255 (2026-12-11)
- **Gnollcrag after Arnd's walk-through** (thread "Plan Solvane's dungeons"):
  - **A rope bridge over the ravine** in front of the mouth: planks on two ropes, hand ropes on posts, walkable, the hand ropes keep walkers on it (`bridges` in the dungeon file; checks that both ends stand on the ground and the deck never runs in it).
  - **A belt lantern** at the hip that swings as you move. It lights itself under the rock and at night (20:00 to 06:00) and goes out again in daylight; `L` turns it on or off by hand until the dark next comes or goes. Nobody gives up a hand for a torch.
  - **Patrols underground**: three gnoll rounds walk the gorge, the cistern and the kennel on their own floors (`floors` on a dungeon patrol).
  - **Rock that looks dug**: bedded and jointed walls with clefts, hard lumps and bays, passages that wander and swell, pillars of hard rock left standing in the big chambers (placed by hand where props stand). Tests keep every way open and props and gnolls clear of the pillars. Engine's 1 m voxels still smooth most of it; the cave rock's look is next.
  - The minimap names the **Gnollcrag Warrens** while you are in it, instead of the region.

## 0.254 (2026-12-11)
- **Every bridge rests on its banks, by construction**: the bridge by the Gnollcrag Warrens floated 2 to 9 m over its road (the road was graded below the river and the deck was a flat slab at one height). Bridges are now found from the land: the road is raised to clear the water under every part of the deck (ramps at its own grade, carried into any road that joins it), the span runs from where the road leaves the river's cut channel on one side to the other, and the deck follows the road, so its ends are the road. Stone abutments fill the banks under each end, piers stand in the water, and each part has an exact body. A test checks every bridge of the world (`every_bridge_rests_on_its_banks`); `calibration/bridges` shoots any of them, with paint-over targets for the next look pass (arches, cutwaters).

## 0.253 (2026-12-11)
- **A town's mesh memory really leaves, and painted ground is compressed** (Engine 0.272). On the laptop, about 2 GB of Valenport's mesh pages stayed alive after the town left, held by cached shadow views and draw lists. Those caches are now recorded anew when the mesh pool gives pages back. The painted ground layers (895 MiB on every run) are now stored as BC7, at a quarter of the size. The census gains `gpu_pages_live_mib`, which should match `gpu_geometry_mib`.

## 0.252 (2026-12-11)
- **Patrols walk instead of jittering their legs** (Arnd: "patrolling gnolls just jitter their legs"): a patrol's places move 20 times a second, and its walkers caught up with each step and stood for a frame, which restarted their walk clip a few times a second. Walkers now keep their place's pace and close any gap on top of it, for every patrol (gnolls, beast packs, humanoid and road patrols). Test `a_patrol_walks_at_an_even_pace_between_its_points` (7% of walking frames stood before, none now, at 60 and 140 fps); patrol camp shots report `patrol_walk_stalls` and check "patrol walkers keep their stride". PC: Redjaw prowlers, a wolf pack, a ranger sweep and a road warden round all at 0 stalls.

## 0.251 (2026-12-11)
- **Better-made weapons** (AssetGenerator PR 262): eight weapons are rebuilt with the asset kit's new cut-outs. Both tiers are shipped, and grips and holds are unchanged.
  - The greataxe has two pierced crescent bits with horns. The hand axe and throwing axe have bearded bits with a hooked beard, and the throwing axe is pierced.
  - The halberd has a broad blade with a quatrefoil of holes. The scimitar has a pierced D-shaped knuckle guard.
  - The warhammer and maul have faceted heads, a waffled face and cut bands. The fist wrap has a scalloped knuckle plate with studs.
  - Edges now follow each blade's curve, with a polished ground band.

## 0.250 (2026-12-11)
- **Material maps take a quarter of the video memory** (Engine 0.271): material sets, imported albedo and character maps are stored compressed (BC7), encoded on the GPU as they load; close up, stone looks the same. The `gpu memory` log line is now followed by `gpu memory by name:`, the largest groups of live buffers and textures, to find what still fills the laptop's 8 GB.

## 0.249 (2026-12-11)
- **Habitat pockets visual polish & farmland exclusion** (Refs #191): fixed all five flagged habitat pocket visuals and tightened walking-height (`2.5 m`) readability across Veridia with zero new Palette sets and zero new GPU scatter rules. `spring` bowls now keep a smooth round shoreline (`r >= 4.5 m`, watertight rim lift, water plane cleanly clipped underground, pure mossy seep downhill without square-celled runnels); `tor` outcrops use sharp angular PBR-textured `granite`/`bedded_limestone`/`red_sandstone` blocks and slabs with moss/lichen, ground-seated `den_mouth` burrows cleared of nearby rocks and camps, and `RegionFloor` turf paint eliminating floating white chalk pebbles; `watch_post` sits on crisp unstretched woodland/tor terrain with padded camp rock clearance; `plan_pockets` excludes all region farmland fields, margins/walls/hedges, and settlement farmland reaches (guarded by `plan_pockets_never_lands_on_farmland` in `areas/tests/habitat_pockets.rs`); `fallen_giant` showcases a colossal 14–20 m ground-proud trunk thicker than surrounding pines with a warm weathered bark root plate, mossy root boulders, and wide windthrow clearing; `glade` drops bloom-blob and sphere-cluster shrubs for sunlit woodland wildflower clearings framed by stumps, mossy logs, and leafy `hedge_wild`/ferns. Strengthened walking-height silhouettes for `wall_stub` (solid stepped Concord ashlar courses, angular limestone rubble, cleared `den_mouth` apron), `boulder_field` (40–56 dense angular jointed boulders on readable woodland slopes), `gully` (recessed 2.2–3.0 m U-trough with patchy gravel/cobble bed and zero bank UV stretching), `dry_wash` (open arid cobble/gravel channel, un-mossed sandstone boulders, outer-rim scrub), `acacia_island`, `thicket`, `barrow`, and `cairn`; updated all `1376×768` shots and contact sheets in `calibration/habitat_pockets/shots/`.

## 0.248 (2026-12-11)
- **A town's video memory really comes back** (Engine 0.270): the laptop run on 0.247 still held some 2.4 GB of mesh memory after Valenport left. The cause was that town houses are LOD sets, and those went into shared blocks. They now get blocks for their own square kilometre. The card's memory is also handed out in blocks of at most 64 MiB instead of 512, so a freed block goes back to the driver. The `gpu memory` log line now also counts every buffer, texture and memory block (`all: ...`). To confirm on the laptop: the Valenport to Oakhaven gate run.

## 0.247 (2026-12-11)
- **Less video memory for meshes, and a town's memory goes back to the card** (Engine 0.269): meshes take about a quarter less GPU memory (smaller vertices, same picture), and mesh memory is kept in blocks per square kilometre, so when a town leaves (0.246) its blocks are freed instead of staying held by a few meshes from elsewhere. The `gpu memory` line in the log now also shows the driver's own figure (`driver: X of Y MiB budget`) and splits meshes into geometry and instances. Still to confirm on the laptop: the Valenport to Oakhaven gate run should end near an Oakhaven start's memory.

## 0.246 (2026-12-11)
- **Towns leave the world when everyone is far**: a town once drawn used to stay for good, so Valenport kept some 4 GB of GPU memory wherever the player went and filled the laptop's 8 GB card (7 to 15 fps, in town and long after). Now each town keeps what it put into the world (houses, insides, panes, colliders, lamps, fires, smoke, dust, farm animals, cats) and takes it out a 2 ms slice a frame once everyone is past 2.1 km; its folk, quest people, band and sounds go with it, and it is built again in the background when someone comes back. Laptop run (Valenport, then the Gate to Oakhaven): Valenport left 11 s after the crossing, the game's mesh memory fell from 5.5 to 3.7 GB and its batches to Oakhaven's. Engine does not yet hand those freed pages back to the GPU (the driver still shows 7.7 GB in use), which the GPU memory thread takes up.

## 0.245 (2026-12-11)
- **Named rares wear a darker coat**: creature looks take a `tint` (sRGB, multiplied into the model's coat when it loads), and every named rare has one, so it stands out from its pack at a glance besides its size. Most are a deep brown; Redstinger is a deeper red, The Grey Gaze slate, Amber-Eye a dark amber. PC shot: Cackling Mazra beside her three war-hyenas at the Ochre Springs at dusk.

## 0.244 (2026-12-11)
- **Faction clashes are close fights**: patrols are sent to meet only when they are at most 3 levels apart, and each side's mob levels step up to 2 towards the other. Blood-Fang war parties are bigger and the Iron Tusk level floors lower. PC run at the Red Crags: the Blood-Fang war party beat four Iron Tusk outriders and lost two of its own, over about two minutes.
- **Bandits round their fire**: camp folk take spots away from each other instead of crowding one side, and name labels over a crowd stack instead of covering each other (Engine 0.268).
- **Cliff-Bandits wear dyed tunics** (red, green, slate, charcoal): the tan ones read as bare skin by firelight.

## 0.243 (2026-12-11)
- **Named rares, two per alpha region, with their own loot** (world population plan, wave 6): Old Greymane and Sir Aldric the Unburied on the Suncoast, Tuskmother Brindle and Silent Moll in Brambleford, Widow Nettlecoil and Hollowfang in the Pineward, Gnarljaw and Amber-Eye on the Amber, Cackling Mazra and Redstinger in the Red Crags, Scarmane and The Grey Gaze on the Bloodsteppe, King Gnawbone and Old Mange in Valenport (`data/world/veridia/rares.json`). Each takes one ordinary mob's spot in a planned camp and comes instead of it now and then: 10% each time that mob comes back, and 10% when the camp wakes, rolled at most once per half hour. It stays until it is killed. A named is 1.3x its kind's size, sits at the top of its region's level band and has more health and damage, and drops an item of its own with its own signature aspect (14 new seeded items). Report `named_up`. PC shot: Cackling Mazra with her war-hyenas at the Ochre Springs at dusk.

## 0.242 (2026-12-11)
- **Habitat pocket terrain shaping, streamed visuals, and 4 camp stages** (world population plan, M1 visuals): every planned habitat pocket across Veridia (all 17 open-land kinds plus the `den` overlay) now shapes the land and streams its props off the main thread (`HabitatPocketPlan` with 128 m spatial buckets in `solvane_areas`, `game/src/habitat_pockets.rs`, `LandLoader` + `Land::populate`). Flat-topped `tor` plateaus, grassed `barrow` mounds with weathered rubble trilithon doorways and standing monoliths, S-bend `gully` and `dry_wash` cuts, watertight `pond`, `spring` (with downhill mossy seep runnel), and `waterhole` bowls feeding real Engine water, `fallen_giant` trunks with root plates and root-pit hollows, sunlit wildflower `glade` clearings, `copse`, `thicket`, `hedge_island`, `outcrop`, `boulder_field`, `wall_stub` (dry-stone & Concord ashlar ruins), `cairn` (stone cairn, rag stake, bone pile), `acacia_island` (acacias + red-earth termite mound), and tucked `den` mouths.
- **Four camp stages** (`CampStage`: `bivouac`, `bandit_hide`, `waycamp`, `watch_post`): unified through `CampPlan` in `game/src/camps.rs` using background-prepared `.glb` props (`prop_campfire_ring`, `prop_tent_canvas`, `prop_camp_banner`, `prop_termite_mound`, `prop_den_mouth`, `prop_root_plate`, `prop_rag_stake`), faction-tinted banners, tight woodland clearing for `bandit_hide`, roadside rest pads for `waycamp`, and Redjaw timber scaffolds vs. stone parapets for `watch_post` (`redjaw_watch.json` set to `watch_post`). Zero new Palette texture sets and zero new GPU scatter rules; calibrated against paint-over references in `calibration/habitat_pockets/`.

## 0.241 (2026-12-11)
- **Sundered Coast: headlands, bays and sea stacks** (recipe `coast.ragged_m`): the sea-cliff line wanders in and out, lone basalt stacks stand off it, a broken rock shelf at the cliff foot breaks the surf, and cliff and stack faces are rock right down to the water. Fallen marble columns lie in the shallows too.
- **Ashen Marches**: birch crowns olive-yellow instead of rust; burnt patches fade into the ash with frayed edges (recipe `ground.scrub_edge`).
- **Valenport**: blocks and slabs stand on the limestone outcrops (recipe `scatter.outcrop_rocks`); steeper knolls with 1.8 m terraces. Shots: branch `claude/region-looks-shots-leftovers`.

## 0.240 (2026-12-10)
- **Life comes into sight as often as the plan asks** (world population plan): a new test runs the alpha regions' roads and straight 2 km runs across the land at 6 m/s with a 150 m sight and counts new groups. Region life densities went up about 2.3 times and territories shrank by a quarter: a new group every 41 s off the roads and every 53 s on them (target 45 s and 90 s; before 70 s and 98 s). About 425 groups across Veridia instead of 226. A PC demo shows the same share of slow frames as before.

## 0.239 (2026-12-10)
- **Faction patrols meet and fight** (seen in PC runs, `calibration/humanoids/ingame/`): enemy road patrols planned to clash set off towards each other, and on the Bloodsteppe road the Iron Tusk outriders now meet a Blood-Fang war party and cut it down. Road patrols walk through a road's bends and stop to look round only at corners and ends (they used to stop every 25 m).
- **No hitch when humanoid camps wake**: their faction's looks are dressed on a background thread once a player is within 600 m, long before they wake (a verify run froze 7 s dressing them at waking).
- The combat log leaves out chases and deaths of fights between factions more than 100 m away. Camp shots (`SOLVANE_CAMP`): the waiting player goes unnoticed, the followed patrol and its planned foes stay awake, new report `patrol_moved_m` and `faction_fight_seen`, check "the patrol walks its round". The `world_camps` example plans the land as the game does, so its camp ids are the game's.

## 0.238 (2026-12-10)
- **The story pockets have their people** (world population plan, M6): `data/world/veridia/story_life.json` says who lives at each drawn story pocket, placed before the open land's life and just outside the pocket's dressing. Forest spiders at the Pale-Rot Hollow (a red spider lair in some worlds), harpies in the Sheared Ring, warthogs and hyenas drinking at Ochre Springs at dawn and dusk, Redjaw lurkers by the burned Oakhaven cart, the Frontier Check-Line held by Oakhaven militia by day and Redjaws by night, a Redjaw watch at the pack boundary, and sometimes Red-Briar highwaymen or Iron Tusk outriders resting at the cold camps.

## 0.237 (2026-12-10)
- **The Sundered Coast gets its own look** (region looks, W2), matched to paint-overs of the game's own frames (`calibration/regions/sundered`): wind-flattened sea turf (new texture set `sea_heath`) with heather (new set `heather`) and rocky knolls; sheer 60 m sea-cliffs of dark columnar basalt banded with white marble (new set `basalt_marble`); broken white Silver Concord marble in the turf, column stumps half sunk and drums fallen on their side; rough turquoise sea with foam and a cool grade. New recipe knobs: `coast.shore_m` (how wide a region's land falls to the sea: a few metres is a sheer cliff) and `scatter.ruins`.

## 0.236 (2026-12-10)
- **Far bodies** (world population plan, M3): the groups of the world's plan sleep past 220 m from every player, so the land looked empty beyond. Now a sleeping group that is out at this hour shows out to 700 m as cheap far bodies: one crowd per creature model (6 % of its triangles, posed on the GPU, no AI, no labels, no shadows), each mob where it would stand, patrols walking their round. They grow a little with distance (1.8x at 700 m) so distant life reads through the haze. Meshes are simplified on their own thread at start. Humanoids get none yet. `SOLVANE_CAMP=<id>:<bearing>,<m>,<h>,<camera m>` puts the camera close to a far camp with the player far off.

## 0.235 (2026-12-10)
- **Fen pools lie flat and stay put** (Arnd: water by the River Dusk tilted, flowed and foamed like a stream out of nowhere). A wet hollow's pool took its level from the ground under it, so on a slope its water tilted and the water simulation ran it downhill. The hollows are now dug as the last land layer (`Continent::pond_at`): each pool takes a flat level from a band of the land's height (the region's terrace step), nothing is dug within about a metre of a band's edge, so a ridge of peat keeps pools of two levels apart, and there are no hollows on the banks of rivers, beside roads, round places or by the coast. About a quarter of the bog is water. Test `pools_lie_flat_and_hold_their_water` samples every metre.

## 0.234 (2026-12-10)
- **The Ashen Marches get their own look** (region looks, W2), matched to paint-overs of the game's own frames (`calibration/regions/ashen`): dying birch woods on a pale ash floor (new texture set `ash_floor`) with black burnt patches; thin yellowing crowns, white trunks charred black at the foot, dead white snags, charred stumps and fallen logs (Engine 0.267 `Decay::char_m`, `deadwood_model_charred`); granite tops and scree, forest tracks with dead leaves on the verges; a cool grey grade and amber mist banks. New recipe knob `scatter.trees` sets how wooded a region is instead of the map's placeholder (`Continent::wooded_look`).

## 0.233 (2026-12-10)
- **Faction camps and patrols in the land** (world population plan, part C): the places planner now sets out about 30 faction groups. Cliff-Bandit hideouts and lurkers with Yeomanry patrols on the roads of the Suncoast, Shire warden rounds in Brambleford, Ranger sweeps and Militia watch posts in the Pineward, Red-Briar camps and ambushes in the Amber Riverlands, and in the crags round Grom-Vash and on the Bloodsteppe, Blood-Fang outcamps and war parties against Iron Tusk outriders. Patrols walk the roads, and enemy factions fight where their walks cross (one planned clash on the steppe road so far). Each recipe in `data/areas/camps/` has its habitat. The bestiary lowers the level floors of patrols and outlaws so they fit the land. Fix: a road patrol no longer gets a route with points under a metre apart.

## 0.232 (2026-12-10)
- **Road patrols, enemy factions and day and night** (world population plan, M1b and M1c): a patrol recipe with `"road": true` walks a stretch of road out and back. Groups of factions at war are never placed within 300 m of each other, and enemy road patrols on the same road within 900 m walk towards each other, so they meet and fight (`LifePlan::clashes`, report `planned_clashes`, map layer). Planned groups now keep their habitat's hours (`active`: day, night, dawn, dusk): a night haunt stays away by day, and an awake one leaves once no player is within 150 m.

## 0.231 (2026-12-10)
- **The waiting creatures live in Veridia**: the 25 camp recipes from 0.226 get habitat profiles (`data/areas/habitats.json`) and region life lines: feral dogs and black-tail rats in Valenport; shore crabs, cliff harpies, a rabid wolf and a rare harpy matriarch on the Suncoast; briar spriggans in Brambleford and the giant thorn-boar at Briar Hollow; cave crickets, black bears, forest and red spiders, lumen slimes, young griffins and highland spirits in the Pineward March; alligators, crocodiles, murkwatchers and mist-wraiths in the Amber Riverlands; Duskfang bivouacs and prowls and a rare hyena matriarch round Grom-Vash; honey badgers in the Bloodsteppe. The Duskfang bivouac no longer brings a Redjaw scryer (its levels don't fit the land round Grom-Vash). Not placed yet: the apex griffin (Lv 28, no alpha land so high) and, on this seed, the two matriarchs.

## 0.230 (2026-12-10)
- **The new creatures live in Veridia**: 16 camp recipes (`data/areas/camps/`) with habitat profiles (`data/areas/habitats.json`) and region life lines, after the pockets spec (section 6): drain skeletons in Valenport; barrow skeletons and grave-wisps on the Suncoast barrows; forest-sprite rings, snapping turtles, goblin scrap camps and bog-stained dead in Brambleford; a hill giant on the Amber tors; canyon scorpions, giant black scorpions, drake hatchlings and sun-bleached dead in the Red Crags; a stone basilisk, a manticore, a cyclops brute and dust devils in the Bloodsteppe. 38 new groups over the alpha regions (152 in all). The places planner no longer puts a home at a pocket's edge over a region border.

## 0.229 (2026-12-10)
- **No more neighbours' forests deep inside a region**: trees pick their region by a sharper blend across borders (a region under a fifth of the weight puts out no trees, the rest weigh cubed), so Pineward's tall ponderosas no longer stand far into Valenport among its stone pines. Test `trees_come_only_from_a_heavy_region`.

## 0.228 (2026-12-10)
- **Grave-wisps and dust devils are drawn as what they are**: a body may now be mostly medium, drawn as Engine effect volumes round its model (`data/looks/creatures.json` model `volumes`, `game/src/fx_bodies.rs`): the grave-wisp is a pale see-through veil, hood to hem, round a small heart-light that bobs and lunges with its clips; the dust devil is a 3.5 m funnel of red sand over a dusty foot, its stones and twigs whirling on three spinning bands (AssetGenerator PR 258 carrier models). Volumes are drawn within 140 m of the camera, fade in as a body comes near and fade away over 2 s when it dies. New bestiary entry `dust_devil` (storm elemental, Lv 12-18, Eastern Bloodsteppe); `grave_wisp` Lv 5-9. Calibration scene `calibration/bestiary` (`BESTIARY=<ids>`) shoots creatures in a row as the game draws them.

## 0.227 (2026-12-10)
- **Places planner: habitat pockets and life placed naturally** (world population plan, M1; pockets spec): 17 kinds of small unnamed hiding places (copse, thicket, hedge island, tor, outcrop, boulder field, gully, dry wash, pond, spring, waterhole, fallen giant, glade, wall stub, barrow, cairn, acacia island) plus four camp stages are data (`data/world/pocket_kinds.json`). Each region lists its pocket mix per km² and its life per km² (`data/world/veridia/regions/*.json` `pockets`, `life`, `clump`), and each camp recipe has a habitat profile (`data/areas/habitats.json`: preferred pockets, way, territory, active times). `areas::places` scatters pockets in clumps over a slow noise field (busy stretches and quiet ones, never a grid), keeps them off towns, roads, rivers, coasts, steep slopes and neon's story pockets, then puts each group in a pocket or spot that suits it, with territories so packs don't crowd. About 700 pockets and 115 groups over Veridia (was 60 in a 160 m grid). Pockets are not drawn yet (they get their looks next); groups already stand in them. Map layer `tools/world_map.py --life`; tests `game/tests/world_life.rs` (no-grid spacing, dry open land, same seed same world).

## 0.226 (2026-12-10)
- **The waiting creatures join the bestiary** (world population plan, part A): 24 new kinds with models, sounds and camp recipes: cliff harpy and the rare harpy matriarch (Suncoast), briar-spriggan and the rare giant thorn-boar (Brambleford), forest spider, red spider, cave cricket, young griffin, highland spirit, lumen slime and black bear (Pineward), mist-wraith, murkwatcher, river crocodile and the rare apex griffin (Amber Riverlands), feral dog and black-tail rat (Valenport), Duskfang raider, Redjaw scryer and the rare hyena matriarch (Red Crags), honey badger (Bloodsteppe), shore crab, vat-slime (Gnollcrag) and murk slime (Duskhollow Fen). Existing entries get bodies: stone gargoyle, weeping banshee, alpine griffin, gorge harpy, the rabid grey wolf (its own mangy coat, now also on the Downs at night), the wharf rat (its own model) and the mire alligator (also in the Amber Riverlands). 22 AssetGenerator models in `game/assets/creatures`, WildMesh3D black bear, alligator, honey badger and crab plus coats (rabid wolf, thorn-boar, hyena matriarch, crocodile) in `assets/wildmesh3d`. 25 camp recipes in `data/areas/camps/`; nothing places them until the places planner lands. Shots of all 28 in `calibration/creatures/shots/` (`tools/creatures/parade.py`).

## 0.225 (2026-12-10)
- **Real stone pines and olives round Valenport** (Engine 0.265 `TreeSpecies::StonePine`, `TreeSpecies::Olive`): the umbrella pines have tall bare reddish stems under one wide, flat crown of dark needle tufts, and the olives short, thick, twisted grey trunks under loose silver-green crowns you see light through, instead of recoloured acacias and oaks. Orchard olives are drawn at 0.7-0.95 of their own size.

## 0.224 (2026-12-10)
- **Thirteen new creatures for Veridia's life** (pockets spec, section 6; AssetGenerator PR 256): canyon scorpion and giant black scorpion, canyon-drake hatchling, stone basilisk, manticore, cyclops brute, hill giant, risen skeletons (ivory, bog-stained, sun-bleached), goblin scavenger, forest sprite and giant snapping turtle, rigged and animated (`game/assets/creatures/`, `data/looks/creatures.json`). New bestiary entries `canyon_scorpion`, `giant_scorpion`, `canyon_drake_hatchling`, `stone_basilisk`, `manticore`, `cyclops_brute`, `hill_giant`, `drain_skeleton`, `bog_stained_skeleton`, `sun_bleached_skeleton`, `goblin_scavenger`, `forest_sprite`, `snapping_turtle`; the waiting `ivory_skeleton` (now also Suncoast, Lv 6-16), `roadside_skeleton`, `badlands_basilisk` and `goblin_scrap_crew` get these bodies. Concept sheets c14-c25 in `world_bible/art/creatures/`. They are not placed in the world yet: their habitats and camp recipes come with the places planner.

## 0.223 (2026-12-10)
- **Factions act** (world population plan, part C): mobs belong to their bestiary faction, and factions that are enemies in `data/factions.json` fight each other when they meet (`data/ai.json` `factions.feud_radius`). Your standing decides how a faction's mobs treat you (tier field `guards`): Scowling attacks, Threatening warns you off first ("come no closer") and attacks if you stay, better tiers ignore you, and allies come to your aid. Killing a faction's mob moves your standing with it and its friends and enemies. Fight units have a `team` and feuds between teams; the simulator is unchanged.
- **Humanoid mobs on MetaHuman bases**: 19 new humanoid foes and guards in eight factions (Cliff-Bandits, Valenport Yeomanry, Shire Wardens, Pineward Rangers, Oakhaven Militia, Red-Briar Highwaymen, Iron Tusk clans, Blood-Fang exiles), dressed per faction from the people bases with faction outfits and colours, ranks (fighter, bowman, caster/healer, leader) and weapons in hand, with their own idle, walk, run, attack, death and camp clips (`data/looks/humanoids.json`, `game/src/humanoids.rs`, built on a background thread). New families `humanoid_archer` and `humanoid_healer`. Lineup scene `calibration/humanoids`.

## 0.222 (2026-12-10)
- **Clothes no longer clip in motion** (Engine 0.266 body-wrap): fitted garments are pinned to the body in strict layer order when a character is dressed (no simulation, nothing per frame), so tunics, gambesons, mail and plate keep their order walking and running; only hems hanging off the legs swing as cloth. The anti-clipping gate over 20 bodies x 5 outfits in idle, walk and jog: 7,339 points through down to 247 (plate, chain, leather and the base outfit at 0 on every body; hose under the wizard robe is what is left). `game/clipping-baseline.json` reset to these numbers (Arnd's choice): the stretch count on the base tunic rose a little at armpit and crotch, where the cloth now stretches with the skin.

## 0.221 (2026-12-10)
- **The land round Valenport is a white limestone hinterland** (world bible ch03 section 1; concept views and paint-overs in `calibration/regions/valenport`): golden summer grass over red terra rossa earth with dry garrigue patches, olive groves and a few stubble fields behind white dry-stone walls, limestone outcrops and screes, terraced swells and knolls, umbrella stone pines, cypress avenues along the roads, grey-green maquis and herbs. New ground sets `terra_rossa` and `garrigue`; `olive` and `stone_pine` tree kinds (stand-ins until Engine's own species land).

## 0.220 (2026-12-10)
- **Veridia pockets quality overhaul**: replaced every hand-built primitive placeholder in all 6 signature Veridia micro-recipes (`crown_scar`, `steaming_terraces`, `pale_rot_grove`, `updraft_monoliths`, `glass_orchard`, `wildfire_scar`), frontier vignettes, and road wayfinding with 5 dedicated 1024×1024 PBR ground texture sets (`scorched_earth`, `travertine`, `moss_hollow`, `alkali_crust`, `wildfire_ash`, resolved by name in `Palette`, zero new GPU scatter rules), 16 QA-green `AssetGenerator` `.glb` props prepared off the main thread in `LandLoader` (`PocketAssets::prepare_with_looks`), real Engine `Water` basins (`Land::water_level`), Engine rocks (`Boulder`/`Slab`/`Block`/`Spire` + `TextureLayer`/`Growth`), and Engine vegetation (including chalk-bleached pine deadwood snags, glossy smoky-silver volcanic-glass `Acacia`/`Juniper` trees, ferns, reeds, and blooming fireweed). Full 1376×768 hero + 2.5 m everyday views, paint-over references (`calibration/pockets/reference/`), and before/after comparison sheets (`calibration/pockets/shots/*_sheet.png`).

## 0.219 (2026-12-10)
- **Fen moss up close looks like moss** (Engine 0.264): the beards are narrow, see-through strands of thin threads with ragged tips, two crossed cards each, a lighter grey-green than the bark, instead of dark flat flags. Distant fen woods keep their dense shroud.

## 0.218 (2026-12-10)
- **The fen's pools are murky bog water** (Engine 0.263 `WaterLook::reflections`): they mirror the grey sky far less and show their own olive-brown body, as in the paint-overs, instead of blue-grey sheets. `data/looks/light.json` `water` takes `reflections` (1 = clean water; the fen 0.35).

## 0.217 (2026-12-10)
- **The fen has its own light**: in the Duskhollow Fen the day turns cold, dim and grey (a per-region `grade_shift` in `data/looks/light.json`, blended by region weight outdoors), and low mist banks lie over the pools (`mist`: ground-mist tiles that follow the camera and sit at the water). The hummocks are darker peat moss.

## 0.216 (2026-12-10)
- **The fen's trees are shrouded in moss** (Engine 0.262): long dark grey-green beards hang all along every limb of the fen oaks, near and far, their crowns thinner, so they read as dark shaggy masses like the paint-overs; the tussocks are a darker olive with only a little dull tan at the tips.

## 0.215 (2026-12-10)
- **Fen fixes from the PC shots** (Engine 0.261): the tussocks' moss cushions are dark, low and lumpy under denser, duller sedge (no more bright yellow domes); fen oaks far off are thin and sickly, not round green balls; the dead spruce "spires" (they read as radio masts) are gone; snags stand thicker round the pools; road poplars from a neighbouring region no longer stray into the fen (an avenue tree stands only where its own spot lies in a region with avenues).

## 0.214 (2026-12-10)
- **The zone title follows where you are.** The banner, the minimap plaque and the subtitle under a place's name now name the region of Veridia's map you stand in (at Grom-Vash: "Grom-Vash & The Red Crags"), not "Suncoast Downs" everywhere. Crossing into a new region shows its name as a banner (once: walking a border to and fro gives no banner after banner), and the map's towns and villages are places you arrive at like landmarks (banner with the region under it, first visit pays discovery XP: `progression.json` `discovery.kill_equivalents.town` 1). Co-op guests get their region from the host.
- **No stars in the afternoon sky** (Engine 0.260): by day the Pale Crown's debris ribbon is only a soft ghost; its shards (they read as stars) and streaked lane (it read as the Milky Way) show at night only.

## 0.213 (2026-12-10)
- **The fen's plants look the opposite of pristine** (Arnd; Engine 0.259): the Duskhollow Fen's oaks are half dead, hung with long grey-green moss, their bark mossed and lichen-crusted, their crowns thin and a sickly yellow-olive; the bog willows are mossed too. Dead trees stand among them in loose groups (bare lichen-crusted oaks and a few dead conifers; recipe scatter `snags`/`snag`), the stumps and logs under the fen's trees are mossed over, and sedge tussocks on moss cushions cover the ground (`gpu_scatter` kind `tussock`).

## 0.212 (2026-12-10)
- **Into the world without a cut** (Arnd: "a little polish to the start game tunnel"). Entering the world, the title room's camera now turns round, from the orrery or from the scrying mirror's dais, to a stone passage in the room's wall (brass and moon-glass arches, two of the world paintings at its mouth, the pale light at its end) and flies in; the loading passage goes on from inside. When the world is ready, the end of the loading passage opens onto the arrival place itself, already drawn behind it, and the view rushes down the last stretch and out into it (1.6 s) instead of fading. Shots: `calibration/loading/shots/` (`dive-*`, `arrival-*`).
## 0.211 (2026-12-10)
- **Grom-Vash looks lived in**. Its lanes and yards are red dust and its wheel lines red ruts, the Red Crags' own ground, no longer the grey earth and mud of the green lands' towns (a region recipe can now name its towns' ground: `town_earth`; with it a town's ruts are the region's too). Bones, fallen blocks and dry scrub lie down every street, bone totems stand along them (Engine 0.257), and a low red dust haze hangs over a war town. Arnd: the arena can wait.

## 0.210 (2026-12-10)
- **Duskhollow Fen becomes a bog** (Arnd: "looks like a park"): many small black pools between the hummocks (about a third of the fen is still water), and in a third of it a maze of water with narrow winding peat ridges (recipe `relief.hollow_scale_m`, `pool_from`, `maze`). The pools come close to the lakes. Peat-brown, murky water that follows the camera from region to region (`light.json` `water`, `WaterTint`). The ground between thin grass keeps its dark peat and moss instead of Engine's one straw colour (Engine 0.258 `GroundCover::soil`, recipe `ground.soil`). The fen has its own grey climate in the weather: overcast, ground mist, drizzle, pale sun now and then. Shots in `calibration/regions/fen/shots/*-v5/v6.png` (branch `claude/region-looks-shots-fen`). Moss-hung dead trees, snags and sedge tussocks follow with Engine 0.259.

## 0.209 (2026-12-10)
- **Hedgerows along the fields and weeping willows** (Engine 0.256): field edges in the Amber Riverlands (wild and banked hedges, 1.9 to 2.6 m) and Brambleford Vale (trimmed, blossoming and wild, 1.4 to 2.0 m) are now continuous hedgerows, one kind and height per field edge (recipe `farmland.bounds.hedge`), solid to walk into. Willows by the rivers hang their tresses to the ground. Shots in `calibration/regions/amber/shots/*-v3.png` and `calibration/regions/brambleford/shots/*-v4/v5.png`.

## 0.208 (2026-12-10)
- **Dynamic regional weather, rare *Star-Ash* nights, and high-altitude Pale Crown shooting stars:**
  - Added data-driven Veridia climate profiles in `data/world/veridia/weather.json` and pure deterministic weather state evaluation + runtime controller in `game/src/weather.rs` (`WeatherFile`, `WeatherState`, `WeatherSystem`, `ShootingStarTrack`), with zero churn to `map.json`, `knowledge.json`, or `atlas.json`.
  - **Regional climates & smooth borders:** coastal regions (Valenport, Suncoast Downs, Sundered Coast) cycle clear sun → coastal overcast → passing sea squall → sunlit clearing mist; highland/valley/fen regions (Pineward March, Brambleford Vale, Amber Riverlands, Duskhollow Fen) cycle highland sun → valley morning mist/overcast → gentle rain → clearing; arid regions (Red Crags, Eastern Bloodsteppe, Ashen Marches) stay mostly dry with dusty high clouds and rare brief showers. Crossfades smoothly across multi-minute fronts and across region borders via `Continent::regions_at`, driving Engine's `SkyWeather` (rain, wetness/puddles, cloud cover/thickness), wind, and subtle `AirFollow` mist/haze modulation while keeping indoors and dungeons strictly dry.
  - **Rare clear-night *Star-Ash* drift:** deterministically occurs on ~1 in 4–5 clear Solvanic nights outdoors (`night_weight > 0.65 && cloud_cover < 0.35`, zero indoors/daytime), driving camera-centered pale silver-grey mineral dust motes (`#DCE4F2`) with sparse tumbling glints (`#E8F0FF`), a non-spammy one-time night log notice, and subtle `<= 1.8×` HDR cool silver-blue resonance on Pale Crown (`crown_scar`) and Silver Concord (`updraft_monoliths`) anomalies in `PocketWorld::update`.
  - **High-altitude Pale Crown shooting stars:** tapered `FxLine` silver-ivory streaks (`#DCE4F2`) gliding across the upper sky dome (`22°–72°` elevation, `360–480 m` radius, angled loosely outward from the Pale Crown), suppressed in daylight, heavy clouds, rain, and underground, and gently more frequent on Star-Ash nights.
  - Wired into `game/src/main.rs` (instrumented with `parts.mark(world, "weather")`) and `calibration/continent/src/main.rs`, with deterministic `SOLVANE_WEATHER=clear|overcast|rain|squall|star_ash` override for calibration shots and unit tests covering regional dryness, temporal/border continuity, Star-Ash gating, shooting-star sky bounds, and override parsing.

## 0.207 (2026-12-10)
- **Duskhollow Fen gets its own land** (recipe `data/world/veridia/biomes/duskhollow_fen.json`; it was the flattest region, 58% dead level): sedge hummocks up to 2 m, peat banks in low steps, and **small pools of still water in the hollows between the hummocks**, with reeds and bog-water ground round them (recipe `relief` `hollows`/`hollow_m`; Continent `pool_level`, kept off roads and places). Peat moss, bog-pool and peat-bank textures; thinner grass so the peat shows (new recipe ground `green`); moss-grey gnarled oaks and willows, deadwood, ferns; a low thick fen mist (`light.json` air).
- The "no dead-flat land" test also counts hummocks and banks (a 40 m square more than 1 m off its plane) as structure.
- Concept views, shots and paint-overs in `calibration/regions/fen/`. Open: overcast sky and drifting mist (weather), brown bog water, moss-hung trees (Engine willow work under way).

## 0.206 (2026-12-10)
- **Richer, warmer frames** (Arnd: "the renderings always have less saturated colors" than the paint-over targets; "the paint over also uses warmer colors"). Measured over 40 frame/target pairs: our colours were as strong, but the pictures were flat (blacks lifted, highlights capped at about 0.76 against 0.85) and carried three times the targets' blue. The day grade (`data/looks/light.json`) now has contrast 1.6 and +0.32 stops (Arnd's pick B, fitted to the targets over 10 cameras), and his pick "W2 golden": warmer white balance and sunlight, and Engine 0.254's new colour mixer calming the blue of sky and shade while lifting golds and greens. Nights stay as they were; the mixer fades out by night. Method, numbers and tools: `calibration/saturation/README.md`.

## 0.205 (2026-12-10)
- **The Amber Riverlands get their own land, and no region may lie dead flat** (Arnd: "Lets not have big, completely flat regions, at all"). Recipe `data/world/veridia/biomes/the_amber_riverlands.json`:
  - **Region relief** (new recipe part `relief`: rolling swells, low knolls, soft terrace banks; blended across borders, faded round lakes). Amber steps down to its rivers in 3 m terraces with knolls up to 6 m between; the share of its land that lies dead level went from 33% to 6%. A test (`no_region_with_a_recipe_lies_dead_flat`) now fails any region with a recipe that is more than 15% flat.
  - Deep green water meadows with buttercups, golden wheat behind hedgerows, the King's Causeway paved in flags, silt banks with reeds.
  - **Willows on the river and lake banks** (recipe scatter `bank_trees`) and **rows of Lombardy poplars along stretches of the roads** (`avenues`).
  - New texture sets `water_meadow`, `silt_bank`. Concept views, shots and paint-overs in `calibration/regions/amber/`.
- Pockets (0.203) no longer stand on the Suncoast's road flagstones: their ground is mud, earth or pale soil.

## 0.204 (2026-12-10)
- **No longer stuck after a portal onto a hillside** (Arnd: through the Gate to Beacon Hill the character could not move and the game said "You are in the air"; save and continue fixed it). Out of a doorway the feet came out at the height they had at the near end, half a metre past the far door; on Beacon Hill's slope that is inside the hillside (his save: about 0.6 m under the ground), and a character inside the ground never stands or moves. Now the feet are put on top of the ground after every crossing (`arrival::out_of_the_ground`). The gate demo runs through like a player, checks that the player walks on from the far door, and `SOLVANE_GATE_SINK=<m>` puts the feet that deep into the ground to show the bug (PC runs: stuck before, walks 19 m after).

## 0.203 (2026-12-10)
- **Data-driven micro-recipes (`pockets`), frontier spillover vignettes, diegetic road wayfinding, and inspectable lore clues:**
  - Added `data/world/veridia/pockets.json`, engine-free `areas/src/pockets.rs` (`PocketPlan`, `Continent::with_pockets`), and `game/src/pockets.rs` (`PocketWorld`, `LandLoader::with_pockets`) with zero churn to `map.json`, `knowledge.json`, or `atlas.json`.
  - **Six signature discoverable Veridia pockets**, each grounded with its own terrain shaping (`Bowl`, `Pad`, `Terrace`), ragged ground painting, foliage/cliff/farmland clearing, local atmosphere blending into `AirFollow`, positional audio, and human-scale foreground anchor: **The Crown-Scar** (`crown_scar`), **Ochre Springs** (`steaming_terraces`), **The Pale-Rot Hollow** (`pale_rot_grove`), **The Sheared Ring** (`updraft_monoliths`), **The Star-Glass Thicket** (`glass_orchard`), and **The Cinder Swath** (`wildfire_scar`, directional wind-carved ellipse).
  - **Eight causal frontier & roadside vignettes** using the same `pockets.json` seam: three Redjaw spillover sites around Gnollcrag Warrens (`burned_cart`, `felled_barricade`, `redjaw_warning`), two Oakhaven timber-edge `lumber_stack` clearings, and three subtle roadside halts (`cold_camp` ×2, `concord_drum`).
  - **Diegetic road wayfinding:** wooden multi-arm road signposts derived deterministically at Veridia's road junctions with arms aligned to outgoing bearings and real road distances, plus weathered Age II Silver Concord stone milestones spaced ~450 m along major roads.
  - **Vellum map pins, one-time discovery XP, and living-ink inspection:** discoverable pockets chart cleanly into `CharacterSave::chart` via `Charting::add_places`, award one-time exploration XP through `Host::discover_with_xp`, and open a diegetic parchment note (`E`) when standing near any pocket anchor, signpost, or milestone. Proximity-culled animations (`150 m`) instrumented with `parts.mark(world, "pockets")`. Concept references and calibration shots in `calibration/pockets/`.

## 0.202 (2026-12-10)
- **Grom-Vash stands on the Red Crags' mesa** (Arnd travelled there and found nothing). The orc capital is now a war town of its own culture (Engine 0.252 `Culture::orc_fortress`): banded basalt and red sandstone blockwork under flat crenellated roofs with beam ends, hide awnings and hides hung down the fronts, a stepped keep, a round terraced duelling arena in the market with ways where the streets come in, braziers burning at the arena, the keep, the temple and every gate, war drums, bone totems and banners, chained standing stones outside the gates and bones and skulls along the streets. The fires are lit in the game (flames, and lamps on every other one). Its people are orcs. **Orcs start at Grom-Vash** (by the arena) instead of Oakhaven, and the GM Gate lists "Grom-Vash, by the arena" and its gate. Concept views and paint-over targets: project files `settlements/grom-vash/`.

## 0.201 (2026-12-10)
- **Suncoast Downs and Brambleford Vale get their own land** (Arnd: "a lot of it is still basic, default plains"). Outside the hand-built Suncoast patch both regions were the placeholder plains. Now (recipes `data/world/veridia/biomes/suncoast_downs.json`, `brambleford_vale.json`):
  - **Farmland over whole regions** (new recipe part `farmland`, `areas/src/farmland.rs`): a turned, wandering grid of fields near the roads, as in the patch, with a grass strip round each field and dry-stone walls or hedgerows on their edges, gateways here and there; streamed per tile, solid walls. Suncoast: golden barley in walled fields. Brambleford: small hedged hay meadows and pastures, a third of them orchards with fruit trees in rows.
  - Suncoast: pale chalk cart tracks with ruts, cypress groves, chalk on the steep banks and in the cliffs. Brambleford: clover meadows, brown earth lanes with ruts, oaks, mushrooms, leaves and twigs.
  - Towns lay their streets in their region's own road set (Brambleford's streets are earth lanes, no longer the Suncoast's flagstones).
  - Six new ground texture sets (`chalk_track`, `chalk_ruts`, `clover_meadow`, `hay_meadow`, `earth_lane`, `lane_ruts`). Concept views, paint-overs and before/after shots in `calibration/regions/suncoast`, `calibration/regions/brambleford`.

## 0.200 (2026-12-10)
- **Lakes never sound of the sea** (Arnd: "Lakes should not make ocean wave sounds."). The sea shore's surf and gulls were chosen by the distance to the coast alone, and Mirrormere, the lake nearest Oakhaven, lies 54 m from the sea, so its banks played surf. Near a lake is now always the lake: still air with frogs, the odd duck, a blackbird by day and an owl by night. A lapping-water loop was tried, but the sound model made streams or surf every time, so lakes have no water loop.

## 0.199 (2026-12-10)
- **Aggro Off holds while you attack** (Arnd: "for testing attacks"). With the GM power on, a mob you hit takes the damage and dies, but never enters the fight: it does not turn on you, chase you, strike back or call its camp. Taunts and healing raise no threat on you, and mobs already fighting someone else ignore you. Your own swings go on as long as you have a living foe targeted. Pets of a GM with Aggro Off count as unnoticed too. One rule in the fight (`Fight::unnoticed`, every pull goes through `aggro`), so co-op guests see the same.

## 0.198 (2026-12-10)
- **Two action bars of eight, arranged out of a fight** (Arnd's design). Before, the bar showed up to 12 abilities in level order with only 10 keys, so at level 60 the newest two or three abilities could not be used at all. Now the bar always shows the 8 slots of one of two bars, each labelled with the key bound to it (1 to 8 by default); a small I/II button at the bar's end, or X, switches bars, in a fight too. A newly learned ability takes the first free slot by itself (bar I, then bar II); if both are full the game says so, and one you took off never comes back on its own. **Action Bars (N)**, also on the top bar: your abilities on the left with where each sits, the bar below drawn exactly as in play, Bar I / Bar II above it and a card for the ability under the pointer. Drag an ability onto a slot (or click it, then a slot), drag one slot onto another to swap, off the bar or right-click to empty it; Undo goes back to how the bars were when the window opened. Locked while fighting. Kept in the save; old characters get their bars filled in learning order. Options files from 0.190 lose their keys 9 and 0 for abilities. `systems/ACTION_BARS.md`.

## 0.197 (2026-12-10)
- **No more stutter once a second near region borders** (Arnd: "sky and ability bar" slow while running). The haze that eases from region to region never quite settled (it mixes through ln/exp and rounds the ground colour), so it sent Engine a new atmosphere every second, even while standing still, and each one rebuilt the sky on the main thread (12.8 to 14.8 ms in Arnd's hitch.log). `AirFollow` now takes the wanted air once it is within 1% and then sends nothing more. Engine 0.251 (PR 313) also builds a new sky in the background, so real changes at borders no longer stall a frame either.

## 0.196 (2026-12-10)
- **A top bar with a button for every window** (Arnd: nobody should need to learn keys). A slim brass rail between the portrait and the compass holds a small moon-glass button per window: inventory, quests, map, augments, settings, the GM's gate when it is on the bar, and the game menu. The key prints under each button and the tooltip says "Map (M)"; the open window's button glows. A click opens that window and shuts the others, or shuts it again. Every window names its key in its title too ("Augments (K)", "Inventory (I)", "Quests (J)", "Map of Veridia (M)", "Settings (O)", "Paused (Esc)"), always the key bound in Settings. Settings has its own key now (O); opened by it or its button, Done goes back to play. Eight button icons painted by Meta Muse; Engine 0.250 brings the menu bar (`ui.menu_bar`). The action bars window gets its button when it lands.

## 0.195 (2026-12-10)
- **Magic comes from other planes, and you see it.** While a spell with a cast time is cast, a torn rift opens beside the caster onto a small living pocket world of its plane, eleven in all, each in its own light: basalt slabs over a magma river with rising embers (fire), isles over a teal sea (cold), pale shards strung with light (lightning), pillars with amber veins (wards), star shards joined by violet ley (astral), rings of cobalt (arcane), golden pillars (radiant), floating isles of trees under falling petals (healing), green-veined isles (nature, poison), obsidian walls over a violet river (shadow, the mind, curses), pale rings over a cold river (disease, spirit). Pieces drift and turn, rivers flow, veins pulse, motes rise or fall. The rift grows with the spell's power, is strongest at its torn edge and clear in the middle so the target stays in sight, stands to the caster's side, lights the caster and the grass in its colour and spills a few motes. Everyone's casts open one; the nearest two are drawn. All of it is built behind the loading screen. `data/planes.json`, `systems/MAGIC_PLANES.md`, calibration scene `rifts`.
- **Pins Engine 0.249:** shader materials and particles show through portal views, torn rift openings, see-through openings that are clearer in the middle, and portals that switch on and off without rebuilding the renderer.

## 0.194 (2026-12-10)
- **Every ability takes augments now, songs and forms too** (Arnd: a Lv 10 Bard had none for 3 of 6 abilities). Five toggle augments for on/off powers (songs, Wildshape, Lich Form, Weight Discipline): Harmonious (5% stronger, free), Bracing (2% less damage taken while on, free), Resonant (18% stronger), Emboldening (+5% damage while on), Swift Measure (+6% attack and cast speed while on). They change what the power holds while it is on, so switching it off stays free; the priced ones raise the start cost and the upkeep. Summons take the augments meant for the caster. Only portal spells take none. A test keeps every ability at three or more augments, one of them free. Painted emblems for the five.

## 0.193 (2026-12-10)
- **Data-driven GPU biome ground clutter (`GroundLayers::with_scatter`).** Added `gpu_scatter` rules to Veridia's biome recipes (`data/world/veridia/biomes/*.json`) and `data/areas/biomes/suncoast_downs.json`, authored in muted natural PBR palettes: fallen pine twigs, needle/leaf litter, clumped woodland mushrooms, low ground-carpet ferns, granite river pebbles and freshwater reeds in Oakhaven & the Pineward March; red-ochre shale pebbles, sun-bleached scrub twigs and canyon-pool reeds in Grom-Vash & the Red Crags; steppe shale pebbles, dry brush twigs and golden-brown leaf scatter in the Eastern Bloodsteppe; and chalk/limestone pebbles, hedgerow leaves and twigs, sparse woodland-edge ferns and mushrooms, and freshwater bank reeds across Suncoast Downs and fallback regions. `compile_gpu_scatter` resolves biome role names to painted ground layers, coalesces identical specs by bitmask (18 authored specs → 14 GPU rules, within Engine's 16-rule budget), and attaches them inside `ground_layers` on `LandLoader`'s background thread.

## 0.192 (2026-12-10)
- **The title band turns the plate you point at all the way to the front** (Arnd: Continue and Quit still stopped short in 0.191). Pointing at a plate swings it to the middle of the band; while the band turns under a still pointer, the hover and a click stay with that plate, and the next plate takes over only once the band has come round, so holding the pointer at the side steps along one plate at a time. Arrow keys pick as before.

## 0.191 (2026-12-10)
- **Fix: Continue and Quit on the title band could not be reached** (since 0.190's Settings plate). With six or seven plates the band swung only halfway, so the end plates stayed too far round to see or hit. A plate further out than two steps now turns to within one step of the front; five plates swing as before. A test checks every plate of every band size.

## 0.190 (2026-12-10)
- **Settings.** A Settings screen on the moon-glass skin, from the game menu (Escape) and from a new Settings plate on the title screen's band. Display: window or full screen (Ctrl+Enter still flips it, and is remembered), vertical sync, and what the window and the 3D picture measure now. Graphics: quality preset, TAA, render scale 50-100 %, and automatic resolution, which holds a frame rate (off, 30, 60 by default, 90, 120, 144) by lowering the render scale first, then detail, never below the lowest render scale (80 % by default) and brings it back when there is room. Sound: master, music, bard songs, town musicians, effects, ambience and interface, each its own slider. Controls: mouse look speed, invert mouse and every key (click one, press the new key; a key already in use swaps). Interface: damage numbers, frame rate in the corner. Kept in `options.json` beside the saves; a broken file is an error that names it. `systems/SETTINGS.md`.

## 0.189 (2026-12-10)
- **The augment screen, redrawn** (Arnd: "more like an excel sheet"). A painted moonlit backdrop; the abilities as big medallions in a column that scrolls; the chosen ability large in a brass orrery that swings in, its augments as gems riding round it; every augment that fits as a painted gem below, the free ones in silver so they stand out; one card on the right for the augment under the pointer only, with the cast time and cost now and after. A gem flies onto the ring when added, free gems breathe, rows slide in. The confirmation shows old and new side by side on its own. 25 painted augment emblems and the backdrop by Meta Muse (`game/ui/README.md`).

## 0.188 (2026-12-10)
- **Augments in the game: the augment book (K).** Every ability you have, the augments on it, and those that fit with their price; hovering one shows what it does and the new cast time and cost. Apply shows the old and the new side by side before anything changes. The change itself takes 10 s to take an ability's augments off and 10 s to put the new set on, out of a fight and never for silver; a fight breaks it off. A level that brings a point says so. Augments are kept in the save. `systems/AUGMENTS.md`.

## 0.187 (2026-12-10)
- **Pins Engine 0.247: props drawn from one GPU instance buffer.** Trees, rocks, fences and other instanced props on streamed land and in towns are now culled in one GPU pass (frustum, hidden rooms and occlusion together) and drawn in a handful of multi-draws instead of one draw per batch. The picture stays the same; nothing changes in Solvane's code. `ENGINE_MEGA_INSTANCES=0` gives the old path to compare.

## 0.186 (2026-12-10)
- **No global cooldown, no free abilities, two new early abilities per class, and ability augments in the rules** (Arnd's design: https://claude.ai/artifact/4T959zcVS27KaDgi6soTYW). An ability now waits only on its own cooldown, cost and cast time, so a warrior can burst and is then dry. Every class ability costs something (a pin checks it); the Monk's Ki is a real pool now (starts full, 12/s in a fight) and Tiger Claw costs 10 Ki; Lay on Hands 4% mana, Harm Touch and Divine Aura 10%, Symphony 15%. 28 new abilities at Lv 2-12, two per class (Hamstring, Shield Brace, Radiant Brand, Shadow Lash, Moonfire, Crane Kick, Discordant Strike, Dirge of Dread...), with painted icons. Augments (`data/augments.json`, `systems/AUGMENTS.md`): a point on every level that brings no ability or mastery tier (40-47 by 60), 25 augments (5 neutral and free, the rest priced in cast time and cost), a pool per class, ranks, strength that follows the ability; in the rules and the simulator (`--augment`) only, the screen comes next. Win rates in the simulator are about as before, a little stronger for most classes.

## 0.185 (2026-12-09)
- **Bard songs cost mana and turn off when used again; on/off powers light up on the action bar** (Arnd's decision; pins Engine 0.246, which also brings 0.245's GPU ground scatter layer, unused here). The Bard has a mana pool now (60 + 4 per level; 2.5%/s out of a fight, 1%/s in one). No song slots: a song costs 4% to start and an upkeep every second while it plays (0.8% of the pool, Chant of Flame 1%), so out of a fight about three play for free and in a long fight the pool decides; a dry pool ends the newest song, at most 5 at once. Using a song again turns it off at no cost; the same now holds for every power that puts a toggle on its user (Wildshape, Lich Form, Weight Discipline; checked at load). The action bar lights a power that is on with a warm breathing halo. Songs reach allies within 30 m (they get the buff too) and a song's harm lands only on a foe already in the fight, so Chant of Flame never pulls a targeted mob and never scorches the Bard. War-Chanter now makes songs 25% cheaper instead of a 4th slot. Resonant Thrust, Vexing Chord, Lullaby, Siren's Soliloquy and Fading Memories cost a little mana. Beefier in a fight to pay for it: Chant 1.2 → 2.0 spell power per pulse, Resonant Thrust 1.6 → 2.0 weapon; even fights 33 s → 20 s (simulator), and the Bard now rests for mana between pulls (XP/h at L30 64k → 49k, the middle of the classes).

## 0.184 (2026-12-09)
- **No hitch when a dressed character appears** (Engine 0.244). A character's cloth eased in from the rest pose in the frame it appeared, about 45 ms of the main thread on the character screen each time a character was swapped in; that now runs in the background, and the cloth rides on the skin until it is ready.

## 0.183 (2026-12-09)
- **CI fast again.** CI on main had grown from about 5 to 14 minutes (the tests take ~40 s; the rest was building and a 4.7 GB cache). The rules loader (`Rules::load`, and the quest, item-look and clip-book loaders) was compiled anew in every test binary (25-35 s each); now once. CI builds without debug info, and only main saves the cache. Nothing changes in the game.

## 0.182 (2026-12-09)
- **Ctrl+Enter switches between full screen and windowed** (Engine 0.243), everywhere: title, character screens and in play. Alt+Enter does the same. The key press is taken by Engine, so Enter in a menu does not also confirm.

## 0.181 (2026-12-09)
- **Clothes swing as cloth, and the clipping gate is a ratchet** (Engine 0.242). Skirts, robes, hems and mail skirts are simulated against the legs and the layers under them for every character within 25 m of the camera, for every garment at once; hose poking out of boots and gloves through mail are hidden. Engine 0.242 fixes a crash on the first frame when dressing hides a garment whole (Engine 0.239 to 0.241 crashed on the character screen on a real GPU). The gate (`every_base_wears_every_kit_without_clipping`, all 20 bodies in every kit) now fails only if a body and kit clip or tear more than `game/clipping-baseline.json` allows: 7,339 vertex-poses through over 100 outfits today (509k with the old dressing).

## 0.180 (2026-12-09)
- **Pin Engine 0.240: the performance audit's waves 1 to 5.** Quality-preserving speed-ups across the renderer and the CPU side: room culling no longer rebuilds the GPU and shadow scenes every frame, a depth-only prepass for solid meshes and voxel ground, grass and stones culled and placed by a compute pass, cheaper TAA, post, SSAO, sky, GI and water, skinning done once per frame on the GPU, a leaner SSR and Hi-Z, and cheaper animation, foot IK, streaming, solids and crowds on the CPU. Same picture, except that moss, weathering and leaf lumps on meshes now take their noise from the shared noise texture (same look and statistics, a new random draw, as the ground in 0.173). Also brings Engine 0.239: loose cloth (skirts, robes, hems) swings as cloth.

## 0.179 (2026-12-09)
- **Sharper textures at lower render scales** (Engine 0.233). When the game draws below 100% and upscales, textures (cobbles, bark, walls) are sampled as sharp as at full resolution instead of going soft. At 100% (the default) nothing changes.

## 0.178 (2026-12-09)
- **Crash reports** (Engine 0.232). When the game has to stop because the GPU driver reset or a background thread crashed, it writes `crash-<time>.txt` in the folder it runs from (the error, GPU and driver, versions, where the camera was, the last frames' timings) and a message box says where it is. On NVIDIA cards the GPU now carries checkpoints at every pass, so the report also names the pass the GPU hung in: the next rare driver reset on Arnd's RTX 5070 tells us where to look.

## 0.177 (2026-12-09)
- **No more silent hangs on the loading screen** (Engine 0.231). If a background thread of the game or the engine crashes, the game now stops with an error naming it instead of waiting on the loading screen forever. Starting on DirectX 12 (`WGPU_BACKEND=dx12`) without Microsoft's DXC compiler says so at once (set `ENGINE_DXC_DIR`); Vulkan, the default, needs nothing.

## 0.176 (2026-12-09)
- **Cheaper townsfolk, sharper upscaling** (Engine 0.230). Characters further away are drawn with fewer triangles (half, a quarter, an eighth, only where the difference stays under a pixel) in every pass, shadows included: the Oakhaven market at true 4K on an RTX 5070 goes from 43.5 to 46.7 fps median with the same picture. Render scales below 100% now sharpen the upscaled picture and smear less at moving edges (75%: 55.6 fps, 67%: 59.2 fps). If the GPU driver resets, the game now stops with an error that says so instead of freezing.

## 0.175 (2026-12-09)
- **Cheaper far shadows** (Engine 0.229). The far sun cascade draws trees, rocks and props with a coarser cut of their own triangles (about a sixth), made when the mesh is built; its texels are a metre and more across, so the shadows look the same. True 4K on an RTX 5070: far cascade 5.0 to 2.35 ms per draw at the Oakhaven market (43 fps median), 5.0 to 1.8 ms in open land.

## 0.174 (2026-12-09)
- **The way into the world is a real passage now** (Arnd: "that tunnel could have some of our artwork on the side and become a more real tunnel"). Entering the game you fly down a vaulted stone passage in true perspective, ribbed by arches of engraved bronze with golden runes and of glowing moon-glass, with nineteen of Solvane's own paintings set into its walls in gilded arched frames (the world bible's nine scenes and the ten homelands), each throwing its colour onto the stone round it, mist on the floor, gold and silver dust in the air and the silver light at the end where the world waits. It still runs on the loading screen's own thread; the pictures are read in the background and fade in (Engine 0.228 lets a loading screen draw pictures). A different painting comes first each time. Concept, paint-over target and shots: `calibration/loading/`; shoot it with the `loading_view` package.

## 0.173 (2026-12-09)
- **Cheaper ground** (Engine 0.227). The ground's noise (colour blotches, grain, rock beds, flower dots, the frayed edges of paving and painted ground) now comes from one texture lookup instead of eight hash calculations: the ground at the Oakhaven market takes 4.9 ms instead of 5.8 ms at true 4K on an RTX 5070, about +1 fps. Same look and statistics, but a new random draw: edges and blotches sit in slightly different places.

## 0.172 (2026-12-09)
- **Faster town views** (Engine 0.226). Automatic occlusion culling now counts instanced props (stalls, crates, plants) and switches on at the Oakhaven market, where it hides two thirds of their triangles: meshes 3.4 to 2.2 ms, about +2 fps at true 4K on an RTX 5070. The GPU profile (`ENGINE_GPU_PROFILE_EVERY`) now times the sun's cascades and the lamp faces apart, and the depth prepass apart from AO.

## 0.171 (2026-12-09)
- **Icons on the minimap for places you can use** (Arnd). Each town's inn, smithy, bakery, temple, town hall, stable, market and the workshops you can walk into show as small engraved tokens on the minimap (at its widest zoom only the inn, temple, market and hall), quest givers as gold pins; hover names them. The world map shows them too when zoomed in, where you have been. Worked out on a background thread from the same town plans the game draws. Shot: `calibration/worldmap/shots/minimap_town.jpg`; how it works: `systems/MAP.md`.

## 0.170 (2026-12-09)
- **Gorge walls in bedded limestone, with a rocky foot** (Arnd: "better, but lacks details"; target: the Gnollcrag paint-over `calibration/gnollcrag/reference/po_approach.webp`). The Pineward's steep rock is a new texture set `bedded_limestone` (grey limestone in thin beds with joints, water streaks and lichen, tiled at 9 m) and its cliff faces have thinner, deeper beds and shorter blocks (`cliffs` 2.6 / 2.4 / 4.5 m). A dungeon's gorge and yard walls now keep their rock right down to the floor (the trodden earth no longer climbs them). Where a wall meets the floor lie fallen stones (rule `FOOT` in game/src/land.rs, up to 6 m out) with sprigs and ferns between them, kept 16 m clear of the dungeon's door. PC shots: calibration branches `claude/gorge-detail-shots-d1..d5`.

## 0.169 (2026-12-09)
- **Cloth no longer tears** (Engine 0.225). The tunic hem pulled into a long spike between the legs on the character screen: points of one hem followed different legs. Dressing now finds edges that would stretch in the body's clips and blends or restores their weights; the slow gate counts torn edges too and reads 0 clipping and 0 tears on all 20 bases in all 5 kits.

## 0.168 (2026-12-09)
- **Clothes no longer clip** (Arnd: skin and hose through the tunic on the character screen; Engine 0.224 `Dresser`). Garments used to move with their own skinning weights, so in the idle and walk poses skin and inner layers came through: all 100 combinations of the 20 people bases and 5 kits clipped (about 509,000 vertex-poses). Now cloth on the skin moves exactly with it, covered skin is not drawn, and what still comes through in the body's clips is left out; the slow gate `every_base_wears_every_kit_without_clipping` reads 0 for every base and kit. The character screen dresses each people on a thread.

## 0.167 (2026-12-09)
- **Faster towns: lamp shadows take turns** (Engine 0.223). The fires and lanterns of a town square redrew their shadows of the whole square every frame; now each lamp's shadow faces are drawn in turn, every third frame. At the Oakhaven market on the RTX 5070 at 4K: 29 -> 39 fps, the shadow pass 15.3 -> 6.3 ms, no shadow stutter seen.
- The minimap's picture is prepared on the map's own thread (nothing of it on the main thread), and at the widest zoom it always covers the whole round window (no smeared rim).

## 0.166 (2026-12-09)
- **Gorge walls and road cuts stand in rock.** Steep ground in the Pineward March, the Red Crags and the Eastern Bloodsteppe is no longer one smooth wall near you: it stands out in beds of rock split into rounded blocks, with ledges and overhangs, in the ground's own rock (Engine 0.222 cliff faces). It is the ground itself, so nothing hangs in the air and you walk and climb against it. Per region in the recipe (`cliffs`: bed thickness, how far blocks stand out, block length, roughness): granite courses in the Pineward, thinner beds in the Crags and the Bloodsteppe. Not on a road's bed, a dungeon site's floor, by water or within 10 m of a dungeon's door. Far off the walls stay smooth.

## 0.165 (2026-12-09)
- **The frame rate is back** (Arnd: "only 25 fps for a starting character"; not the minimap, which draws in 0.1 ms). Since 0.161 the forest floor cost most of the graphics card's time, mainly in the shadows: ferns, reeds and the low sprigs were drawn out to 450 m like trees, and the ponderosa pines (three times a pine's triangles) a third farther than pines. Ground cover now ends at 90 m (reeds 150 m), ponderosas draw at pine-like distances (`lod_range` in game/src/land.rs; a test keeps ground cover near). Measured on the RTX 5070 at 3072x1728: walking out of Oakhaven 46 -> 62 fps, the shadow pass 9-17 -> 5-6.5 ms, and it no longer sinks the longer you walk.
- The minimap redraws its picture at most once a second while you walk, instead of after every few steps.

## 0.164 (2026-12-08)
- **The camera swims and climbs with you.** Swimming, it comes down close over the water behind you; when you dive it follows you under, and you see the lake from below (green-blue water, the lit bed). On a wall it comes in behind you and looks up the wall. `Cam` in game/src/main.rs.
- **Reeds in the shallows.** Clumps of reeds with brown bulrush heads stand where lakes and slow rivers are up to half a metre deep and on the wet edge above them, thick in beds along the shore, none where the land is dry (Engine 0.221 `reed_model`). Shots: `calibration/swim/shots/pass5`.

## 0.163 (2026-12-08)
- **Haze that changes with the region** (Arnd: the land "lacks almost all the details from the reference"). Each region of the continent has its own air in `data/looks/light.json` (`air`, by biome id): warm red dust over the Red Crags and the Bloodsteppe, so far mesas fade into it; a low, damp blue haze in the Pineward. Where regions meet the airs blend, and the air eases over as the camera crosses (`look::AirFollow`; Engine gets a new atmosphere only for a change one would see, at most about once a second). The continent calibration scene now shows the game's air and day grade, so its shots look like the game.
- **Ponderosa pines in the Pineward.** The Pineward's pines were the Mediterranean stone pine and a conical pine; now they are ponderosas (Engine 0.220 `TreeSpecies::Ponderosa`): tall orange-plated stems, bare for half their height, under open crowns of needle tufts. Shots: `calibration/regions/pineward/shots/tour*-v4.png`.

## 0.162 (2026-12-08)
- **Swimming** (Arnd: "swimming is not in yet"). Walk into deep water and you swim: tread water when still, crawl when moving (Mixamo swim clips), Space or the rise key comes up, walking down dives. Under water a breath bar runs out in 30 s, then you drown slowly until you surface. Swimming is 0.6 of the run speed. Splash in, strokes, dive and surface sounds; small wakes and rings spread behind a swimmer or wader, and no grass grows under water (Engine 0.215, 0.218, 0.219). Mobs that follow you into water float with their heads out; co-op guests see you swim. Demo: `SOLVANE_DEMO=swim` (finds a shore, 13 checks).
- **Climbing** (Arnd: "we will also need climbing"). Walk into a steep wall, cliff, palisade or tower for a moment and you take hold: walking into it climbs up, away from it climbs down, sideways shimmies; at the top you pull yourself over, onto a low wall or box you pull straight up, and Space pushes off (Engine 0.217 `Character::climbs`). Climbing is 0.3 of the run speed (`climb_mult` in data/world.json), you face the wall, and height climbed never counts as a fall. Mixamo climb clips (hang, up, down, left, right, ledge pull-up, onto a box); co-op guests see you climb. Demo: `SOLVANE_DEMO=climb SOLVANE_START=oakhaven` (finds a tall wall, 10 checks).
- Concepts and paint-over targets with their work lists: `calibration/swim/`, `calibration/climb/`.

## 0.161 (2026-12-08)
- **Ferns on the Pineward's forest floor** (Arnd: "pinewards is lacking other details too"). Knee-high bracken (Engine 0.216 `fern_model`) grows thick under the woods and in patches out in the open; recipe field `ferns` (Pineward 1.0). Shots: `calibration/regions/pineward/shots/tour*-v3.png`.
- **No rocks hanging in the air on steep walls.** Loose rocks and talus blocks were set on ground of any steepness, and on the Gnollcrag gorge walls (drawn smoother than their height) they hung in mid-air. They now keep to ground no steeper than 1.4 (about 55°).

## 0.160 (2026-12-08)
- **The character screens stand before a scrying mirror** (Arnd: "it has an empty background"; he picked the scrying mirror of five concepts). Choosing Characters or New Character on the title dives toward the globe and turns round to an alcove of the observatory, where the figure stands on its rune dais before a great cracked moon-glass mirror in a brass astrolabe frame. The mirror shows the chosen people's homeland (ten painted capitals: Valenport, Sylvaris, Khaz-Dûrn, Brambleford, Vael-Root, Kraghold, Grom-Vash, Cinderwick, Solkara, Nyx-Vael); picking another people mists it over and turns it to the new land. Its light, coloured by the land, falls on the figure's back and the polished floor; candles burn on brass stands either side, dust drifts in the mirror light, the room's candles, cat and griffin go on behind. The select screen shows the picked character's homeland. How: `game/src/scrying.rs`; concepts, paint-over and shots: `calibration/front_end/` (scry-*). Shot recipe: `SOLVANE_DEMO=front SOLVANE_FRONT_SHOT=orc,elf`.

## 0.159 (2026-12-08)
- **The title's griffin flies like an animal** (Arnd). Its speed comes from its height (it dives fast and climbs slow), it banks into its turns as hard as the turn needs, beats its wings only off the ledge, to climb or when slow, sweeps them back in a dive, glides between, and flares to land, slowing into the ledge before it steps round. It comes back across the opening instead of hidden behind the wall. New griffin clips Dive and Flare (AssetGenerator). Shots: `calibration/title/shots/pass7_flight.jpg`.
- **What's new shows Solvane first** (Arnd): the button names Solvane's version, and its list has Solvane's changes, with Engine's folded below (Engine 0.213 `World::set_game_changelog`).

## 0.158 (2026-12-08)
- **Portal doorways look right from both sides** (Arnd: "portals visually only work from one side, they are transparent from the other"). A wizard's or druid's doorway stands free, and Engine's openings have one face each, so from behind one saw straight through the ring. Each end now has a second opening facing the other way, and the two backs are their own portal (Engine 0.211: two portals back to back): from behind a doorway one sees the land behind its far end, and walking in from behind comes out behind the far end. A dungeon's mouth sits in rock and keeps its one face. The follow camera still stands behind the doorway just after a crossing; the face turned to it steps aside until the camera has come through, so the player is never hidden behind it (`Portals::clear_view`). Fix: the land seen through a spell's doorway has its painted ground, grass, water and sun shadows again. Engine gives those to the first far view only, and since dungeon mouths came in (doorways that stand for good) a mouth far away held that place; now the doorway nearest the camera comes first, seen from the camera's side, so looking back through a doorway one has crossed is right too. `SOLVANE_PORTAL_SIDE=back` makes the portal demo walk round its doorway (it opens where the way round is free) and in from behind.

## 0.157 (2026-12-08)
- **A world map and a minimap** (Arnd: both start with what every citizen knows and fill out as you discover things). **M** opens the map of Veridia: an inked vellum map of the coast, the regions, the great ridges, rivers, lakes, forests, main roads and the places everyone has heard of (cities, towns, Way-Spires, the lighthouse, the toll bridge), with engraved symbols, a legend, a compass rose and a scale; wheel zooms, drag moves. Wherever you walk the ink gives way to a painted map of the real land (hills, woods, fields, roofs, roads, the sea), with a watercolour edge; small places appear once you come near and "<place> is added to your map." The minimap sits in a brass ring top right with the place, the day and the hour on its plaque (the old clock line moved there); + and − zoom it, a click opens the map. What you have charted is kept in your character's save. In co-op the party fills one map together: every player charts round everyone they see. Engine 0.214 (map widgets on the UI skin). How it works: `systems/MAP.md`; concepts and shots: `calibration/worldmap/`.

## 0.156 (2026-12-08)
- **Low sage and scrub spread over all the open ground**, not only the scrub patches: recipe scatter `sprigs` (Red Crags 1.0, Bloodsteppe 0.4, Pineward 0.3), small shrubs of the region's kind every few metres in loose drifts. The dry regions' saltbush and sage are pale grey-green now instead of dark green. Shots `calibration/regions/red_crags/shots/road*-v5.png`.

## 0.155 (2026-12-08)
- **Loose stones and wheel ruts on the ground near the player** (Arnd: the regions were smooth and boring next to their targets). Engine 0.212 `GroundLayers::with_stones`: real little stones lying on a texture set near the camera, made on the GPU like the grass. Ground sets in a recipe take `stones` {amount, size, color}: red sandstone grit and chips on the Red Crags' sand, scrub and tops, a scree of them on the talus; fewer on the Bloodsteppe; grey stones on the Pineward's track, scree and banks. Recipe ground `ruts` paints two wheel tracks along a region's roads in a darker set (new textures `red_ruts`, `forest_ruts`). Shots `calibration/regions/red_crags/shots/road*-v4.png`.

## 0.154 (2026-12-08)
- **A griffin nests by the title screen's opening** (Arnd). It sits on a stone ledge at the opening's right edge, moonlit, preens and looks into the room; every half minute or so it rouses and swoops out across the opening in front of the moons and comes back to land. The moonbeam is gone. The cat no longer follows the pointer: it glances now and then at where the pointer was, watches the griffin fly, and swats a passing moon only when it feels like it. AssetGenerator `creature_adult_griffin` gained Glide, Preen and Rouse clips. Shot: `calibration/title/shots/pass6.jpg`.

## 0.153 (2026-12-08)
- **Aggro Off**, a new GM power (Arnd: "Lets have aggro off as a GM power so i can explore things"). Use it once and it is on, again and it is off; it shows among the buffs while it is on. Mobs do not notice the game master coming near and wild animals do not run, so camps, dungeons and herds can be walked through and looked at. A mob you attack still fights back, and its camp with it. Switching the GM powers off takes it off too.
- Rules: an ability can be an on/off power (`effects.switch`): used while its toggle is on, it takes it off. A unit with a status tagged `unnoticed` is not noticed by mobs or wild animals.

## 0.152 (2026-12-08)
- **No more falling through the world after dying** (Arnd). A slain player gets up at home (where they entered the world); when that is far from where they fell, its ground had not streamed in yet and they dropped below the world. Now a player put down far away waits in place, out of the physics, until the solid ground under them is loaded, then walks again (`game/src/arrival.rs`, with a regression test). Ground that never loads within 60 s stops the game with an error instead of an endless fall. Verify reports count `waits for the ground after being put down`.

## 0.151 (2026-12-08)
- **Road cuts in rock country stand as cliff walls** (Arnd: the Red Crags road was smooth and boring). Where a road cuts deep through high ground in a region whose recipe has `cuts` (Red Crags, Pineward March), the sides rise as near-sheer walls in the region's banded cliff rock over a ragged talus apron, instead of laying back as smooth slopes; fallen blocks gather on the apron (`Continent::cut_talus`). Recipe field `stone: "sandstone"` gives a region warm banded sandstone rocks instead of grey (Red Crags, Bloodsteppe); the standing stones stay grey. Shots `calibration/regions/red_crags/shots/road*-v3.png`.

## 0.150 (2026-12-08)
- **Title screen, third pass** (Arnd). The words on the plates are hand-lettered (one sheet of star-atlas capitals from the image model, `tools/title/lettering.png`); a hovered plate still glows but glides out without the wiggle. The walls are old stone: chipped, pillowed blocks, lime bloom, grime low down, rain streaks under the opening, a plinth and a string course. The candle table is a round, worn oak table on a turned pedestal, with an open star atlas, an ink pot and quill, and the astrolabe on a stand. A soft moonbeam falls through the opening onto the orrery, the cat watches the pointer and swats at a passing moon (Engine 0.209: hand IK on front paws), the globe spins when clicked and the telescope pans the sky. Shots: `calibration/title/shots/pass5.jpg`, `pass5_table.jpg`.

## 0.149 (2026-12-08)
- **Stumps and fallen logs in the Pineward woods** (Engine 0.210 `stump_model`, `log_model`: deadwood in the tree's own bark, growth rings on the cut ends). Region recipe field `deadwood` scatters them where the woods stand; stumps are solid, logs one steps over. Fix: the Bloodsteppe's standing stones no longer appear as stretched rocks in every other region (they follow the recipe's `monoliths` only).

## 0.148 (2026-12-08)
- **The Pineward March round Oakhaven has its own land** (world plan W2, third region). Old pine forest on a floor of brown needle litter with patches of grass and moss; grey granite crags breaking out above the trees, granite scree and pale boulders; rivers banked with rounded cobbles; a brown dirt forest road. Six new texture sets (`pine_litter`, `pine_moss`, `granite`, `granite_scree`, `river_stones`, `forest_track`). Concept views, paint-over references and the open work list (stumps and fallen logs next, ferns, ponderosa shape, the gorge before Gnollcrag) in `calibration/regions/pineward/`.

## 0.147 (2026-12-08)
- **Grass tufts no longer sit on a chess grid** (Arnd). Engine 0.208: tufts are irregular clumps on a lattice turned off the world axes and bent by noise, they gather their blades more or less tightly, and some blades stand loose between them, so the sward has no rows or squares. Shot: `calibration/grass_fade/shots/after-tufts-near.jpg`.

## 0.146 (2026-12-08)
- **Grass fades into the distance** (Arnd: the ground foliage stopped hard and streamed in as he moved). Engine 0.207: over the far half of the grass the blades thin out one by one, the ground under and beyond them takes the grass's own colour and slowly returns to its painted colours further out, and the grass map is built about twice as fast and ahead of where the player is going, so it no longer ends in a line or pops in while running. Reference and before/after shots: `calibration/grass_fade/`. Measured on PyrionDesktop: same fps and GPU time as before, no hitches after loading.

## 0.145 (2026-12-08)
- **Room for 64 ground texture sets** (was 16; Arnd asked why the limit was there). Engine 0.206 keeps only the 4 heaviest sets per paint map cell, so the ground can hold many more sets without costing more per pixel; the regions still to come (fen, pine woods, riverlands, coast) get their own sets. The land looks the same as before.
- Engine pinned at 0.206.

## 0.144 (2026-12-08)
- **Title screen quality pass** (Arnd's review of 0.140). The room no longer appears in pieces: the screen stays black until every shader is compiled (Engine 0.205 `World::materials_ready`), then the opening plays whole. The menu words are engraved in the moon-glass plates instead of floating over them: the chosen plate springs out with a wobble, its word lights gold with a sweep of light and a few sparks. Candles have small teardrop flames on wax with drips, and their light breathes slowly instead of flickering. The night through the dome is deeper, with moonlit clouds drifting past, and the opening has stone jambs, a frame and a sill.

## 0.143 (2026-12-08)
- **Low-level creatures where the land had none (W4b).** Valenport gets its first camps: wharf rat packs (Lv 1-5, the cavern rat smaller) and bilge oozes. Boar sounders root through the Downs, the vale and the Red Crags. Six more licensed WildMesh3D animals: brown bears and lynx in the Pineward woods (lynx also at the vale's edges), warthog sounders in the Red Crags, lion prides and pumas on the Bloodsteppe (its first camps) and pumas in the Amber Riverlands. 60 planned camps in all. Packs keep their own spacing on the move (`file_m`: lion prides wide, rats close). The animal converter now binds rigid parts that hang on a joint (the warthog's tusks) to that joint. A model in looks/creatures.json can reuse another's file at its own scale (`glb`).

## 0.142 (2026-12-08)
- **The Eastern Bloodsteppe has its own land** (world plan W2, second region). A wind-scoured red-ochre steppe: thick tussocks of dry straw grass over bare red earth and grass litter, rust-red brush, lone acacias, tall weathered standing stones in loose groups, and a few low mesas far apart on the skyline. Long grass on ground that is not green now stands as straw instead of green, and wildflowers keep to green ground (Engine 0.204); the Red Crags' tussocks turn straw too.
- Recipes gain `monoliths` (standing stones); `tufts` now sets how thick the tussocks stand. Two new texture sets (`red_earth`, `steppe_litter`). Concept views, paint-over references and the open work list in `calibration/regions/bloodsteppe/`.
- Engine pinned at 0.204.

## 0.141 (2026-12-08)
- **New title music** (Arnd picked B and C of four new pieces): the title screen and character screens play "The Orrery" (celesta, harp and pizzicato ticking like the orrery's gears under a horn theme, growing to a full orchestral climax), then after a short pause "Frontier Overture" (a bold heroic overture), and on in turn. Both are new Google Lyria pieces, levelled like the rest; the two old front-end themes are gone.

## 0.140 (2026-12-08)
- **A new, animated title screen: the astronomer's orrery** (Arnd picked concept 2 with the moon-glass shatter). A night in the Way-Spire observatory: the dome's shutters open on the live sky with Vespera and the Pale Crown low together, candles light one by one, and a brass orrery turns with both moons on its rings. The menu stands on moon-glass plates on the orrery's band, which turns to the chosen plate (mouse or arrow keys). A house cat sleeps on the band, wakes, stretches, grooms, and sits up when the cursor rests. Continue shatters its plate into shards; New character opens the rings and dives into the globe. Then the familiar character screens follow. Demo `SOLVANE_DEMO=title` (`SOLVANE_TITLE_PICK=continue`); references in `calibration/title/`.

## 0.139 (2026-12-08)
- **The Red Crags have their own land: mesas** (world plan W2, Arnd: "mesas are more dramatic"). Flat-topped mesas and buttes with sheer cliffs on talus aprons, in two tiers, from Engine 0.203's `landform::Mesas`; the cliffs show layered beds of rust red, ochre and cream (`GroundLayers::with_strata`), near and far. The floor is pale red dust with scrub patches, dry tussocks and saltbush; bare slickrock on the tops and breaking through; fallen blocks on the talus; junipers; a red dirt track. Mesas keep off the roads, places, rivers, lakes, coast and region borders, and the road through them lays its cut sides back.
- **Region recipes** (`data/world/veridia/biomes/<biome>.json`, `areas::recipes`): each region names its ground sets by role (floor, scrub, top, cliff, talus, road, verge, bank), its landform and its scatter; regions without one keep the Suncoast's look. Six new texture sets (`red_*`). Concept views and paint-over references in `calibration/regions/red_crags/`, with the open work list.
- The foot of a cliff no longer paints as cave, and wildflowers keep off bare ground (Engine 0.203). Engine pinned at 0.203.

## 0.138 (2026-12-08)
- **Quiet, plain ambience; sounds come from their sources; no chatter.** Arnd walked the start village: too loud, a loop with dog barks that came back every round and then went off, and inn chatter that reads as failed speech. Every place now has a plain bed (`ambience/bed_<place>`: even air at -34 dB, no voice, animal or single event), kept only when it measures calm and an audio model heard nothing in it (`tools/sounds/listen.py`). The "then off" was a 2 to 4 s silence at the end of the generated takes, now cut from every loop. Barks come only from yard dogs (rarer), chopping, sawing and the well from townsfolk working there, the temple bell from temples, crackling from the fires in open buildings; sounds from nowhere (dogs, cats, tools, bells, mugs, wolves, hawks) are gone. Birds and animal calls moved to the ambience bus, which is quieter (0.45). A check of all 825 sounds for words found two, both remade.

## 0.137 (2026-12-08)
- **A musician at the inn is rare, and nobody stands about holding an instrument.** Arnd saw three players at the inn standing idle with instruments in hand, then starting like coin-operated robots. The inn now gets one player (lyre, fiddle or lute) on about three nights in ten, the same nights every time for a town. Every band now rests with the instruments laid on the floor beside them, drinking, warming their hands or standing about; before a piece they crouch, take the instrument up and stand, after it they lay it down again (`musicians.handling`, `rest_clips`, `alone`, `days` in data/townsfolk.json; systems/MUSICIANS.md).

## 0.136 (2026-12-08)
- **No insects indoors** (Arnd, playing at night: "butterflies appear indoors"). They were moths: at night every lit lamp near the player drew six, the lamps in inns, shops and houses too, and nothing checked for a roof. Engine 0.202 looks straight up from every spot (`World::roof_over`, the same idea as the camera's roof test): lamps under a roof draw no moths, butterflies are not dealt indoors and turn back at walls and eaves, songbirds do not hop, land or start in a house, fireflies and midges stay out of cells a building stands in, and flocks fly over a town's roofs instead of through them. Dungeons and caves count as roofed.
- Butterflies were already day-only (a new test pins the hours: night 19 to 5 h, day 7 to 17 h, dusk and dawn between).
- Engine pinned at 0.202.

## 0.135 (2026-12-08)
- **Mobs over the whole alpha land (W4 "Life").** Each alpha region has a spawn table (`data/world/veridia/regions/`) and the camps come from recipes (`data/areas/camps/`: Redjaw camps, lookouts, prowlers and hyena handlers; hyena packs, wolf packs, rabid wolves). A level field per region (lowest at its town, rising to its far edge, pulled by anchors such as Hyena Gulch) sets their levels: inside the region's band and the field ±2. The plan puts 33 camps on gentle land 120 m or more from a town's edge, off roads and rivers, apart from each other, in the woods or meadows their recipe wants. Camps sleep (no bodies, no fight) until a player comes within 220 m and sleep again past 300 m; the dead keep their respawn time. Packs on the move walk rounds over the land. The world map shows the level field and the camps (`world_camps` example, `tools/world_map.py --life`). Valenport and the Bloodsteppe have no camps yet: no creature fits their levels.

## 0.134 (2026-12-08)
- **No hitch when the world first shows, or when the player changes armour.** PyrionDesktop's hitch log showed 486 ms in the first frame after the loading screen: the player's 12 garment files were read (111 ms) and the outfit dressed (260 ms together) on the main thread. A thread now reads the garments and dresses the player while the land loads (the loading screen waits for it), and after a change of gear the old outfit stays on until the new one is ready. A verify run still dresses at once.

## 0.133 (2026-12-08)
- **Woods: shadow drawing from 9 to about 5 ms** (Engine 0.201). PyrionDesktop showed in 0.132 that the sun's cache of still shadows was used almost every frame in the woods and still cost 9.1 ms of shadow drawing, against 5.3 ms with it off (2.20 against 2.05 ms in open land). The cache never measured cheaper, so Engine now leaves it off by default.

## 0.132 (2026-12-08)
- **Another try at the woods frame rate** (Engine 0.200). 0.131 did not fix it: on PyrionDesktop the sun's shadow drawing in the woods was still 9-10 ms, against 5.5 ms with the shadow cache off. Streamed land and rewritten tree batches kept changing what the cache holds, and each change refilled it (every still tree drawn twice). A shadow map now fills its cache only when nothing changed since its last draw; otherwise it is drawn once, plainly. `hitch.log` now counts cache fills and plain draws.

## 0.131 (2026-12-08)
- **Walking through woods keeps its frame rate** (Engine 0.199). On PyrionDesktop the demo walk from Oakhaven fell from 115 to 54 fps where it enters woods: the sun's shadow maps refilled their cache of still things every frame while the camera moved, drawing every tree twice (shadow drawing 10.4 ms; 5.6 ms with the cache off). A shadow map that moved is now drawn once, plainly; the cache is used again when the view holds still.

## 0.130 (2026-12-08)
- **The Gnollcrag Warrens run fast again deep inside.** The dungeon mouth was drawn with the whole outdoor land behind it on every frame, even 150 m away through solid rock: 13 ms of a 24 ms frame in the deep kennel (40 fps on an RTX 5070, yard 91 fps). Engine 0.196 (0.198) asks the GPU whether a doorway shows at all and skips its far side when it does not. Engine 0.195 comes along too: far shadow cascades keep swaying trees in their still cache (a forest no longer halves the frame rate).

## 0.129 (2026-12-08)
- **No hitch when a new people's town comes in.** The hitches thread measured the game part "townsfolk" at 203 ms in one frame on PyrionDesktop when Brambleford came in (and 290 ms after the loading screen): each of a people's dressed looks (about 14) was simplified for distance in the frame it was added. Now each look is simplified on the thread that dresses it (Engine 0.197, `PersonLook::prepare_far`) and the looks go into the world one a frame; the town's people come out once all are in.

## 0.128 (2026-12-08)
- **Walking into woods no longer halves the frame rate** (Engine 0.195). On PyrionDesktop the demo walk from Oakhaven fell from 115 to 53 fps where it enters woods: every swaying tree was drawn into every sun shadow map every frame (shadow drawing 2 to 10 ms on the graphics card). From 40 m on, trees now go into the still-shadow cache; their sway there is smaller than a shadow texel. `ENGINE_SHADOW_STILL_SWAY_FROM=4` gives the old way for a comparison.

## 0.127 (2026-12-08)
- **The Gnollcrag Warrens' fires are heard**: every torch hisses and every brazier and shaft fire crackles where it burns (the `torch` and `campfire` emitters of `data/sounds.json`); the nearest few in earshot play.

## 0.126 (2026-12-08)
- **Houses light their windows at night.** Three houses in four have someone home, and from dusk a little over half of their windows glow warm, close by and across the land (Engine 0.192 `TownLook::lit_windows`; `towns::set_window_daylight` turns them up as the daylight goes). Shot: `SOLVANE_START=oakhaven:inn SOLVANE_HOUR=22 SOLVANE_VIEW=180,3`.
- **A room at night is lamp-lit, not moonlit.** The night grade (2.6 stops darker, half the colour, cooler) also fell on rooms under a roof, so the inn at 22:00 was grey and nearly black inside. Under a roof (the camera's `indoors`) it now mostly gives way (`ROOFED_NIGHT_LIFT` 0.8 in `game/src/main.rs`): the lanterns and the hearth read warm.
- **Inns look used** (Engine 0.192): the lime wash is worn through in patches, dirty at the foot and sooted over the fire, the ceiling is darkened by years of smoke, the windows have frames, mullions and transoms, and sacks stand by the counter.

## 0.125 (2026-12-08)
- **Mob camps that live** (Arnd: "gnolls are just scattered in the landscape, unmoving"). The three Redjaw camps east of Valenport are places now, built by Engine 0.186 from a seed (`data/encounters.json` camp `site`): a cook fire with a spit, hide lean-tos with beds, logs to sit on, a bone totem, standing stones at the bone-cackler's camp; trodden earth without trees or rocks; flames, smoke, firelight and the campfire sound. Posts and stones are solid, mobs walk round them.
- **Their people go about their day**: each gnoll holds a spot of its camp by its role (folk, guard, shaman, young), sits, eats, talks, laughs, keeps watch, chants or sleeps there, and moves to another after a while; at night the camp sleeps and the watch stands (`data/ai.json` `camp_life`; new clips in the gnoll models, named per model in `data/looks/creatures.json` `life`). A sleeper notices a player late (0.45 of the radius), a guard on watch early (1.25). After a fight it walks back to its spot and picks its life up again. Co-op guests see what each one does.
- **Patrols**: a camp with a `patrol` walks a route and back in file, wheels round corners, stops at each point to look about, and waits for one of its own that fights; wherever it is, is home. The first: two Redjaw prowlers on a round beside the three camps, in sight of the road.
- `SOLVANE_CAMP=<camp id>[:<bearing>,<metres>,<height>]` looks at a camp (or a patrol's start) without the bot. Gate: "Redjaw prowlers" in the camps group. Concept views, game shots and a paint-over target with its work list in `calibration/camps/`.

## 0.124 (2026-12-08)
- The music's speaker test (`a_piece_reaches_the_speakers_quietly`) no longer depends on how fast the machine is: it failed once when every core was busy, because the file reader fell behind the offline mix and the stream gave silence. It now judges the level on the stretches that hold sound and asks for at least two seconds of them (25 runs with every core busy passed).

## 0.123 (2026-12-08)
- **People in the inns** (Arnd: "when you populate that inn, make a populated reference shot first"). Inns, temples and shops stand open since 0.100, but whoever went inside vanished at the door, so the rooms stood empty. Now they walk in through the door, up the steps, to a place of their own and stay there: of an evening an inn's guests fill its seats (the game table in twos, the tables by the fire first, the corner stool, the counter, the armchairs), its keeper serves behind the counter and carries to the tables until the last guest has gone, the others of the house cook; at dawn a temple's visitors sit in its pews; by day a shop's keeper stands at the counter (Engine 0.191, `TownLife::open_rooms`, in the pinned Engine).
- **The evening band plays by the inn's hearth**, in a row from the bard's place, clear of the seats and the keeper's ways; where a town has no open inn it stands before the door as before (`data/townsfolk.json` `inside`, `spacing_inside_m`).
- **No stall when a town's people appear**: the town's day plan is made on its own thread, quest people come out one a frame, and Engine puts out at most 8 people and makes at most 2 full characters a frame (another thread measured one frame of half a second at a Gate).
- Pictures: project files `townsfolk/game/inn-people/` (game shot of Oakhaven's inn at 20:33, its paint-over target and the work list: warmer light, people sitting on their stools with something in hand, food on the tables).
- `SOLVANE_DEMO=inn` with `SOLVANE_HOUR` of an evening checks that people are in the inn; reports `townsfolk seen indoors`.

## 0.122 (2026-12-07)
- **Three more causes of hitches gone from the main thread** (Arnd: "Main thread needs to stay clear of doing heavy work"), with Engine 0.194:
  - **A townsperson's first appearance** no longer stops a frame for about 30 ms. Townsfolk share most of their maps, and the renderer read through all of a person's maps (about 110 MB) again for every new one to find the shared copies. Each map is now read through once, on the thread that loads or dresses the model (`AnimatedModel::prepare`, called at the end of `character::dress`).
  - **Pictures of the HUD** (portraits, icons, panels) were opened and decoded on the main thread the first time a widget drew them. A background thread reads them now; a picture shows a frame or two after it is first asked for.
  - **The frame comes first**: the main thread and the frame's helper threads run one step above normal priority on Windows, so threads that load or build, and other programs, cannot take their core for a time slice while every core is busy. (`ENGINE_FRAME_PRIORITY=normal` turns it off for a comparison.)
- **`hitch.log` says more**: every file the main thread read in a slow frame, by name (models, pictures, sounds, effects), how many cores the game and the whole machine kept busy, how long the main thread waited for its helper threads, and the parts of a model's first drawing.
- **Changing weapons no longer stops a frame.** A weapon's or shield's model was read from disk on the main thread the first time someone held it (80 to 95 ms each, found by the new file guard). A background thread reads it now; the hands keep what they held for the few frames that takes. (`Held::settled` in `game/src/held.rs`; a verify run still reads at once.)
- **`hitch.log` is empty after loading when nothing is wrong**: frames under the loading screen are no longer written to it (there the main thread is meant to load, and the screen has its own thread).
- **New townsfolk and crowds no longer stop a frame** when they first come into view (40 to 370 ms on PyrionDesktop): their vertices, morph tables and baked clips are made on a background thread (Engine 0.194), and a person shows a frame or two later.

## 0.121 (2026-12-08)
- **Farm animals come into a town without a long frame.** Planting a town's herds took 190-375 ms in one frame: the animal models were read from disk on the main thread and each new kind's far model was made in the frame of its first herd. Now the town's build thread reads the models and makes them ready (`livestock::Shelf`, Engine 0.193 `Animal::prepare_far`), and the herds go down 3 a frame. Cloud run: Oakhaven's animals cost at most 3.9 ms a frame.
- **Engine 0.193** (pinned): herd far models made ahead of time on any thread; also 0.189-0.192 (quiet hitch log under the loading screen, cheap solid trees and fences, people seen in open buildings, inns look used, lit windows).

## 0.120 (2026-12-08)
- **Trees, rocks and fences are solid** (Arnd: "collision seems to be off for things that SHOULD have it. Fences, trees..."). The player, mobs and wild animals no longer walk through tree trunks, rocks taller than 0.6 m, paddock fences, yard fences, hedges and haystacks. Engine 0.190 cheap solids: each tree and rock on the land adds a post or box to an index (no physics work); a collider exists only near a body, so a forest costs the frame nothing. Mobs and animals slide round them (`land::walk_body`, a sidestep when stopped dead); a mob held by a tree leads its fight once the fight is 1.5 m ahead. A teleport lands on free ground, and a player found inside a solid is stepped out. Shrubs stay walk-through.
- `SOLVANE_DEMO=tree` and `SOLVANE_DEMO=fence SOLVANE_START=oakhaven` walk the player at the nearest tree or fence and check it stops (both stop 0.37 m short).

## 0.119 (2026-12-08)
- **Towns no longer cost frame rate before you reach them.** 0.114 drew every town within 1800 m as soon as it was built in the background; on the PC the demo walk fell from 104 to 64 fps (54 to 27 later on), with 3272 draw batches instead of 2006. A town is still built ahead from 1800 m (`towns::PREPARE_M`), but now waits until the player or a portal's far end is within 900 m (`NEAR_M`), as before 0.114, and is handed over then. One built town waits at most, and one nobody came near is let go past 2100 m to free its memory. Cloud run: 2006 batches again, worst slice 2.0 ms.

## 0.118 (2026-12-08)
- **The game has its sounds** (Arnd: sound effects through OpenRouter, generous with variants). 853 sounds in 281 sets, `assets/sounds/` (20 MB), every one generated from a prompt with ByteDance Seed Audio 1.5 and cut and levelled by `tools/sounds/make.py`. A kind of sound is a set of variants and the game never plays the same file of a set twice in a row, so a fight or a walk does not repeat itself.
  - **Fights**: a swing by weapon, a blow by weapon on what it lands on (flesh, leather, chain, plate, bone, stone, wood, ooze, ghosts), blocks on wooden and metal shields, parries, dodges, crits, the players' efforts and cries (female and male), every creature family's voice, bodies falling. Spells gather, strike and tick by damage type; stuns, roots, fears, wards and the other statuses have their own sounds; a cast hums while it lasts.
  - **Footsteps** by ground (grass, dirt, gravel, stone, wood, sand, mud, water, leaves, snow) with the creak or clink of the armour worn; jumps and landings.
  - **HUD**: clicks, windows, loot by rarity, coins, equipping by armour weight, quests, errors.
  - **Places**: a bed for meadow, forest, shore and water at dawn, day, dusk and night, towns by day and night, inn, temple, shop and cave, crossfaded as you move, with single birds, owls, frogs, a dog far off, mugs in the inn. No wind in any of them. Forges (with hammer blows in working hours), ovens and travel nodes sound where they stand; farm animals, cats, wild animals and idle gnolls call now and then.
  - **Portals**: the channel, the doorway's hum at both ends, the step through, a fizzle.
- Which sound plays when is data: `data/sounds.json` (weapons by item kind, blows by surface and damage type, creatures by family, spells by damage type, statuses by tag, steps by ground, beds by place, and the mix of Engine's four buses). The game stops at start with one error that lists every missing file, every weapon, family, ground or HUD moment without a sound, and every set nothing plays; the same check is a test. Sounds are decoded on a background thread while the loading screen is up, never during play.
- The spell effect files no longer play cast, impact, tick and status sounds themselves (they would sound twice); they keep the fireball's flight loop, the portal openings and the level-up chime. The stand-in knocks for footsteps, landings, hits and deaths are gone.
- New: `game/src/sounds.rs`, `systems/SOUNDS.md` (how it works, the hooks for other systems, how to add a sound), `tools/sounds/` (the catalogue of prompts, the maker, the listening page builder). Verify checks: "the fight was heard", "the place has its air".
- **Test runs start mute** (Arnd, 2026-12-08): a demo (`SOLVANE_DEMO`) or verify run is silent from its first frame, music included; any other test run sets `SOLVANE_MUTE=1`, and `SOLVANE_MUTE=0` lets a test run be heard. It is Engine's own mute, so everything still loads and plays unheard. Rule in AGENTS.md; verify reports `muted`.

## 0.117 (2026-12-08)
- **The Gnollcrag Warrens are dressed.** The Redjaw built with timber lashed with rope, bone and red-dyed hide: a palisade with a gate across the gorge and a watch platform behind it, bone totems at the mouth, a cage in the yard; a timber frame at each end of every tunnel and about every 9 m between (as wide and high as the tunnel); a torch on a pole where each tunnel light burns and an iron brazier on a tripod in each chamber, bigger in long chambers; Grizzak's shrine of totems and banners, Snarltooth's vats and brewing platform, the kennel's cages, and Ironmaw's throne between two braziers under his banners. Ten props from AssetGenerator (`game/assets/props/gnoll/`, README there), placed by rule (`Warren::frame_spots`, `light_spots`) and by hand (`dressing.places` in `data/looks/dungeons/gnollcrag_warrens.json`, in a chamber's own frame). They are read and made ready while loading and handed to the world as one LOD set per prop; the solid ones (palisade, totems, cages, vats, braziers, the throne) stop walkers with collider boxes.
- Braziers round a chamber stood in the map's frame, not the chamber's: they now go round the chamber as it is turned.
- Torch flames are smaller and less hot: close by they burned out to white.

## 0.116 (2026-12-07)
- **Collection quests are real: what a quest asks for lies in your bags, and the quest giver takes it** (Arnd: "Collection quests make looting that stuff more interesting"). Until now the one collect quest only counted kills; nothing ever lay on a body or in a bag.
  - **Quest things on bodies:** while you are on Maren Holt's "The Cacklers' Stones", every Redjaw bone-cackler you kill carries a Bone Fetish (its own icon). Click the body and take it: the journal counts what your bags hold, and Maren takes the two fetishes when you hand the quest in. Nobody buys a quest thing, and it leaves your bags if you give the quest up.
  - **A bounty on ordinary loot:** new quest "Fangs for the Yeomanry" (Maren Holt, Millwright's Crossing, ask her about [fangs]; level 6 and up): bring three Gnoll Fangs. Fangs drop as always (about 3 Redjaw gnolls in 10), and the ones already in your bags count the moment you take the quest. She takes three; spare ones stay yours.
  - **"Quest item" mark** (Arnd: "so the player at least considers to find a quest giver before selling them"): loot a quest takes says so in gold in its tooltip, in the loot window and on its bag cell: "Quest item: Fangs for the Yeomanry (2/3)" on a quest you are on, "Quest item: someone is asking for these" when you have not found the giver yet. Once the quest is done the mark is gone.
  - Sold or destroyed things open the step again, also after the journal already said "return". In a party the body holds the looter's quest thing and the others on the quest get theirs straight into the bags.
  - Quest notes ("Fangs for the Yeomanry: 2/3") now show below the target's frame instead of on top of it.
- For builders: `rules/src/quests.rs` (`Step.trophy`, `Step::quest_thing`/`takes`, `QuestBook::drops`, `on_items`, `takes`, `wanted`; `on_kill` no longer takes a roll and counts kill steps only), goods kind `quest`, `ItemOp::Give`, `Host::quest_items` after every change to a player's things, `Card.quest`. The items demo is on both quests and kills a bone-cackler (two new checks). Seams: `systems/WORLD.md`, `systems/ITEMS.md`.

## 0.115 (2026-12-07)
- **The Warrens' mobs stand where they belong.** Mob bodies were drawn at the height of the Suncoast patch's own land formula, which means nothing outside the patch: the Gnollcrag camps stood far off their ground and nobody saw them. Bodies now stand on the continent's land, and inside a dungeon on its floor (`dungeon::ground_under`); a mob that stands still keeps its ground.
- **The follow camera stays in the cave.** It lifted the eye above the land, which under a hill is the hilltop 60 m up. Under the land the rock itself (a collider) keeps the eye in the air. A saved character inside a dungeon comes back on its floor, not on the hill above.
- **War-hyenas and rabid grey wolves** (Arnd, 2026-12-06: the Redjaw beasts): the WildMesh3D hyena and wolf (`assets/wildmesh3d/`, licence note there; converted with `tools/animals`), as creatures `war_hyena` and `grey_wolf` with idle, walk, run, bite and death clips. A creature model may now live under the repo's licensed `assets/` (`file`, `height_m` in `data/looks/creatures.json`). They stand at the yard fire, with Grizzak, in the east burrow and in the kennel.
- **Light**: torches, braziers and fires burn lower and reach less far, and the eye opens up less (`eye_brighter_stops` 0.6): a chamber with four braziers was one orange wash in the game. A long chamber's braziers are bigger and reach further (`LightSpot::size`), so the War Hall keeps its light.
- **Engine 0.187** (in the pinned 0.188): the cave lighting's land-top map is made ready on a worker (it was resampled on the main thread each 128 m walked).
- `SOLVANE_AT=<x>,<z>[,<yaw>]` or `<x>,<y>,<z>,<yaw>` starts at a spot of the map or on a dungeon's floor, for shots.

## 0.114 (2026-12-07)
- **A town that comes into view no longer freezes the game.** Walking up to a second town held one frame for 2.2 to 2.5 s and the next for 0.4 s (the hitch guard on 0.102), and a Gate cast to Valenport one for over 10 s: the town was built and spawned on the main thread. Now a town within 1800 m of the player or of an open portal's far end (`towns::PREPARE_M`) is planned and built on a thread of its own (Engine 0.188 `prepare_town`) and handed to the world a few pieces a frame, nearest first: its solid boxes, then its houses, insides and ivy, then on a frame each its lamps, farm animals, cats and smoke. So a town at the far end of a portal appears a second or two after the cast, not with it. The towns round the start are still drawn behind the loading screen (`NearTowns::draw_now`). Left for their thread: planting a town's farm animals still takes one long frame.
- **A town takes gigabytes less memory** (Engine 0.188): each of its thousand pieces and every ivy carried its own copy of its textures. The game had stopped fitting into the cloud test machine; it runs there again.
- `SOLVANE_TOWNS=arrive` lets the start's town come in the background way too; verify reports how many towns came in while playing, how many frames took a slice, the longest slice and the last steps in ms.

## 0.113 (2026-12-07)
- **New characters begin in a town** (Arnd: "Players should start in a town or city now"). A character without a saved place is put down on the road at the market of its people's town: humans, elves, goblins, drakeborn and umbral in Valenport, halflings and sylvan in Brambleford, dwarves, giantkin and orcs in Oakhaven (orcs until Grom-Vash is built, the peoples of other continents until those exist). Which town is data: `data/world/veridia/starts.json`. A saved character still wakes where it was; `SOLVANE_START` and `SOLVANE_WILD` still win.
- **GM powers** (Arnd: "a GM power pool, for testing purposes"). The game menu (Escape) has "GM powers: on/off"; `SOLVANE_GM=1` turns them on at start. They are abilities like any other, in `data/gm.json`, added to the bar of whoever has the switch on, at any level and for any class, and saved with the character.
- **Gate** (GM power, also key G): a list of places that are ready to test, in groups (towns, inns and houses, dungeons, mob camps, wildlife, spires and circles, land and landmarks; 40 places now). Picking one casts the real portal: the see-through doorway opens before you, the far side is drawn through it, and stepping through takes you there. It stays open for a minute. A place is greyed out with "(not ready)" when it cannot be worked out (its reason is in the log), and wildlife places wait until a herd of that kind lives near.
- **Windstride** (GM power): run three times as fast for an hour.
- The list is `data/world/veridia/destinations.json`: one line per place (a town's market, gate, inn, temple, smithy, bakery or hall; a point before a place; a mob camp; a herd near a place; or a point). Threads add a line when something new can be tested. `data/world/README.md` says how.
- The places are worked out on a background thread while the game runs (all seven towns are planned for it, about 5 s), herds one a frame; the town at the far end of a doorway is drawn while the portal is cast, so the view through it shows the town.
- `SOLVANE_DEMO=gate` (`SOLVANE_GATE_TO=<place>`, default `oakhaven`) casts the Gate, shows the list and walks through; tests check that every start and every place on the list stands on open ground (slow suite) and names real towns, camps and animals (fast).

## 0.112 (2026-12-07)
- **Background music.** 96 recorded pieces (4.5 hours, about three minutes each) play quietly under the game: a piece that fits where you are, then silence, then another. Each of the ten lands of Veridia has its own by day (the downs: flute, guitar, harp; the fen: bass clarinet and a detuned music box; the steppe: duduk over a drone) and shares its neighbours' as second choices, so an hour passes without a repeat. There are pieces for dawn, dusk and night, for towns by culture (human, harbour, halfling, frontier, orc) by day and by night, for caves, crypts and the arcane vault, 13 battle pieces and a theme in the front end.
- **How it behaves** (all of it data, `data/soundtrack.json`): a piece plays to its end while you stay where it fits, and the hour never cuts one. A town, a cave or a land with other music takes over after ten seconds there. A fight of more than two seconds brings battle music in fast; afterwards the piece from before goes on where it stopped, and a new fight within two minutes goes on with the same battle piece, so a chain of pulls is one piece of music. The bard's weave comes first: while a bard plays, the background music is silent. The dead hear none.
- **Quiet on purpose**: every file is levelled to the same loudness (-20 LUFS) and played at 0.30 (fights 0.38), on the music bus.
- **Live music comes first**: while a bard weaves, and near a town band that plays (0.111), the background piece fades out and waits; farther from the band it is only turned down.
- **The wind is gone** (the looped wind bed that played everywhere).
- The pieces were generated with Google's Lyria 3 Pro through OpenRouter from the prompts recorded with them; `tools/music/make.py` makes, levels and checks them, `tools/music/page.py` builds the listening page. They are in `assets/music/` (164 MB, Ogg Vorbis) with their note on where they come from; like every asset the game does not start without them.
- Pieces are read while they play (Engine 0.181, `SoundStream`), each opened on a thread of its own: decoded they would be 6 GB, and the frame never waits for the disk.
- See `systems/SOUNDTRACK.md`.

## 0.111 (2026-12-07)
- **Town musicians** (Arnd: ambient musicians, fitting the instrument they play; pieces, not endless music). Every town has a band of three: by day beside the market a lute, a pipe and a drum play calm market pieces, of an evening before the inn a lyre, a fiddle and a horn play livelier ones. A band plays a finished piece of the song crate (0.098), each player's part sounding from where that player stands, then rests 45 to 110 seconds before the next. A piece starts only when someone is within 30 m; they are heard quietly and not far, as part of the place (0.101's `pieces.world`).
- **They hold and play their instruments.** No clips of people playing exist, so each instrument is held by its marks (`game/src/musicians.rs`, `data/townsfolk.json` `musicians.holds`, `systems/MUSICIANS.md`): the lute across the body, the lyre on the hip, the drum by its handle, pipe and horn at the mouth, the fiddle under the chin. Each hand is turned to what it holds with the fingers closed round neck, pipe, handle, beater or bow, and the note starts of the player's own part move it: the lute hand strums, the lyre hand plucks, the beater comes down on the skin and the bow changes direction with every note.
- New calibration scene `musicians` (both bands on a green; `MUSICIANS_VIEW=tour` shoots all twelve close views in about four minutes) with concept views, a paint-over and the list of what still differs. `SOLVANE_DEMO=musicians` puts the player before the band of the start town.
- No hitches (0.104's rule): a band comes out one player a frame, its piece is composed and rendered on a low-priority thread, and `musicians` is its own part in `hitch.log`. Not yet read on a real GPU.
- Left for later, and said in `systems/MUSICIANS.md`: everyone stands (the lute player of the concept sits), in the townsfolk's wide standing pose; between pieces they stand still with the instrument up; no listeners gather; nobody plays inside the inn yet. How it sounds in a town is for ears to judge: the runs here have no speakers.

## 0.110 (2026-12-07)
- Damage and healing numbers rise 0.75 m instead of 1.1 m (`data/ui.json`). The first pictures of 0.106 showed a foe's numbers climbing into the target frame at the top of the screen, and the player's own reaching the foe's name; now they stop below both.

## 0.109 (2026-12-07)
- **Letting a town's cats loose no longer holds a frame** (the main thread stays clear of heavy work). Finding the places a town's cats climb, above all its fence posts, took 20 ms at Oakhaven and 130 ms at Valenport, in the frame the town was drawn. They are now found with the town's plan, which is made on a loading thread; the frame itself spends under 1 ms on the cats, and the slow test of every town's cats holds that.
- `calibration/town_cats`: the third round of game shots (a black cat on a bench, a tabby on a fence post, a ginger stalking on the cobbles) and what they showed.

## 0.108 (2026-12-07)
- **The game no longer stops at a second town.** Since 0.102 a walk from Oakhaven to the next town could end the game with "no free ground for a cat near the home's spots or centre": Engine looked for a cat's start only beside one of the town's perches, and a perch behind walls or outside the town had none. Engine 0.182 (pinned at a8bc9f4) looks wider, and a town with no dry open ground simply has fewer cats. A slow test plants the cats of every town on the map.
- **Cats stay up where they start.** In the second round of shots both perched cats were down again within 15 s. A cat that starts the day on a bench, lid or rim now holds it far longer (asleep 40 to 120 s, loafing 30 to 90 s, sitting 20 to 60 s) and settles again more often than it leaves.
- **A town's cats differ**: coats are dealt in turn by their shares, so four cats wear four coats instead of two gingers and two greys.
- The cats' crowds are made under the loading screen (about 9 ms a coat), not when the first town is drawn (the main thread stays clear of heavy work).
- Verify reports `shot cat @NNs` each second: what the shot cat was doing, so a run tells when it left its perch.
- `calibration/town_cats`: the second round of game shots (0.102 on the PC) and what they showed.

## 0.107 (2026-12-07)
- **Loot with a click** (Arnd: "Try to click on the corpse to loot. Nothing happens", "looting with mouseclick is better"). A left click on a dead mob's body opens its loot window when you stand within 5 m (click a thing or "Take all"; Escape or walking off shuts it). The window no longer pops up by itself. A click on a body with nothing on it, on someone else's loot or from too far says so in the log.
- **Bodies with loot glint**: slow motes of light rise from a kill that holds something for you, pale gold for trophies and plain things, the rarity's colour for better gear.
- **The log tells what you got**: "Redjaw scout left loot: click the body to take it", "You loot 10 copper", "You loot Gnoll Fang". Coin still goes straight into the purse (most gnolls carry only coin: an item drops from about one kill in seven).
- Trophies (Gnoll Fang, pelts, bone shards) have an icon now; a click on the loot window does not reach the world behind it.
- `game/src/loot_click.rs` (the open window, the click's answer, the glints) on the world pick of 0.106; the items demo clicks its kill on the screen through that pick (check "clicking the kill's body opened its loot").

## 0.106 (2026-12-07)
- **Click a mob to target it** (Arnd). A left click on a unit in the world, on its body or on its name, makes it your target, alongside Tab: camp mobs, wild animals, other players. A click is a quick press and release without moving the mouse (under 0.4 s, 6 px), so holding the left button still turns the camera, and clicks on the HUD stay with the HUD. Small and far bodies stay wide enough to hit, the living win over a corpse they stand on, and a wall or a hill between you and a body stops the click (its name can still be clicked). Reach 80 m. A click on a dead mob is handed on as `clicked_corpse` in `main.rs`, for the loot click (items). The picking is `game/src/pick.rs`.
- **Damage and healing numbers rise from whoever was hit** (Arnd), each with a short name of its cause under it: "Smite", "Sun-Lance", "Attack" for a weapon swing. Pale for what you deal, gold and larger for a critical hit, red for what you take, green with a plus for healing. A foe's numbers start over its name; your own rise beside you (what hurt to the left, what healed to the right), so they do not cover the foe in front of you. A number rises once, eases out and fades in 1.3 s; numbers that land together stand side by side; nothing bounces or bursts. Only your own fight shows. They are on by default now (`data/ui.json` `damage_feedback`; before they were off with an option for subtle ones), and `SOLVANE_NUMBERS=off` hides them until the options menu has the switch. The look is the skin's (`float_number`, `float_crit`, `float_cause` in `game/ui/skin.json`); the list and its motion are `game/src/numbers.rs`, drawn by `CombatHud::numbers`.
- The fight demo checks both: numbers rose from the fighters, and a click on the chest of the bot's target picks that unit.

## 0.105 (2026-12-07)
- **The Gnollcrag Warrens, the alpha's first dungeon** (world plan W6, levels 8 to 16): the Redjaw lair is carved into the limestone crag north-east of the Split-Tooth ravine. A gorge leads to a yard under the cliff; the mouth is a see-through doorway that stands open for good and fits the opening in the rock exactly (Arnd: "the portal needs to fit EXACTLY"). Inside: the burrow tunnels, the Spiral Watch-Shaft with its ramp and side burrows, Fang-Caller Grizzak's shrine, the Cistern Vats (an old Silver Concord cistern, half flooded) with Master Brewer Snarltooth's pit, the kennels, and the Deep Hall of War-Chief Ironmaw. 24 pieces of shape in `data/dungeons/gnollcrag_warrens.json`, cut out of the streamed voxel ground by the land's density (`areas::dungeon::Warren`, `game/src/dungeon.rs`); nothing is a separate level.
- **Its dwellers**: 15 camps in `data/encounters.json` (Redjaw scouts, pups, bone-cacklers and guards, cavern rats, cistern oozes) and the three bosses Fang-Caller Grizzak, Master Brewer Snarltooth and War-Chief Ironmaw from the bestiary; dungeon mobs and bosses have their own respawn times in `data/ai.json`. Mobs stand on the cave floor under their camp, not on the hill above.
- **Light**: torches along the tunnels, braziers round the chambers, fires on the shaft's landings, placed by rule and lit from `data/looks/dungeons/gnollcrag_warrens.json` (`lights`: colour, strength, reach). Inside, the eye opens up less than outside (`eye_brighter_stops`), so the dark between two fires stays dark. Still pools in the shaft and the cistern.
- **Engine 0.178** (in the pinned 0.180): caves show bare rock and keep dry (0.168 to 0.172), and they are dark by day: no sun through the hill, no open-sky light and no daylight haze under the land (found here: the hall 60 m under the crag was lit like a foggy day).
- **Start there**: `SOLVANE_START=gnollcrag_warrens`. Calibration views: `calibration/gnollcrag` (`GNOLL_VIEW`, 14 cameras), with concept views and paint-over targets in `calibration/gnollcrag/concept` and `reference` (work list in the README).
- Not yet: the timber, bone and hide dressing (shapes are drawn: palisade, tunnel frames, totems, banners, cages, vats, scaffolds, torches, the throne), war-hyenas and grey wolves (models converted, not wired), mob paths that know the caves' floors.

## 0.104 (2026-12-07)
- **A guard on the main thread** (Arnd: the main thread stays clear of heavy work). The game now writes `hitch.log` beside itself: every frame of 25 ms or more of this session, with the step that took the time, the game's own parts by name (towns, townsfolk, animals, mobs, events and effects, camera and outfit, HUD, screens), what the GPU was sent, and how long the main thread itself was on a CPU in each phase (far less than the phase took: it waited). An offender shows up there by name; the rule and how to read the log are in AGENTS.md.
- Engine 0.180 (pinned at d388ab7): two more loops off the shared thread pool (new LOD sets, ground meshes of uploaded meshes), which could still stall a frame for 15 to 33 ms on Windows; the hitch log's work-or-wait line.

## 0.103 (2026-12-07)
- **The camera comes inside with the player** (Engine 0.179). Under a roof it closes in to 3.2 m and stands in the room, and it stops at house walls instead of passing through them: Engine's rays and the camera's sweep now see a town's solid boxes. The walk into Oakhaven's inn (`SOLVANE_START=oakhaven:inn SOLVANE_DEMO=inn`) reports `camera under a roof 1.00`.
- **The inn's second pass** comes with it: a fieldstone chimney up to the ceiling, a pelt on the floor before the fire, fur throws over turned armchairs, barrels, sacks and a chest along the free walls.
- Engine 0.178 comes along: caves stay dark by day.

## 0.102 (2026-12-07)
- **Cats keep to the houses** (Engine 0.177). The first shots in Oakhaven had every cat on the ground and two out in the meadow. Now about two in five of a town's cats start the day already up on a barrel lid, a well's rim, a bench or a fence post (sitting, loafing or asleep; on a post they only sit), the others within 5 m of one, and a cat that wanders over 10 m from every such place turns back. Barrels, rims and benches are liked far more than the hundreds of fence posts.
- **Four coats**: tabby, silver grey, ginger and black with a white bib and paws (AssetGenerator recolour variants of the house cat: same shape, clips and speeds). Each cat's coat is drawn by the shares in `data/cats.json` (`coats`).
- `SOLVANE_CAT=perched[:n]` shoots the n-th nearest cat that is up on something; verify reports `cat coats` and the shot cat's coat.
- `calibration/town_cats`: the first game shots (shrunk) and what this pass does about them.

## 0.101 (2026-12-07)
- **The bard is heard in the game.** A bard who keeps songs up plays: one improvised piece that follows the songs they have up, sparse on the road and full in a fight, with the lead on the instrument they wear; Resonant Thrust is a run on it, Vexing Chord a stab that resolves. The music reads the fight's state each frame (`game/src/bard_music.rs`), and the piece is made on the audio thread with Engine 0.175's new live sounds. Levels and reach are in `data/music.json` (`world`, `gestures`).
- **Town musicians play quietly, as ambience** (Arnd: "not bad, but not stellar"): `pieces.world` in `data/music.json` gives their volume (0.35) and reach (full within 3 m, gone at 40 m).
- Engine pinned at 0.176 (live sounds came in 0.175; 0.176 ends the frame stalls on Windows).

## 0.100 (2026-12-07)
- **Inns, shops, temples and halls stand open** (Arnd: enterable buildings first). Every town draws them with their insides (Engine 0.174): the inn has its taproom with a wide fireplace, armchairs, round tables and stools, a counter and a kitchen behind it; shops, workshops and temples have theirs. A fire burns in every hearth, forge and oven, a lamp in every lantern under the beams, and the daylight in the window panes fades with the evening (`towns::set_window_daylight`).
- **Towns are solid.** Houses, town walls and street fixtures (wells, stalls, troughs), and inside the open buildings the walls, floors, stairs and furniture stop the player (`spawn_town_solids`). Front steps are walked up like a ramp.
- **Towns on high ground show their real houses.** Engine placed a town's pieces at height 0 and picked near or far meshes from there, so at Oakhaven (176 m up) the game drew only the distant version: no timber frames, no flower boxes, no ivy, flat doors. Fixed in Engine 0.174; every town in the game looks different from close by now.
- The camera is ready to come close under a roof (3.2 m, eased), so that it stands in the room with the player and not out in the street looking in through the door. It needs Engine 0.175 (rays and the camera's sweep do not see a town's solid boxes yet, so the camera also still passes through house walls); until that is pinned the camera behaves as before.
- `SOLVANE_START=<town>:inn` (or `:temple`, `:smithy`, `:bakery`, `:hall`) starts five metres before that house's door; `SOLVANE_DEMO=inn` then walks in and checks that the player stands on the floor inside.
- Engine pinned at 0.174.

## 0.099 (2026-12-07)
- **Co-op for up to four players** (alpha M6, over gamehub). In the game menu (Escape), **Invite friends** opens your world: the top of the screen shows a short code. A friend picks a character and presses **Join a friend** on the character list, types the code and arrives beside you in your world. The host's machine runs the world (mobs, fights, loot, XP, portals, the clock); each guest keeps a copy of it that follows the host 20 times a second and walks its own character, which the host takes on its word. Friends are drawn with their own people, face, hair, worn gear and weapons, a blue name over their heads, walk and fight clips; they see the same blows, casts, deaths and doorways as the host. A guest's character is saved on the guest's machine (the world stays the host's): on leaving, and when the host closes the game, which sends every guest home with a note on the character list.
- Bandwidth: units that only moved are re-sent 4 times a second (their bodies' places go every tick in a small list), and a player's held move goes alone instead of with the whole kit (the first co-op verify run spent 754 KB on that). The host reports where its bytes go (`coop_kb_by_part`).
- The game ships `game/coop.json`: the server (games.futuremagic.de) and the Solvane app key Arnd minted. If the server cannot be reached or refuses, Invite and Join say why on screen; nothing pretends to work.
- **Wild animals in co-op**: the host's machine runs the herds, round the host. The animals near any player (55 m, where they become targets) are sent to guests, who see each as a body of its own following the host's; the far herds only the host sees for now.
- Rules fix found by the co-op demo: a player who turns on auto-attack beside a foe that is already fighting someone else now joins that fight (before, only a mob noticing you or an ability started one, so a friend's blows never came).
- **Townsfolk and quests in co-op** (0.097's): a guest's hails, questions and quest choices go to the host like every other intent; the quest log is part of the character, so it reaches the guest's journal and comes home in the guest's save. The townsfolk are drawn on each machine from the shared clock. Not yet tried with two players.
- **Tried on PyrionDesktop with two game processes over games.futuremagic.de**: they met with a code and killed the same Redjaw scout together; the guest passed all 20 checks, the host 21 of 22 (the last one looked for the friend after she had gone home; it now remembers having seen her). 12.8 KB/s from the host; about 50 frames a second with both running.
- Rules: `Fight::mirror`/`apply_mirror` (`rules/src/fight/mirror.rs`) copy a unit's state (health, pools, cast, statuses with their sources, cooldowns) onto a guest's copy; pets remember their kind. gamehub client pinned at a rev with boxed transports (a game picks the server or an in-memory relay at run time).
- Game: `game/src/coop.rs` (host side, guest side, in-memory bots for tests and demos), `game/src/host_net.rs` (snapshot and per-tick frames of the host), `game/src/remote.rs` (other players' bodies). Tests `game/tests/coop.rs`: a guest joins, fights a gnoll beside the host and sees the same fight unit by unit, gets the same XP, leaves; a guest of another build is refused.
- Verify demos: `SOLVANE_DEMO=coop` (a friend joins from the same process and fights beside the bot) and `SOLVANE_DEMO=coop-guest` (this screen is the guest of a host world running in the same process). Two real machines: `SOLVANE_COOP=host` / `SOLVANE_COOP=join:<code>` skip the menus.

## 0.098 (2026-12-07)
- **The bard is a song weaver you can hear** (Arnd: "very special", each song an improvisation in a style, several at once, never boring or obnoxious). New crate `song`: every song the bard keeps up is a part of ONE improvised piece. All songs share a pulse (one bar is the 3 second song pulse), a key and a chord progression that move on every 16 to 24 bars; each song has a style and a lane (Chant of Flame: frame drums and a drone; Hymn of Restoration: a choir; Selo's Accelerando: a whistle reel; Anthem of Alacrity: horn calls; Psalm of the Four Veils: a harp canon). One song leads each phrase, on the instrument the bard holds (lute, wind flute, brass horn, drum); more songs make it richer, not louder; travel is sparse, a fight is full. Resonant Thrust is a run on the instrument, Vexing Chord a stab that resolves.
- **Town musicians play pieces** (Arnd: fitting the instrument they play, not endless). `Piece::compose(music, players, mood, seed)` writes a piece for up to four players (lute, wind flute, brass horn, drum, lyre, fiddle) in a mood (`tavern_lively`, `market_calm`, `evening_slow`): an intro, a tune, often a second tune, and an ending that comes home; each part renders on its own for a sound at the player, with its length and note times known.
- Everything is synthesized by the crate (one voice, instruments as data, reverb, echo, limiter); rhythms, modes, instruments and the mix are in `data/music.json`, read strictly. See `systems/MUSIC.md`.
- **Listen:** https://claude.ai/artifact/MHj2gF9WvcAKc2FV4LDUrR runs this crate and data in the browser (`song/web/`, a WebAssembly build). `song-render` writes WAV files with measurements.
- Not in the game yet: the weave is made as it plays, which needs a live sound source in Engine (next). CI runs the `song` tests (13, about 3 seconds).

## 0.097 (2026-12-07)
- **Towns come to life** (alpha M4): townsfolk go about their day on the world clock. Merchants, farmers, fishers, bakers, crafters, smiths, guards, priests and elders leave home in the morning, work at forges, ovens, benches, stalls, wells and fields, drink and talk at the inn of an evening and go home at night; guards keep watch. Up to three people of a look near the player are full MetaHumans (dressed from their people's bases in `assets/metahuman/peoples`, each role in its own clothes and colours), everyone beyond is drawn as a crowd. What they wear, which people lives in which town and which clip each kind of work plays is `data/townsfolk.json`.
- **Work animations**: smithing at forge and anvil, quenching, kneading and chopping in kitchens, carpentry at the bench, chopping wood, hoeing, digging, harvesting, fishing, sitting on benches to drink and eat. They are RBStudio motion capture (Fab), converted by `tools/clips/rbstudio_clips.py` and shipped only inside the encrypted `assets/rbstudio/clips.pack`, as their licence asks (`assets/rbstudio/README.md`).
- **Quest givers** stand at their posts: Sergeant Maren Holt in the market and Tobin Marsh at the well of Millwright's Crossing, Ysolde Varre inside Valenport's land gate, Aldric Thorne inside Oakhaven's gate, each in their own clothes, hair and face, with their name over them.
- **Talking and quests**: walk up to a named person and press F. Their words write themselves onto a page in living ink; words in red are things to ask about (click them). When they have work, the page shows the quest, what it pays and *Take it* / *Not now*. Kill and explore steps count as you go, and the giver pays coin, standing and XP when you come back. J opens the journal: the quests under way on the left, the chosen one with its next step, giver and reward on the right, and *Give up*. Short notes show progress (2/4, quest done +XP).
- The quests and the standing they earned are saved with the character.
- Engine 0.167 (in the pinned Engine): ink text with clickable keywords (`SkinUi::ink_words`).
- `SOLVANE_DEMO=quests` (with `SOLVANE_START=millwrights_crossing`, `SOLVANE_QUEST_GIVER=<person>`): a verify run that stands before a quest giver, hails them, asks about their keyword, takes the quest and opens the journal.
- The game does not start without the work-clip pack or any garment the townsfolk wear (listed with the other missing files).
## 0.096 (2026-12-07)
- **Bard instruments** (Arnd: the bard class had no instrument props). Twelve models made with AssetGenerator (`tools/weapons/instruments.py`, PR 247): lute, wind-flute, drum with its beater and brass horn for the bard's four instrument items, plus a lyre and a fiddle with its bow for inn bards, each in tier I (workshop wood, gut, dull brass) and tier II (heartwood, inlay, silver strings, bright brass). They are in `game/assets/items/instrument_<kind>_t<tier>.glb`.
- Held like the weapons: `grip` is the playing hand, `grip2` the other hand, `sheath` where it hangs. New marks `mouth` (flute, horn) and `chin` (fiddle) are the player's head frame while playing, so the instrument sits as it is played. The drum's `beater` and the fiddle's `bow` are their own mesh node with the grip on them.
- `data/looks/items.json`: the four instrument bases have a model, and `held.props` names held things with no item base (lyre, fiddle; `ItemLooks::prop_model`). Model names now carry their prefix (`weapon_*`, `instrument_*`).
- The four instrument icons are repainted over the renders of the models. `game/assets/items/README.md` says where the held models come from (all made by us, no third-party assets).
- Not yet: nobody plays them. Instruments are the bard's class focus, which is not shown in the hand, and there are no playing clips.

## 0.095 (2026-12-07)
- **Cats in every town** (Arnd: people know cats and look critically, so cat-typical things should happen). A new house cat made with AssetGenerator (`creature_house_cat`, 25 clips) lives in each town as it is drawn, one for every eight houses (2 to 8, `data/cats.json`). They wander, sit with the tail round their paws and groom, loaf, curl up for naps (more by day) and stretch after, stalk and pounce, and jump up onto barrels, well rims, benches and fence posts to sit or sleep there. Stand still near a friendly one and it trots over, tail up, rubs round your legs and sits beside you; run at one and it starts and darts off, up onto a perch when one is near. Engine 0.173 (`engine::cats`, `settlement::perches`).
- `game/assets/creatures/LICENSE.md` says where the AssetGenerator creatures come from.
- `SOLVANE_CAT=<n>` shoots the n-th nearest town cat from 2.4 m.
- Engine pinned at 0.173.

## 0.094 (2026-12-07)
- Engine pinned at 0.171: feet no longer search every tree and prop in the world for the ground each frame (far groups are skipped), so the animation step costs less than half (3.3 to 1.3 ms in a cloud run of the Oakhaven walk). This targets the short stutter every few seconds at Oakhaven. Engine 0.170 brings verify reports with the real window size and the loading time.

## 0.093 (2026-12-07)
- **Wild animals live in the land** (Arnd: wild animals need combat behaviour, birds too, insects for ambience). Red deer (a stag and his hinds), wild boar, foxes, rabbits and pheasants graze, wander and lie down in groups at wood edges and on meadows, dealt round the player from `data/wildlife.json` (a group per cell, by kind, region and habitat). Deer, foxes, rabbits and pheasants watch you come, then bolt; a boar fights back once attacked and goes back to its group when calm. Anything killed falls: deer and boar play their death, rabbits and pheasants topple. Each is a real fight unit (bestiary `red_deer_stag`, `red_deer_hind`, `red_fox`, `wild_rabbit`, `pheasant`, `razorback_boar`; families `game` and `small_game` drop hides and pelts, no coin). Tab finds foes before game.
- **Small life** (Engine 0.164 critters): butterflies over the meadows by day, songbird flocks that lift off when you come near or a blow lands, fireflies low over the grass at dusk, moths at night; where they live comes from the land (woods, wood edges, meadows, water, towns, roads).
- The animals are WildMesh3D library models (licensed for Arnd's games, `assets/wildmesh3d/LICENSE.md`), converted by `tools/animals/convert.mjs`; the hinds wear the stag's red coat (new `textureFrom`), the library's hind is a spotted fallow deer.
- Engine pinned at 0.169 (critters came in 0.164).
- `SOLVANE_WILD=<kind>[:n]` starts near the nearest group of that kind and shoots it from 24 m. Shots in `calibration/wildlife/shots/`; Nightstar held 93 fps at Full HD with the deer about.

## 0.092 (2026-12-07)
- **Verify runs wait for the world to load.** Since the loading tunnel got its own thread (0.087), a verify run on a fast GPU could spend all its frames inside the tunnel and pass on an empty world. Engine 0.169 counts a run's frames only once the loading screen is gone, and fails the run if the screen stays up longer than `ENGINE_VERIFY_LOADING_S` (600 s by default).
- `tools/verify.py` takes the window size from `--width`/`--height` first, then `ENGINE_WIDTH`/`ENGINE_HEIGHT`, then 1280x720, and prints the size it uses.
- Engine pinned at 0.169.

## 0.091 (2026-12-07)
- **The land through a portal looks like the land you stand on**: the far side was plain, flat-lit ground. Now its roads and fields are painted (Engine 0.163), its meadow grows grass (Engine 0.165) and the sun casts shadows there (Engine 0.168), so the Way-Spire's meadow seen through the doorway matches the meadow you step out onto.
- Engine pinned at 0.168.

## 0.090 (2026-12-07)
- **Real sheep and pigs** (Arnd: no placeholder looks): the farm sheep (a hornless lowland ewe) and pig (a ginger, black-spotted sow) are made with the creature pipeline (AssetGenerator `creature_farm_sheep`, `creature_farm_pig`, with walk, graze, lie down, lying and get up) and replace the bighorn and the boar that stood in for them. They live in `game/assets/creatures`.
- **Every herd wears mixed coats**: white, brown and black sheep; ginger, pink and black pigs (AssetGenerator's recolour); black-and-white, brown-and-white and red cows and calves, grey, bay and chestnut horses, brown, white and black goats, brown, white and black hens (the library models recoloured with the same rules by `tools/animals/coats.py`). `data/animals.json` gives each stock its `coats` and the share of a herd that wears each.
- Brighter cows: the white of their coats was a dull grey-brown.
- Engine 0.162: paddock herds gather along their trough, paddocks are worn bare inside the gate and scuffed where the stock stands, and a herd starts as a group instead of scattered over its pasture. Sheep keep closer together.
- `SOLVANE_HERD=<stock>[:<n>]` (sheep, swine, cattle, ...) shows the nearest herd of that stock from close by.
- Engine pinned at 0.162.

## 0.089 (2026-12-07)
- **The portal rims move like magic** (Arnd: "Please make the outer decoration animate magically."). A wizard's doorway: light runs round the rim in crests, the inner edge shivers, the two lattice bands turn against each other and breathe in and out, the crystal shards orbit at their own speeds, bob and flare with comet tails behind them, small runes kindle round the rim, grow, turn and fade, and sparks spiral off it. A druid's doorway: slow waves of light round its vein, sap pulses rising up the roots out of the ground into the rim, and star motes drifting and twinkling round it. All in `game/src/portals.rs` (`rim_lines`), colours and speeds from `data/looks/portals.json`.

## 0.088 (2026-12-07)
- **Bigger houses in every town** (Arnd: "Nobody will complain about too big houses, but too small ones are always frustrating"). Engine 0.161 builds houses at game size: storeys 3.5 to 3.8 m (were 2.6 to 2.9), taprooms higher, the ruler's hall 4.3 to 4.7 m, temples 7 to 8 m; footprints, plots and lanes about 25% wider; doors and windows grow with the storey. Walking into inns, shops and temples comes next (Engine already plans and draws the insides, `settlement::interior`).
- The map's `footprint_m` stays each town's radius, so a town now holds fewer, bigger houses; to keep the old number of houses its footprint would grow about 25%.
- Engine pinned at 0.161.

## 0.087 (2026-12-07)
- **The loading tunnel no longer stutters** (Arnd: "The tunnel stutters. I guess it and the game prep are on the same thread. That should not be so."). He was right: the tunnel was painted by the thread that loads the world, so it stood still whenever a loading step took longer than a frame, and for the whole of the second-long start of the game. It is now an Engine loading screen (Engine 0.160, `World::show_loading`): a thread of its own paints and presents it at the display's rate, however long the loading holds the game. It goes up when Begin is pressed and fades out over the world as before. Loading also takes bigger steps now (100 ms instead of 20), since they no longer cost the tunnel anything.
- Engine pinned at 0.160.

## 0.086 (2026-12-07)
- **Portal spells open real see-through doorways** (Arnd: "not a teleport like in EQ but a real see through portal"). Way-Spire Portal (wizard) and Star-Circle Portal (druid) ask where to go (a glass list of the nodes you have attuned), channel 4 s, then an oval doorway opens 3 m in front of the caster: you see the Way-Spire or Star-Circle through it, kilometres away, and walk through onto its meadow. It stays open 30 s; anyone can walk through (co-op guests get the same events). A wizard's doorway has a rim of woven ley light with crystal shards orbiting it; a druid's a rim of twisted roots grown from the ground with one bright vein; each has its own light and sound (Seed Audio), and a closing sound.
- **Attuning**: touching a Way-Spire or Star-Circle attunes it (saved with the character, `Kit.attuned`); the broken Sundered Coast spire fails every portal aimed at it. `data/world.json` travel channel is 4 s (was 6).
- **The four nodes stand in the world** (`data/world/veridia/map.json` places): the Way-Spires as white towers of cut blocks on round stepped plinths, iron bands, ley light up the corners, a glowing crystal over the top and fallen blocks round them; the Star-Circles as twelve standing stones round a carved star disc. The arrival doorway stands 40 m (spire) or 26 m (circle) in front of the node, facing it, so the landmark is framed in the portal. Looks are data: `data/looks/portals.json`.
- Engine 0.158 (in the 0.159 pin): while a portal is cast and while it stands open, its far end loads like a second camera, a few hundred metres round it (ground, trees, detail), so there is solid ground to walk onto.
- Rules: a new effect `portal` (`network`, `open_s`) for abilities; the host carries it out (`game/src/host_portal.rs`, events `PortalChannel`, `DoorOpened`, `DoorClosed`, `Attuned`, intent `Portal`). The doorway piece is general: a dungeon entrance is the same `Doorway` with no end time.
- `SOLVANE_DEMO=portal`: a level 40 wizard who has touched the West Way-Spire casts a portal to it and walks through (verify checks: the doorway opened, the player crossed, came out at the spire, stands on solid ground). Concepts and paint-over targets: project files `calibration/portals/`. Known gap (next Engine step): through the portal the far meadow has no grass, ground paint or sun shadows yet; standing there it has.

## 0.085 (2026-12-07)
- **Farm animals round the towns** (Arnd: "a good time to plant farm animals"): every town now keeps livestock where its farmland has room for it: cattle and calves, horses and donkeys in fenced paddocks, sheep and goats on pasture, swine, hens with a rooster, geese and ducks in farm yards, a farm dog. They graze, wander, walk to water, stand about and lie down to rest and get up again, keep to their pens and stay together (Engine 0.159 `herd`, `settlement::livestock`). Oakhaven has 16 herds, 80 animals.
- The animals are WildMesh3D library models (licensed for Arnd's projects), converted for Engine by `tools/animals/` and shipped in `assets/wildmesh3d/` with their licence note; which clips and speeds each kind uses is data (`data/animals.json`). A missing model stops the game at start with the file named, like the other assets. The static yard hens of the town dressing are switched off where real hens walk.
- `SOLVANE_HERD=<n>` shows the n-th nearest herd (for shots). Concepts, shot and paint-over with its work list in `calibration/farm_animals/`.
- Engine pinned at 0.159.

## 0.084 (2026-12-07)
- **Gnolls run at you again** (Arnd: "it moved to me at a snail's pace, stuttering and not playing any animation"). Every frame the game wrote a mob's body place back into the fight, wiping the fight's step forward at each 20 Hz tick, so a chasing mob moved one frame in three (a third of its speed) and its animation flipped between idle and run. The fight now keeps its lead and only takes the body's ground height; the body's whole place goes back only where it walks round a wall. Test `a_chasing_gnoll_runs_smoothly_at_frame_rate` (60 fps frames, 20 Hz ticks) failed before at 1.7 m/s and passes now; in a full fight the scout runs at 5 m/s every frame with its run clip.

## 0.083 (2026-12-07)
- **A loading view** (Arnd): entering the world no longer shows a blank screen. A tunnel of pale moon-glass and bronze rings with golden runes turns slowly toward a light while the world loads, with the character's name and a progress line, and fades away over the world once the ground is there (`game/src/loading.rs`; concept and paint-over in `calibration/loading/`).
- To keep it moving, loading is spread over frames: the trees, rocks, textures and bridges are made on a background thread, the area's pieces go in a group at a time (`land::LandLoader`), and the ground around the start streams in slices. Before, all of it ran in a single frame.

## 0.082 (2026-12-07)
- **See the time and skip to night** (Arnd: "Still no night", with an old and a new character): every character shares one world clock, so a world that was in its morning stays in its day for up to half an hour of play, and the sun moves only about 4° a minute. The time of day is now in the top right corner (`Day 3, 21:40`), and **F8** moves the clock one hour on (`SkyClock::hour_later`, which goes through dawn, dusk and midnight at each phase's own pace). Seven presses from midday reach the night.
- **The clouds drift visibly**: Suncoast's wind is 38 m/s (`light.json` `cloud_shapes.wind_mps` [36, 11], was 17), so a cloud crosses the sky in a few minutes. Engine 0.157 also stops the cloud pattern from jumping every few minutes (the wind's drift wrapped at one cloud size while the wide weather pattern repeats far less often).
- Engine pinned at 0.157.

## 0.081 (2026-12-07)
- **Farmland round the towns, and their streets on the ground** (Engine 0.156): every town on the map now has its fields, meadows and farmsteads round it (strips of wheat, barley, beans and fallow with grass balks, ploughed furrows, fenced paddocks, haystacks, farmhouses with barns and stables). The town's streets, yards and fields are painted into the streamed ground: cobbles and gravel in the road texture, yards, tracks and ploughed land in trodden earth, ruts in mud (two new ground layers, `trodden_earth` and `mud`), standing grain as golden field with stalks near the eye, hay meadows left long. Wild trees and rocks keep off the farmland. One plan per town (`towns::MapTowns`, planned on first need) feeds both the ground and the drawing.
- Older town walls (Engine 0.156): moss, lichen and stains on wall stone, broken and missing merlons, weathered and leaning palisade logs with broken tips, weeds along the foot and round the towers, fallen blocks outside stone walls.
- Engine pinned at 0.156.

## 0.080 (2026-12-07)
- `SOLVANE_CLOCK` and `SOLVANE_VIEW` refuse a value they cannot read (an error naming the setting) instead of quietly running the real day or the usual camera (Arnd's rule: no silent fallbacks).

## 0.079 (2026-12-07)
- **The day runs, and night comes** (Arnd: "Any reason to not do night now?"): the world clock from the bible (72 real minutes a day, `data/world.json` `clock`) now moves the sky. A new world starts at 16:24 and a saved one goes on where it was (the save's `clock_s`); the sun sets about 2 minutes in, blue hour follows, and after 10 minutes it is night for 20 minutes, then dawn. Each clock phase names the sky's hours it runs through (`hours`: dawn 5.4–7, day 7–17, dusk 17–18.6, night 18.6–5.4), so the short dawn and dusk move the sun faster. `solvane_rules::world::WorldFile::hour_of` / `world_s_at`; `game::sky_clock::SkyClock`. The clock stops with the game (a solo pause stops it).
- **Vespera and the Pale Crown** in the sky (world bible 01 §2.1, 05 §2.1; `light.json` `moons`): Vespera, the whole pearl-gold moon, and the Pale Crown, Orelis's cracked silver-ivory core with a band of its debris (shards, boulders near the core, fine dust) arching overhead from horizon to horizon. Night 0 sees the Crown rise in the east-south-east as the night begins. Their `shine` draws them bright in the sky without lighting the land like day (Engine 0.155 `MoonSpec::shine`).
- **A dark night** (paint-over targets in `calibration/night`): the region's grade has a `night` part (`light.json` `grade.night`: 2.6 stops darker, half the colour, moonlight blue in the darks and lights) blended in as the sun goes down, and the eye opens up at most 0.75 stops at full night instead of 3, so the night stays dark: pale road slabs and grass tips catch the moonlight, the rest falls towards black under a navy sky with stars. Engine 0.155 also stops cloud shadows from taking the moonlight a second time.
- Engine 0.150 works out the atmosphere's new sky on a background thread, so the moving sun costs no frame time (it was 20–40 ms once a second).
- For shots: `SOLVANE_CLOCK=stop` holds the sky, `SOLVANE_CLOCK=60` runs a day in 72 seconds, `SOLVANE_HOUR=22` starts at that hour, `SOLVANE_VIEW=turn,pitch` holds the camera turned and tilted; the verify report says where the moons stand (`moon_0`, `moon_1`). Work list in `calibration/night/README.md` (night sky still a little bright against the land, clouds at night, blue hour's copper rim, lamps).

## 0.078 (2026-12-07)
- **Towns are drawn in the game** (`towns::NearTowns`): when the player comes within 900 m of a settlement on the map (outside the hand-made patch), the town is planned from its map place (`town_site`, with the continent's own height and water) and spawned whole by Engine: houses, streets, stalls, its wall or palisade with open gates, smoke from every third chimney, and fire, smoke and light on the palisade's beacon towers. One town per frame, each once. The `continent` calibration flyover draws them too and reports `towns_drawn`.
- `SOLVANE_START=<town>` now starts on the road just outside the town, facing its gate (it used to start in the market, among the stalls).

## 0.077 (2026-12-07)
- **No stand-ins, ever** (Arnd): the game no longer falls back to a stand-in body, to Lorenzo, or quietly skips a garment or hair piece it cannot load. At start it checks every file it needs (the player, all 20 people bases with their hair and garments, every garment of every armour tier, the clip library) and, if any is missing, stops with one error that lists them all. Later loads fail loudly too and name the file.
- **The game ships its licensed assets** (`assets/`, see `systems/ASSETS.md`): the Epic MetaHuman player, the ten peoples' bodies (woman and man), their hair and fitted garments (`assets/metahuman/`, marked with the MetaHuman licence), so a checkout or `start.bat` has everything; PrivateAssets is no longer needed to play. The first update downloads about 1.7 GB.
- **Mixamo clips, encrypted**: Adobe's terms forbid handing the clips out as files, so they ship as one encrypted file (`assets/mixamo/clips.pack`, ChaCha20-Poly1305) that the game opens in memory while loading; they are never on disk in the open. `pack_clips` (an example of the game crate) rebuilds it from the PrivateAssets library, byte for byte the same for the same clips.
- CI checks out everything except the people bases (the tests load the player, its garments and the clip pack, which are now always there).

## 0.076 (2026-12-07)
- **Engraved brass on the HUD** (Engine 0.154, from the HUD's paint-over target): rivets, scrolls and leaves round every portrait, the target portrait and the bags button; two armillary bands turn slowly round the player's portrait under a small crown; the target astrolabe has a star chart under its glass (tropics, ecliptic, twinkling constellations); leaves over each ability socket and capped ends with moon-glass beads on the arc. No game change: the skin's new `shape.filigree` and `shape.star_chart` come from Engine's moon-glass skin. Before/after: project files `ui-theme/game/engine-polish-before-after.jpg`.

## 0.075 (2026-12-07)
- **Levelling**: kills give experience (shared by the party within 100 m, conned from its highest member, grey mobs give none), and so does the first visit to each named place (a landmark, a spot, a point of interest; each pays once per character). A level-up rebuilds the character at the new level (more health, mana and attributes from the class curves), fills health and mana, and puts the abilities of that level on the ability bar. Dying adds Ashen XP debt (10% of the level, at most one level; half of every gain pays it off); you never lose a level. The one place XP changes is `rules/src/progress.rs`; quests will call `Host::grant_xp`.
- **Faster pace** (Arnd: "a lot faster than EQ", about 25 hours from 1 to 60): `kills_per_level` is 0.35 of the first pass. Level 1 to 2 is about 4 even-con kills, 10 to 11 about 18, the alpha's 1 to 16 about 2 to 3 hours. Quest and discovery rewards scaled with it.
- **On screen**: an experience bar with ten notches under the ability arc (hover for the numbers and the debt; "Ashen debt" beside it while you owe), "Level 12 / You learned Lay on Hands" across the screen, log lines for every gain, and the level-up moment: a column of warm light, a rune seal turning at your feet, a ring running out over the ground, sparks and a chime (`data/fx.json` moments, `game/assets/fx/level_up.json`, made against a paint-over in `calibration/level_up/`).
- Saves keep XP, the debt and the places found (`debt` and `discovered` default for older saves).
- `SOLVANE_XP_RATE=70` multiplies every gain, to see level-ups at once (a test knob, not a setting).

## 0.074 (2026-12-07)
- **Make a character and keep it** (alpha M5): the game opens on a character list and a creation screen on the moon-glass skin, around the character standing on a bronze dais with glowing runes in a misty night showroom. Pick one of the ten peoples (painted crests), woman or man, a calling (14 painted sigils; only those your people may follow are lit), a deity, then height, face, skin tone, hair and hair colour, and a name; Random face and Surprise me roll a new one. New characters start at level 10 with their class kit (`character.json` `start`).
- **Saves**: one file per character (things, level, place, standing, look) and one per world (dead mobs stay dead, the world clock), in your user folder (`SOLVANE_SAVES` overrides). Versioned with forward migration, written safely (temp file and rename) with three backups. Escape with nothing targeted opens the game menu: Resume, Save, Save and quit to menu, Save and quit game; a solo game pauses under it. Autosave every two minutes when nobody is fighting. See `systems/SAVES.md`.
- Looks: Actors bakes one base per people and body (all 20 exist; they live in PrivateAssets `metahuman/solvane/peoples/`); the game mixes face sliders (live morph weights), height, hair, skin and hair colours from each people's own palette, and dresses the figure in the base outfit. A people whose base is missing on a machine falls back to the Actors stand-in at the chosen height. The HUD shows the people's portrait for a made character.
- Engine 0.152: menu widgets on the UI skin (buttons, sliders, choices, swatches, text field, medallions, cards), `set_escape_quits(false)` so Escape no longer closes the game, glTF files with empty morph data load, and despawning a custom-material mesh no longer crashes.
- The continent's map folder is found on Linux too (the map names it "Veridia", the folder is `veridia`).
- References: `calibration/front_end/` (concept views, crests and sigils prompts, paint-over of the creation screen and its work list).

## 0.073 (2026-12-07)
- **Towns from the world map** (`game/src/towns.rs`): every settlement place of `data/world/veridia/map.json` becomes an Engine `TownSite`: its size name an Engine size, its footprint the town's radius, its culture how its people build (human, halfling, coastal, frontier, dwarf, elf), its gates facing the map's roads (`road_dirs`: where each road line crosses the footprint), its `wall` a stone wall or a palisade, its `districts` quarters of other peoples, its `harbour` the shore. Cultures Engine does not build as towns yet (orc fortress, orc camp, camp, ruin) give no site. A fast test checks every town of a known people gets a site with its roads (Oakhaven: frontier, palisade; Valenport: stone wall, quarters, harbour); a slow one plans them all.
- Engine pinned at 0.149 (town walls: stone and palisade, `Culture::frontier`).

## 0.072 (2026-12-07)
- **Veridia is walkable land** (world plan W1): `solvane_areas::continent::Continent` turns `data/world/veridia/map.json` into the ground of the whole continent: the regions' heights blended into each other over about 300 m, the Pineward crest and other ridges, the coast falling to a shelving sea floor (sea cliffs where a region has them, now also the Pineward's north coast), river valleys whose water only ever runs downhill, lakes with a bed and a lip so they hold, flat pads under every town and camp, roads graded to their class (causeway 8%, road 12%, track 18%) and level across, and river channels cut last, so roads cross on stone bridges or through shallow fords. The Suncoast patch is set in unchanged and the land eases into it. Baked in about half a second.
- The game and the land code draw it: Engine's sea, lakes and rivers (springs at the river sources), a placeholder look per region (`look` in map.json: green, dry, wild grass, trees and which kind, rocks) until the regions get their biome recipes, scattered forests, groves, shrubs and rocks streamed per tile, and the bridges streamed with their tiles. `SOLVANE_START=<place>` starts the game at any place on the map (`valenport`, `grom_vash`, ...).
- New calibration scene `continent`: flies the roads from Valenport to Grom-Vash and logs every frame's time per region (`target/continent/frames.csv`) for the 30 fps floor on NIGHTSTAR; `tour` for shots along the way.
- Map fixes so the land agrees with the map: lake levels are now what their land allows (Mirrormere 312 m on the Pineward heights, the Mill-Pond 53.5 m, Way-Spire Mere 12.4 m); the Pineward Track runs down the mere's west shore without crossing the Valen, and a short earthen causeway leads over the mere to the West Way-Spire's island; the Mirrorfalls rise a little inland.
- Fast tests (`areas/tests/continent.rs`, 32 m bake, under a second): lakes sit in their land and hold their water, rivers run downhill and hold water, roads keep their grades and stay dry, bridges are over their rivers, the patch is set in without a step, weights add up, every place is dry, and the roads lead from Valenport to Grom-Vash.

## 0.071 (2026-12-07)
- **The moon-glass HUD in the game** (alpha M3): the whole play screen is drawn on Engine's `UiSkin` (brass orrery rings holding cracked moon-glass, as in the mock Arnd chose). New: the armillary compass with the places ahead (a place's name and distance near the middle; marks only while a target hangs under it), party frames with portraits for every other player (click one to target them), the target astrolabe's arm swings as Tab moves along the foes, a bags button bottom right, the place name on arrival and refusals on the skin. The combat log is always there (systems/ENDGAME_UI.md). The old egui compass (`hud.rs`) is gone.
- **Painted portraits** (Meta Muse, prompts in `game/ui/README.md`): the Actors-made player (from a face close-up in the game, `SOLVANE_SHOT=face`), one for each of the ten peoples (party frames, players as targets, `combat_hud::portrait_for` for character creation) and one for each Redjaw model (scout, ashpelt, pup, bone cackler) on the target frame. The HUD no longer shows the mock's Ysolde for the player.
- `SOLVANE_DEMO=hud`: three companions join and three Redjaws stand ahead; the player tabs along them and fights. Checks: party frames, a Redjaw targeted, the arm swung, combat. The report has `hud_cpu_ms_avg` (3.4 ms on the cloud's 4-core software renderer).
- Engine 0.146 (PR 206, in the pinned Engine): a label fading in a translucent colour no longer leaves a dark ghost of its outline.

## 0.070 (2026-12-07)
- **Town walls, Valenport's quarters and harbour on the map**, for the settlements loader (agreed with the town-planner work): a place may carry `wall` (palisade or stone, height, tower spacing), `districts` (quarters of other peoples as wedges round the centre) and `harbour` (a shore point and the way out to sea). Valenport gets a stone wall, a dwarf quarter to the north-east, an elf quarter to the south-west and its harbour at the Valen mouth facing north-west; Oakhaven a palisade; Grom-Vash a stone wall. The map tests check that walls are palisade or stone and that a harbour lies on the shore inside its town and faces the sea. The world map tool draws them in its footprints layer.

## 0.069 (2026-12-07)
- **The clouds drift** (Arnd: "clouds are not moving yet"): over the Suncoast a fresh sea breeze from the west (16 m/s east, 5 m/s south at the cloud bases) carries the clouds, so their shadows visibly sweep across the downs and the sun comes and goes. Data: light.json `cloud_shapes.wind_mps` (Engine's `VolumetricClouds::wind`; without it Engine's gentle default, about 6 m/s).

## 0.068 (2026-12-07)
- **Real roots for the root spell** (Engine 0.148 `roots` effect layer): when something is rooted, gnarled roots burst out of the ground round it, overshoot, coil up its body and hold it, with broken root stumps round it, dirt clods, dust, cracked ground, a soft green sap light and rising sparks; they sink back into the soil when the root ends (`game/assets/fx/aura_root.json`, made against `vfx/concepts/root.webp`).
- **Damage and healing over time show each tick**: a short pulse on the body every time a DoT or HoT ticks, by damage type: embers and char for fire, rime for cold, violet veins and ash for shadow and disease, green veins and dripping venom for poison and nature, blood spatter for bleeds, a violet flare for arcane, psychic, astral, lightning and spirit, gold motes for radiant and heals. Each has a quiet sound (one new: `sounds/tick_bleed.mp3`, Seed Audio). Data: `data/fx.json` `ticks`.

## 0.067 (2026-12-07)
- **Clouds that cover the sun** (Engine 0.147): the volumetric clouds now cast shadows. A cloud passing in front of the sun dims the sunlight on the land, softens the wall and tree shadows under thin cloud, and its shadow drifts across the hills with the wind, so a sunny valley next to a shaded one is common. The sun disc and its glare hide behind cloud, the air below a cloud darkens a little (light shafts show where the sun stands behind broken cloud), and haze and ground mist lose their sunlit glow in cloud shade. No data change: light.json's clouds cast shadows at full strength by default (`VolumetricClouds::shadows`, 0..1). To compare, start with `ENGINE_CLOUD_SHADOWS=0`. References and shots: `calibration/cloud_shadows/` (concept views, two paint-overs, before/after).

## 0.066 (2026-12-07)
- **Veridia's map as data** (world plan W0, Arnd's OK 2026-12-07): `data/world/veridia/map.json` holds the coast, the ten regions (bestiary zone ids and levels, outlines, biome, base height and relief), five ridges, four rivers, eleven lakes (Mirrormere, Way-Spire Mere, two oxbows, Brambleford's Mill-Pond, fen meres and the Drowning Sink, the Caravan Pool, the Cinder Pool), eleven roads with every bridge, and 42 places, ten of them placed from the region maps (Sea-Cliff Roosts, Briar-Hollow Thicket, Ash-Well Cisterns, Hyena Gulch, Red-Scrub Flats, Drowned Causeway, Pyre-Fields, Siren's Arch, the Silver Sovereign wreck, the Tidal Causeway). The Valen now meets the King's Causeway at the Three-Arches Toll Bridge, with Wayfarer's Rest on the far bank, as the Amber region map shows; the lower Valen is the border between Brambleford Vale and the Suncoast Downs.
- `solvane_areas::world::WorldMap` loads it and lists what is wrong with it; `areas/tests/world.rs` holds every push to the rules in `data/world/README.md` (places on land in their region, no overlapping footprints, rivers that end somewhere, a bridge or ford at every crossing, every settlement on one road network, regions = bestiary zones, the Suncoast patch on Suncoast land).
- `tools/world_map.py` draws the map with layers to switch.
- Frame words fixed: the Suncoast patch, `encounters.json` and the aqueduct notes said "z north"; Engine's +z is south. No coordinate moved: the aqueduct and the Redjaw camps lie south of the road, towards the sea.

## 0.065 (2026-12-07)
- **Moss and grass on the aqueduct's ledges and deck** (Engine 0.145 `LedgeGrowth`, from the aqueduct paint-overs): moss cushions creep over the lips of the impost ledges and hang a little down their faces; the deck's top grows grass and weeds along both edges, a ragged fringe against the sky that still shows from the side view (broad blades far off). Everything is rooted on the stone itself, so nothing stands over a fallen block. Data: parts.json `"ledge"` (share of each edge grown; cornice 0.75, channel 0.9) and `"ledge_depth"` (cornice 0.275 m, the ledge round its pier); `land.rs` `masonry_ledge`. Compare: `calibration/aqueduct/shots/ledge1-compare.jpg`.

## 0.064 (2026-12-07)
- **Three attributes instead of six** (Arnd): Strength (health, attack power with every weapon), Dexterity (dodge, parry, weapon and spell crit, attack power with a bow, two weapons or fists, a little attack and cast speed, longer Mez and Charm) and Resonance (mana, spell power, magic avoidance: resistance on all channels and against Mez, Fear, Charm and Silence). Each class follows a profile (`caster`, `hybrid`, `melee`) that pools the points into what it uses, so every attribute is worth something to every class: a caster's STR is mostly health, a fighter's RES all magic avoidance (×3). Data: `combat.json` `attributes` (effects, profiles), class `attribute_profile`, `attributes`, `attribute_growth`, `gear_weights`; items, affixes, seeded items and races moved to `str`/`dex`/`res`. `Rules::class_attr_rates` is the one place points become stats; buffs on an attribute use the same rates in a fight. Every class's health, attack power, spell power and mana stayed within about 10% of before; every balance pin passes.
- **Skills are fixed by class** (Arnd): each class has a 0–1 value per skill and it is just a multiplier. Weapon skills (by weapon kind) on the weapon hit, Spellcraft on the spell-power part of spells, utilities (First Aid, Safe Fall, Pick Locks, Tracking, Sneak) on what they do. No skill-ups, no magic schools, no Defense skill. Humans: +0.02 to every skill their class has (replaces +5% skill-up rate); in the simulator that is a 1–3% damage edge, about what the other peoples' attribute points give.
- **No carrying capacity** (Arnd): encumbrance is gone from the rules (`economy.json`) and the inventory screen; the Giantkin perk lost its +50% carry.
- Item tooltips say what an attribute gives your class ("for you: +150 health, +8 attack power") and show your skill with a weapon below 1. The character sheet lists Strength, Dexterity and Resonance. Gear cast speed (`spell_haste_pct`) now counts.
- Diplomacy (Enchanter Alliance, Bard song) gives a flat +300 standing; it no longer reads WIL. Heroic Over-Power pin moved to a Lv 59 dragon (a warrior's Resonance now resists dragon fire, so Lv 58 was too close to 100%).
- Bible chapter 06 §1.3, chapter 02, `systems/COMBAT.md`, `PROGRESSION.md`, `WORLD.md`, `SOCIETY.md` updated.

## 0.063 (2026-12-07)
- **Ivy lies on the aqueduct's stone** (Engine 0.143): seen from an angle, the ivy on a pier's next face stood out as a green strip with sky behind it (Arnd's report). Its leaves now stay within 2 cm of the stone, tilt out only a little and never reach past a face's corner, near and far (`land.rs` ivy lift 0.03 -> 0.02, under the blocks' 1.8 cm relief). Before and after: `calibration/aqueduct/shots/ivy-hugs-before-after.jpg`.
- Engine 0.143 also brings 0.140 to 0.142 (harbour life, local fog), not used here yet.

## 0.062 (2026-12-07)
- **The player blinks and winces** (Engine 0.139 loads a glTF's named morph targets): the Actors-made player blinks every 2 to 6 seconds, now and then twice, and screws up the face when hit, harder the bigger the blow (`game/src/face.rs`; the export's faces are blink, mouthOpen, smile, laugh, sad, angry, surprise, fear, disgust, pain, shout). Lorenzo has no faces and stays as he was.
- **The world goes soft behind the inventory screen** (Engine 0.138 depth of field): the player stays sharp, the land behind and anything between camera and player blur, as in the screen's paint-over target.
- Engine 0.139 (also brings 0.137 spell effects pass and 0.138 depth of field and motion blur, both off unless set).

## 0.061 (2026-12-07)
- **Fighters look at each other** (Engine 0.132 look-at): every living fighter with a living target turns its head, neck and a little of its upper spine toward the target's face, within what a neck can turn, and eases back when the target dies or is dropped. Player and gnolls both do it (`bodies::look_at_targets`; skeletons without a head joint are skipped). A full fight passes every check, with both fighters looking.
- Engine 0.136: held weapons and other moving meshes get TAA motion vectors (no smearing during swings), blend spaces in the anim graph (not used yet).

## 0.060 (2026-12-07)
- **Grass, clover and moss in the Concord road's joints** (Engine 0.133 `GroundLayers::with_joints`): short grass and clover root between the flags, and moss and dark earth fill the joints in patches, so the road reads as old and unmended. Data: `"joints": 0.75` on the biome's road paint set (`PaintSet.joints`, 0..1). Shots: `calibration/game/shots/joints1-close.png`, `joints1-f80.png`.
- **Room for town ground**: Engine 0.129 paints up to 16 ground texture sets (was 8), and Engine 0.135 lays town surfaces from a town plan (cobbles, gravel lanes, rutted earth roads, trodden earth by doors and wells, level pads under houses). New texture sets for it: `trodden_earth`, `gravel`, `cobbles` (calibration/assets/textures).
- Engine pin 0.135 (bcd7a86).

## 0.059 (2026-12-07)
- **Heal, rot and mez closer to their reference pictures** (project files `vfx/concepts/`). The heal is a narrow, bright golden updraft instead of a muddy column; the rot aura (damage over time) shows strong veins under the skin and more ash; the mez crystal cage is 1.75 times bigger, round the head. Same files as Engine 0.135's `spell_fx` example.

## 0.058 (2026-12-07)
- **Glowing spell bolts read as light, not smoke.** In a verify run of the real fight, Flash of Dawn's trail and impact looked like a dirty grey puff with dark specks (the coloured part was an absorbing mist). The six element bolts (radiant, arcane, psychic, astral, nature, poison) now draw that part as soft emitting glow: a golden comet with light on the ground, a bright burst on the body. Checked in Engine's effects lab, side and target views.

## 0.057 (2026-12-07)
- **Items in the game (alpha M2, first pass).** What you wear is now real items, and kills drop things you can pick up and wear.
  - Rules: `Inventory::apply(ItemOp)` owns the paper doll (19 places), the satchel, bags and coin: move, split, equip, take off, loot, buy, sell, destroy, repair, death wear. Every refusal has a message (no room, wrong slot, needs level, two-hander and shield, ...). The character sheet comes from the worn items (`Rules::worn_gear`, `player_sheet_with`); a test pins it to the modelled kit (attributes within 8 %, armour 10 %, weapon damage 6 %). The combat simulator's output is unchanged.
  - The game: players start dressed in an uncommon kit for their class and level. A kill rolls the loot roller: coin straight into the purse, gear and trophies ("Gnoll Fang") wait on the corpse for 2 minutes. Equipping rebuilds the fighter's sheet mid-fight.
  - Weapons and shields in the hands from what is worn (AssetGenerator models placed by Actors' grip maths on the hand bones).
  - The inventory screen (I or B) in the moon-glass skin: worn things on the orrery's hex slots around the live player (the camera turns to face you), bags as glass cells, the character sheet, tooltips that compare with what you wear, ▲ on upgrades, drag and drop. The loot window opens beside a corpse: click a thing or "Take all".
  - `SOLVANE_DEMO=items`: a short demo for verify runs (kill a gnoll, loot it, wear the upgrade, open the screen) with checks "the kill's loot went into the bags", "equipping changed the character sheet", "a weapon is in the hand". Reference: `calibration/inventory/`.
  - Carrying: base 90 stone (was 60): the plate starting kit alone encumbered a level 10 paladin.
  - Armour on the body: the player is now the Actors-made MetaHuman (Lorenzo stays as the fallback), wearing Actors garments for each worn armour slot (Engine 0.122 outfits, `game/src/outfit.rs`): tinted by tier the way Actors recolours them (texture brightness times the tier colour), skin under a garment hidden, a tunic, hose and boots where nothing is worn.
  - Engine 0.122 outfits and 0.125 (glTF parts sharing one vertex buffer load compact); pinned at 0.126 like main.

## 0.056 (2026-12-07)
- Combat clips fit the armour-ready player model too (`SOLVANE_CHARACTER=actors-player.glb`, the Actors-exported MetaHuman with garments; lorenzo.glb stays the default until equipping switches over). Its hands have metacarpal joints, so the clip bake now aims a hand at its middle metacarpal where there is one, else at the middle finger. A full fight with the new model passes every check.

## 0.055 (2026-12-07)
- **Lamp shadows right again** (Engine 0.126): since Engine 0.118 lamp shadows were drawn from the wrong shadow layer; the pin moves to 0.126, which fixes it.

## 0.054 (2026-12-07)
- **Clover in the sward** (Engine 0.123): in patches of the grazed turf some blades are clover, dark trefoil leaves lying open under the grass. Shot: `calibration/game/shots/clover1-close.png`.
- **A crumbling deck on the Broken Aqueduct** (Engine 0.124 `Masonry::ruin`): `"ruin": 0.4` on the channel part drops top blocks, so the skyline is ragged. Fallen blocks now show as recesses in shade, not black windows. Shot: `calibration/aqueduct/shots/ruin1-side.png`.
- Data: `PartDef.ruin` (0..1) for masonry parts.

## 0.053 (2026-12-07)
- **Swings no longer slide while running.** Engine animation layers (0.115, pinned since 0.052 at 0.118): sword swings and ability clips play on an upper-body layer over the stance, so a moving player keeps running with the legs while the arms swing or cast; standing still the whole body takes the clip (footwork), eased in between below 0.6 m/s. Flinches are additive (60 %) over any stance, so a heavy blow now shows while moving too. Death stops both layers. The fight's one-shot states (`swing_N`, `ab_<id>`, `flinch_N`) are now graph overlays with the same trigger names.

## 0.052 (2026-12-07)
- **A grazed sward on the downs.** The open grass is now low and dense (0.24 m, was 0.45), so the land reads as sheep-cropped downland. Long grass and wildflowers stay where the ground is wild: road verges, field strips and banks. Shots: `calibration/game/shots/sward1-*.png`.
- Engine 0.118: sun shadows near and far (a far cascade to 1.5 km on High, so the aqueduct and big trees cast long shadows across the downs; contact shadows under small things).

## 0.051 (2026-12-07)
- **Far trees keep their shape** (Engine 0.117; Arnd: "from afar they all look spherical but that changes when I get closer"). A tree's far level is now a few hulls wrapped round clumps of its own leaf tufts instead of one smooth ball, so oaks stay lumpy with sky between the limbs, cypresses stay spindles, and the outline no longer changes as you walk up. Before/after: project files `calibration/trees/`.

## 0.050 (2026-12-07)
- **Ivy on the Broken Aqueduct** (Engine 0.116 `IvyGrowth`). Strands hang from the arch rings and the deck's edges, and mats climb some pier faces from the ground. The leaves are glossy evergreen sprigs that sway and cast shadows like the trees. Data: `"ivy": [climb, hang]` on a masonry part in `parts.json` is the chance that each face is climbed and each edge or ring is hung (pier 0.45 climb, arch 0.45 hang, channel 0.35 hang). Shots: `calibration/aqueduct/shots/ivy1-*.png`.
- Pier feet: softer bare ground round the fallen blocks.
- Engine 0.116 (also brings 0.114 settlements and 0.115 animation layers).

## 0.049 (2026-12-07)
- **Spell effects in the fight** (Arnd: "aim much higher", Hollywood-grade effects whose size follows the spell's power, with sound). Every spell now shows an effect from Engine 0.112's spell effects: a cast in the hand, a bolt that flies, an impact on the body, and sounds made with Seed Audio. Statuses show on the body for as long as they last: mez lattices, a stun star over the head, dread veins, root rings, rot mist, frost for snares, holy light for heals over time, a ward for shields.
  - `data/fx.json` (new) says which effect each spell and status shows: by ability, else heal, else damage type, else hex; statuses by id, then tag. Power grows with the ability's unlock level (1 at level 1, 4 at level 60).
  - `game/assets/fx/`: 21 effect files and 14 sounds (prompts in `sounds/README.md`).
  - `fx::SpellFx` plays them from the staged combat events (cast bars start the cast, interrupts fizzle it, `StatusOn`/`StatusOff` start and end auras). A spell's hit now waits for its own bolt's flight (`SpellFx::travel_s`).
- Engine 0.112 brings the spell effects (ray-marched fire, smoke, mist and frost; looks that grow on bodies; glowing sigils and lightning).

## 0.048 (2026-12-07)
- Engine 0.113: motion vectors for animated characters, so TAA and the render-scale upscale no longer leave a running or swinging character jagged or smeared. Nothing changes in the game code. `ENGINE_MOTION_VECTORS=0` turns it off to compare.

## 0.047 (2026-12-06)
- **The Broken Aqueduct is built of real blocks** (Arnd: "the aqueduct stones are still flat textures with nothing on it"). Piers, arches, the channel, the cornices and fallen blocks now use Engine 0.111 masonry near by (within 140 m): every block its own solid with worn and chipped edges, a little proud or sunk, deep joints, interlocking corners, arch rings of voussoirs with a keystone. From afar they keep the flat `concord_ashlar` look. A part opts in with `"masonry": "<look>"` in `parts.json`.
  - New texture set `concord_face` (the face of one pale cream limestone block; the joints are geometry). Age on `concord_ashlar`: less lichen (0.35), more rain streaks (0.85).
  - Every standing pier has fallen blocks and broken pieces at its foot, on trodden ground with thinner grass (`Area::rubble`). Bushes root in the silted channel along the deck.
  - Shots and targets: `calibration/aqueduct/` (`shots/masonry1-compare.jpg`: before, now, paint-over). Still missing against the target: ivy, moss on the ledges, a crumbling top edge, bigger rubble heaps.
- Engine 0.111 (masonry_box, masonry_arch).

## 0.046 (2026-12-06)
- **Combat in the world** (alpha milestone M1, first pass). The Suncoast Downs have Redjaw gnolls: three camps north of the Valenport road (`data/encounters.json`, new), drawn with the rigged AssetGenerator gnolls (`data/looks/creatures.json`, `game/assets/creatures/`). The player is a level 10 paladin with the class's kit.
  - Rules: `Fight` works in 3D through a `Space` (distance and sight; the simulator keeps its line, and its output is byte-identical). Each unit has its own combat state; players are `controlled` (the fight never moves them or picks their abilities; auto-attack is a toggle); mobs notice by `ai.json` aggro radius, pull their camp, chase, leash home and respawn; hostile effects pull. An event stream (`FightEvent`: swings, hits, misses, casts, statuses, deaths) feeds the game.
  - Game: `Host` runs one fight; new intents Target, TabTarget, UseAbility, AutoAttack, StopCast, refused with a reason (out of range, can't see, not ready...). Hills block sight (`space.rs`). Mobs walk around field walls on a walk map (`nav.rs`).
  - Bodies: Mixamo combat clips from the private library are baked onto the MetaHuman at start (`clipbake`): a fighting stance, combat walk and run, backing up, five swings, ability clips from `data/looks/clips.json`, flinches, death and getting up. Gnolls idle, walk, run, attack and die; their names hang over them in their con colour.
  - Timing: the stage (`fx.rs`) shows each blow when it lands (the swing clip's blow, a spell's flight at 25 m/s), and `fx::on_event` is the seam for spell effects.
  - HUD: the moon-glass skin (Engine `UiSkin`, files in `game/ui/`): portrait with health and mana crescents and zeal pips (a painted Lorenzo), target astrolabe with con colour, cast bar and target of target, buffs and debuffs, the ability arc with cooldown frost and the art thread's icons, the cast bar, the combat log. Damage numbers stay off (`SOLVANE_NUMBERS=subtle` shows them).
  - Keys: Tab, 1..0, ` (auto-attack), Escape. The verify run's bot walks round the walls to the Redjaw lookout, pulls the scout with Flash of Dawn and kills it.
- Engine 0.110: foot IK no longer stands a foot on the player's own capsule (Arnd saw the idle with one leg lifted).

## 0.045 (2026-12-06)
- `start.bat` (Arnd): double-click to play the current main. It updates Solvane and PrivateAssets (`PRIVATE_ASSETS`, default next to the repo) from GitHub's main without touching uncommitted changes or local commits, builds `solvane` in release and starts it; on any problem the window stays open with the message. The work is in `tools/start.ps1`; `SOLVANE_NO_PULL=1` skips the update.

## 0.044 (2026-12-06)
- Slow suites never start on their own (Arnd): no push or path triggers, only by hand. AGENTS.md says so.

## 0.043 (2026-12-06)
- **Weapons, armour looks and icons for the alpha.**
  - `game/assets/items/`: 32 weapon kinds in tier I (Frontier Iron, Pinewood) and tier II (Veridian Steel, Heartwood), 64 .glb files built by AssetGenerator (`tools/weapons/kit.py` there) and lightened for the game by `tools/items/ship_weapons.py` (JPEG textures at 1024 px; Engine's glTF loader reads no WebP). Each carries the grip marks the hands hold it by: empty nodes `grip`, `grip2`, `tip`, `tip2`, `nock`, `strap`, `sheath`, +Y along the handle, +Z the leading edge, `extras.thickness` on grips. Bows have their string as a separate `string` node.
  - `data/looks/items.json`, read by `game::items_look::ItemLooks`: item base to weapon model (`held_model(base, tier)`, nearest built tier), armour weight and slot to Actors garments with tier I/II colours (`armour(weight, slot, tier)`), and the icon paths.
  - Icons: all 171 abilities at `game/ui/icons/abilities/<class>/<id>.webp` and all 91 item bases at `game/ui/icons/items/<base>.webp` (256 px, Meta Muse; weapons painted over studio renders of the models). Made by `tools/icons/make_icons.py` and `make_item_icons.py` from `abilities.json` and `items.json`.
  - Tests: every held base has a model and every armour piece garments; every ability and item base has an icon; weapon files have grips and load through Engine's loader (all of them in the slow suite).

## 0.042 (2026-12-06)
- **Barley at the start, gold from afar** (land pass 3). Engine pinned to 0.108.
  - Maps take hand-touch fields: `fields_at` lists points whose field cell is barley, whatever the dice and the slope say. The Suncoast patch puts barley on the rise to the right of the road at the start, as the reference frame f80 has it. The new field edges get walls too.
  - Barley stays gold to the horizon. A paint role can name the `crop` that stands on it. Engine's `GroundLayers::with_crop` turns that ground towards the crop's colour where the grass blades end, so far fields no longer show as bare brown soil past 60 m.
- Now against the target: `calibration/game/shots/land3-compare.jpg`.

## 0.041 (2026-12-06)
- **How each weapon style holds its weapons** (`data/looks/clips.json` `holds`, read as `game::clips::StyleHolds`): per style the main hand, the off hand and, for staves, the two-handed melee grip. `tilt` is the wrist tilt in degrees on top of the clip, measured on each style's Mixamo clips with Actors' `grip-style.mjs` (swords, great swords, daggers and swung staves 20, axes 25, a staff carried for casting 0). `second` puts the other hand on the weapon's second grip by IK, `strap` wears a shield on the forearm strap, `bow` makes the other hand draw the string. These feed Actors' grip (`HoldOptions`, `actors_core::grip` 0.48) when the combat code puts weapons in hands. A test checks that every style has an entry.

## 0.040 (2026-12-06)
- **Walls built stone by stone, real wildflower heads** (land pass 2). Engine pinned to 0.106.
  - Field and road walls are now Engine dry-stone walls (`drystone_wall`) instead of boxes with a rubble photo. They have courses that break joint, thin stacked stones, through-stones, closed ends and a coping of stones set on edge. Each piece of wall is one of 15 sections (5 heights × 3 seeds), placed as LOD instances and stretched a little to fit. Bodies come from `add_collider_box`.
  - Parts data: new part shape `wall`, and a `tint` per part. `drystone_wall` uses the new `fieldstone` look: limestone at a stone's scale, warm grey, with its own age.
  - Engine's lichen now grows as small pale crusts with a few big old ones, and moss on tops grows in drifts. This replaces the flat green lids and the orange blotches.
  - Wildflower heads are round, with petals per species: poppies with dark eyes, cornflowers, yarrow florets, buttercups and knapweed. There are also slightly fewer of them.
- Before/after: `calibration/game/shots/walls1-compare.jpg`.

## 0.039 (2026-12-06)
- **Volumetric clouds** (light pass C). Engine 0.105's `World::set_volumetric_clouds` replaces the sky's flat cloud streaks with cumulus that has depth: marched through a shell of the sky and lit by the sun through the cloud above each point and by the sky (from the 0.104 atmosphere), so the tops are bright, the bases grey-blue and the edges fray into wisps; they drift with the wind. `data/looks/light.json` gains `cloud_shapes` {bottom_m, thickness_m, size_m, detail, steps}; Suncoast Downs: bases at 1400 m, 1500 m deep, clouds about 1100 m across, 40 steps. `SOLVANE_CLOUDS=flat` shows the old layer. Shots: `calibration/game/shots/passC-*`.

## 0.038 (2026-12-06)
- **Two open creature questions settled (Arnd).** The Redjaws keep two kinds of beast: **war-hyenas** (the chained beasts at the Gnollcrag palisade and Fang-Caller Grizzak's two hound-guards) and **rabid grey wolves**. Chapters 03 and 04 use these names everywhere, and `data/bestiary.json` has `war_hyena` (new, Lv 8–14, Gnollcrag, Redjaw faction) and `grey_wolf` (was `dire_wolf`). The adult alpine griffin, also the Tamed Alpine Griffin mount, stands **1.6 m at the shoulder** (2.3 m to the head); the c09 sheet draws it smaller. AssetGenerator's `creature_adult_griffin` is built to that size. `COVERAGE.md` drifts 11 and 12 are closed.

## 0.037 (2026-12-06)
- **Combat clips: the gaps filled.** 14 more Mixamo clips in the private clip library (PrivateAssets `mixamo/`, now 312 clips), used in `data/looks/clips.json`:
  - Casts: a new `cast.hold` slot (looping casting, two clips) fills the rest of a long cast bar after the cast clip; `cast.channel` is now a real loop (wide-arm casting); `cast.heal` gets Magic Heal; `cast.long` gets one more variant.
  - Monk (unarmed): martial blocks for `block.start`, `block.hit` and `parry` (center, outward and body block), and a martial fighting idle for `combat.idle` and `block.hold`.
  - Rogue (dual wield): a knife fighting stance for `combat.idle` and `block.hold`, and an outward block as a parry.
  - Dodges: left, right and back dodges join the bow pack's dodges in `dodge`, and a new `duck` slot.

## 0.036 (2026-12-06)
- **Light from real air** (light pass B). Engine 0.104's physically based atmosphere (`World::set_atmosphere`, after Hillaire 2020, like Unreal's Sky Atmosphere) lights the game. The sky comes from scattering, the sun is coloured by its path through the air, shade is lit by that same sky (warmer on the sun's side), and distance fades into the air's own light, golden towards the sun. `data/looks/light.json` gains `atmosphere` {haze, haze_height_m, distance_scale, ground}. Suncoast Downs is now shown at 16.4 h, with exposure +0.45, contrast 1.22 and a neutral grade. Measured against the paint-overs: the sky's red/blue went from 0.73-0.81 to 0.96-1.06 (target ~1.0), the middle distance from 1.31-1.54 to 1.65-1.93 (target 1.80-1.96), and the near shadows from 0.17 to 0.13-0.15 (target 0.10-0.14). Still off: the sky is darker than the target, because the clouds are flat (volumetric clouds are next). Shots: `calibration/game/shots/passB-*`. `SOLVANE_AIR=off` shows the old sky for comparison.
- HUD compass fixed: it had east and west swapped against Engine's sun. Engine's sun rises at +X and stands at +Z at noon, so yaw 0 faces south, 90 east, 180 north and 270 west.

## 0.035 (2026-12-06)
- **Land look, pass 1** (Arnd: the game frame looked like an old console game; grass weak, no flowers). Engine pinned to 0.103, which brings two new features:
  - 0.102: photo texture sets on the streamed ground. `GroundLayers` (up to 8 sets) blended by height, chosen per spot by `WorldGenerator::paint(x, z)`, triplanar on steep ground.
  - 0.103: lush grass. Tufts, long wild grass where `WorldGenerator::wild(x, z)` says so, seed heads, and real wildflower heads (5 species in drifts and clusters).
- Six new ground texture sets from Muse photos (`calibration/assets/textures/`): turf, verge, chalk_soil, stubble, road_flags, chalk_bank. The biome's `ground.paint` gives the roles (turf, verge, soil, field, road, bank) as data; `Area::paint` and `Area::wild` compute them. The road is now painted into the ground with wandering edges instead of a flat ribbon mesh. Verges grow long and flowering, never on the road.
- Rules in `data/areas/README.md`: "Painted, never flat" and "Wild where nobody grazes".
- Benchmark on Arnd's PC (RTX 5070, true 4K): the game runs at 212 fps, GPU-bound, so the scene can grow about 3.5 times before 60 fps is at risk.
- Before / now / target: `calibration/game/shots/land1-compare.jpg`. Still open: walls as real stones (moss on the tops is too flat, lichen spots too big), round flower heads, trees, distant grass, barley on the hill.

## 0.034 (2026-12-06)
- **Combat animation clips** (alpha plan, parallel track for M1). Mixamo mocap is the main source (Arnd's decision): 298 clips (sword and shield, great sword, axe, longbow, magic, injured and adventure packs, plus single clips for the monk, the rogue, knockdowns, kneeling and throwing) in a private clip library, PrivateAssets `mixamo/clips/`, played on MetaHumans with Actors 0.45 (`ClipLibraryClips`, retargeted at runtime, fingers included).
- `data/looks/clips.json` says which clip plays for what: slots per weapon style (idle and fidgets, walk and run in four directions, turns, draw and sheathe, swings in turn, strike, heavy, sweep, kick, charge, block start/hold/hit, parry, dodge, light and heavy hits, deaths, casts), shared slots (casting kinds, knockdown, get up, stun, feign death, hurt locomotion, sneaking, sitting, drinking, kneeling, looting) and ordered rules that give every ability a slot from its data (spell, target, aoe, effects, cast time, movement), with a few overrides. `game::clips::ClipBook` reads it; a test checks every class has every slot and every ability of the 14 classes gets a clip, and (with PrivateAssets present) that every clip is in the library.
- `systems/ALPHA_PLAN.md`: the combat-animation decision now reads Mixamo first, Quaternius (Actors human pack) for sitting, drinking and picking up.

## 0.033 (2026-12-06)
- **CI test budget: 2 minutes** (Arnd: the project will get big, CI time must not creep up). New `.github/workflows/ci.yml`: the tests of `rules`, `sim`, `coop`, `areas` and `game` on every push and pull request, compiled in their own step, then run with a 2 minute timeout (today about 15 s, most of it the balance pins). Slow tests are `#[ignore = "slow"]` and run only when the workflow is started by hand. Rule in AGENTS.md; the same rule is in Engine, AssetGenerator, Actors, gamehub and the Toolbox AGENTS template.

## 0.032 (2026-12-06)
- **The game runs (alpha milestone M0).** New crate `game` (`solvane_game`, binary `solvane`): walk the generated Suncoast Downs patch as the MetaHuman Lorenzo (from PrivateAssets; a stand-in without it), third-person camera, WASD/QE/mouse, jump, auto-run, walk. `cargo run --release -p solvane_game`; see `game/README.md`.
- The plan's seams, Engine-free and tested: `Intent` (every player action), `Host::apply_intent` (one place applies them, logged for replays; solo is a host without guests), `Host::move_order`/`report_motion` (Engine's character controller moves the player and reports back), one event stream (`take_events`), and the view model (`view::hud`) the HUD draws from. Speeds from the rules (`combat.json` run_speed, `world.json` movement); the host ticks at 20 Hz.
- HUD in the theme's spirit until `UiSkin` (M3): a thin brass compass strip with the landmarks and nearby places, the place name as you arrive, short refusal lines.
- The land drawing moved from `calibration/patch` into `game::land`, shared by both, so the calibration shots judge what the game shows; in the game the built pieces are solid. Area data gains place names (`name`), the map's `continent` and a `start`; `Area::sites()` lists the named places.
- Demo bot under `verify.py` (66 m along the Valenport road, a jump, a walk): 5 checks pass (stays on the land, walks the route, leaves the ground, walk and jog clips, footsteps).
- References first (`calibration/game/`): concept views of the game camera from the description, then paint-overs of two game frames; the difference is the work list (verges, road, walls, fields, light, the player's clothes) in `calibration/game/reference/README.md`.

## 0.031 (2026-12-06)
- **Old stone, pass 1** (Arnd: moss, lichen and crumbling stone make it look old). Engine pinned to 0.099, which adds age as data on any mesh: `Mesh::set_growth(Growth { moss, lichen, stains })` grows moss on tops and in shaded joints, lichen in lobed, mottled patches, and rain stains down the faces.
- `data/areas/parts.json` gives each stone material its `age`; the Broken Aqueduct is built from a new pale texture set, `concord_ashlar` (`calibration/assets/textures/`), with cornice ledges at the arch springs. Broken piers end in a ragged top with fallen blocks scattered around their feet.
- Concept views of old stone drawn first (`calibration/patch/concept/age1.jpg`, `age2.jpg`); first result in `calibration/patch/shots/age-pass1.jpg`. Close up it reads; from 100 m it still washes out. Next: streaks under ledges, denser lichen, a Concord kit with chipped edges and missing blocks (AssetGenerator), ivy.

## 0.030 (2026-12-06)
- **Co-op network client** (alpha plan, parallel track for M6). gamehub got a Rust client (its `rust/` crate: socket on its own thread so a frame never waits, plus an in-memory relay with the server's room rules for tests and verify runs; the same scenario passes against both and against a real local gamehub). New crate `coop` on top: `Host` and `Guest` for Solvane's rules in `session.json` (four players, seats, same build only, 30 s warning when the host quits, no host migration, co-op never pauses). Guests' intents arrive on the host with their seat; each tick's event stream goes to every guest with acks for their predicted movement; snapshots start guests off and resync them when a tick goes missing; characters go home with what they gained. Generic over the game's `Intent`, event, snapshot and character types, so the `game` crate plugs in at M6. Tests with a toy game: in memory, and over a real gamehub with `GAMEHUB_TEST_*` set.

## 0.029 (2026-12-06)
- **Alpha implementation plan** (`systems/ALPHA_PLAN.md`), agreed with Arnd: Veridia Lv 1–16 plus Gnollcrag Warrens, milestones M0–M6, one seam per concern (intents, `Fight` in 3D behind a `Space` trait, `Inventory::apply`, one event stream, view model), looks as data (`fx.json`, item looks), the moon-glass orrery UI theme with ink for map and journal, and the Engine, Actors, AssetGenerator and gamehub work it needs. Crafting is parked.

## 0.028 (2026-12-06)
- **Areas as data, first proof: a generated 1 km² of the Suncoast Downs.** Agreed with Arnd: the map is authored, the bulk generated from biome recipes, small places from POI recipes (never the same twice), and hand spots composed piece by piece, all as data (`data/areas/`, read by the new `areas` crate, drawn by `calibration/patch`).
- Rules held by tests: a POI in sight (150 m) from 100% of the ground, a landmark above the land, no two POIs alike, clear roads, nothing floating.
- Composition from concept views drawn from the description first (`calibration/patch/concept/`), targets from paint-overs of our own frames (`calibration/patch/reference/`).
- Pass 3: little hills and dry valleys; the Broken Aqueduct strides side-on across its own valley, its piers taller towards the floor with a lower row of arches; Beacon Hill Watchtower bigger, on a hill behind it; dry-stone walls and hedgerows on every field edge and walls along the road; chalk on steep banks.
- Engine pinned to 0.098: grass blades on streamed ground (0.097) and ripe barley in the fields (0.098), both made for this.
- Next (Arnd): age on the stone, moss and lichen, crumbling edges; then wildflowers, cypress at a distance, the landmark in view more often (audit: POI in view 58%, tower 33%).

## 0.027 (2026-12-06)
- **Reference rule, step 0** (Arnd): before any blockout, draw a few concept views of the scene from its description alone, for composition (not a spec). `AGENTS.md` also says what a paint-over cannot judge (the layout itself) and that it is checked against chapter 05 and play before it is chased.

## 0.026 (2026-12-06)
- **`AGENTS.md` (and a `CLAUDE.md` pointer)**: the agent rules for this repo. New rule from Arnd: never design a 3D scene without a reference. Block it out in Engine, paint the frame over with the image model (same camera), keep the pictures in `calibration/<scene>/reference/`, and compare after every pass; for generated land, everyday walking-audit views too, not only hero views.

## 0.025 (2026-12-06)

- **Players have the edge, with reserves.** Arnd wants players to win most 1:1 fights clearly, with power to spare for an add. `combat.json` gains `power`: flat multipliers on all player power and all mob power (health, damage, healing; pets take their owner's), and each difficulty now sets both sides. Mob damage is at 0.7: even fights leave 85–88% health on average and the classes survive an even add 84–90% of the time. `combat-sim --add <seconds>` brings an add into a duel. New pin `pin_players_have_an_edge`.
- **Fun utility spells for every class**: Spirit of the Wolf for Shamans (and Rangers), Levitate, Invisibility, See Invisible, Enduring Breath, Shrink, Gate, Illusion, Camouflage, Hide, Eye of the Spire, Song of the Open Road and more, 38 in all, outside the 12-ability kits. `world.json` utility_tags says what each does in the world.
- **Weak spots fixed**: the Shaman kites hard mobs with Spirit of the Wolf (Lv 50 against +3: 2% → 100% on open ground); the Druid's Sun-Sear burns undead +60% (solo against the lich bosses: Baron Vane 100%, Abbot Veyn 72%).
- The mastery pin measures damage and reach instead of a win rate at one level.

## 0.024 (2026-12-06)

- **Systems pass 3: the remaining gaps are filled as data.** 63 more rows of `systems/GAPS.md` are filled, in the same strict, data-driven way as passes 1 and 2:
  - **Bestiary** (`data/bestiary.json`, `mobs.json`): 22 new mob families with passives, the zones, dungeons and wings with level bands, the creatures of each zone, and 34 named bosses with their abilities, rotations and relic drops. `Rules::boss_sheet` is the only place boss numbers are made and `Rules::drop_context` the only place a bestiary kill becomes a loot roll. `combat-sim --boss <id>` fights them. See `systems/BESTIARY.md`.
  - **Factions and deities** (`factions.json`, `character.json`): standing tiers, starting standing per race, class and deity, changes per kill and quest, the Frozen Crown triangle, illusions, diplomacy, sneak-trading, Crossbloods, the nine deities. `systems/SOCIETY.md`.
  - **Crafting and gathering** (`crafting.json`): tradeskills, stations, success and skill-up formulas, gathering tiers, Star-Ash clusters. `systems/CRAFTING.md`.
  - **Progression** (`progression.json`, `races.json`, classes): masteries, skills, racial perk numbers, class utilities outside the kit, pet rules and skeleton palettes, the full item stat vocabulary. `systems/PROGRESSION.md`.
  - **Endgame and UI** (`endgame.json`, `ui.json`, relic quest lines in `quests.json`): four seals forge the Loom-Key, the tether, planes tiers 1 to 3 for v1, Renown and titles, controls, HUD, map and the threat rim. `systems/ENDGAME_UI.md`.
  - **World and combat rules** (`world.json`, `combat.json`): clock, Crown-Tide, Star-Ash, movement, mounts, travel, bind, exposure, size, vision; CC caps and diminishing returns, stacking groups, the AoE cap, positional arcs, feign death, songs and forms. Added to `systems/WORLD.md` and `systems/COMBAT.md`.
- **Bug fix: Heroic Over-Power made better gear worse.** The level delta subtracted over-power instead of adding it. Fixed and pinned.
- **Balance**: every mob family is a fair even fight and every named boss is soloable by most classes (pinned). Ten new pins, 26 in all, each watched red.
- **Bible fixes**: renames that clashed with other names (Rallying Breath, Shade-Fade, Rime-Vault Clans, Stoneborn Thanes, Pacify, Harmony of the Wild, Slay Undead) and "Data (0.024)" notes where the data settles a conflict.

## 0.023 (2026-12-06)

- **MetaHuman skin, hair and cloth look right under the torch.** Engine 0.096 (pinned now) adds character looks, and plate 07 sets them on Lorenzo and Celeste: skin scatters the light warm past the shadow line on cheek, brow and nose and shows red through ears lit from behind; hair cards, brows and lashes fade softly at their tips instead of being cut off hard, with two highlights along the strands; shirt and shorts get a soft sheen. `PLATE07_LOOKS=off` renders them as before. The converter's notes now point at PrivateAssets for the raw exports.

## 0.022 (2026-12-06)

- **Creature concept sheets for Veridia.** Creatures were the largest picture gap in the bible (`world_bible/art/COVERAGE.md`). Thirteen sheets in `world_bible/art/creatures/` now cover the first playable stretch and the rest of Veridia: the Redjaw gnolls (scout turnaround, the five ranks, Grizzak, Snarltooth and Ironmaw), cellar and cistern oozes and vat-slimes, giant rats, the Suncoast cliff harpy, the briar-spriggan, the Pineward forest spider, young and adult griffins, wisps and the highland spirit, Duskhollow's wraith, banshee, blood-wraith and gargoyle, and the four Ashen Blight stages. Each is a Meta Muse picture with a 1.80 m human silhouette, which the new `tools/creature_sheet.py` measures to draw a 0.5 m grid behind the figures, the sizes as drawn, the bible references and six hex swatches. Prompts and captions are in `creatures/sheets.json`, the raw pictures (the input for AssetGenerator's `fal3d.py`) in `creatures/raw/`.
- **Bible fixes found on the way.** Gnollcrag's war-chief is Ironmaw everywhere (Chapter 04 said Krag-Jaw; GAPS NAM-01 filled). Chapter 04 links the sheets and gets §4.4.7 for the Veridia threats Chapter 03 named but 04 never listed (oozes, rats, spriggans, forest spiders, wisps and spirits, gargoyles, blood-wraiths). `COVERAGE.md` lists the sheets, marks gaps 5, 6, 16 and 19 as (partly) done and adds drift 10–14; two stay open for Arnd: the five names for the Redjaws' beasts, and the adult griffin's size if it is to be a mount.

## 0.021 (2026-12-06)

- **The MetaHumans moved to the private PrivateAssets repo.** Epic's terms allow MetaHumans in our own engine and inside a built game, but not as loose files in a public repository, so `lorenzo.glb` and `celeste.glb` left `calibration/assets/` (Arnd's decision). They now live in ArndRosemeier/PrivateAssets under `metahuman/solvane/`, with the raw UE exports in `metahuman/raw/`. Plate 07 loads them from a PrivateAssets checkout next to this repository, or from wherever `PRIVATE_ASSETS` points (`PLATE07_PARTY=metahuman`, `PLATE07_CHARACTER=lorenzo.glb`). The converter `calibration/tools/metahuman_convert.py` is our own code and stays here. The files are still in this repository's history.

## 0.020 (2026-12-06)

- **Two MetaHumans join the calibration party.** `lorenzo.glb` and `celeste.glb` in `calibration/assets/` are the MetaHuman presets Lorenzo and Celeste, exported from Unreal Engine 5.8 and converted by the new `calibration/tools/metahuman_convert.py` (bpy): face and body of the Optimized MEDIUM build, 55 joints with the face rig folded in, hair cards (both card groups of long hair), baked skin, eye and teeth maps, and `character.glb`'s clips retargeted. **They are Epic Games MetaHuman content under Epic's licence, not CC0** (see `calibration/assets/ATTRIBUTION.md`). `PLATE07_PARTY=metahuman` casts the party from them; `calibration/plate07/metahuman-party.png`, `metahuman-celeste-closeup.png`, `metahuman-lorenzo-closeup.png`. Up close they beat the MakeHuman character clearly; the hair still reads wet and stringy and the brows thin (alpha is cut hard), and the default outfit is a plain shirt and shorts, barefoot.

## 0.019 (2026-12-05)

- **Plate 07 can look a character in the face.** `PLATE07_CLOSEUP=1` puts the camera under a metre in front of the torch-bearer (untinted), and `PLATE07_CHARACTER=<file>` swaps the party's model for another file in `calibration/assets/`. Made for the human base model test: our MakeHuman body fitted onto a fal Hunyuan3D figure, compared with today's `character.glb` (sheet and files in the project's `calibration/human-fal-test`; the fitted models are not in the repository yet).

## 0.018 (2026-12-05)

- **Plate 07, twelfth pass: moonbeams in the rain.** Engine moved to `a2a2bff` (0.095), which adds light shafts: the sun, or the moon at night, lights murky air (haze, fog, rain), and whatever stands in its way casts a shadow through it. In the plate the moonlight falls in beams past the battlements and through the spruce crowns, and the great tower throws its shadow across the rainy air (`PLATE07_SHAFTS=<strength>`, 3 by default, 0 off). `calibration/plate07/twelfth-pass.png`.

## 0.017 (2026-12-05)

- **Plate 07, eleventh pass: eyes that adjust to the dark.** Engine moved to `b70be94` (0.094), which adds eye adaptation (auto exposure): the camera meters the view and opens up in the dark or stops down in glare, around the exposure the sky already sets. The plate has it on, as the game will (`PLATE07_EYE=off` to compare). It opens the night court by about 1.1 stops, so the masonry of the towers and walls reads in the dark as in the concept art, while the sky and the moon keep their place. `calibration/plate07/eleventh-pass.png`.

## 0.016 (2026-12-05)

- **Plate 07, tenth pass: a spruce and fir forest.** Engine moved to `9e01f20` (0.093), which adds two conifer species: `Spruce` (drooping tiers, scaly bark) and `Fir` (level tiers, smooth blistered bark). The rounded pines behind the wall are now dark spruce and fir, sixteen of them at varied size and turn, closer to the concept art's forest. Their crowns catch a pale rim of moonlight on the moon side; it reads a little like frost and may want toning down later. `calibration/plate07/tenth-pass.png`.

## 0.015 (2026-12-05)

- **Plate 07, ninth pass: the Pale Crown.** Engine moved to `c741761` (0.092), which can break a moon: fissures across its face, chunks gone from its rim, and a ribbon of its debris along its path from horizon to horizon. The ribbon is a bright silver thread with glinting specks and tumbling shards, densest round the moon and faint by day. The plate's moon is now the cracked Heart-Shard on that ribbon, which shows through the gap in the rain clouds (`crown_moon`, after chapter 01 §2 and chapter 05 §2.1). Chapter 05 §0 still lists the debris arc as an Engine gap; Engine has it now. `calibration/plate07/ninth-pass.png`.

## 0.014 (2026-12-05)

- **Plate 07, eighth pass: moonlight through the clouds.** Engine moved to `32222dc` (0.091), where a moon lights the scene as much as the clouds drawn over its disc let through. Before, the plate's rain sky (no sun left) hid all moonlight although the moon stood bright in a gap. Now the wet court in front of the party has the silver moon sheen of the concept art, and the figures are rimmed by it. `calibration/plate07/eighth-pass.png`.

## 0.013 (2026-12-05)

- **Worn edges and grime in the corners.** Engine moved to `508eff3` (0.090), which wears every mesh's outside edges paler in ragged chips and puts grime in inside corners, measured from the depth buffer, so box blockouts get it too. The close-up scene's limestone block is now two blocks of Solvane's ashlar with weathering on (`ENGINE_CLOSEUP_VIEW=block`, `CLOSEUP_WEAR=off` to compare): `calibration/closeup/weathering.png`. Plate 07 has it on as well (`PLATE07_WEAR=off`), but from the plate's camera it barely shows: the walls' edges there are silhouettes against the sky or thinner than a pixel. It matters from close by.

## 0.012 (2026-12-05)

- **Plate 07, sixth pass: light in the air.** Engine moved to `107ac70` (0.089), where lamps and torches light the rainy air around them. The torch now has a warm glow in the rain against the dark gate wall, and the figure in front of it cuts a shadow through that glow. `calibration/plate07/sixth-pass.png`.

## 0.011 (2026-12-05)

- **Plate 07, fifth pass: wet in the rain.** Engine moved to `dfa0089` (0.088), which soaks what the rain reaches: darker, glossier stone, puddles in the low parts of the flagstones with rings from the drops, and dry ground under roofs. The torch now shows as a streak in the wet court and the gate's cold light lies in the puddles in front of it. The scene's stone takes its dry roughness again; the rain makes it wet. `calibration/plate07/fifth-pass.png`.

## 0.010 (2026-12-05)

- **More of Solvane's own textures:** dressed stone (ashlar) for the towers, weathered limestone for the broken column, wet mud for the ground around the court, and pine bark (not used yet: Engine's trees share one bark atlas). Prompts are in `calibration/assets/textures/README.md`.
- `tools/texture_maps.py` makes pictures tile along the path where the overlapping copies differ least (through joints and cracks), so regular masonry courses meet at the edges; all sets were remade with it.
- **Plate 07, fourth pass:** towers in ashlar, the column in limestone, mud around the court, and a lighter stone tint (the photographs carry their own colour). `PLATE07_DAYLIGHT=1` shoots the scene under an afternoon sky to judge the materials. `calibration/plate07/fourth-pass.png` and `fourth-pass-daylight.png`.

## 0.009 (2026-12-05)

- **Loot, economy, death, AI, quests, co-op and saves as data (systems pass 2).** `items.json` (19 slots, 91 base archetypes, rarities, stat costs, material tiers) and `loot.json` (drops per rank, coin, 52 affixes, 15 aspects, 9 regional and lineage biases, seeded boss items) feed a deterministic loot roller in the `rules` crate: same seed, same item. Aspects are combat procs in the same effects structure as abilities, so `combat-sim --aspect` tests them. `loot-sim` rolls drops, shows items and checks the wage. `economy.json` prices everything in hours of wage (the wage is what loot pays, pinned), and `death.json`, `ai.json`, `quests.json` and `session.json` settle death and recovery, aggro and respawns, quests and trainers, co-op ownership, XP split, pause and saves. `systems/LOOT.md` and `systems/WORLD.md` explain them; seven new pins, each watched failing.
- **Combat changes from it:** the simulator's gear model now uses the loot roller's real numbers (weapons count, more attributes): even fights about 3% shorter, Rogue at Lv 30 wins 97% instead of 85%. `on_block` procs never fired and now do; procs can carry a condition and fire on casts and interrupts. Resting health regeneration 1% → 0.75% a second so a campfire refill takes 30–60 s.
- **Bible fixes:** a `Ranged` slot (19 slots really are 19), Exquisite names follow the Rare grammar, the sample helm is Rare with a legal glow cap, seeded Mythics' affix count explained, campfires 30–60 s, Summon Remains range and Coffin-Shards, waiting for a resurrection before release, daily vendor restock. `systems/GAPS.md` marks 52 more entries filled.

## 0.008 (2026-12-05)

- **Solvane's own stone.** `calibration/assets/textures/` holds two stone texture sets (castle rubble wall, flagstone paving) made from photographs generated through OpenRouter (`meta/muse-image`) and turned into albedo, normal-with-height and occlusion-roughness maps by the new `tools/texture_maps.py`. The README there records each prompt, the model, the seed and the settings, so a set can be made again.
- **New calibration scene `closeup`:** Engine's stone close-up scene (a wall and a court from across the court and from half a metre) with these sets; `CLOSEUP_TEXTURES=texgen` swaps in Engine's own textures. `calibration/closeup/compare.png` shows both. The generated stone wins clearly, most of all from close by.
- **Plate 07, third pass:** the gatehouse, ruins, court and steps use the new sets. `calibration/plate07/third-pass.png`. At night the gain is small: the court reads as real paving, the walls are mostly too dark to tell.
- Engine moved to `bd27de5` (0.087): relief, fine grain and anti-tiling for triplanar stone, and `TextureLayer::load` for texture sets from files. `calibration/README.md` now shoots scenes with Engine's `tools/verify.py`.

## 0.007 (2026-12-05)

- **Combat as data, and a combat simulator (systems pass 1).** The combat rules are JSON in `data/`: formulas and the level-delta table (`combat.json`), XP (`progression.json`), the 10 peoples (`races.json`), mob curves, ranks, families and pets (`mobs.json`) and all 14 class kits with their rotations (`classes/`). Every ability is one record with an `effects` block; one function uses an ability and one function applies effects, so procs, songs and later augments are data too. The new `rules` crate loads it strictly (a misspelt field is an error) and runs fights; `combat-sim` fights one character against one mob on a line, about 11,000 fights a second, with win rate, fight length, health left, DPS, rest, XP per hour and a full log of one fight. Mob curves are fitted so an even fight lasts about 20 s; `systems/COMBAT.md` has the decisions, the formulas, the balance table and the known weak spots. Nine pins guard the loader, the single effects function and the balance.
- **Bible fixes from it:** six classes get their interrupt by Lv 10 (kits in chapter 06 reordered), the Enchanter's Mirror-Thrall comes at Lv 5, one Shaman Slow (35% → 55%), Mez 30 s, Root 15% per hit, Endurance instead of Stamina, solo-loop ability names match the kits, and the level-delta formulas are declared the source of truth over the rounded table. `systems/GAPS.md` marks 30 entries filled and 8 partly filled.

## 0.006 (2026-12-05)

- **System gap review:** `systems/GAPS.md` lists what the World Bible leaves undefined, vague or contradictory in its game systems, without filling anything in. 147 entries in 17 areas, each with a priority (P0 blocks a first combat prototype, P1 a playable loop, P2 content production, P3 naming) and the data table it would belong in. Biggest finds: no base numbers behind any formula (attributes, HP/mana per level, mob stats, XP, damage from Attack and Spell Power); no definition at all for inventory, currency, quests, respawn, saving, skills, targeting or controls; co-op has a transport but no rules; and about 30 conflicts between chapters (three versions of the Frozen Crown factions, three ways into the Outer Veils, three Shaman Slow caps, six classes without the promised interrupt by level 10).

## 0.005 (2026-12-05)

- **Plate 07, second pass.** Engine moved to `b808e34` (0.085), which brings clouds lit by the moons, rain from the weather, and smoke and rain lit by torches and lamps. The scene's own hand-made rain is gone: the storm weather now makes it. `calibration/plate07/second-pass.png` is the new shot, and `compare.png` stacks the plate, the first pass and the second pass.

## 0.004 (2026-12-05)

- **Picture coverage audit:** `world_bible/art/COVERAGE.md` checks every visual thing the World Bible names against the nine plates. Nothing has a measurable sheet yet (turnaround, height chart, swatches, map, game-camera view); creatures are the biggest gap (about 40 designs need a new rig, one has a picture). It records drift already visible (three different Pale Crowns, no Vespera anywhere, a glowing Veil-Tear against chapter 05, childlike Halfling and Goblin in plate 08) and a prioritized list of 30 sheets to make. Peoples take their canonical pictures from Actors renders.

## 0.003 (2026-12-05)

- **First code: a calibration scene.** `calibration/plate07` rebuilds concept plate 07 (torchlit dungeon delve) in Engine from the plate's camera, so plate and screenshot can be compared side by side; `calibration/README.md` explains how to run it and take the screenshot. The repo is now a Cargo workspace pinned to Engine `431ae69`. `calibration/plate07/first-pass.png` is the first shot.

## 0.002 (2026-12-05)

- **Co-op transport decided:** 1–4 player co-op runs through `ArndRosemeier/gamehub` (host-authoritative relay; the host's game runs the simulation and holds the save). Recorded in the spine and Chapter 05 §0. A Rust client for gamehub's protocol is still to write.

## 0.001 (2026-12-05)

World Bible v1.2: retargeted to Arnd's own engine, scoped as solo and 1–4 player co-op, and made consistent across chapters.

- **Engine:** every Unreal Engine 5 / Lumen / Nanite reference now points at `ArndRosemeier/Engine`. Chapter 05 has a new §0 that maps each visual rule to an Engine feature and lists the gaps (Pale Crown debris arc, volumetric light shafts, automatic eye adaptation, skin SSS and hair shading, cloth).
- **Not an MMO:** removed the MMORPG framing, the "raids deferred to a future expansion" notes, offline player stalls, the player-run teleport economy, anti-grief rules and "non-instanced" dungeon wording. The spine now says: single-player with optional 1–4 player co-op, no persistent server, no raids, no player market.
- **Consistency fixes:**
  - Chapter 04 dungeon table now uses Chapter 03's order and level bands.
  - Racial vision tiers follow Chapter 02 everywhere (Halfling Low-Light, Giantkin Infravision).
  - Chapter 02's 14 Soulbound Relic names now match Chapters 04 and 06.
  - Grom-Vash sits in the Red Crags (Chapter 02 and the Chapter 03 travel map said Eastern Bloodsteppe).
  - Vaelryx is "the Pale-Crowned" everywhere.
  - Galleon schedule is 12–18 minutes everywhere (Chapter 04 said 10).
  - Resurrection XP recovery is 85–96% (Paladin 85%, Cleric 96%), matching Chapter 06.
  - Stoneborn Giants are 6–12 m everywhere; Kraghold doors and the 12 m Hall of the Frost-Thane no longer share one rule.
  - Pale Crown latitude shift in Chapter 05 now matches Chapter 01.
  - Level cap is 60 ("60+" removed); soloing level-58–60 content at the cap uses Heroic Over-Power from Chapter 06 instead of "+3–6 levels".
  - "Loom-Forged Item Engine" renamed to the canonical "Loom-Forged Procedural Loot Engine".

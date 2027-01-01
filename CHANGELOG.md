# Changelog

The version is in `VERSION`. It starts at 0.001 and goes up by exactly 0.001 with every merge to `main`.
A branch writes its entry on top under the heading `## next`; `tools/merge.py` gives it its number and date.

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

- Round the Slag Tooth a great drake flies over on some days. Its shadow comes first. Whoever stays in the open under it for some seconds it comes down on; in a wood, under a rock or a roof it leaves you alone, and it comes down on nobody twice. After the fight it flies on.
- On other days the ground near Cinderwick begins to knock, and a great borer breaks up through it. Or it meets Old Bellows and they fight. Both are your enemies, but if you strike one down the other leaves you alone, and whoever is left walks on with its wounds.
- The cheat menu has "Great beast" beside the world events: the next great thing of the region you are in, now.
- For makers: `flies_over`, `fights` and `comes_up` as kinds of `great`, `round` for one that comes only near a place, and `great` in a film's scene.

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

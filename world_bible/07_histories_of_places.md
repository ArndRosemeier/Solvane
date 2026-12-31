# World Bible — Chapter 7: Tivik's Histories of Places

The long accounts that **Tivik**, historian of the Grand Athenaeum in Cinderwick, lends to anyone who
asks him about a place. In the game he gives a short answer first (what a traveller should know, in
`data/world/veridia/quests.json`) and offers the long account behind a link; the reading window shows
the text below.

This chapter is the source. `python3 -B tools/build_histories.py` turns it into
`data/world/veridia/histories.json`, which the game reads, and `tools/check.py` fails while that file
is out of date. Edit the text here, never the JSON.

Where the other chapters were silent, the histories below were invented for this chapter (2026-12-21)
and are now canon. They keep to Chapter 1's Four Ages, Chapter 3's gazetteer and dungeons and the
place notes already in the data (`pockets.json`, `athenaeum.json`, the quests). Tivik is a careful
historian with opinions: where his sources disagree he says so, and the disagreement is canon too.

**Format.** `### Title {#id}` starts a history (the id is what a topic's `history` names; give it
the id of the map place or dungeon it tells of, or name those as `{#id places=map_id,other_id}`). The
first line in `*italics*` is its era line. Paragraphs follow. Lines starting with `>` are Tivik's
margin note, drawn last in red ink. `##` headings group the histories and are not shown in the game.

**Keep them current.** Tivik tells of places as the game has them now. When a place changes in the
game (a town is overrun, a dungeon opens, a new master takes it), change its history and Tivik's
short answer in the same change. Every settlement and dungeon on the map has a history, and every
dungeon's history names whoever holds its deepest room: the quest tests refuse anything less
(`tivik_knows_every_settlement_and_dungeon_as_it_is_now`).

---

## The Ages of the World

### The First Sculpting {#first_sculpting}
*Age I · about 10,000 BS to 3,200 BS · the Elder War and the first peoples*

Nobody wrote anything down in the First Sculpting, which has never stopped anyone writing about it. What we have are the scars. The southern islands of the Ashen Archipelago lie in broken chains because Scalebound fire split them. The fjords of the Frozen Crown run straight as plough-furrows because Stoneborn rune-sledges were dragged down them. The Elder War was fought over the ley-nodes, the knots where the Loom runs closest to the ground, and for some three thousand years the two colossus-kindreds tore the world open to reach them.

The peoples came out of that war, not after it. The temple histories say the Nine Thrones shaped the mortal kindreds around 7,500 BS to steward a world the Elders were unmaking: the dwarves from hearth-fire and ore under the Ironspine, the elves at the silver springs of the Emerald Reach, the sylvans out of Sylvara's First Grove, humans along Veridia's rivers, halflings in its sheltered hills, orcs from storm-blood on the steppe. My own people, I am pleased to report, quickened in the scrap. The goblins of the volcanic isles grew up picking through broken dragon-relics and the gears of giant engines, and some of us have never really stopped.

Two peoples were made by the war itself. Around 5,200 BS mortal champions in the Verdant Rim swore blood-oaths to Scalebound patrons and became the drakeborn; in the same age the frost-thralls of the Stoneborn broke their rune-collars and became the free giantkin of Kraghold. Around 4,100 BS a circle of elven and mortal seekers went down into the Under-Roots and did not come back up. They would come back, much changed, after the Moon broke.

The age ended in exhaustion rather than victory. By 3,200 BS the Elders had withdrawn into the Frozen Crown, where their quarrel froze into what the giantkin call the Long Stare. Mortal kingdoms found themselves with roads to build and nobody large enough to stop them.

> The Stoneborn waymarkers on the Rune-Road are the oldest writing anyone has found. I have a rubbing of one. Three scholars have translated it as a boundary, a prayer and a recipe. I lean towards the recipe.

### The Silver Concord {#silver_concord}
*Age II · 3,200 BS to 1 BS · open roads, the Spires and the Circles*

In 3,200 BS envoys of Sylvaris, Khaz-Dûrn, Valenport and Solkara met under the silver light of Orelis, the moon we no longer have, and swore the Silver Concord: open roads, shared study of the ley, and defence of any signatory by all the others. Within a thousand years Brambleford, Vael-Root and Oakhaven had signed too. Grom-Vash, Kraghold and Cinderwick never signed. They held trade charters at the Concord's borders instead, which is a polite way of saying they paid more at every gate.

The Concord's great works still stand all over the world, or lie where they fell. Between 2,850 and 1,900 BS elven and human mages of Mirelle worked with dwarven runemasons to raise the Way-Spires, while the druids of Sylvara answered with the living Star-Circles. Limestone aqueducts fed the ports. Paved highways ran from the Harbor Wards to the Ironspine. Every coast had its citadel and every citadel its library. Children of mixed heritage were common in the port towns, and the Concord's lawyers wrote seventy pages on how they should inherit.

The rot began at the edges. Orc war-clans were kept out of the councils; goblin guilds were taxed out of the Concord harbours; ambitious archmages chafed under Vaelor's civic law. From about 640 BS secret temples to Malakor, Nyssara and Morvath took root inside Concord cities, and in 92 BS twelve masters of the highest academies founded what history calls the Shattered Conclave. They believed the planar core of Orelis could be drawn down through the Way-Spires and used to free mortals from the Thrones. They were right about the first part.

Three thousand years is a long time to be lucky. It is worth remembering, when people call the Concord a golden age, that the gold was not spread evenly.

> My grandmother kept a Concord customs receipt for a single barrel of goblin lamp-oil. The duties fill both sides. Under the last line a clerk has written "with regret". I have never decided whether he meant it.

### The Moon-Sundering {#moon_sundering}
*Age III · Year 0 AS to 340 AS · the Broken Crown and the Centuries of Ash*

On the fifteenth of Crownshadow in the year we now count as 0, at the height of a winter alignment, the twelve archmages of the Shattered Conclave seized the master Way-Spires all at once and began to draw on Orelis. The Thrones, Mirelle and Solarius foremost, shut the planar conduits in the middle of the rite. Caught between the siphon and the backlash, the moon broke. Half of it became the arc we call the Pale Crown; the rest came down as burning stone and glowing star-ash.

What followed was worse than the night itself. Tidal surges drowned the central straits and the rich lowland baronies of Veridia and the Archipelago. Coastal spires snapped like glass. Hundreds went dark or burst, and Veil-Tears opened over jungles, peaks and seas. Beneath the Emerald Reach the shock cracked open seams of raw shadow, and the old enclave of the Under-Roots, by a bargain with Nyssara, drank it in and became the Umbrals, who raised Nyx-Vael within twelve years.

Then came the ash. For more than two centuries the sun was dim. Harvests failed, roads vanished under scrub and the first Hollowed dead walked out of drowned graveyards. Khaz-Dûrn shut its bronze gates for over a hundred years. Solkara's island colonies sank. The halflings of Brambleford hid their shires under Sylvara's mists. And, to be honest about my own people, Cinderwick and Grom-Vash did rather well, taking abandoned Concord mines and forts that nobody else could hold.

From about 211 AS the sky thinned into the steady silver ring we know, and the guilds of Valenport, Oakhaven and Sylvaris began clearing roads and sailing again by Vespera's tides. The historians call those years the First Lanterns. Most of the lantern-oil, I would point out, came from Cinderwick.

> At least four of the twelve still exist in some form. I keep their names in a drawer I do not open after dark. Historians are allowed one superstition.

### The Frontier Age {#frontier_age}
*Age IV · 341 AS to the present, 612 AS · rebuilding at the edge of the lantern-light*

The Frontier Age begins with a date everybody agrees on, which is rare. In 341 AS ley-weavers of Sylvaris and artificers of Valenport re-lit the first Way-Spire link since the Sundering, using star-ash lenses quietly bought from Cinderwick. The Valenport Charter that followed set the rules for keeping the spires: neutral Keepers, open fares, and no single realm holding a spire alone. It has been broken many times and never repealed.

The centuries since are a story of roads reopened one at a time. In 418 AS the giantkin of Kraghold, pressed by waking frost giants, opened trade with Valenport and Khaz-Dûrn: glacial iron and hides for steel and medicine. In 489 AS, after a decade of knife-work in the deep tunnels between dwarven miners, goblin tunnellers and the Shadow Houses, the Under-Roots Accord set up neutral deep-markets. It is called a cold peace by people who have not been to one. Cold is generous.

In 564 AS a Crown-Tide pulled a great fragment of the old moon down into Veridia's southern fens. The Red Ashfall began the first true epidemic of the Ashen Blight and gave the roads their masked plague doctors. In 598 AS Kraghold's scouts reported aurora-lit tears in the glaciers of the north and Elder Dragons stirring in their sleep. Both stories are still being written.

So here we are in 612 AS. The banners fly farther from the capitals than at any time in six hundred years, and the lantern-light still ends a few miles past every town gate. Half the spires are dark. Every road that is open is open because somebody walked it with a sword. In a hundred years historians will give our age a better name than Frontier. I hope they are kind.

> People ask me when the Frontier Age will end. When the roads are safe, I tell them. Then they ask when that will be, and I offer them tea.

### The Way-Spires {#way_spires}
*Age II works, 2,850 BS to 1,900 BS · broken at the Sundering, re-lit since 341 AS*

A Way-Spire is a tower of white marble and runic iron standing on a ley-meridian, one of the long straight currents of the Loom. Two lit spires on the same weave can hand a traveller from one to the other in the space of a breath. Elven and human mages of Mirelle worked out the weave; dwarven runemasons cut the iron. Nobody else could have built them, and for nine centuries nobody else was allowed to.

At the height of the Concord several hundred spires stood, from the Harbor Wards to the Frozen Crown. That is exactly why the Shattered Conclave chose them. On the night the Moon broke the twelve drove the whole network at once to draw down Orelis, and the backlash ran through every spire on the weave. Some burst. Some sheared clean through, like the one still humming on the Sundered Coast. Most simply went dark and stayed dark.

Re-lighting a spire is slow, expensive and occasionally fatal. Since the first link was restored in 341 AS each one has taken years: the stone surveyed, the iron re-cut, the lenses ground (by goblin hands, mostly, and I will not apologise for that) and the far end found awake. The Valenport Charter says a spire belongs to its Keepers, who are sworn to no realm and must carry anyone who pays the fare. Each of Veridia's working spires, at the Amber Riverlands, the Bloodsteppe and the Harbor Wards, is a treaty as much as a building.

Fewer than half are lit today. The rest wait on the ridges and in the jungles for somebody brave or greedy enough to wake them.

> The Keepers say a spire hums a little before it carries you. My clerk swears each one hums a different note. He has written them down. If anyone can read music, the Athenaeum would be grateful.

### The Star-Circles {#star_circles places=whispering_meadow_star_circle,blight_edged_star_circle,star_circle_barrow}
*Age II, from about 2,600 BS · the druids' answer to the spires*

When the mages of Mirelle began to raise the Way-Spires, the Root-Singers of Vael-Root and the druids of Sylvara objected. A spire, they said, takes the Loom where a city wants it to go. A grove lets it go where it goes. They planted their reply: rings of standing stones and silver-oaks at the old wild sanctuaries, tuned to one another by song over generations, so that a druid at one circle could step through to another.

The Star-Circles were never as many as the spires, and they were never centralised. Each circle has its own keepers, its own songs and its own temper. That is why so many survived the Sundering. The Conclave's backlash ran down the spires' iron; it had nothing to run down in a ring of living oak. A few circles were scorched, but most only fell silent for a season and woke again when the ash thinned.

Veridia has two. The circle of the Whispering Meadow above Brambleford is the gentlest in the world: halfling children dance in it at midsummer, which the druids allow, and leave bread in it at midwinter, which the druids eat. The Blight-Edged Star-Circle in the Ashen Marches is the opposite. Its keepers have been holding it against the blight for eighteen years, and the silver-oaks on its eastern side have turned the colour of old bone. When the druids there say they are tired, they mean it as a report.

What the druids of that circle do not say, unless they are asked twice, is that it stands on something older. There is a barrow under the hill, a ring of great stones with a chamber in the middle, and nobody's songs say who raised it. The rot in the Marches' trees was seen there first, coming up between the stones, in 594 AS. The druids grew a warden round the place where it came up, a silver-oak that could walk, and gave him the name of the eldest of them. Ansgar Hollow-Heart held the wound shut with his own roots. He has held it for eighteen years. The sap runs gold on one side of him and black on the other, and the keepers who went down to sing to him have not come back up to say which side is winning.

They do say, asked a third time, that the barrow had singers of its own. Nine stone beds stand there in a ring, and whoever lay in them got up when the rot came and has been walking the passages ever since, two by two, singing. The song has ten lines. Nobody has found a tenth bed. At midwinter the first light used to come in at the low door and run straight through the hill to the middle, and I would give a good deal to know who they let sit in the way of it.

A circle still answers to druids alone. The rest of us must take the spires and pay.

> I asked a druid how the circles choose where to send you. She said they send you where you were already going. I have been turning that over for nine years.

### The Ashen Blight {#ashen_blight}
*First seen in the Centuries of Ash · an epidemic since the Red Ashfall of 564 AS*

The Blight is star-ash that has learned to live. Fallen ash from the Pale Crown carries a faint resonance from the Astral Shard. Where it gathers in standing water, rotting timber or a pasture, it gets into sap and blood and changes them: deer swell and crack, wolves crust over grey, and people, if nobody intervenes, follow the deer.

There were outbreaks as early as the Centuries of Ash, but they were small and burned themselves out. The modern Blight begins with the Red Ashfall of 564 AS, when a Crown-Tide pulled a fragment of the old moon into the southern fens of Veridia. The fen-folk said the sky went red for a week. Within two summers the silver-birch country to the east was dying, and the Ashen Marches got their name.

Three orders of plague doctors came out of the crisis, and they still disagree about everything. The Hearth-Chirurgeons of Aurelia look for cures in clean sylvan sap and prayer. The Cinder-Masks of Valenport's magistrates burn what they cannot cure and pay bounties on infected beasts. The Ash-Reapers, of whom nobody admits to being one, gather blight-ichor for reasons best not guessed at. All three wear the beaked mask, which has made the work of historians much harder.

The Iron Quarantine Wall, the pyres of Ashbury and the sealed Abbey of Saint Veyn are the Blight's monuments. None of them has stopped it. Each has slowed it.

> A Cinder-Mask once told me the Blight has no history, only a body count. I have filed his remark under "history".

---

## Veridia: the Harbor Wards and the Downs

### Valenport {#valenport}
*Human capital of Veridia · a steading by about 6,800 BS · a Concord founder in 3,200 BS*

Valenport began as a beach. The first human traders of the Valen mouth hauled their boats up on the sand under the white cliffs of Sapphire Bay, because the reefs broke the swell and the river brought down timber. By about 6,800 BS there was a stockade, a shrine to Solarius on the headland where the Bastion Spire now stands, and a market where the fishermen of the bay traded with the coral-kin who lived beneath it. The Pelagians still come to the Exchange Wharf with pearls. They remember the beach better than we do.

In 3,200 BS Valenport sent one of the four envoys who swore the Silver Concord, and the next three thousand years made it rich, and then made it vain. The Concord city was built for people who expected to be looked at. It had the limestone terraces and the Grand Sea-Wall; the Long Aqueduct, which brought sweet water forty miles across the Suncoast Downs and strode into the city over the roofs on two tiers of arches; the Sea Road, a colonnade from the market to the Sea Gate, with a triumphal arch at its head; the Rotunda and its great dome; and two colossal kings at the ends of the quay, each taller than any tower in the city, so that every ship coming in passed between them. Late in the age the Valen Kings ruled from the upper ward, and their King's Causeway ran east to the river crossings. They were not grand kings, whatever their statues say. Their charters begin "by leave of the guilds", and the guilds made sure of it.

The Sundering nearly ended the city. The surge of Year 0 came over the sea-wall at night and drowned the lower ward to the second terrace. The last Valen King, Aurel the Fourth, was in the lower ward. The aqueduct broke on the downs; the cisterns filled with silt and the bones of the drowned. When the survivors rebuilt, they built on top. The Undercroft, where smugglers and worse now keep out of the Watch's way, is the old city, still standing under the new one, arch for arch. The giants above ground fared no better. The surge threw down the colossus on the far shore, whose head still lies in the bay across the river mouth, and cracked the Rotunda's dome, which has been under scaffolding for as long as anyone can remember.

Valenport governed itself after that, through the Admiralty, the guild halls and a council of magistrates, and it governed well enough to lead the First Lanterns. Its artificers stood with the ley-weavers of Sylvaris in 341 AS when the first spire was re-lit, and the Valenport Charter still sets the rules for every Keeper in the world. The merchant city of today lives inside the bones of the old one. Shops lean against the colonnade, washing hangs from the aqueduct, and the guilds patch Concord marble with timber and argue about who pays for the scaffolding. Valenport is the heart of the Bastion Accord: proud, lawful, crowded and very wary of anyone it cannot tax.

> The Admiralty's own history says the city was never taken in seven thousand years. That is true if you do not count the sea. The sea took it once and handed it back.

### The Undercroft Cisterns {#undercroft_cisterns}
*The drowned lower ward of Concord Valenport · under the harbour wards · sealed about 40 AS, never quite*

When the surge of Year 0 went out again, the lower ward of Valenport was full of silt to the first-floor sills. There were not enough hands left in the city to dig it out, and there was a winter coming, so the survivors did what tired people do. They bricked up the doors, threw brick vaults across the streets from cornice to cornice, and built their new houses on top. The Undercroft is what they covered. Quay Street still has its house numbers, and the canal down the middle of it still has water. The baths still have their tiles. On the drowned market a stall is still set out, and nobody I have asked will tell me who dusts it.

The great cistern is older than any of it. The Concord dug it to hold the water of the Long Aqueduct, and the masons, who were paid by the column, held up its vaults with sixteen columns taken from sixteen older buildings, no two of a height and no two capitals alike. A single shaft in the middle bay lets the daylight in. The city drew from it until about 230 AS, when the last keeper retired and was not replaced. He had said for years that the water was perfectly good and that it was what settled that worried him.

Below the street is the First Ossuary. The dead of the lower ward were carried there by the grave-wardens of the Dawnwarden, a shelf for every street, so that neighbours should lie by neighbours. The first of the wardens swore an oath to keep them in order. It did not occur to anyone to put an end date in it. At the far end of the nave is the King's Ward, where Aurel the Fourth, last of the Valen Kings, sat down on the night of the surge and said that he would go up when everyone else had. The water round his chair has never drained, although it stands well above the sea.

The smugglers came back for the wharf. The old low-tide harbour has a water gate of its own under the sea-wall, and since the 590s a quartermaster named Mags has run it by the book. The Admiralty knows. The Admiralty has counted eleven casks in every twelve for years. What the Admiralty does not know is that the road from the wharf to the harbour drain runs along Quay Street, and that in the last two winters the people of Quay Street have got up and objected. Her crew is cut in two. They fight it out at the bridges over the old canal, and one hears it in the great cistern.

Three ladders go down: the harbour drain, which is the one for beginners, the Cutlers' grate, and the bone-hatch by the Basilica, which is barred from below.

> In the bakehouse on Quay Street the ovens are cold and the counter is swept, and there was a loaf on it when I was there. I did not touch it. It was fresh.

### Saltwick Cut {#saltwick_cut}
*A salt mine off the King's Causeway · room and pillar · worked from 310 to 471 AS*

There is an old sea under the hill east of Valenport, a very old one, and it has been dry for so long that it turned pink. The miners of Saltwick cut it out in square rooms and left square pillars standing, because salt is strong and also because it is cheap. For a hundred and sixty years most of the fish that left Valenport left it in Saltwick salt.

In 471 AS they cut one gallery too low and the water came in. It came slowly, and everybody walked out except the tally man, who went back for the book. A crack in the roof of the last hall let the daylight in some winters later, and the pool under it has grown a fence of blue salt glass that nobody planted.

The wreckers moved in because it is dry above the water line, near the coast and not on the way to anywhere. They prop the roof with ships' ribs and shut the door with a hatch. Keziah Lanthorn leads them. Her father kept the Lighthouse of Solarius, and she took a lens with her when she left. By night they carry it to the cliffs. By day they hang a lantern in an empty hall, for practice.

> I saw a lamp burning over a sea chest with nobody near it, and I am glad to say that at my age one does not run towards things.

### Bellkeeper's Rest {#bellkeepers_rest}
*A burial house in the hills over Valenport · a string for every one of the dead · kept from 571 AS*

In the winter of 570 AS a fever went through the harbour wards, and it was a fever that looked like death for two or three days before it made up its mind. After the third funeral that had to be stopped, the magistrates did a sensible thing. They cut a house into the hill, laid everybody in it on their own slab, and gave every one of them a string. The strings go up to a bell, and the bells go to a keeper. Whoever was not dead had only to pull.

The keeper was Osric Knell. He wrote a line in his book for every night, and I have seen a copy of the first forty years of it, and it says "nothing" fourteen thousand six hundred times. Nobody had been buried too soon. The city was very pleased and stopped sending him his oil. Knell went on listening. He was a careful man, and it began to trouble him that a bell which has never rung and a bell which does not work sound the same.

So in the sixtieth winter he rang the great one himself, to see. It works. They have been getting up ever since, one for each ring, and they lie down again when they are left alone. He and his under-ringer are still on duty. If a string lies across your way down there, step over it.

> One grave was made in a hurry, by a family in a hurry, and it is not on the plan. I asked the family's great-grandson about it. He asked me who had told me about the string.

### The Lost Assay {#the_lost_assay}
*A silver mine on Assay Lane, east of Cinderwick · worked from 548 to 551 AS · never held any silver*

In 548 AS the assayer Corl Hask cut open a grey stone from this hill and wrote *silver* beside it in his book. It was a Tuesday and he had not slept. The company of the lane sold shares by the end of the week.

They dug for three years after a wall that shone. Every morning it was a little farther in, and brighter, and Hask weighed each basket and wrote the same word. When they broke through at last there was a hole in the roof, a pool under it, and the sun going up and down on the wet rock. Several of the men laughed. Hask weighed the next basket.

On the fourteenth of Emberfall 551 the hill came down between the hall and the stope. Sixty men had hung up their tags that morning, and nobody ever took one down again. Nineteen of them lived behind the fall for nineteen days. They set their lamps out in a row and dug towards the sound of the weights, because where somebody was weighing there had to be a way out. They were one good push short.

The shift goes on. The dead of the Assay carry baskets of grey stone to the scales, and those who lie under the rubble get up when they hear knocking. They do not seem angry. They seem behind. Weigh-Master Hask, as the company called him by then, is still in the weigh-house with his apron on, and the last line in his book was wet when I read it.

Since about 609 AS the customs house at Cinderwick has been getting bills with the Assay's seal on them, properly pressed. There was a warm loaf behind one of the walls. I do not think that the dead bake.

> I took one of the grey stones home. In the sun on the window sill it really does look like silver, for about an hour.

### The Lighthouse of Solarius {#lighthouse_of_solarius}
*On the Grand Sea-Wall · Concord stone, re-lit about 212 AS · kept by the Dawn-Watch*

The tower at the end of Valenport's sea-wall is older than the light in it. The Concord raised it around 2,400 BS as a signal tower, one of a chain of beacons that ran down the coast so that a message could pass from the Harbor Wards to the river mouths in an evening. Beacon Hill on the downs was another link of the same chain.

On the night of the Sundering the chain went dark. The surge took the keepers' lodge at the tower's foot, and for two hundred years of ash nobody had oil to spare for a light that no ship would see. Then, in about 212 AS, a knight-chaplain of the Dawnwarden named Ysolt Merrow climbed the tower with a jar of goblin lamp-oil and a vow. She swore the flame would not go out until the Pale Crown fell too. Her order, the Dawn-Watch, has kept the vow ever since. The lamp has twelve rays, one for each hour of the Dawnwarden's day, and has not been dark in four hundred winters.

That is not quite true, and the Dawn-Watch knows it. In 488 AS a storm cracked the great lens, and for nine nights the light burned bare behind canvas. The Watch says the flame never went out, which is so. The pilots say they could not see it, which is also so. The new lens was ground in Cinderwick, and the Watch paid for it in three instalments, the last of which arrived in 503 AS.

Ships bound for the Exchange Wharf still steer by it through the shoals, and the Dawn-Watch still climbs the stair at every dusk. They do not like visitors on the gallery. They like visitors who bring oil.

> Ysolt Merrow's vow is carved over the door. The last line has been chiselled out and re-cut at least twice. Nobody will tell me what it said first.

### Suncoast Downs {#suncoast_downs}
*Chalk country east of Valenport · Concord farmland · the Yeomanry's patrol since 380 AS*

The downs are the land Valenport eats from. Chalk hills roll from the city to the Valen, terraced for barley since the Concord and cut along the sea by white cliffs where harpies nest. People think of them as gentle country, and in daylight they are. They have also been fought over more often than any land in Veridia, because whoever holds the downs holds the city's bread.

In the Concord the downs were crown farms, worked by tenants and crossed by three great works: the aqueduct to Valenport, the King's Causeway east, and the chain of beacons along the coast. All three were broken at the Sundering, and the Centuries of Ash turned the terraces to scrub. Cliff-bandits held the coast road for most of Age III; the barrow-fields below the cliffs gave up their dead in the worst winters; and the Valen Kings' farms became nobody's.

The downs came back slowly, farm by farm, during the First Lanterns. In 380 AS the magistrates of Valenport raised the Yeomanry, freeholders who held their land in return for riding patrol, and the Yeomanry has kept the cobbles ever since. Their sergeant's tally-board at Millwright's Crossing is the nearest thing the downs have to a chronicle: every wolf, gnoll and highwayman since 380 AS has a notch on it somewhere.

The White Griffin on the hill above the Causeway is younger than people like to think. The Yeomanry cut it in 412 AS, down through the turf into the chalk, a hundred and forty metres from beak to tail. The riders wanted the bandits on the coast road to know whose downs these were. Chalk goes green if it is left alone, so every seventh summer the farms send their children up with brushes and buckets to scour it, and the Yeomanry sends the cider. It has no feet. The foreman always said that they are there, and that the grass is long.

Today the downs are safe enough by day and less so by night. The barrows still whisper. The harpies still scream. And the Redjaw gnolls, who once kept to the pines of the north, have started to come down to the cookfires on the downs, which the old notches on the tally-board say has happened before, and ended badly for somebody.

> The Yeomanry's tally-board was replaced in 501 AS when it ran out of room. The old board is in the Crossing's inn, behind the bar, under the shelf of good cider. I have read it from the end. It is the only history I have ever had to read lying down.

### The Downs War {#downs_war places=hurdle_muster,cartwreck_camp,thornside_muster,toll_camp,broken_wheel_muster,halter_camp}
*The Valenport Yeomanry against the Cliff-Bandits · Suncoast Downs · since the spring of 630 AS*

It started with one cart. In the spring of 630 a miller's waggon was stopped on the Causeway, and because the axle was gone the bandits could not take it down to the cliffs as they usually did. They dragged it into a sheep pasture south of Millwright's Crossing and sat down behind it. The Yeomanry came to fetch it. Neither has gone home since, and there are fourteen carts there now.

That pasture is called the Hurdle Field, after the hurdles, of which four are left. Half a kilometre farther south is the Thorn Hedge, which the bandits cut down to make a toll-gate and the Yeomanry cut down to make another facing it. A woman called Mother Quill still takes a penny from anyone who walks through, and gives receipts. The hard end is out west at the Broken Wheel, below the high downs, where the grain road passes behind the Yeomanry's camp. Whoever holds that road decides what bread costs in Valenport, so the people who fight there are the ones who have done it before.

The Yeomanry take help from anyone they have no quarrel with. The city's own rules apply, which means humans and halflings first, elves, dwarves and sylvan after them, and goblins and giantkin if they are polite. The Cliff-Bandits will have anyone the Yeomanry do not count as a friend. That is a great many people, and some of them have turned out to be very good at it.

It is not a cruel war, as these things go. Both sides stop to let sheep through. But it does not end either, because every time one side is driven back to its gate and loses its serjeant or its chief, the other goes home to celebrate.

> Mother Quill charged me a penny to write this down. I have the receipt.

### Millwright's Crossing {#millwrights_crossing}
*Village and coach inn on the King's Causeway · founded 402 AS on Concord footings*

Millwright's Crossing is where the Watch-Road leaves the King's Causeway for Oakhaven. There was a crossing here in the Concord, a posting-house with stables for the royal riders, and its footings are still under the inn. But the village takes its name from Hobb Carran, a millwright out of Valenport, who came in 402 AS with an ox-cart and a grant from the magistrates to build a mill on the stream and a well for the coaches. He built both, then an inn because the coach drivers kept sleeping in his mill.

The village grew around the well. It is a good well: dug deep into the chalk by the Concord, cleared by Carran and kept clear by every alewife since. Coaches change horses here, the Yeomanry musters here, and anyone who wants news of the downs goes to whoever is sitting by the well. For the last thirty years that has been Tobin Marsh, who will tell you he is not old and who has watched the downs longer than most of the Yeomanry have been alive.

The Crossing has burned twice: in 447 AS, when cliff-bandits fired the stables, and in 538 AS, when an ostler dropped a lamp. The second fire did more damage. Both times the inn was rebuilt larger, and the stable doors now open outward, which is the sort of lesson a village learns only once.

It is a small place with a long memory. The Yeomanry's tally-board hangs in the inn, and Carran's first millstone is set into the floor of the yard, worn smooth by four hundred years of boots.

> Carran's grant from the magistrates says "a mill, and a well, and no tavern". The inn has an official name, the Carran Rest House. Nobody has called it that since 403 AS.

### The Broken Aqueduct {#broken_aqueduct}
*Concord water-line to Valenport · built about 2,700 BS · broken in Year 0 AS*

The arches marching across the downs once carried sweet water from the springs of the upper Valen to the cisterns under Valenport, forty miles at a fall of one finger in a hundred paces. Concord engineers built it around 2,700 BS from Suncoast marble, and for nearly three thousand years it never ran dry. Valenport grew as large as it did because of it.

The Sundering broke it in a dozen places. The shock threw down whole runs of arches and cracked the channel along most of its length, and the survivors in the city were too busy to mend it. By the time anyone could, the springs had shifted and the cisterns were full of silt. Valenport has drunk from wells and rain-tanks ever since, and has been proud and thirsty in roughly equal measure.

There have been three serious attempts to repair it, in 366, 449 and 521 AS. Each one ran out of money where the line crosses the deep coombe north of Beacon Hill. The masons' marks of all three can still be seen on the piers, one above another, like the rings in a tree. The last survey suggested re-routing around the coombe. The magistrates thanked the surveyor and asked what it would cost, and the surveyor has not been seen in the council chamber since.

Today the aqueduct is a landmark, a shelter for shepherds and a haunt of the will-o'-wisps that seem to like old channels where water ought to be. A sailor once told me she could find her way home from sea by the shape of the missing arches against the sky. That may be the most useful thing the aqueduct has done in six hundred years.

> One of the 449 masons cut his name, Edric, into a pier and added "I will finish this". It is very neat lettering. The pier beside it fell in 470.

### The Sea-Cliff Roosts {#sea_cliff_roosts}
*In the chalk below the downs · egg-gatherers from about 380 AS · harpies since always*

The sea has been at the chalk of the Suncoast for longer than there has been anybody to mind. It has made a run of caves there, one above another, with windows over the surf, and the harpies found them first. The people of the downs found them second, in the hungry years after the Moon-Sundering, when a harpy's egg fed a family for two days. They cut a stair from the cliff top, hung ropes from every ledge, and made one rule. It is cut in the wall of the first cave: leave one in every nest. She counts.

For two hundred years the rule was kept, and the gatherers and the harpies got along about as well as a landlord and a tenant who both believe themselves to be the landlord. Then eggs came into fashion in Valenport. Gatherers from the city came down with bigger baskets. In 598 AS the harpies took the stair back in a morning, and several of the gatherers are down there still, on their ropes.

Mother Skerry has the top cave, which is open to the sky and to the sea. She built her nest in 601 out of the lugger *Fair Wind*, which had a good deal of brass on her. The crew of eleven were let go. She kept a button from each, on a line, and it is thought that this is a receipt.

> I left my hat on the third ledge and one egg in every nest. When I looked back there were two harpies looking into the hat. They seemed to be counting it.

### Beacon Hill {#beacon_hill}
*Watchtower south of the aqueduct · a link of the Concord coastal beacons · unlit since Year 0 AS*

The tower on Beacon Hill was one link in the Concord's chain of signal fires, which ran from Valenport's sea-wall down the coast to the river mouths. Each tower could see the next. A fire on the sea-wall at sunset could tell the lower Valen by the end of supper that a fleet was in the bay, or a plague ship, or the king's own barge. The chain was lit for fleets, for festivals and, in 1,140 BS, for a whale stranded on the Suncoast sands that the whole coast turned out to see.

After the Sundering the chain was never lit again. The towers on the lowland coast fell or drowned; the beacons on the hills simply had nobody to answer. Beacon Hill's tower was used as a cliff-bandit lookout for much of Age III and as a sheepfold for some of Age IV. The iron fire-basket on the roof was taken down in 455 AS and sold in Valenport by weight.

People on the downs still say the tower was lit when the ships came in, and that is true. They also say that on certain nights a fire burns on its roof with nobody to feed it, and that ships which see it should turn back. I cannot confirm this. I can tell you that the Yeomanry patrols the hill more often than it patrols anywhere else on the downs, and that none of them will say why.

From the top you can see the aqueduct, the barrow-fields, the sea and, on a clear day, the Lighthouse of Solarius burning at the end of the sea-wall. The Concord built its towers to see one another, and they still do.

> The sold fire-basket turned up in 590 AS in a Valenport bathhouse, where it heats the water. The bathhouse is very popular with old soldiers. I suspect they know.

### Old Mariner's Barrow {#old_mariners_barrow places=old_mariners_barrow_delve}
*Barrow field below the sea cliffs · Concord-era graves of Valenport's sea-captains*

The three grass-backed barrows on the downs belong to the Old Mariners, the pilots' brotherhood of Concord Valenport, who held the right to bring every ship over the bar of Sapphire Bay. They were rich, they were proud and they liked to be buried where they could watch the water. Their captains went into the barrows facing the sea, in their best coats, with their sounding-leads and their lanterns, between about 1,800 and 200 BS.

After the Sundering the brotherhood failed with the ships. Its rights passed, after much argument, to the Mariners' Guild of today, which still claims the barrow field and still pays the Yeomanry to keep the sheep out of it. The sheep come anyway. Nobody can stop the sheep.

The barrows were first robbed in about 150 AS, during the hungriest years of the ash. That was when the dead began to walk. The downs folk believe the captains rose to fetch back what was taken. A scholar of Mirelle who studied the field in 512 AS thought it more likely that star-ash had settled into the opened graves. Either way, the ivory dead have come up out of the barrows on dark nights ever since, and they walk towards the sea and stand on the cliff edge until dawn, as if waiting for a ship that is late.

The Yeomanry's advice, which I share, is to keep well clear after dusk. The Mariners' Guild's advice is the same, with an additional clause about salvage rights.

A captain of the brotherhood lay under his own ship. She was drawn up from the bay, turned over and let into the chalk as his roof, and the hands who had no family were laid on the benches below. The brotherhood had a law for it, *down with the captain, down with the crew*, and it still holds: when one of them pipes, his crew gets up, and when he falls they lie down again. Bosun Haldrick, who never had a ship of his own, keeps the stair to the great one.

> Captain Teague of the *Patience* was buried with his ship's cat, in a small lead coffin of its own. The robbers left the cat alone. That tells you something about robbers, or cats.

---

## Veridia: the Vale and the Pineward March

### Brambleford {#brambleford}
*Halfling capital in Brambleford Vale · burrows from about 7,000 BS · a Concord signatory by 2,600 BS*

The halflings say they did not settle Brambleford Vale; they woke up in it. The temple histories agree, in grander language: the halflings blossomed in Veridia's sheltered hills under Aurelia's warmth and Sylvara's green, and the oldest burrows above the river bend may be nine thousand years old. Nobody can say for certain, because halflings do not leave old burrows. They extend them. The Tumblewick smial has rooms from every age of the world, and the family argues about which is the kitchen.

Brambleford signed the Silver Concord around 2,600 BS, after four hundred years of being asked. The delay was not reluctance. The Moot of the Vale had to agree, and the Moot meets only on market days and only after lunch. Once in, the vale did very well. Concord roads brought buyers for its cider, cheese and pipe-leaf, and Concord engineers built the stone bridges over the trout streams that the Shire-Wardens still keep in repair.

In the Centuries of Ash the vale did something no other people managed. It disappeared. The druids of the Whispering Meadow drew Sylvara's mists down over the hills, the hearth-priests of Aurelia warded every door, and for two hundred years travellers on the Causeway found a fog where the vale should be and went round it. The halflings ate badly, kept warm and kept quiet. When the mists lifted in about 220 AS, Brambleford had lost fewer people than any realm in Veridia, and had invented eleven new recipes for turnip.

The Great Mill on the river bend was built in 371 AS and serves as council chamber, tavern and granary at once, which tells you how halflings govern. Today the Shire-Wardens keep the bounds against gnolls and boars, and the vale welcomes almost anyone who wipes their feet. In the hills to the west the Wardens keep one more watch, over the Hollow Sun, an old clock under the ground that the vale would rather not talk about.

The merry-go-round on the green is older than anyone who rides it. The carver Dilly Tumblewick made it in 402 AS for the Moot, to keep the children quiet until the vote was over. It carries a goose, a pig, a snail, a hare, a trout and one pony, because the Moot had asked for ponies and Dilly had asked who would check. By the second session the Moot was voting on it, sitting down, and the children were waiting their turn. Nobody has yet found what drives it. The miller says it is the river. The river is some way off.

> I counted six homes on the hill above the mill in the painting. The miller counted eleven. We were both right: five of the doors open into the same burrow. Halflings consider this obvious.

### The Hollow Sun {#hollow_sun}
*An underground sun-clock in the hills west of Brambleford · built about 880 BS · stopped on the last day of summer*

In about 880 BS a priestess of Solarius named Solenne persuaded the Moot of the Vale, the Concord's astronomers and a remarkable number of halfling stonemasons to build her a clock under the hill. A mirror shaft brought the noon sun down into a court where a great dial told the hours; a water clock kept them through the night; and in the Ephemeris, a library of brass charts, the astronomers recorded every eclipse that had been and every eclipse to come. The halflings called it the Hollow Sun and set their market days by it for eight hundred years.

The clock's end is a halfling story, which means that it is told kindly and that the facts are in the footnotes. Solenne lived very long, as priests of Solarius sometimes do. In her last years she could not bear to let the summer go, and on the last day of one summer she stopped the clock. The vale says she would not bury the last day of summer, so she buried the sun instead. The Ephemeris showed an eclipse due the next morning. Archivist Ved, her clerk, struck its date from every chart but one, and the eclipse came anyway, and the mirror shaft brought the black sun down into the court. When the Sundering came, the water clock overflowed, and the lower halls have been flooded ever since.

The Shire-Wardens kept a watch at the clock until the night watch ended at sunrise and nobody came to relieve the last warden, Meret, who has stood there since. Above the drowned water clock the watch cut a dry inspection way; the Watch Gate leads in by it. The watch did not guard the court alone. Solenne's masons cut guards of brass and pale stone, with a lens for an eye, that stood in rows along the walls and woke for whoever came at night. Most of them have gone dark. The Pickers' Gate leads into the arcade, where scavengers prise the hours off the small copy of the dial. Their leader, Nix the Sunpicker, has carried eleven of them off to a room that only he knows, and wears a tooth of the twelfth, which will not come loose. Further in, the counterweight of the dry cistern has learned to walk, and beyond the flood the oldest meridian still points to the black sun, where Solenne the Unsetting waits.

Below the court the household is still at work. Nobody dismissed it. Drawers carry pails of nothing up from a dry cistern to a wheel that lifts them down again. Clerks copy the year that Ved burned, and strike out the same day on every sheet. Acolytes swing the censer for a sunset that is late, and the bearers of the shade hold up the black disc that Solenne had put before the sun when the real sun would not wait. Every few minutes the clock remembers the eclipse. Then every lamp that hangs on it burns red for as long as it takes to say a short prayer, and the dead stand straighter and strike harder. The man who built the water clock did not care for this. He kept a lamp of his own, of white glass, and there are a few more of them in corners where a tired person might sit. The debtors who worked off what they owed the temple had a different answer, and dug it with spoons.

There was a child. The Moot's footnote says only that Solenne had promised somebody that it would stay summer. Behind the black sun is a room with a wheat field painted on its wall, and a table laid for two.

> The Moot's record of the clock's last day is one line long: "The sun did not come up in the Hollow today. Market postponed." Halflings have a gift for proportion. I envy it.

### The Mill-Race {#the_mill_race}
*The old mill under the hill west of Brambleford · built about 1,300 BS · burned 588 AS*

Before the Great Mill there was the old mill, and the old mill was mostly underground. The halflings of the vale wanted more fall than their river had to offer, so they dug for it. A leat led the water off the river and down into the hill, a pit was sunk for a wheel nine metres across, and the spent water ran away through a tail race as wide as a street and came out in a pool under a waterfall. Only the roof ever showed. Halflings regard this as a natural way to build a mill.

It ground the vale's corn for the best part of two thousand years. It was too far from the taverns to be loved, and once the Great Mill stood on the river bend it was kept on mainly for the look of the thing. In 588 AS a flour store caught a spark. The roof went up and the hill came down through it. The miller, who was at his second breakfast, was unhurt. The leat was shut and the river put back, but nobody had told the springs in the hill, which had been running into the wheel pit for centuries without anybody noticing. They kept coming. The wheel still turns, the stones still turn with it, and there has been nothing between them for twenty-four years.

There were fourteen sacks of flour in the loft, according to the books. Goblin scrap-pickers from the gully by Briar-Hollow found them, and have been stealing them ever since, chiefly from one another. Their leader is Snagg, who found the miller's hat and drew the obvious conclusion. What the gang does not steal from itself goes to the rats. The old meal chute never quite stopped running, and in the cellar at its foot the meal has caked into a hill with streets in it, where the mill rats have been born warm and fed for some two hundred generations. Mother Middlings is as long as a flour sack. The goblins call the rats thieves. The rats have been there longer. The two meet between the stones and the gate winch most days, and neither has ever won.

The miller kept a fifteenth sack, which is not in the books, and somewhere to sit down with it. Nobody else at the mill knew. After the fire the miller mentioned it to nobody but me, and only to ask whether the bread had burned.

The eel-catcher's cellar on the tail race has gone to the snapping turtles. The pool at the bottom belongs to Old Grindstone, whose shell is the size of a millstone and has been mistaken for one at least once, by the miller's grandfather, who tried to have it hauled out. The crew he hired left by the way they had come, rather faster, and their tackle still stands where they stopped for a beer.

> I stood in the wheel house for an hour. It is the only ruin I have ever visited that was still at work.

### Barrow-Hill {#barrow_hill}
*A chief's grave in the west of the vale · bog oak and wattle · raised about 2,500 BS*

About 2,500 BS a people came up the river into the west of the vale, asked the halflings very politely for a hill, and were given one. They stayed for some generations and moved on, nobody knows where. Barrow-Hill is the only thing they left. It is a grave built as a village. Under the hill stands a street of houses, split logs below and woven hazel above, with ridge-poles and thresholds and a hearth in each, and in the houses lie the dead in log boats, with their bowls beside them. There was a bog here when it was made. The bog is gone, but it had already done its work: the oak has turned as black and as hard as iron, and the people are extremely well preserved.

They were buried with everything they would need, and with somebody to keep the list. The great pot in the first house is pressed all over with little marks, a knife, a cloak, a wagon, four oxen, and Archivist Ved of the Hollow Sun once worked out that it is an inventory. He proposed to check it. The Moot of the Vale proposed that he should not. Halflings from the nearest farms have always left a bowl of porridge at the kerb, on the principle that one does not have to know one's neighbours to be civil to them. It has since turned out that the river people held the same principle. Behind the chief's house is a room with a low table laid for four, and two beds no longer than a barrel.

In 594 AS a man with a spade dug in from the side and took one thing. Nobody has established what. The lamps in the houses lit themselves that night, and burn green, and have not needed filling. The sleepers got up. In the wagon house the Seated Wife has turned her chair to face the door, and in the last house Ulwen Bog-Crowned, whose hill it is, has begun to count. Those who are not up yet lie with their lids on, and the lids knock when somebody hurries by.

An oak has come down through the roof since, in the round hall in the middle, and stands with its roots among the houses. The dead have hung lamps on it.

> The robber left a warning scratched beside the way in. It says: "Dont take the pot. The pot is a list." In fifty years of reading inscriptions I have not met a better one.

### Cider-Press Commons {#cider_press_commons}
*Orchard village of Brambleford Vale · a common press since 1,400 BS*

The Commons are the vale's orchards and the great press that serves them. By old Moot law, any halfling who grows apples in the vale may press them here, and pays the press in cider, one jug in ten. The rule has stood since about 1,400 BS, when the families of the upper vale got tired of carting their apples to the mill and built a press of their own out of Concord oak and a ship's capstan.

The press has been rebuilt four times, and it still turns on the same capstan. The orchards around it are old enough that some trees have names, and the oldest, Grandmother Russet, was already called old in a Concord tax roll of 312 BS. She still fruits, a little, in good years. The village holds a small feast when she does, and a larger one when she does not, to cheer her up.

The Commons' quarrels are the vale's quarrels in miniature: who may graze the common strip, whose hedge is whose, whether the Merchant Guild's seed loans are a help or a trap. In 559 AS the argument over the common strip came to blows for the first time in living memory, and the Moot sat for nine market days before anyone would say sorry. It is still not entirely settled.

In autumn the whole vale smells of the Commons. The press runs day and night, the Shire-Wardens double the watch on the orchards because the boars come for the windfalls, and nobody gets any sleep.

> The Concord tax roll lists Grandmother Russet as "one apple-tree, old, of no value". She has outlived the Concord, the roll and the clerk. I like to think she knows.

### Briar-Hollow Thicket {#briar_hollow places=briar_hollow_thicket}
*Bramble wilds of Brambleford Vale · fey ground since before the halflings*

Briar-Hollow is older than the hedges of the vale and older, the druids think, than the halflings. Bramble walls taller than a rider close around a mossy hollow where rings of toadstools come and go overnight. Halfling children are told the thorns move when nobody looks. Halfling parents believe it too, which is why nobody has ever tried to clear the thicket, and why the vale's hedges end politely a long stone's throw from its edge.

The Shire-Wardens' records mention the Hollow first in 1,920 BS, when a shepherd went in after a lamb and came out three days later insisting he had been gone an hour. Similar accounts turn up every generation or so. The sprites who live in the thicket are not wicked, only bored, and the briar-spriggans are not hostile, only territorial. The giant thorn-boars who root there in autumn are both, and worse.

In the Centuries of Ash the Hollow was the one place in the vale the mists did not cover, and the halflings kept well away from it. Since then the Wardens have treated it as a boundary rather than a threat: if the sprites are cheerful, the vale is safe; if the spriggans come out to the edge, something is wrong elsewhere. In 571 AS they came out in daylight for the first time in a century, a week before the first Redjaw scouts were seen in the north orchards.

Goblin scrap-pickers have lately set up in the gully nearby, sorting what the vale throws away. The sprites find this hilarious. The goblins do not.

> A Warden once left a jar of honey at the edge of the thicket as an experiment. The next morning the jar was full of thorns. She tried again with a jar of cider, and the next morning the jar was empty and the Hollow was singing. Draw your own conclusions about fey diplomacy.

### Oakhaven {#oakhaven}
*Human frontier capital of the Pineward March · an oak-vale steading by 6,500 BS · a Concord signatory*

Oakhaven was built by people who wanted to be left alone and found that the forest did not care. The first steaders came up the rivers from the coast in about 6,500 BS, cleared a vale of oaks among the pines and built a hall of fieldstone. The temple histories credit Aurelia with the hearth; the steaders credited their axes. Both were needed. The Pineward March has always had wolves, bears and worse, and Oakhaven has always had a palisade.

The vale signed the Silver Concord within a few centuries of its founding, and the Concord built its watch-road north through the March to the timber passes, with towers along it. Gnollcrag was one of them. Oakhaven became the March's market: timber, furs and horses went down to the coast, and salt, iron and news came up. Its rangers were already famous in the Concord, which hired them to guide its surveyors over the ridges.

Oakhaven survived the Centuries of Ash by burning the forest. That is the blunt way to say it. The steaders cut a ring of clear ground around the town and kept braziers lit on the palisade through two hundred years of dim noon, and whatever came out of the pines in the dark met fire and steel. The stumps of that ring are still there, grey and huge, under the logging clearings. During the First Lanterns, Oakhaven's rangers were the ones who walked the roads to Brambleford and Valenport again and found them still there.

Fort Oakhaven today is the frontier garrison of Veridia's north. The rangers watch the east road, the militia keeps the walls, and the two argue about whose job the dark is. The shrine of Aurelia inside the gates has been burning since the first hall, or so the priests say.

> The painter sent a pressed oak leaf in the bill for her picture of Oakhaven. Our clerk filed it under timber imports. I went to look for it last spring and found it, and found that someone had also filed the bill under botany.

### Gnollcrag Warrens {#gnollcrag places=gnollcrag_warrens}
*Under the Pineward March · a Concord signal-tower and cistern · a Redjaw den for three generations*

The limestone tooth north of Oakhaven was a Concord work long before it was a den. Around 2,200 BS the Concord built a signal-tower on the crag to guard the northern timber pass, and cut a great cistern beneath it so that the garrison could hold out through a siege. The tower spoke to Oakhaven by mirror in the day and fire at night; the cistern held enough water for a hundred soldiers for a year. It was never besieged.

After the Sundering the garrison went home and did not come back. For six hundred years the tower crumbled and the cistern filled with rain, and the only residents were bats and the ivory dead of the watchmen who had not gone home. Then, about three generations ago, in the 530s AS, the Redjaw gnolls came down from the north ridges, found the cistern and started digging.

They dug well. The Redjaws have turned the Concord's vaults into a spiralling warren, a shaft and a flooded brewery, with kennels for their war-hyenas and a hall for their chief. From it they raid Oakhaven's logging camps and Brambleford's orchards, and every few years the rangers and militia go in and drive them deeper, which so far has only made the warren larger. Their present chief, whom the rangers call War-Chief Ironmaw, carries a Concord greatsword taken from the old garrison's armoury. The gnolls believe it makes him unkillable. So far the evidence is on their side.

Lately they have not been raiding but preparing. The rangers hear war horns under the crag, a new one at every watch, and a scout who got as far as the lower halls saw a pine trunk on four wheels with an iron head. There is only one gate in the north that such a thing would fit.

The tower's log ends in the middle of a page. Oakhaven has always taught that the garrison marched home in good order. The rolls count thirty-one who left and twenty-two who arrived, and a cistern of that size needs a sluice, a sluice needs a keeper, and a keeper needs a way to walk. No gnoll has mentioned one. Perhaps nobody has asked.

The rangers mark the way down by the scraps of red cloth the gnolls tie at every turning. The red, I am told, is a warning to other packs. To us it is a map.

> Three scouts described Ironmaw's throne to our painter. They agreed on nothing but the smell. I have put all three descriptions on file. The smell I have left to the painting.

### The Griffin Shelf {#griffin_shelf}
*In the lip of the sea cliff north-west of Oakhaven · four hundred metres up · term begins in spring*

Griffins are hatched knowing how to do almost everything except land. The Pineward griffins leave their first jumps on the crag above Split-Tooth, where the ravine is only deep enough to teach a lesson, and those that pass go on to the Shelf, where the sea cliff is four hundred metres high and there is time to think. It is a string of ledges and nest caves in pale limestone, orange with lichen, with old branches run out over the edge. The branches are worn smooth in the middle, where thirty centuries of claws have changed their minds.

The Pineward Rangers have had a hide there since 540 AS, a bench, and a plank with every fledgling's name burned into it. They will tell you that they do not interfere. In 609 one chick fell off the lower shelf four times in a week, and was carried back up four times by the same ranger, who gave her the name that is on the plank. Not Again has grown to a full griffin. She has the highest nest, she has three eggs in it, and she has not forgiven anybody for the lifts. The sling they carried her in still hangs in a room inside the rock, behind a wall that the rangers would rather you did not lean on.

A griffin's primary feather fetches four silver in Valenport, and an egg a good deal more. Since the summer a climber named Corin Halfrope has been working up the ledges with his friends. They hold the feather cave, the griffins hold the old nest across the cliff from it, and the two parties meet on the flying school between them, several times a day and never politely. The wind on the Shelf is a poor friend to thieves. It is a schoolmaster, and it has begun to take an interest in their form.

> I was told that the view would take my breath away. It was the last ten metres of the climb. The view merely looked on.

### Split-Tooth Ravine {#split_tooth_ravine}
*On the Pineward Watch-Road · a cleft ridge · a griffin school since before memory*

The ridge here splits like a cracked molar, and the Pineward rangers say it did so in a single night. Their story is that a Stoneborn giant of the Elder War, fleeing north, caught its heel on the ridge and broke it. The geologists of Khaz-Dûrn, who visited in 498 AS, say frost did it over ten thousand years. The rangers say the dwarves did not look at the heel-print. The dwarves say it is a rock.

Whatever split it, the ravine is the best flying school in the March. Young griffins learn to fly off the crag above, launching from the high lip and catching the updraught that rises out of the cleft. They have done so for as long as anyone has kept records, and the Concord's surveyors noted the nests in 1,600 BS. The ravine is where the griffins of the Amber Riverlands come from, and the grown ones remember it: in spring an adult griffin will sometimes circle the crag for an hour, watching the young ones fall, and then fly home.

The cave at the foot of the scree has been a bear den for nearly as long. Rangers who have to go past it in winter carry honey. Rangers who forget the honey move quickly.

The ravine runs on behind the den, a good deal further than it looks from the road. The pines on both lips have been falling into it for centuries, and since about 590 AS spiders have been tying them together. Under that roof the Nettlecoil family keeps a larder, a nursery, and at the far end a court, where the Dowager Nettlecoil sits between the two halves of the tooth in a web nine metres across. For most of that time the bears and the spiders had an understanding, which consisted of the bears not having noticed. It ended last autumn, when the Nettlecoils hung up a full honey pot with a yearling still attached. Since then the two halves of the ravine have been at war over the ground in the middle, and neither side has any quarrel with a stranger who hits the right one.

The Watch-Road climbs past the ravine on the north side, and the rangers keep a post there to watch both the road and the sky. Their log is mostly griffins and weather, with a gnoll scout now and then. Lately the gnoll scouts have outnumbered the weather.

> The rangers have named every griffin that fledged here since 540 AS. The names get worse as the log goes on. The 609 hatchling is called "Not Again".

---

## Veridia: the Amber Riverlands

### The Amber Riverlands {#amber_riverlands}
*The middle Valen · Concord crossroads · neutral ground of the Merchant Guild since 430 AS*

Every road in Veridia comes to the Amber Riverlands sooner or later. The slow golden Valen runs through a broad valley here, the King's Causeway crosses it, and the old roads to Oakhaven, Brambleford, the fens and the Bloodsteppe all meet within a day's ride of the river. The colour, by the way, is the river's own: it runs over beds of amber-brown clay washed down from the eastern hills, and in the evening sun it looks like honey. The Concord poets made a great deal of this. The ferrymen make a great deal of the mud.

In the Concord the valley was the heart of the Valen Kings' realm and the Way-Spire on its river island tied Veridia to the world. After the Sundering it was nobody's. The spire went dark, the Causeway's bridges were held by whoever had the most spears, and for three hundred years a merchant crossing the valley paid a toll to every gang between one bank and the other.

The Merchant Guild of Veridia ended that, not by fighting but by buying. Between 410 and 430 AS the Guild bought out, bribed or hired every toll-gang on the Causeway, rebuilt the inn at Wayfarer's Rest and declared the whole crossroads neutral ground. Its terms are simple: keep the peace on the road, pay the Guild's toll and nobody else's, and you may trade here whoever you are. The West Way-Spire was re-lit in 452 AS under the same terms, with Keepers sworn to the Valenport Charter.

The peace holds on the road and nowhere else. Off the Causeway the Red-Briar gang takes its own toll, river crocodiles take cattle, hill giants wander down from the east, and an apex griffin on the crags takes what it likes. The Guild's view is that this is good for business. People pay more for a safe road when they can see the alternative.

> The Guild's founding charter has a clause forbidding "any toll upon the river itself". It was added after a ferryman tried to charge the Guild's negotiators for crossing. He was hired the same afternoon.

### Wayfarer's Rest {#wayfarers_rest}
*Crossroads inn on the far bank of the Valen · the Guild's house since 430 AS*

Wayfarer's Rest has been an inn longer than it has been anything else. The Concord built a posting-house here around 900 BS, where the King's Causeway climbs out of the river valley on the eastern bank; the Valen Kings stopped here on their progresses, and one of them died here of a surfeit of eels in 214 BS, which the inn has never been allowed to forget.

The Sundering left the house standing and the road around it in ruins. For three centuries it was a fortified farm, a bandit hold, a ruin, a waystation for whoever held Three-Arches and, for a short and unhappy year in 389 AS, a temple of Morvath. When the Merchant Guild made the crossroads neutral ground in 430 AS, it bought the ruin for less than the price of a good horse and rebuilt it as the house it is now: a great common room, stabling for sixty, a strong-room for caravans and a binding stone in the yard, so that travellers who fall on the roads wake up somewhere they can buy breakfast.

The Rest is the Guild's house in all but name. Its innkeeper is always a Guild officer; its ledger records every caravan that passes; and its common room is where most of the deals of the Riverlands are made, over the eel pie that the kitchen still serves, out of defiance. Caravans riding the Causeway try to make the Rest by dusk. Those who cannot make cold camp half a league short, by the ring of river cobbles on the verge, and arrive at breakfast looking sorry for themselves.

Since 599 AS there is a balloon at the edge of the village. Two goblin brothers, Fizzo and Brint Tatterwick, put it up over a single night, and by breakfast the Guild had forbidden it, inspected it and gone up in it, in that order. It is tied to a steam winch and goes no higher than the rope. The ride is free. The brothers sell the Guild a list of every caravan on the Causeway, a full day before it arrives, and the Guild has stopped asking when the balloon will leave.

> The binding stone in the yard was a Concord milestone before it was a binding stone. The distance to Valenport is still cut into its face. It is wrong by three miles, and has been since the Causeway was re-routed in 433 AS. Nobody has ever complained.

### Three-Arches Toll Bridge {#three_arches places=three_arches_toll_bridge}
*Concord stone over the lower Valen · older than the Causeway it carries*

The bridge is three arches of grey Concord stone, and it is older than the road on top of it. Concord engineers built it around 2,300 BS to carry the river road over the Valen. When the Valen Kings laid the King's Causeway some two thousand years later, they simply widened the deck and ran the new road across. If you look under the eastern arch you can see the join: grey Concord stone below, yellow Valen limestone above, and the masons' marks of both.

It was built to last and it did. The Sundering shook the valley hard enough to drop every timber bridge on the Valen, and Three-Arches lost only a parapet. That made it the most valuable crossing in Veridia for three hundred years, and the most fought over. Between 40 and 430 AS the bridge changed hands, by my count, nineteen times. The gangs who held it built towers at each end, cut murder-holes in the deck and took a toll from everyone who crossed, which is how a bridge became a toll bridge in the minds of the whole valley.

The Merchant Guild bought the bridge in 418 AS, from a gang captain called Hesk who was by then too old to fight for it, and kept the toll. A copper a wheel and a silver a wagon has been the price ever since. Foot traffic crosses free, which the Guild calls generosity and the gangs called good sense: nobody fights a bridge over a pedestrian.

The toll-keeper will tell you the river takes its own toll from anyone who tries to ford below the bridge. That is not a curse. It is the current, which runs fast and cold under the arches and has drowned more travellers than all nineteen gangs together.

> Hesk's bill of sale is in the Guild archive. It sells "the bridge, the towers, the toll and the river under it". The Guild has never tried to collect on the river. Hesk was a better lawyer than they knew.

### The Mist Ferry Cellars {#mist_ferry_cellars}
*Under the bank of the Valen, north of Wayfarer's Rest · six ferries deep · closed since the winter of 418 AS*

There was a rope ferry here for three hundred years, because the bridge downstream belonged to whichever gang had the most spears and the river belonged to nobody. The ferrymen were a careful family. When a boat wore out they did not break it up. They dug a cellar in the clay, turned the boat over and used it for the roof. The next boat went under the first. By the end there were six of them, winding down round the well through which each had been lowered, to a landing below the bed of the river. The family kept the ropes there, the fares, and anything they did not wish to discuss with a gang. Visitors have always counted five boats, and then only if they count the one that is still afloat. The family said six, and smiled.

In 418 AS the Guild bought the Three-Arches bridge and let walkers cross it free. The news came up the river at about noon. The last ferryman heard it, looked at his passengers, none of whom he could now charge, and made the two o'clock crossing with nobody aboard. There was mist. The landing broke up that winter and nobody rebuilt it.

The bell has gone on ringing. Osk, who rang it, kept the time by the ferryman's return, so that for him it has been five minutes to three for something under two hundred years. The bell hangs in the well, so that everybody hears it. The passengers wait at every turn of the way down with their pennies ready, and each of them has a lantern, because the notice said to bring one. When the bell goes, the next two come up to see whether it is their turn. The rates are painted on the first hull, where everybody can see them, and they say quite clearly that the dead go free. It is my experience that nobody reads the small print, but this is in letters a foot high.

> I rang the bell. I had been told not to, and I was only going to touch the rope. A voice below said "Two minutes," in the tone of every ferryman who ever lived, and I found that I had joined the queue.

### The Weir-Sluice Cistern {#amber_weir_cistern}
*Under the hill at Wayfarer's Rest · the weir of the Valen Kings · being carried away since the spring of 612 AS*

The Valen floods every spring, and for as long as it has flooded there has been somebody under the hill at Wayfarer's Rest to let it. The weir is Valen work, older than the Causeway: a gate across a stone canal, a wheel to lift the gate, a vault where the water could lie down and drop its mud, and a hall for the people who saw to all this. They were called the keepers, and they were paid in eels.

The keepers had one trouble. The ferrymen could not see the gate from the river and never knew how much water to expect. So a bronze rider was set on the river bed below the ferry and geared to the wheel. When he faces downstream the weir is open, and when he has turned to face upstream it is shut. It worked very well. In a dry summer one could read him from the ferry, and children were held over the side to wave. The last keeper left in the year the Guild stopped paying in eels, and the gate stayed as it was, open by about a hand.

In the spring of this year the river stopped twice in one day. The Redjaws have found that there is a great deal of cut stone under that hill and nobody to say no. They have a master for it, Hradge the Undercutter, who has worked out which stones a roof can do without. They shut the gate to get at the canal's floor. What they break out they carry up the hill on their backs, and then they go down for more. Their tally stood at four hundred and some when I last heard, and there is still a hall there, which is a credit to the keepers.

> I asked a ferryman if he had ever seen the rider turn. He said no, but he had once seen him take his hat off. I have written this down as I was told it.

### The Crocodile Bend Sinkhole {#crocodile_bend_sinkhole}
*Under the bend of the Valen above Wayfarer's Rest · caves in pudding-stone · open since a night in 610 AS*

The Valen has been trying to straighten Crocodile Bend for as long as there have been maps of it, and since it could not get round the bank it went under. It washed out a run of caves in the pudding-stone, which is river gravel that has been sat on for so long that it has forgotten it was ever loose. In the autumn of 610 AS a piece of bank the size of a barn went down in the night, with two willows on it. The willows are still growing. They have simply let down longer roots.

The caves are as warm as a kitchen, for reasons nobody has stayed to look into, and the crocodiles had been laying in them for centuries. The drovers' favourite, Gnarljaw, hatched here. So did his mother. Old Mother Bend is thought to have been full grown when the Guild signed for the Causeway, and she keeps to the lowest cave, on a mudbank, beside a pool the colour of a wine bottle. She does not hunt. Things are brought.

The bank has fallen in before. In 409 AS, a year before the Guild began to buy them out, one of the toll-gangs of the Valen built its strongroom here, on what looked like the firmest ground on the river, and lost the strongroom, the tolls and the toll-keeper in one night. The Guild's books still carry the sum as "outstanding".

An angler from Millwright's Crossing has fished the sinkhole every week since it opened, and he keeps his tally in a willow root. He has lost ten boots. He describes the fishing as excellent.

> I measured the largest one from nose to tail, by eye, from the top of the bank, going backwards. I make it eleven paces. They were long paces, and towards the end they were not paces so much as a decision.

### Thornwall Estate {#thornwall places=thornwall_estate}
*A haunted garden ruin above the Valen · a Concord villa · the Thornwalls' house from 431 to 579 AS*

The house on the terrace above the river was built in the last century of the Concord as the summer villa of a Valenport merchant-prince, Casimir Oleander, who wanted his gardens to look down on the river and his guests to look down on everyone else. He built the long garden wall, the fountain with the bronze Lady and the glass orangery whose broken dome you can see from the Causeway. The Sundering emptied the house, and for four hundred years the gardens grew wild.

In 431 AS the house was bought by the Thornwalls, a family of river-carriers who had made a fortune in the first years of the Guild's peace. The Thornwalls carried everything, and some of it was legal. Most of the Red-Briar gang's contraband went down the Valen in Thornwall boats, and the family paid for it with a great deal of fine glass and a reputation for parties. Four generations lived well on the terrace.

The last Lady of the house, Maribel Thornwall, was a hedge-witch, and she loved her gardens more than anything in the house. In her later years she tried to make them grow for ever, and bound the estate to the briar with something of her own, which the servants said was her heart and which I think was only partly a figure of speech. On the family's last evening, in the autumn of 579 AS, the household sat down to dinner and did not get up. The servants who knew what the Lady had done were found later in the cellar cells, where they had been put the week before. Her son Rook, disowned for running with the Red-Briars, was not at the table, which may be why he is still alive.

The ghosts replay that last evening still, from the servants' stair to the dining hall, and the household walks the upper court and the family plot. Captain Rook Thornwall has come home. He holds his family's coach house, with a hedge witch of his mother's school at his back, and the Red-Briars hold the lodge and the stable yard. By day his people go up the terrace stair in pairs, with oil and clubs, to look for the silver. When it gets dark they are back behind the low wall, because then the footmen come down to lock the gate, and nobody in the yard was invited. Under the house it is still the week before the dinner: the butler pours, the Turnkey walks his rounds through all the cellars with a lantern, and the names of those he kept are scratched in the plaster. Lady Maribel Thornwall had a tomb cut for herself in the family crypt and never lay in it. She is below it, under the orangery, where the briar was planted, and I am told that something beats there. The roses in the gardens bloom in every season. That is the one thing about Thornwall that everyone agrees on, and it should frighten you more than the ghosts.

> Someone paid handsomely for a painting of the house with its roof whole. The artist gave the money back. How else, she asked, would you know where the rain comes in?

### Red-Briar Bandit Fort {#red_briar_fort places=red_briar_bandit_fort}
*A stockade off the river road · the Red-Briar company since 461 AS*

The Red-Briar company began as a smuggling crew and became an army by accident. Its first captain, a deserter from the Valenport Yeomanry named Jory Brand, gathered a crew in 461 AS to move goods past the Guild's tolls, and took his badge from the wild red briar that grows along the Valen's banks. For a generation the Red-Briars were a quiet business partner of the Thornwalls and a nuisance to everyone else.

When the Thornwall household died in 579 AS, the business lost its boats and the company lost its manners. Captain Rook Thornwall, the disowned son, took the company into the house's outbuildings, and its new lieutenants turned from smuggling to the road. The stockade off the river road was built in 584 AS from timber cut in the Thornwall woods, and the company now keeps ranks, drills, flags and a captain, and takes a toll on the river road that is not the Guild's.

The Guild has tried three times to burn the fort, in 588, 596 and 607 AS. Each time the Red-Briars had been warned, and each time the fort was rebuilt within a season. The Guild suspects one of its own officers sells the warnings. The Red-Briars encourage this suspicion, which costs them nothing and keeps the Guild busy.

Every Red-Briar wears the red briar sewn on a sleeve, and a few wear it tattooed. The company's rule is that a briar may be cut off but never taken off, which in practice means that nobody leaves the Red-Briars on two good arms.

> Jory Brand's original crew-book survives, seized in the 596 raid. Under "purpose of company" he wrote "profit and the river". Someone later crossed out "the river" and wrote "the road". The handwriting is Rook Thornwall's.

### The Griffin Crags {#griffin_crags}
*Highest crags above the King's Causeway · an apex griffin's eyrie since at least 500 AS*

Every drover on the King's Causeway knows the shadow. A full-grown griffin nests on the highest of the crags above the valley, and it takes what it likes: a sheep, a calf, a pony now and then, and once, famously, a Guild strong-box that it seems to have mistaken for a tortoise. The wise keep to the road and look up often.

Griffins have nested on these crags for as long as there have been crags, and the Concord kept a register of them. But the present bird is special. The drovers call her the Old Queen, and by the rangers' reckoning she fledged at Split-Tooth Ravine around 500 AS, which makes her more than a hundred years old and very much larger than a griffin ought to be. She has outlived three mates. Her eyrie, seen through a good glass, is lined with harness-leather, broken lances and the bright cloth of a hundred stolen banners.

The Guild has twice offered a bounty for her, and twice withdrawn it: in 547 AS after the hunters did not come back, and in 581 AS after the hunters did come back and asked for more money. Since then the Guild has preferred to count the Old Queen as a cost of doing business. Caravan masters are told to travel in daylight, keep the beasts close and never, ever carry anything shiny on top of a wagon.

Young adventurers sometimes climb the crags to prove something. The rangers keep a list of their names. It is a short list with a long tail of question marks.

> The Guild strong-box was found in the eyrie in 590 AS, unopened. She had been sitting on it. The rangers maintain she was trying to hatch it.

---

## Veridia: the Red Crags and the Bloodsteppe

### Grom-Vash {#grom_vash}
*Orc capital on a crimson mesa · founded in the Year of the Split Sky, about 3,400 BS*

The orcs remember the founding of Grom-Vash better than any other people remember theirs, because they sing it. Before the city, the war-clans roamed the Bloodsteppe and the Red Crags and fought one another for water. Then, in the year the orcs call the Split Sky, lightning broke the old pillar of the Storm-Tide on the steppe, and a war-chief named Vash Iron-Tusk took it for a sign from Korrath. She led her clan up the crimson mesa, dug the first cistern, and announced that any clan who could beat her in the ring might have it. Eleven tried. The twelfth joined her. Grom-Vash means "Vash's Hold", and the ring is still at its heart.

My best reckoning puts the Split Sky around 3,400 BS, which means Grom-Vash is older than the Silver Concord, a point the Iron-Tusk clans make to Valenport envoys at every opportunity. The Concord never admitted Grom-Vash as a signatory. It granted trade charters instead, and the charters grew harsher every century. By 640 BS orc clans were paying twice the duty of anyone else at the Concord's gates, which may be why so many of them listened when Malakor's priests came calling.

When the Sundering broke the Concord, Grom-Vash was ready. The Iron-Tusk clans spent the Centuries of Ash taking the Concord forts and mines along the steppe that nobody else could hold, and by 200 AS the citadel ruled from the Red Crags to the Valen's eastern hills. Its walls of stacked basalt and red sandstone date from that time; so do the bronze war-drums on the battlements, which can carry news across the plains faster than a rider.

The arena law, which says that any dispute between orcs may be settled in the Iron-Tusk Arena and must stay settled, is the city's constitution. Those who break it are exiled. The Blood-Fang raiders of the canyons are what exile looks like after a few generations.

The war gong stands beside the ring. It was cast in 212 AS from the bronze doors of a Concord toll fort, and the face on it is said to be the toll-keeper's. A fight begins when it is struck, and nobody may strike it twice while it still rings, which is the only rule in Grom-Vash that has never been broken. Visitors may pull the ram. The orcs consider it good manners, and like to see who jumps.

> Listen to the drums from the east and the crags answer each strike. My first inventory of the war-drums of Grom-Vash was twice as long as it should have been.

### The Ash-Well Cisterns {#ash_well_cisterns}
*Beneath the Red Crags · the first wells of Grom-Vash, deepened by Concord engineers*

Vash Iron-Tusk's first act on the mesa was to dig. The Ash-Well, as the orcs call it, was a pit sunk through the sandstone to a seam of water that the steppe-clans had always suspected was there. The orcs say she dug it with her own tusks. The Concord engineers who surveyed it in 1,850 BS, under one of the more generous trade charters, say it was dug with good iron picks and a great deal of patience.

Those engineers did something remarkable. In return for a reduction in the duties on orc horses, they spent eleven years cutting galleries out from the Ash-Well, tapping the water that runs in the cracks of the crags and leading it into a chain of vaulted cisterns. Grom-Vash has never wanted for water since. The orcs are proud of the cisterns and say little about who cut them. The masons' marks on the vaults are Valenport's.

The cisterns earned their name in the Centuries of Ash, when star-ash drifted down the open shafts and turned the water grey. The clans strained it through cloth and drank it anyway. Since then the shafts have been roofed, and the ash in the name has become a matter of pride: the cisterns that kept Grom-Vash alive through the dark.

The city drinks from newer shafts now, cut higher up the mesa in the 300s AS. The first well failed slowly. Its seam ran thin, the ash that had blown down it for two centuries settled on the floor in a drift as deep as a man's knee, and the strainers' cloths dried on their lines. One cistern still has water in it, cold and very clear, and a dozen of the stone cleaners the Concord engineers left behind still scrub it. The deepest cistern never held water at all: the masons built it over a crack, and wrote home that it was a feature. Old Dry-Tail has it, a scorpion that has been in the dark so long that it has gone as pale as the ash.

The well is still a place of oaths, though. The words are cut in the wall at the bottom, under a round of sky. An orc who swears by the Ash-Well swears by the water that kept their grandparents alive. It is not an oath to break lightly, and the arena law has a special clause for those who do. Those who run from the clause have lately taken to hiding in the vaults, among the only people in Grom-Vash who are guaranteed to know what they did.

> One of the Concord masons left a little relief of a horse in a cistern vault, under the waterline, where only the cleaners see it. The orcs have kept it scrubbed for eighteen hundred years. I find this one of the most moving facts I know.

### Redstinger's Hollows {#redstingers_hollows places=redstingers_hollows}
*Burrows under Red-Scrub Flats, south-east of Grom-Vash · found the hard way in 623 AS*

The flats look like good ground for a caravan, being level and dry. They are level because the sand has filled them, and what it has filled is a scorpion warren that may be older than Grom-Vash. The Iron-Tusk riders have a rule about it which they teach to children first: if the scrub grows in a ring, ride round the ring. A scorpion lies under it, and it feels you coming before you see its claws.

In the spring of 623 AS a drover out of Cinderwick, with nine carts and thirty-one people, did not know the rule. The lead carts went through the roof of the largest chamber. The rest were lowered after them on ropes, on purpose, because there was a sandstorm coming and it was out of the wind down there. That decision was sound for about a day. Two people came back up. They had dug their own way, by hand, and stood boards up behind them. The tally they had kept is still where they left it.

The hole never closed. The desert has been running down through it for eleven years, a thread at a time, and because the sand of the flats is half mica the thread shines when the sun stands over it. The riders call it the Mica Well and will tell you it is the most beautiful thing in the Crags. They will also tell you how many people have seen it, which is not many.

Everything down there comes from one mother. Redstinger, the big male that hunts the flats, is only the one that left home. Old Mother Barb never has. She lies in the lowest hall, on the husks of everything she has outgrown, and she is said to know the step of each of her children, and to be able to tell when a step belongs to somebody else.

> I asked the riders why they do not smoke the warren out. "And have them where?" said the eldest. I had no answer to that, and I have been turning it over since.

### The Eastern Bloodsteppe {#bloodsteppe}
*Red steppe between the Valen and the Crags · Age I monoliths · contested since the Sundering*

The Bloodsteppe takes its name from its earth, not its wars, though it has had plenty of both. The soil is red ochre, and after the spring rains the whole plain looks wet with it. The orcs call it the Red Grass. The Valenport magistrates, who have sent more than one army across it, prefer the other name.

The steppe is very old ground. The cyclopean monoliths that stand alone on its mesas were raised in the First Sculpting by Stoneborn giants who never wrote their names, and the Shattered Pillar of Korrath is the greatest of them. The Concord never really held the steppe. Its Way-Spire there, half-buried now in red sand, was a gift to the Iron-Tusk clans to keep the caravan roads open, and it was guarded by orc warlocks long before the Sundering.

After the Sundering the steppe became the frontier between Grom-Vash and everyone else. Iron-Tusk outriders ride its western edges; Valenport bounty-hunters ride its eastern ones; and between them the exiled Blood-Fang clans raid both. The spire was re-lit in 468 AS under a treaty that took nine years to negotiate and is the only document I know of signed by both an Iron-Tusk war-chief and a Valenport magistrate. Its Keepers are neutral. Its guards are orcs.

The steppe is also simply dangerous. Basilisks hunt the mesas, manticores the arroyos, and the dust-devils on the salt pans have swallowed caravans whole. The nomad caravans who cross it know every waterhole by name, and they do not share the names.

> The spire treaty of 468 AS is signed in blood by the war-chief and in ink by the magistrate. The magistrate's ink has faded. The blood has not. The Keepers point this out to new Valenport envoys.

### Nomad Caravan Oasis {#nomad_caravan_oasis places=caravan_pool_grotto}
*Waterhole camp on the Bloodsteppe · a halt of the caravan roads since the Concord*

The oasis is a spring in a hollow of the steppe, ringed by palms that somebody planted on purpose a very long time ago. It has been a halt for caravans since the Concord at least, and probably for steppe herds long before. Whoever holds the oasis holds the caravan road from the Valen to Grom-Vash, and for most of history that has meant a tent camp, a market and a great deal of shouting.

The present camp belongs to the Iron-Tusk caravans, who keep watch from the tents and set the price of water. Cinderwick traders come every season with goods from the isles; Valenport merchants come when the treaty allows; and a goblin with a cart and a good story can usually find a place by the fire. The rules of the camp are old and strict. Nobody fights at the water. Nobody drinks before the beasts. And the seventh cup at any meal is set aside for whoever is still on the road.

The spring has failed twice. In 290 AS it simply stopped, and the camp moved away for a generation. In 594 AS it began to run thin again, and the camp's water-finders traced the trouble to a buried river under the steppe, choked by a collapse in an old Concord culvert that nobody knew was there. Digging it out took two summers. The orcs did the digging. The Cinderwick traders, by long custom, did the arguing about who would pay.

What the diggers found under the mesa they mostly kept to themselves. The spring rises in a cave of honey-coloured stone, in a blue pool deep enough to drown a cart, with the roots of the oasis palms hanging down through a hole in its roof. On a wall beside it somebody painted seven riders and seven cups, long before there were caravans here. The camp put a rope across the cleft on the north side of the mesa and called it a holy place.

In 633 AS the Blood-Fang cut the rope. Their water-seller, Urgha Seventh-Cup, sits at the pool with her lionesses and a price board, and takes a silver for what the oasis has given away for as long as anyone remembers. The camp has not decided yet whether going in to stop her would count as fighting at the water. The outriders say that if somebody from outside did it, nobody would have to decide.

One person never left. Saffa Cupkeeper touches up the seven riders each spring, as her aunt did, and sells jars and skins beside them. The raiders buy from her too, since she knows which of the pools under the mesa one drinks from and which one one washes the beasts in. She will say, if asked, that the lionesses come to a horn, and that the man who blows it sleeps in a hollow of his own between the water and the den.

The diggers of 594 AS closed their culvert behind them with square stones. They told the camp that it had fallen in. Three of them signed the wall inside before they left.

Lions come down to the waterhole at dusk. The outriders keep watch from further back then. Travellers who have not been told this learn it in one evening.

> I asked an outrider why the seventh cup is set aside. "For the one still riding," she said. "And if nobody comes?" "Then someone always is." It is the best answer to a historian's question I have ever had.

### The Shattered Pillar of Korrath {#pillar_of_korrath places=shattered_pillar_of_korrath}
*An Age I pillar of the Storm-Tide on the Bloodsteppe · broken by lightning about 3,400 BS*

The pillar was raised in the First Sculpting by Stoneborn giants, which is the only fact about it that every source accepts. It is a single shaft of basalt, banded and fluted, that stood some forty metres high before it broke. The giants cut storm-sigils into its drums: waves, lightning and the spiral the orcs call the Eye of Korrath. Whether they worshipped the Storm-Tide or merely feared him is a question I would not put to a giantkin after supper.

Lightning broke the pillar in the year the orcs call the Split Sky, about 3,400 BS. The upper drums lie on the steppe where they fell, in a line pointing east towards the Red Crags. The orcs say the pillar fell to show Vash Iron-Tusk the way, and every Iron-Tusk war-band still stops here before a raid to leave rags and bones on the fallen drums and swear its oaths. The oath-rags of three thousand years have worn a dark stain into the stone.

The pillar is contested ground now. The Iron-Tusk clans say it marks their grazing; the Blood-Fang exiles say it marks their dead, because the first exiles of the arena law were sent out from Grom-Vash to this very spot and told not to come back. Both claims are true. Each side has a banner on its side of the pillar, and each side has torn down the other's more often than either can count.

There is water near the pillar, hidden between the stones, which the caravans know and the war-bands guard. The route to it is one of the steppe's oldest secrets and one of its least kept.

> The giants' sigils on the fallen drums include one nobody has identified, a circle with seven marks inside it. A Kraghold scholar told me it was a count. "Of what?" I asked. "Of the times it has fallen," she said, and would say no more.

### The Korrath Line {#korrath_line places=iron_tusk_war_camp,blood_fang_war_camp}
*A battle just north of the Shattered Pillar · Iron Tusk against Blood-Fang · since 622 AS, without a day off*

Two camps face each other across two hundred paces of trampled grass just north of the pillar. The Iron Tusk hold the eastern one, a ring of sharpened stakes round four straight rows of everything. The Blood-Fang hold the western one, which is made of the carts they stopped the Iron Tusk from using. Between them runs the line, and the line is wherever the fighting happens to be.

It began in the winter of 622 AS over the hidden water by the pillar. The clans sent a file of outriders to hold it for a season, the exiles came to take it, and neither has found a way to leave that would not look like losing. Every few minutes a drum sounds on one side or the other and fresh fighters march out to relieve those who fell. The line moves thirty paces east, then thirty paces west. On a very bad day one side stands at the other's gate, its warlord or warchief comes out to fight in person, and if he falls the drum goes quiet until his people have settled who is next. It has never stayed quiet as long as an evening.

Both sides want help, and neither wants it from just anybody. The Iron Tusk take those their clans have no grudge against: orcs and goblins, and as a rule drakeborn, giantkin and umbral. Humans, elves, dwarves, halflings and sylvan are chased off the way they are chased off everywhere on the steppe. The exiles are easier. They take anyone the Iron Tusk do not count as a friend, on the grounds that such a person has at least shown some judgement.

Those a side would have may walk right through its ranks. Whoever then strikes the other side has joined, and both see it at once: one closes its shields round the newcomer and the other comes for them. It is forgotten again soon enough, if the newcomer keeps their hands still for a while. An orc of the clans who strikes a clan soldier has joined nobody, and is hunted by everyone in sight.

Ghasha Long-Count keeps the drum for the Iron Tusk, and writes down where the line stands at each beat. Skarn Half-Oath leads the exiles, whose mothers and fathers were struck off the wall in Grom-Vash. Both pay by the day for help, and both will tell you that they are winning.

> I asked Ghasha to add up eleven winters of her numbers for me, east against west. She did it twice. The line has moved four paces. She would not say in which direction, and asked me not to print it.

### The Korrath War {#korrath_war places=iron_tusk_well_camp,blood_fang_well_camp,iron_tusk_fold_camp,blood_fang_fold_camp,iron_tusk_thorn_camp,blood_fang_thorn_camp,iron_tusk_grave_camp,blood_fang_grave_camp}
*Iron Tusk against Blood-Fang, from the Red Crags to the end of the steppe · since 622 AS*

The Korrath Line was the first place the two sides stood still, and for some years it was the only one. Then somebody in Grom-Vash worked out that a side which is pushed in one place sends fewer drums to the next, and somebody among the exiles worked it out the same evening. There are five places now. A good day at one is felt at its neighbours before supper.

The Cracked Wells lie west of Grom-Vash. There were three, kept by one family for the clans, until a Blood-Fang warlord tried to widen the first with his maul. Two still have rims. South of them is the Goat Fold, sixty goats' worth of fence with no goats in it. Neither has anything left that is worth taking, and the young fighters of both sides are sent there first, to learn what the rest of it will be like.

The Thorn Cut is out on the steppe south of the pillar. It was a wood once, in the way that three hundred thorn trees are a wood on the Bloodsteppe. Both sides have felled it, dragged it into two hedges with the points toward each other, and gone on standing between them. The Line itself lies to the north-east of the cut. Far to the south, past the caravans' spring, comes the Long Grave.

Both peoples buried their dead at the Long Grave before the oath was broken, and both have done it since, in the same ground, so that nobody can say any more who lies where. The Iron Tusk want the exiles' bones out. The exiles say that this would mean digging up everybody and asking. The captains there, Old Morgash and Shura Third-Burial, have each told me privately that they would settle for half. Neither knows it of the other. I have been asked by both not to say so, and I have not, except here.

> I walked all five in nine days. At each I was told that the war is decided somewhere else.

### The Quarry of Ur-Korrath {#ur_korrath places=quarry_of_ur_korrath}
*Where the monoliths of the steppe were cut · First Sculpting · held by Blood-Fang exiles*

Every standing stone on the Bloodsteppe came out of one hole. Ur-Korrath lies three hundred metres west of the Shattered Pillar, an open pit in four benches of nine metres each, which is a comfortable step if you are a giant with a crane. The Stoneborn cut downwards for as long as the First Sculpting lasted, and when the surface stone ran out they went in under the north face and left square pillars standing to hold up the hill. You can still count the days in the pick marks.

The last stone never left. It lies on the floor of the pit on its rollers, finished, lettered and inlaid with bronze, pointing at the haul road. Nobody knows why they stopped. In the hall where it was split from the rock there is an instruction to the masons, in giant-script a metre high: cut one for the storm, cut one for the sea, cut the last for whoever comes after, and leave it lying. The clans of Grom-Vash have never agreed on who came after.

The Blood-Fang exiles took the quarry in the 590s, and put thralls into it to break the last stone up for its bronze. They have got through about a third. Their overseer keeps a tally by the door of the lower hall, and it is the most honest document I have seen on the steppe, because he does not understand what it says about him. The galleries below his hall are left to the cyclopes, who like the ceilings.

Under the cyclopes there is a natural cave that the giants broke into and then walled off from their side. The exiles opened it. It is called the Grey Court now, for the people standing in it. A basilisk went down there from Bone-Cairn Ridge at some time in the Centuries of Ash, and it has not needed to come up. The hunters call it the Long Stare, and they do not hunt it.

There is a second way out, west of the pit: a stair with treads a metre high, cut for its owners, with a ramp down one side that they must have made for their children, or their dogs, or us. The gate over it hangs on a windlass, and the windlass stands inside, so whoever wants to go in that way has to have come out of it once.

I now lean towards "us". Forty-one of the Iron-Tusk were taken down into Ur-Korrath on one rope, and nine of them walked home. They did not fight their way out. They took four nights over one stone with a spoon. The place they lay up in is still there, behind the wall of the first gallery and behind the brand pens, and they left their irons in it, in a row. One of the nine told me something else. In the hall where the stone was split there is a slab nobody has ever put a pick to, and at night there is a draught round it.

The prisoners who are down there now know all this. They work, and they count the drivers. When the last driver of a gang falls, the hammers go down, and there is nobody on the haul road fast enough to catch them, though the drivers of the next gang will certainly come and look.

> A quarryman in Kraghold told me the giants never wasted a stone. I described the one on the rollers. He was quiet for some time. "Then it isn't waste," he said.

### Bone-Cairn Ridge {#bone_cairn_ridge}
*A ridge of hunters' cairns on the Bloodsteppe · basilisk ground*

The cairns on this ridge were built by the steppe hunters, orc and human both, over the beasts that nearly killed them. It is an old custom: when a hunter brings down something that should have won, the skull and horns go up on a cairn on the ridge, facing the way the beast came from. Some of the oldest cairns hold skulls of animals that no longer live on the steppe, giant elk and a kind of horned lion, and one holds the skull of something with three eyes that the Athenaeum would very much like to borrow.

The custom has a second rule, which is that you may not build a cairn for a beast you did not face. The ridge is therefore also a record of who was brave, and there are families on the steppe who can point to a cairn and name the great-great-grandmother who raised it. The cairns are not graves. The hunters are buried elsewhere. The beasts are the ones being honoured.

Some of those beasts are still here. Stone basilisks have nested along the ridge since at least the Centuries of Ash, and they turn hunters to stone, which has added a melancholy third kind of monument to the ridge: the hunters who did not win. The steppe-folk leave those statues standing, with a cairn of small stones at their feet. Manticores and the wandering cyclops brutes of the eastern hills complete the company.

Hunters still come to the ridge to prove themselves. The custom is that if you take a basilisk, you may add its skull to the cairn of the hunter it petrified. There are three cairns on the ridge where that has been done. There are many more statues.

> The three-eyed skull has a goblin's name scratched inside it, Pell, and a date, 214 AS. I have not been able to find out who Pell was. I like to think he got away.

---

## Veridia: Duskhollow Fen and the Ashen Marches

### Duskhollow Fen {#duskhollow_fen}
*Once the Barony of Duskhollow · drowned in Year 0 AS · a haunted fen ever since*

Before the Moon broke, Duskhollow was not a fen. It was a barony of wet meadows and willow-lined dykes on the low ground south of the Amber Riverlands, famous for its cheese and its eels, held from the Valen Kings by House Vane. The Vanes had a stone keep on the only hill, a village at the crossing of the dykes and a causeway of stone that ran north to the river. In the Concord tax rolls Duskhollow is assessed as "rich, damp and contented".

The surge of Year 0 came up the Valen and over the dykes in a single night. When it drained, it did not drain far. The land had sunk, or the sea had risen, or both; the scholars still argue. The meadows became peat bog, the dykes became sinkholes, the village of Vane's Crossing went under to the roof-beams, and the only dry ground left in the barony was the hill where the keep stood. What happened in the keep that night is a story of its own, and a bad one.

For six hundred years Duskhollow has been a place of rain. The drizzle almost never stops; bald cypresses have grown out of the old meadows and hung themselves with moss; marsh-lights float over the sinkholes; and the dead of the barony, bog-stained and patient, walk its causeways. Living people come to the fen for three reasons: to hunt what lives there, to burn what should not, or, in the case of the eel-men who still work the outer meres, because their families never left.

In 564 AS the fen's eastern edge received the fragment of old moon that began the Red Ashfall, and the Blight came out of the fen into the birch country beyond. The Dawnwarden Inquisitors have kept a fortified camp at Hanging-Tree Crossroads ever since, to make sure nothing else does.

> The Concord's assessor in 41 BS wrote that Duskhollow was "unlikely to give the crown any trouble". I keep his report on my desk as a reminder of the limits of my profession.

### Duskhollow Keep {#duskhollow_keep}
*House Vane's hill keep · bound to Morvath on the night of the Sundering, Year 0 AS*

Baron Aldric Vane was not a wicked man until the night he was asked to choose. By every account he was a careful lord, fond of his library and of his family, who kept a good table and paid his men-at-arms on time. On the night of Year 0, he stood on his keep and watched the surge drown his barony, his village and his people, and watched the water climb the hill towards his walls.

What he did next comes to us from one witness, a kitchen-boy named Wat Hollin, who climbed out of a scullery window, swam to the Riverlands and lived to be eighty. Wat said the baron went down into the crypt with a candle and the old book from the locked shelf of his library, and came up an hour later with his face grey. The water stopped at the gate. In the morning every soul in the keep, the baron's wife, his children, his steward, his household and his six riders, was dead at the places where they had been standing, and by the next night they were walking again. Morvath, the Hollow King, had preserved the keep above the fen at the price of every life inside it.

For six centuries the keep has kept its bargain. Rain pours on the slate roofs; the steward Malrik lays the feast every evening for guests who never eat; footmen and maids carry the dishes up from the kitchen through ways behind the panels, as they were taught to, so that no guest need see a servant; the cook, who was Wat's mother, has the ranges lit and eels in the pot; Lady Isolde, the baron's sister, tolls the bell in the weeping tower for the drowned; and the baron sits in the ossuary beneath, a lich in blackened plate with a violet soul-heart burning in his ribs, still keeping the roll of his dead in fresh ink. His wife Maud is not on it. She had a room made for herself behind the wine cellar, without a door, and the baron has looked for her ever since. I have this from the fourth Dawnwarden expedition, and they would not say how they knew. Every name he adds is a soul the Hollow King has been promised.

The Dawnwarden have tried to break the keep four times, in 214, 377, 466 and 590 AS. The gargoyles on the gatehouse are the reason the first three failed. The Dawnwarden do not discuss the fourth.

> Wat Hollin's account was taken down by a Valenport clerk in 61 AS. In the margin the clerk wrote: "Boy says the baron wept." Every later copy leaves that out. I have put it back.

### Hanging-Tree Crossroads {#hanging_tree places=hanging_tree_crossroads}
*Watch-camp of the Dawnwarden Inquisitors · on the Fen and Blight Road since 566 AS*

The crossroads is where the road south from Wayfarer's Rest meets the old Duskhollow causeway and the track east to the Ashen Marches. The oak that gives it its name is older than the Sundering. In the barony's day the Vanes hanged poachers from it; in the Centuries of Ash the fen-folk hanged the walking dead from it, to keep them off the road; and the Dawnwarden, when they came, used it for both, with a gibbet cage for whatever did not fit the other categories.

The Inquisitors of the Dawnwarden built their camp here in 566 AS, two years after the Red Ashfall, when it was clear that the Blight was coming out of the fen and that something had to stand between the fen and the Riverlands. Their charter from Valenport is short: watch the roads, burn the dead, and let nothing blighted pass north. They have kept it with a thoroughness that the fen-folk find comforting and the eel-men find tiresome.

The camp is a stake palisade, a watchtower, a ring of wall-tents and a sun-banner of Solarius that is replaced, by order, the moment it begins to fray. The Inquisitors hold service at dawn and dusk, ride the causeway by day, and at night keep a fire burning at each of the three roads. Travellers are searched, questioned and, if they look ill, held. Most are let go in the morning. The camp's log records everyone who was not, and why.

The fen-folk say the oak has not put out a leaf since 566 AS. The Inquisitors say this is because of the Blight. The fen-folk say it is because of the Inquisitors.

> The Inquisitors' log is the most complete record of the fen since the Sundering. It is also the dullest document in the Athenaeum. I have read all of it. On page four hundred and twelve, an Inquisitor wrote in the margin, "today a heron". I treasure it.

### Vane's Crossing {#vanes_crossing places=sunken_vanes_crossing}
*The barony's village, drowned in Year 0 AS · its people still keep house under the water*

Vane's Crossing stood at the meeting of the barony's two great dykes, a village of forty houses, a mill, a chapel of Aurelia and a tavern called the Eel and Anchor. It was the busiest place in Duskhollow: the eel-markets were held there, the baron's courts sat there and the causeway north to the river began at its bridge.

The surge of Year 0 put the whole village under water in an hour. Most of its people were asleep. In the morning the roofs stood out of a grey lake, and the bridge, the mill and the chapel were gone. The survivors from the outer farms rowed in to search and found nobody, and they did not stay long, because by the next night the drowned were walking in the streets under the water, carrying their lanterns from house to house.

They still are. On still evenings, when the rain stops, you can see the lantern-light moving under the black water among the broken walls, and the pale shapes of the villagers going about their business: the miller at his wheel, the tavern-keeper at her door, the children in the lane. They seem to be waiting for the water to go down. Two of the baron's men-at-arms, bound to his keep, walk the old dyke above them, as if still keeping order in a village that no longer has any.

In places the peat has grown right across, as it does over still water, and closed on the walls like a lid. Under it the lower street is still there, with air in it, and in 631 AS a peat-cutter's spade went through the roof of it from the dyke. There is a stair now, cut by people who meant to look for silver. They found the lamps lit in every window, the tables laid, and the chapel standing up to its gables in black water with its bell beside it. Reeve Hollis was calling the roll in his court. He has two hundred and six names on it, every one of them answers, and there is a line at the bottom that he has been trying to fill for six hundred years. Two of the silver-hunters came back up the stair. The third had been standing near the front.

They keep house as they always did, each family behind its own door. A silver-hunter's note, left on a crate at the foot of the stair, says that they do not come out until they hear a fight, and then they come one door after the other, to see what the matter is. There is a flood board beside every door. The village dropped them across when the dykes ran high. They still hold, from the outside. One door in the lower street has no lamp beside it. The house belonged to the midwife, who was out on the night of the surge, and I have not found anybody who knows where.

The eel-men will not fish the waters of the Crossing. They say it would be stealing from the neighbours. Scholars who have studied the village believe the drowned are not wholly Morvath's, as the keep's dead are: they did not die by the baron's bargain, only on the same night. Whether that means they could be freed, nobody has yet found out.

> The Eel and Anchor's sign was found in 497 AS, floating, miles downstream. It now hangs in Wayfarer's Rest. The innkeeper there says that on certain nights it swings when there is no wind. I have asked him to keep a record. He has asked me to stop asking.

### The Drowned Causeway {#drowned_causeway}
*The barony's stone road north · under the fen since Year 0 AS*

The Duskhollow causeway was a fine piece of Concord road, a raised bank faced with stone that ran from Vane's Crossing north to the Valen. It carried the barony's eels and cheese to market and the Valen Kings' tax-collectors back again. It was eleven miles long and dead straight, and the Concord was very proud of it.

When the fen rose in Year 0, the causeway sank with everything else, but not as far. For most of its length it now runs a hand's breadth under the surface of the bog, a straight hard path through the peat that you cannot see but can feel through your boots. In places it rises above the water; in others it is a fathom down. Fen-folk who know it can walk from the outer meres to the Riverlands without wetting their knees. Strangers who do not know it wade into the bog beside it and are not seen again.

For six hundred years the causeway has been the fen's main road, and its main danger. The bog-stained dead walk it at night, because it is the only firm ground for miles. Marsh-trolls lie beside it in the shallows. Its stones have been taken for walls and rafts and graves, and every taken stone leaves a hole that fills with black water and waits for a careless foot.

The Dawnwarden Inquisitors have staked the causeway's edges with poles from Hanging-Tree Crossroads south as far as they dare. Beyond the last pole the fen-folk mark it their own way, with a knot of reed tied at every hundredth pace, and change the knots every spring so that no stranger can learn them.

> A Concord milestone stands out of the bog at the sixth mile. Its inscription reads "Duskhollow, VI miles. Good roads, good order." The eel-men use it to tie up their boats.

### The Drowning Sink {#drowning_sink places=the_drowning_sink}
*A hole in the floor of Duskhollow Fen, beside the Drowned Causeway · it opened in Year 0 AS and has not finished*

When the sea went back over the dykes it left a great weight of water behind, and the ground under the fen, which is mud over older mud, could not carry it. It gave way in many places. The largest is the one the fen-folk call the Drowning Sink, because of what it does to boats.

Peat-cutters have worked its rim for generations, and they know what is in it. The mud lies in thin beds, blue and grey and black, and in the beds lie oaks: whole trees, black as iron and nearly as hard, from a forest that stood here before there was a Concord or a sea. Deeper than the oaks somebody once buried a man with a cord round his neck and a good last meal in him. He is still there, and he has kept very well. The cutters call him the Sleeper and touch their caps to him. Their grandfathers did more than that: they set out bowls of barley before the wall of his cell, and asked.

At the bottom the water has hollowed out a dome, as wide as a market square, and jellies live in it that make their own light. No one has worked out what they eat. A fen-troll, Grendis Mudmother, came down through the mere some time after 600 AS and took the island in the middle for her own. She hauls down the boats that pass over and sets their ribs up round her in rows, the smallest first. The cutters say she sings to the jellies, and that it is not a bad voice. They also say that she sends the small ones out to hang over the mud with a light, and that a man who follows one is slow to come home. Walk where the reeds are, they say. Reeds want firm ground.

> A cutter gave me a piece of the black oak, the length of my hand. I have had it dated by three scholars, who disagree by two thousand years. It still smells of rain.

### The Ashen Marches {#ashen_marches}
*Silver-birch country east of the fen · fertile until 566 AS · under quarantine since 570 AS*

The Marches were the gentlest country in eastern Veridia. Silver-birch woods ran up from the fen's edge to the hills of the Bloodsteppe, with meadows, beehives, linen-fields and little villages that dyed and wove cloth for the markets of the Riverlands. The abbey of Saint Veyn stood among them, a house of Aurelia and Solarius that took in the sick of the whole region. The Concord called the region the White Marches, for the birch bark.

In 566 AS, two years after the Red Ashfall, the birches began to die. The star-ash that came out of the fen on the east wind settled in the woods and the linen-ponds, and by 568 AS the deer were swelling, the bees were gone and the first villagers were sick. The abbey opened its gates to them. The Cinder-Masks of Valenport came with fire. By 570 AS the White Marches had become the Ashen Marches, and the Admiralty in Valenport had ordered the Iron Quarantine Wall built across the roads.

The Marches today are grey country. The birches stand hollow and dusted with pale ash; amber fog lies in the hollows; warning bells toll from the roadblocks; and plague doctors of three rival orders walk the silent villages, each sure the others are making things worse. Ashbury is the only village still properly lived in, and it lives on the trade in cures, real and false. The Blight-Edged Star-Circle holds out in the woods, tended by druids who have forgotten what rest is.

The Marches are not dead. Their people are stubborn, and the birches put out new shoots every spring, some of them clean. But the Blight is in the soil now, and every summer the pyre-smoke rises over another field.

> In the abbey's old accounts the Marches pay their tithe in linen, honey and "white bark for the scriptorium". The monks wrote on birch bark when vellum ran short. Some of their bark letters survive in the Athenaeum. They are mostly complaints about the weather, which I find very reassuring.

### The Blighted Abbey of Saint Veyn {#saint_veyn places=blighted_abbey_of_saint_veyn}
*A house of Aurelia and Solarius in the Ashen Marches · founded about 1,100 BS · sealed since 571 AS*

The abbey was founded around 1,100 BS by Veyn of the Linen-Fields, a weaver's daughter who nursed the sick of the White Marches through a summer fever and was made a saint for it by the village before the temples heard of her. Her sisters and brothers built a house of Aurelia and Solarius on the hill where she had kept her sickroom: a cloister, an infirmary, a herb-garden under glass and a nave whose candles were never allowed to go out. Every abbot since has taken her name on election. The man the abbey now belongs to is the forty-first Abbot Veyn.

For more than a thousand years the abbey was what Saint Veyn meant it to be, the place the sick of eastern Veridia were carried. It survived the Sundering, fed the Marches through the Centuries of Ash and kept its candles burning through all of it. In 509 AS it took in the first sufferers of what the Marches called the wasting, a slow sickness of grey skin and failing breath that came with ash-years. Most recovered. The abbey's apothecaries were proud of their record.

Then came the Red Ashfall and the Blight proper. By 568 AS the infirmary was full, the cloister was full and the sick were lying in the nave. The abbey's cures stopped working. In 571 AS Abbot Veyn shut the gates, sealed the abbey from within, and turned his apothecaries to remedies whispered to him, the survivors say, in the nave at night by a voice that was not Aurelia's. The quarantine held. What survived inside is no longer holy. Abbot Veyn the Undying still prays in the nave, Apothecary-General Corvus still tends the glasshouse, the Matron still makes her rounds of the infirmary, and the discharge register still records patients as "sent home well" who never left.

They are downstairs. When the cloister was full the monks dug wards under it, whitewashed them, hung a bell over every bed and tied the cords together in the night office, so that one sister could hear them all. The night duty of 571 AS has not been relieved. The sisters bind up whoever is hurt, the lay brothers put back whoever is out of bed, and Mother Aldith rings for the next. The Tolling Field above hears her bell and not her reasons. The dead were carried out by a low road under the hill, at night, so that the ward should not count them; its lower end stands open in the bank below the abbey. And behind the washhouse, the Wardens say, there is still a room of one bed, clean, with lavender drying in it. It is older than the abbey. Nobody down there goes in.

Since 600 AS the Wardens and the Silver Beak have been finding out what that register hides, name by name. Every name they recover is a grave that can be marked. It is slow work, and the kindest work I know of being done anywhere in Veridia.

> The painter of our Saint Veyn canvas said the Matron was already standing in the picture when she turned it to the light. She never painted her. Then she went home, and has not painted since. I have not hung the picture where it catches the evening sun.

### The Ash-Censer Reliquary {#ash_censer_reliquary}
*The crypt of the Order of the Weeping Censer, in the Ashen Marches · dug about 1,000 BS*

The abbey of Saint Veyn nursed the sick, and some of the sick died, and a weaver's daughter who had made linen all her life could not bear to see it put into wet ground. So about 1,000 BS twelve of her people took a cellar in the hills west of the abbey, where the Silver Concord had once painted the stars on the walls and then gone away, and promised to keep the abbey's dead dry until somebody called for them. They did it with smoke: bone ash, frankincense and juniper, burnt day and night in standing censers of bronze. They wore waxed coats against the damp and long bronze beaks full of herbs against the smell. They called themselves the Order of the Weeping Censer, because the smoke made their eyes run. The doctors of the Marches wear the beak to this day, and have forgotten where they got it.

The smoke worked rather better than intended. It keeps whatever stands in it, and the wardens stood in it every day. By the time one of them noticed that nobody had died for a hundred years, they had also stopped eating, and it seemed late to bring it up. They have kept the promise ever since. The coats hang on their pegs, the hall is swept, and at the long table twelve places are laid every evening for people who only take the minutes. Kept long enough in the smoke the dead get up too, and are given a broom.

The abbey sealed its gates in 571 AS. It never sent word to the crypt that the promise might end. The Reliquary Warden, who was the first of the twelve, still waits for it in the nave under the painted stars, with a censer at each hand, and will not hear of leaving before the next man is on duty. Nobody has been able to say where he still gets the frankincense.

> I asked one of them, through the grate, how long he had served. He counted on his fingers for a while and then began to cry, but that may have been the smoke.

### Ashbury and the Pyre-Fields {#ashbury places=pyre_fields,pyre_field_catacombs}
*The last living village of the Ashen Marches · dyers and weavers since the Concord · the pyres since 570 AS*

Ashbury was called Birchbury until 572 AS. It was a dyers' village on the slow stream below the birch woods, famous for a blue so deep that the Valenport magistrates wore it by law. The dye-vats, the drying-greens and the weavers' sheds made it the richest village in the White Marches, and its market drew buyers from as far as the Riverlands.

When the Blight came, the Cinder-Masks of Valenport chose Birchbury as their base, because it had the only road wide enough for their wagons. They burned the infected farms around it, field by field, and stacked the culled beasts on pyres in the meadows below the village. The smoke of the Pyre-Fields hung over Birchbury for three years. When it cleared, the village had a new name, given by the people who had lived through it, and nobody has called it Birchbury since.

Birchbury's chapel stood in those meadows, and it burned with the rest. Under it is the crypt where the dyers had been putting their dead for four hundred years, on shelves, in good linen. The nave floor burned through and fell in on the oldest of them. The Cinder-Masks used what was left of the crypt as a wash-house for the plague dead, and then, when the washers began to fall ill, they shut the door. Sexton Grieve, a careful man, was on the inside of it. It is not recorded whether anyone knew. He is still burying them, and has got as far as doing it twice; the roadblock keepers hear the shovel at night, and in 632 AS somebody opened the stair again to see. Ash still comes down through the broken floor there, as slow as snow.

Those who came back up in one piece say that he does not work alone. The dead carry for him, sew for him and light his way, and the ones in blue hoods say a prayer after which nobody stays lying down. He has dug a hall of his own under the nave, with forty graves in straight rows. There is more behind the walls: the ward where the Cinder-Masks put those who were not dead yet, and the cellar where the dyers made their blue, which they never told the chapel about. A linen thief called Wim Latch lives behind the shelves. He has been buried twice, and speaks well of the workmanship.

Ashbury lived on, and that is the remarkable thing. Its dyers turned their vats to tinctures and washes; its weavers made masks and oilskins for the plague doctors; its market became the place where every order of plague doctor buys, argues and spies on the others. Today the Hearth-Chirurgeons, the Cinder-Masks and the Silver Beak all keep stalls in Ashbury market within shouting distance of one another, and they shout. The village has a register of its own dead, kept by a dyer's son, Oren Vale, in rust-coloured ink, and it is the most honest document in the Marches.

The Pyre-Fields still burn when the Blight takes a farm. The meadows below the village are black ground now, crossed by ash-paths, and the bells of the roadblock toll for each cart that goes out to them.

> Ashbury blue is still made, in one vat, by one family, for one buyer: the Wardens, who wear it on their cuffs. It costs a week's wages for a skein. They say it is worth it to be seen. I think they mean to be seen by the dead.

### The Marches War {#marches_war places=dawn_pond_camp,court_of_linen,dawn_pyre_camp,court_of_jars,dawn_bell_camp,court_of_bells}
*The Dawnwarden Inquisitors against the Ossuary Court · the Ashen Marches · since the winter of 621 AS*

The quarrel is about who may lie down. The Marches have buried more people since 568 AS than in the four hundred years before it, most of them in a hurry, and the Ossuary Court keeps a book with every one of their names in it. In the winter of 621 the Court began to read the book aloud. The dead of the linen villages got up out of the ponds, quite orderly, in the sheets they had been laid out in. The Dawnwarden Inquisitors, who had come to the Marches to look for witches, found that they had other work.

They have fought over three fields since. The Linen Ponds were the bleaching-greens of a village whose name only the Court still knows; the racks are standing and nobody has dared to take the linen in. At the Pyre Rows the Inquisitors burn whatever they can carry off, so that it cannot be called a second time, and the Court comes at night for the ashes. The last field lies below the abbey of Saint Veyn. Both sides call it the Tolling Field, because the abbey's bells ring there without a ringer, and each time they do, somebody gets up.

The Inquisitors take help from anyone who is not at odds with their order, which leaves out the drakeborn, the orcs and above all the umbral. The Court takes anyone the Inquisitors do not count as a friend. It pays on time, in old coin, and asks for nothing except the correct spelling of your name.

Neither side can win it. The Court cannot run out of soldiers while the Marches have graveyards, and the Inquisitors cannot leave while the Court has soldiers. The oldest dyers in Ashbury say that the dead do not look unhappy about it. They look like people who have been woken too early.

> I wrote to the Court to ask whether I was in the book. A clerk answered by return of post, in a beautiful hand, that my page was reserved. I have not slept well since, but I do admire the filing.

### The Iron Quarantine Wall {#iron_quarantine_wall}
*Across the roads into the Ashen Marches · ordered by the Valenport Admiralty in 570 AS*

By order of the Valenport Admiralty, no soul passes east without an apothecary's seal. That sentence, carved over the gate, is the whole of the wall's charter, and it was written in 570 AS by an Admiralty clerk who had never seen the Marches. The Admiralty had decided that the Blight could be stopped at a line, and sent masons, iron and a regiment of quarantine knights to build one.

The wall runs for nineteen miles across the western Marches, from the fen's edge to the steppe hills, and closes every road. It is not a fortress. It is a long iron palisade on a stone footing, with gates at the roads, watch-posts every half-mile and a bell at every gate. Carts are searched, travellers sealed or turned back, and the bell rung for every cart refused. The Quarantine Wardens who man it burn whatever the Blight has touched, and keep the neutral apothecaries who seal the passes from murdering one another.

It has not stopped the Blight. Ash travels on the wind, and blighted deer do not use the gates. But it has stopped the panic, which in 570 AS was the greater danger: farmers fleeing west with sick herds, mobs burning anyone with a grey face. Most historians, myself included, think the wall saved the Riverlands. Most people in the Marches think it abandoned them. Both are right, which is what makes walls so hard to write about.

The Wardens say that some nights the bell at the eastern gate rings for no cart at all. They log those nights. There were eleven in 611 AS.

> The original order names the wall "temporary". The Admiralty renews it every spring, in the same words. The clerk who renews it this year is the great-granddaughter of the clerk who wrote it.

---

## Veridia: the Sundered Coast

### The Sundered Coast {#sundered_coast}
*Sea-cliffs south of Valenport · sheared by the surge of Year 0 AS · the Concord's drowned shore*

Before the Sundering the coast south of Valenport was the Concord's showpiece. Marble terraces climbed the cliffs, academies of Mirelle looked out over the straits, a Way-Spire stood on the headland and pleasure-gardens ran down to beaches where the rich of three continents came to bathe. The poets called it the Silver Shore. The Shattered Conclave, it turned out, called it home.

The surge of Year 0 struck this coast hardest of all, because it was nearest to the Conclave's sanctum when the Moon broke. The cliffs were sheared clean, as if cut with a blade. The terraces went into the sea with everyone on them, the academies were scattered over the shoals in fallen columns, and the spire was cut through in one stroke and left humming. For three centuries nobody lived on the coast but sea-drakes and the drowned.

The Sundered Coast today is the most dangerous shore in Veridia, and the most studied. Fallen star-ash glows violet on the wet tidal flats at night; sirens sing from the arch; kraken-spawn and sea elementals come up with the storms; and gilded skeletal sentinels of the old Concord still stand guard over ruins that no longer have anything to guard. The Arcane Scholars of Mirelle keep a cliffside camp here to watch the Veil-Tear that hangs offshore, and to keep everyone else out of the drowned vault beneath it.

Treasure-hunters come anyway. The Silver Shore was rich, and the sea gives some of it back every winter. It also takes the treasure-hunters, which the Scholars consider a fair exchange.

> A Concord guidebook to the Silver Shore survives, the only copy, in Sylvaris. Its advice on bathing is still sound. Its advice on where to dine is now about two hundred feet under water.

### The Coast War {#coast_war places=sun_terrace_camp,fang_hollow,sun_column_camp,coil_of_reeds,sunset_camp,ring_of_fangs}
*The Vanguard of Solkara against the Shattered Fang · the cliffs of the Sundered Coast · since 617 AS*

Both armies are drakeborn, and both say that this is the whole trouble. The Shattered Fang believes that the Mother Drake broke a tooth on the Moon in Year 0, that the coast sheared off where it fell, and that she has lain asleep under the shoals ever since. In 617 a band of them came over the sea in reed boats to wait for her. Solkara had a different use for the same cliffs. Its Ember-Blood houses hold that a dragon who sleeps is only late, and that whoever wakes her had better be standing in good order with a banner. They sent the Vanguard.

The first camps faced each other across the old terraces, where the Concord grew its wine. The walls are still good, and they have changed hands so often that each side has carved its sign on the back of the other's. South-east of them, before the broken spire, lies the colonnade that once lined the road to the Way-Spire. Every column in it fell in the same direction on the same night, and soldiers of both sides have learned to look on top of them. The last field is the Shedding Ground, out on the empty cliffs north of it. The Scale-Kin go there once a year to leave their old skins on the fang-stones, and a naga matriarch is said to have done it eleven times.

The Vanguard takes almost any spear that comes, though it complains, and only those whom Solkara has struck from its lists for good are sent away. The Fang asks for no papers. It does turn away Solkara's friends, and above all Solkara's own people, because it finds them conceited.

The Scholars of Mirelle, who live on the same cliffs, have asked both armies to fight more quietly on weekdays. They got one answer in verse and one eel.

> I am asked which side is right about the tooth. I have measured the bay. If it is the mark of a tooth, then I am glad that she broke it, and I should like her to go on sleeping.

### The Sheared Spire {#sheared_spire places=the_sheared_spire}
*A Concord Way-Spire on the Sundered Coast · cut through on the night of Year 0 AS, lit again since 611*

The spire on the headland was one of the master spires of the Concord, the ones the Shattered Conclave seized on the night it broke the Moon. Its weave ran straight out to sea, to the Conclave's sanctum, and it carried more of the siphon's force than almost any other spire in the world. When the Thrones shut the conduits, the backlash came back down that weave and cut the spire through in a single stroke, on a clean diagonal, as if a god had swung a sword.

The top half lies where it fell, on its side on the cliff below, with its libraries and observatories still in it. The stump still stands, higher than any tower in Valenport, and the cut face hums, a low sound you feel in your teeth, which grows louder when star-ash drifts in off the shoals. Sparks crawl over the glass of the cut on stormy nights, and on that headland most nights are stormy. The Scholars of Mirelle, who have studied the spire since 520 AS, call it inactive. They also keep their camp half a mile away and will not let anyone touch the cut.

There were forty-one Keepers in the spire on the night it was cut. Their Prime, Ostra Venn, had refused the Conclave the use of the weave and shut the wards against the Conclave's own men, who came up the stairs anyway. When the light came back down the shaft it took all forty-one at whatever they were doing, and they are doing it still. The stones it tore out of the upper rounds never fell. Most hang where they stopped, and the Keepers chained them to the floor so that people could get past. A few were still moving. Those go round the light to this day, one every six seconds, and the Keepers put up a notice.

The Conclave had asked for one thing: that the light be turned out to sea. Ostra Venn let the chapter vote, and forty-one voted no. She wrote the answer on the chart itself, locked the room where the chart hung, and had the two men who brought the question walled in beside the chapter house, to think about it. Nobody was left to let them out.

There is a back stair for the lamp-lighters, from the lower ledge of the shaft to the upper one. It was built so that visitors need not see anybody carry oil. The porters, who are marble, never needed it. They were made to carry the tower up, and since the light came back they carry the fallen half after it, block by block.

There have been three attempts to re-light it, all private and all illegal under the Valenport Charter. The first, in 455 AS, ended in a flash seen from Valenport. The second, in 519 AS, ended with the would-be Keeper appearing at the Bloodsteppe spire, alive but without his boots, his hat or his memory of the previous week. The third, in 588 AS, was thought for years not to have ended, in the sense that the man who attempted it had not been found.

It has ended now, or rather it has worked. In the gales of 611 AS the light in the shaft came on by itself. The wards let go, the fallen half cracked open along its ring, and anybody who can keep their footing may walk in at the broken end, through the fallen storeys and the split in the foundations, and up inside the stump to the cut. The heart of the spire turns there in the open, in the pieces of its own rings: the Scholars call it the Unmoored Core. The third man has a camp under the fallen half. He has been there twenty-three years, and thinks it is still the first week. In that week he has dug a tunnel under the whole of it, as far as the drain stair below the stump.

The spire still points at the drowned vault, and now there is light in it again. That is the real reason nobody is allowed to touch the cut, and the reason the Scholars have begun, quietly, to pay people who can.

> The Bloodsteppe Keepers kept the second man's boots, which arrived some hours after he did. They are on a shelf in the spire, labelled "unclaimed". The Keepers have a dry sense of humour.

### The Wreck of the Silver Sovereign {#silver_sovereign places=wreck_of_the_silver_sovereign}
*In a reef south of Valenport · a Valenport galleon lost in 602 AS, open since the winter gales of 611*

The Silver Sovereign was the pride of the Valenport Admiralty, a four-masted galleon launched in 588 AS to carry passengers and silver between Valenport, Sylvaris and Cinderwick. She was fast, she was lucky and she was, by every account, very well run. On the night of the ninth of Mistrise, 602 AS, she left Valenport for Sylvaris in calm weather and a following wind, and was found the next morning on the rocks two and a half miles south of the city, nearly due south of the harbour, with her masts gone and her hull broken in two.

Of the hundred and forty aboard, one survived: a ship's boy named Callum Rees, who was found clinging to the rocks eleven days later and has never been quite well since. Nobody asked him where he had been for eleven days, and he has noticed that nobody asked. His account is the strangest document in the Admiralty's court of inquiry. He says the ship was steering by the stars as usual when the pilot noticed that the stars reflected in the sea did not match the stars above. There were two skies, Callum said: the one overhead, and one in the water, with different stars, and the ship was following the wrong one.

The inquiry found that the pilot, Tam Oake, had been drinking. Oake's family, and most of the Mariners' Guild, do not believe it. The Scholars of Mirelle noted, in a letter the inquiry did not enter into the record, that the wreck lies almost exactly on a line between the Sheared Spire and the drowned vault of the Conclave, and that the Veil-Tear offshore was unusually bright that week.

The surge that took her had come in with the tear, and it threw her stern first into the reef and through it. Behind the rock lay a hollow nobody knew of: the bathing hall of the same Korrathi temple whose gate still stands in the surf as the Siren's Arch. The reef had closed over it six centuries ago with the tiles still on the walls. Her bow stuck in the cave mouth with the figurehead looking out to sea. Her middle settled across the baths. Her stern broke off, turned over and slid to the bottom, and lies there keel up in black water.

For years the rocks were awash and salvagers worked what the sea brought up. The winter gales of 611 AS moved the shingle, and now there is a beach in front of the reef and a way in under the bow at any tide. The silver is mostly still in the hold. So is the crew. They stand their watches, count the bars and hold the course they were given. Every three minutes somebody on the gun deck strikes the ship's bell and the next watch comes on deck, and Captain Aurel Severin is on his quarterdeck at the very bottom, steering by the stars in the water, which are there every night whether or not there are any overhead.

The sirens found the bathing hall before the salvagers did. It has a better echo than the arch.

> Callum Rees lives in Valenport and keeps a small chart-shop by the Exchange Wharf. He will sell you any chart you like. If you ask him about the second sky, he will sell you one of that too. He has drawn it very carefully. I own a copy.

### Siren's Arch {#sirens_arch}
*A sea-arch on the Sundered Coast · a Concord bathing-temple's gate, now a siren roost*

The arch was not made by the sea. It was the gate of a Concord bathing-temple of Korrath, built around 900 BS on a rock in the surf off the Silver Shore, where the rich came to swim between two pillars and be blessed by the Storm-Tide. When the surge of Year 0 took the temple, it left the gate standing alone in the sea: two pillars and a lintel, worn by six centuries of waves into something that looks like rock and is not.

The sirens came in the Centuries of Ash. Nobody knows where from. Some scholars think they are Pelagian kin twisted by the star-ash; the Pelagians, offended, say they are nothing of the kind. Whatever they are, they roost on the arch and sing to passing ships, and the song is beautiful enough that sailors have jumped into the surf to get closer to it. The Admiralty's charts mark the arch with a skull and the words "plug ears".

The bathing-temple's blessing still clings to the place in a strange way. Swimmers who pass between the pillars at slack tide, the coast-folk say, come out unhurt by the sirens' song for a day. Very few people have tried it. The arch is a long swim from the cliffs and the sirens sing loudest at slack tide.

On calm nights, when the sirens are quiet, you can still read the dedication on the lintel. "To the Storm-Tide, who gives and takes." The sirens seem to have taken it as an instruction.

> A Cinderwick captain once sailed past the arch with his crew's ears stuffed with cotton and a band of goblin drummers on deck playing as loud as they could. The sirens stopped singing to listen. I am told they have since asked about the drummers.

### The Vault of the Pale Conclave {#pale_conclave places=vault_of_the_pale_conclave,tidal_causeway}
*The Shattered Conclave's sanctum · drowned off the Sundered Coast in Year 0 AS*

This is where the Moon was broken. The Shattered Conclave built its sanctum on a headland of the Silver Shore in the last century of the Concord, disguised as an observatory of Mirelle: white marble, gilded domes, a lens-house for watching Orelis, and beneath it a deep vault where the twelve could work unseen. On the night of Year 0 they gathered in the vault, drew on the master spires and began the rite.

When Orelis broke, the surge that followed struck the sanctum first. The headland went into the sea and the whole citadel with it, down to the bottom of the straits. But it did not flood. The wards the twelve had raised to protect their rite held, and they still hold: arcane air-domes, straining and shimmering, keep the sea out of the vault six hundred years later. Inside, the moment of catastrophe is preserved. Shards of lunar star-ash float in the air where they stopped. Corridors end in clean shears of marble. Planar guardians bound by the rite still keep their posts. And some of the twelve, or what is left of them, are still there, gilded liches trying to finish what they started.

The vault can be reached at low tide by the Tidal Causeway, a line of Concord rocks that leads out from the cliffs to the air-lock in the drowned seawall, or by water-breathing for those who can manage it. For a long time the Scholars of Mirelle turned everyone back. Since the Veil-Tear above the vault began to widen in 598 AS they have changed their minds, because they believe the twelve inside are the ones widening it. They let through those who are among the strongest in the world, and they ask them to come back and say what they saw.

What they say is consistent. Beyond the air-lock the sea has got into the catalogue. From the index a drowned stair goes down to the Hall of Fractured Mirrors, which still answers anyone who looks into it, and a second way leads to the Ley-Siphon Conservatory, three galleries deep, which still draws on the spires. Both come out on the floor of the bay, in a gallery of glass with the Conclave's own meridian laid in brass down the middle, and the brass runs west to a dome with the whole sea on top of it. Arch-Librarian Seraphine, an elven scholar gilded into a lich, keeps the Conclave's books in order. A titan of star-ash, bound by the rite, holds the way down. And in the Astrolabe Chamber of the Sundering, Magister Malveron, First of the Conclave, stands where he stood on the night of Year 0, holding the astrolabe's key, still trying to finish the sentence.

Of all the places in this book, it is the one I most want to see and least want to visit.

> The Conclave's observatory had a public gallery where anyone could look at Orelis through the great lens for a copper. My grandmother's grandmother's grandmother did, according to the family stories, and said the Moon looked "very close". I have often thought about that.

### Scholars' Cliff Camp {#scholars_cliff_camp places=mirelles_flooded_dig}
*Expedition camp of the Arcane Scholars of Mirelle · on the Sundered Coast since 520 AS*

The Arcane Scholars of Mirelle came to the Sundered Coast in 520 AS to study the Sheared Spire, and they never left. Their camp began as three tents on the clifftop and is now a small village of stone huts, a library, an observatory and a very good kitchen, perched on the edge of the cliff with the drowned shore below and the Veil-Tear hanging over the sea beyond.

The Scholars are a learned order of the Spire of the Star-Weaver in Sylvaris, and the camp is their most dangerous posting. They study the spire, the vault and the tear, and they keep records of everything: every surge of the spire's hum, every flare of the tear, every light seen in the water over the wreck of the Silver Sovereign. Their records since 598 AS show the tear growing, slowly but steadily, by about a hand's breadth every Crown-Tide.

They also dig. In 632 AS a cliff-fall west of the camp showed the end of a white column, lying on its side in the earth, and the Scholars followed it down. What lies under the cliff is a hall of the Concord that fell over whole in the Sundering, the sea-gate of some harbour that is not on any map. The work was done by hired constructs of star-ash and clay, who asked for nothing and never stopped, which the Scholars thought a great convenience until the day the trench broke through to the sea and they were told to stop. Their foreman, who has only a number, Foreman Two Hundred and Eleven, entered the order in the day book and went on digging. The diggers are at it still, among the drowned. They come through the walls now, and one hears the picks first. The foreman works in a pit of his own, before the front of a temple that lies on its side with its house behind it, floor for a wall. The head of the dig was Linnet Sayle, the youngest volunteer. She went down every day to tell him to stop, and she has not stopped telling him. On the wall at the bottom is a mosaic of the sea roads in blue glass and gold, and the Scholars saw it dry for one afternoon.

The camp has another duty, which the Scholars rarely mention. They watch for the cults. The four surviving members of the Shattered Conclave have followers in the academies of Valenport, Sylvaris, Nyx-Vael and Solkara, and those followers try, now and then, to reach the vault. The Scholars stop them. They do not discuss how.

Visitors are welcome at the camp, within reason. The Scholars are glad of help, short of hands and very interested in anyone who has been near the vault and come back. Their head of camp, by long tradition, is the youngest member of the order who volunteers. The tradition was started by someone who knew what the posting was like.

> The camp's kitchen is famous across the order. The Scholars' explanation is that cooking is the only experiment on the coast that gives a reliable result. I have eaten there. They are right.

---

## The Far Shores: the Ashen Archipelago

### Cinderwick {#cinderwick places=salvage_beach,last_shift,penny_springs,contraband_cove}
*Goblin capital in a volcanic caldera · warrens from about 6,000 BS · never a Concord signatory*

There are two columns of turquoise light on the dry bank west of the harbour. The older harbour books call them the Supper Wells. I once asked the port clerk why a house in the clouds should pay for two berths. He showed me a receipt for thirteen strokes of the steam clock, signed by Theodric Vellorian. The clock has twelve. The clerk has been carrying the difference forward for thirty-seven years.

Up in the Palace of the Thirteenth Hour, Pella Butterwick still cooks for two. When Ada Vellorian died, her husband asked for one more hour with her. He was a Sovereign Wizard and the clock obliged. The servants have outlived their bodies trying to put the house to bed. Pella says the master comes down sometimes to dry the dishes. She gives him a towel and takes the clock key out of his pocket.

My home, so you must forgive me if I am fond of it. Cinderwick began as a scrap-heap. When the goblins quickened among the volcanic scree of the Archipelago, the richest scree was the inside of this caldera, where an Elder War battle had left the bones of a dragon and the wreck of a Stoneborn siege-engine the size of a hill. The first goblins lived inside the engine. By about 6,000 BS they had tunnelled out through the caldera walls, and the workshop-warrens of Cinderwick are their tunnels, extended by every generation since. Some of the oldest streets still have giant rivets in the walls.

The Concord never let Cinderwick sign. Its envoys came, admired the workshops, bought a great many lenses and left again, and the trade charters they granted grew more expensive with every century. By 640 BS the goblin guilds had been taxed out of every Concord harbour but one. We remember this. We are not bitter about it, exactly, but we have kept the receipts.

In the Centuries of Ash Cinderwick did well, and I will not pretend otherwise. The caldera's warmth kept our crops growing when the sun was dim; our tunnels connected us to Concord mines that nobody else could reach; and our lamp-oil lit half the First Lanterns. In 341 AS it was goblin star-ash lenses, bought quietly from Cinderwick, that let Sylvaris and Valenport re-light the first spire. The history books say "quietly". The invoices say otherwise.

The Cinderwick of today is run by the Trade Cartels, which compete with each other in everything from salvage to steam, and govern by auction. On the Outer Isle the Brass Quays were built out over the water in the 450s AS, so that a crane could swing a ship's cargo straight from the hold into a foundry. The Grand Athenaeum, where I keep my desk, stands at the Circle of Nations between the gates of the dwarves and the giantkin, which tells you exactly how Cinderwick sees itself: at the centre of things, with a good view of everyone's door.

The market tells its own time since 588 AS. Before that every Cartel kept its own hour, and a shift could end three times or not at all depending on whom you asked. The steam clock on the square settled it: one boiler, one hour, four faces so that no Cartel has to look at it from behind, and whistles on the roof for those who claim they did not see. The Cartels share the coal. They have not yet agreed whose turn it is.

Those doors are open now. The nine embassies on the Circle each keep a gate that takes anyone to their capital and back for nothing, which makes Cinderwick the one city in the world where a traveller can reach every other for free. The Cartels are still working out how to charge for it. Meanwhile the town goes on as it always has. The beach hands on Salvage Beach fight the Cartel over the old galley the Good Aunt, the night shift's great wheel at Last Shift Works still turns with nobody to clock it out, and under the market the city's drains go down further than anyone has measured. We call them the Underways, and they are where most young adventurers of Cinderwick learn their trade.

> See that crane in the painting? My mother kept its books. One winter the same boiler went up the hook five times. Five owners, five receipts. It never left the quay.

### The Drowned Dynamo {#drowned_dynamo}
*An engine house north of Cinderwick · under water since 598 AS*

Last Shift Works made light. The great wheel on the hill turned a shaft, the shaft went down through a hundred feet of rock, and at the bottom stood an engine of copper and bronze that lit the quays of Cinderwick from one end to the other. Eighteen hands minded it by night. The nineteenth of them was a clock.

The shift had built it themselves, out of a flywheel, a boiler and what the smithy threw away. It could haul a pump rod and it was never late. They called it Old Overtime. It punched their cards, and when the soup came down it stopped its own wheel so that everyone could eat, and stood there until the bowls were empty. The girl who carried the soup brought a bowl for it as well.

In 598 AS the sea found a way into the lower gallery. The charge hand rang the owners at the second bell. The owners said to keep her turning, because the Cartels paid by the hour of light. There is a letter that says all hands are to remain at their posts until relieved, and under it, in pencil, that relief will not be sent. Eighteen tags still hang on the rack by the clock. The light on the quays went out at a quarter to five.

The engine never stopped. Current runs through the black water every few breaths, and the eighteen stand in it and mind her, and do not seem to notice. Old Overtime keeps the time for them. Nobody has clocked out, so it is still the same night.

> I asked my guide why the clock does not simply stop. She said that he does, now and then, for as long as it takes to eat a bowl of soup. That was when she ran.

### The Blind Mint {#the_blind_mint}
*A coiners' cave in the Ember Terraces · in use since 572 AS*

Obol was a striker at the mint of Solkara, a goblin on a drakeborn payroll, and he watched white-hot metal for twenty years because that is how one learns when to strike it. By 571 AS he could no longer see the sun on the coin he was making. The mint gave him a purse and a handshake. He rang the purse on the counter, coin by coin, with his head on one side, and told the paymaster that two of them were bad. They were.

He took what he knew into a cave where the rock breathes. There is a crack in the basalt that lets out its heat every ten seconds and draws it in again, and he had a furnace built round it that has never needed a sack of charcoal. He allows no lamps. Metal tells its heat by its colour, he says, and a lamp talks over it. His people think it is because of the Watch, and paint their faces with soot, and both are true. He has never seen any of them.

He makes coin that rings right, and lately the marks that let a ship pass the ember coast. For those he needed a better hand than his own, so he borrowed an engraver, and when the die was done he had the wall made up behind it. The engraver had cut the sun of Solkara with eleven rays. The true one has twelve. Nobody at the Blind Mint could tell him, because nobody there had looked at it with a light.

> I rang a false coin and a good one for my guide, and could not tell which was which. She could. The good one, she said, sounds sorry to go.

### The Sunken Lens {#the_sunken_lens}
*A lighthouse under the sand, south of the Ash Gate · lit about 1,900 BS, last lit in 511 AS*

The Pilots' Company of the Concord built it on a headland, with a lens as high as two men over a crack that gives fire of its own accord, so that nobody should ever have to carry coal. In Year 0 the sea went away. The desert came instead, and by 300 AS the lamp room was a cellar. The Company, which had been paid in advance, went on sending keepers. A lighthouse that is under the ground needs a great many lamps merely to be found by the man who looks after it.

The last keeper was Orsolo Venn. In 470 AS he took in a drake that had fallen down the stairwell, no longer than his arm, and called him Saar. The young drake learned to sit by every lamp that had gone out until somebody came to light it, and got a fish for it. It was a clever arrangement, and in 509 the drake improved it. Venn's log has four dark lamps, then nine, then twenty. On the last page he has sat up a night and watched, and he writes that he will not tell the Company, because *he was so pleased*.

Saar the Lamplighter has grown since. No fish has come for ninety-nine years, and he goes on putting out the lamps. The Company's guards, who were set in stone or something like it to keep the oil from thieves, still light them again. Neither side has missed a night.

> I left him a herring at the door. In the morning it was gone, and so was my lantern.

### Boiler Sink {#boiler_sink}
*A Cartel pumping house west of Salvage Beach · sunk in 571 AS, out of fire since 604 AS*

The Cartels dug Boiler Sink to drain their beach. They lowered one great boiler down the hole in halves, riveted it together at the bottom and set an engine beside it, and for thirty-three years the two of them pumped the sea out of the salvage and the sea came back in. Nobody had asked where the water would go. The books call this a steady demand.

She stopped on the ninth of Mistrise in 604 AS, at the ninth bell. The night shift let the fire die and lay down in the bunk room. At the tenth bell the boiler breathed in. The men on that shift were not fanciful, and one of them wrote it down in those words. They walled up the room, went up into the rain and told the owners that the grate had cracked. The owners stopped their wages for the grate.

This year two sparks got out of a kiln in town and went looking for somewhere warm. They found a cold firebox and saw to it. So the boiler is hot again, with nobody to mind her, and she blows off through every valve that still opens. The rats came for the warmth and grew, and the largest, whom the salvagers call Mother Scald, has the stokers' room to herself. A pit boss came for the steam, which he sells in jars. I am told that it is cold by the time you get it home.

> I asked the Boilerwrights' Guild whether a boiler can breathe in. They said certainly not. Then they asked me which one.

### Isaura Weld, Painter to the Athenaeum {#isaura_weld}
*A dyer's daughter of Ashbury · fifty canvases for the Grand Athenaeum, 604 AS to 611 AS*

Isaura Weld was born over a dye-shed in Ashbury, into one of the families who made the blue. Her mother taught her that a colour is a place. Ashbury blue comes out of Ashbury water, and the same leaves steeped in Valenport give you the colour of an old bruise. She believed this as other people believe in the Thrones, and when the Athenaeum asked her in 604 AS for eighteen views of the world, she answered with a list of what we were to send her. She did not ask for sketches. She asked for dirt.

So we sent for dirt. Rangers brought leaf-mould from Oakhaven, a caravan brought red sandstone from Grom-Vash, and the boatman at the Drowned Temple charged us twice for a jar of sand. She ground every jar herself, and painted each place in its own earth and nothing else. Adventurers heard that there was a painter in Cinderwick who paid for mud, and began to bring her jars from places nobody had ordered: drains, barrows, crypts, the bottom of a sinkhole. She painted those as well. The trustees said that no visitor would climb three floors to look at a drain. She said that they need not climb, and had the thirty-two carried down to the cellars.

The white is the other half of it. A canvas must be primed before it will hold colour, and Weld was careful with our money. In Valenport she found a builder selling lime for next to nothing, very fine and very white, and she bought eleven barrels. I have since read his ledger. The lime was burnt from marble, and the marble was the rubble of a Way-Spire that burst on the night the Moon broke. Spire-stone was made to hand a traveller from one place to another, and it seems that burning does not cure it of the habit. It only lacks somewhere to send you. Then she covered it, corner to corner, with the very ground of a place.

She knew that something was the matter. She told me once that she had never meant to put a moon over Nyx-Vael, which lies under the earth and has none; the white had asked for one. Her last canvas was Saint Veyn, mixed from the floor of the infirmary. When she turned it to the light the Matron was standing in it. Weld went home to Ashbury the same week. She dyes cloth now, one vat, and has not painted since. She answers letters about the weather and does not answer letters about the white.

Of all the jars only one was not earth. The Sky-Roost of Vaelryx has no earth, so a climber brought her a stoppered bottle of snow, which had not melted on the road and did not melt on her palette. That is the picture that leaks.

> I have counted her jars. Fifty canvases, fifty-one jars, all scraped clean. The label on the last one says "Athenaeum, sweepings from the ground floor", in her hand. We own no such picture. I have asked the porter to tell me if he ever sees one, and on no account to dust it.

### Theodric Vellorian, the Mad Wizard {#mad_wizard}
*Sovereign Wizard, formerly of the Arcane Spire of Valenport · over Cinderwick since 561 AS · at supper since 575 AS*

The guilds call a wizard Sovereign when there is nobody left who could stop him. It is meant as an honour. There are perhaps five of them alive, and the Arcane Spire of Valenport used to be very proud of theirs. Theodric Vellorian could turn a storm round and send it back to whoever had ordered it. The harbour log for the spring of 549 AS records that the tide in Valenport stood still for a quarter of an hour, with eleven ships waiting on it. Under *cause* the harbour master has written: "Mr Vellorian has dropped a ring."

The ring was for Ada Marrable, who sold seeds on the Exchange Wharf. She had watched the whole thing from her stall, and she told him that other men would have bought a second ring. I have this from her sister, who also told me that he went away and thought about it for a week. Nobody had said such a thing to him since he was nine. They were married that autumn. For twenty-six years Ada was the only person in the world who told Theodric Vellorian no, and I have come to think that this was the most important post in the Bastion Accord.

He built her a house. It is made of glass because her seedlings wanted light, and it hangs in the sky because the Cartels of Cinderwick charge for ground and had not thought of charging for air. They have since. He could not see why a library should be a long walk from a kitchen merely because it was a long way off, so he had words with the distance, and there are stairs up there that I would not care to draw. Ada said that it was all very handsome and that there was too little floor. They say he went away and gave her the walls as well. She planted roses with a dinner fork, and by every account they were happy.

She died in the autumn of 575 AS, of a fever, in three days, a little before supper. Theodric had never met a thing that would not wait for him if he asked it, so he asked. He wanted one more hour. There is no such hour, twelve being all that a clock has, so he had a thirteenth put in. The receipt is in our port office, and I looked at it for years before I thought to look at the date. He paid for thirteen strokes of the Cinderwick steam clock in 575. The steam clock was built in 588.

That was thirty-seven years ago and the soup is still warm. An hour like that has to come from somewhere, and it comes out of the house. The servants went on laying the table until they had no hands to lay it with, and then they went on. Magic that is not told when to stop will find itself something to do: there is weather in the upper rooms, the garden has grown opinions, and what they keep in the pantry I would rather not say. If you read any papers up there, mind the years on them. The Arcane Spire counts from its own founding and he never lost the habit, so his house is ninety-four years behind the rest of us. It is the only clock in the place that keeps a steady error.

The harbour children call him the mad wizard, and their mothers do too when the lightning comes in sideways. I went up to see for myself. He gave me a chair and a very good cup of tea, asked after my work, and had read more of it than my trustees have. He apologised for his wife, who was running late. We talked until I had filled a notebook. When I came down the well again, the boy I had paid to mind my umbrella had not yet finished his apple. I have met madmen, and they do not listen to the answer when they ask how you are. I would call him the most reasonable man I know, except about one thing, and I am not certain that I would have been reasonable about it either.

> He asked me what day it was, down here. I told him. He wrote it on his cuff, thanked me, and a moment later I saw him look at the cuff and gently rub it out.

### The Underways {#underways}
*Beneath Cinderwick's market · a buried Concord harbour town and every drain built over it since*

When a Cinderwick drain collapses, the Cartels charge for a new one a little higher up. A flooded workshop becomes a cellar; its roof becomes a street; a generation later that street makes an excellent foundation for another. The city has been climbing out of its own water like this for two thousand years, and the Underways are everything it has climbed over: the Crooked Drains under the market, the Forgotten Cellars, the glowing mushroom groves of Lanterncap Wood, the Rustworks where the first foundries drowned, and Blackwater, where the old ferry still has a toll.

At the bottom lies a town that was never ours. When the Concord taxed the goblin guilds out of its harbours, it kept one open, a trading town on the caldera shore below the warrens, with marble streets, a tollbridge and a bell-tower that rang the high water. The Concord called it a free port. We called it the last place they let us sell a lens. The surges of Year 0 drowned it and the ash buried it, and the goblins built on top, as goblins do. Our earliest pumps drank from its canals without knowing whose they were. Now it is the Buried City, and its towers hang upside down in the dark where the ground fell away beneath them.

Three things down there are worth knowing about. One window still burns in a tower of the Buried City, and Keeper Orr, who calls himself the last Bellman of the Concord, still sends two strokes of his lamp for high water every night. The canals of that city still rise to it, over quays where its flood watch lies, and I am told that the watch still gets up. I have no explanation for Keeper Orr, and he has declined to give me one. The tollkeeper of the old bridge still collects. And beneath it all the Cartels built a flood engine to keep the water out of the market, the Heart of the Machine, which the Pressure Regent now runs for its own reasons. One pull of its lever decides whether the water turns the flumes or feeds the growers' beds, and the whole Underways argues about it.

The market down there has a street of its own, Halfpenny Row, and the street has the Dues. It began as a halfpenny for sweeping. Nobody has swept it in my lifetime, and the halfpenny has become whatever you happen to be sitting on. A certain Vetch, who calls himself Master of the Dues and whom everybody else calls the Claim Jumper, weighs it all on a pair of brass scales he took from a drowned Concord customs house. I sent my own measuring weights down with a friend to have them checked. They came back lighter, and there was a bill with them. Farther in stands the debtors' gate, where the Rent Collector has kept his book for a hundred years without once being alive for it.

Blackwater fed the lower streets for as long as anybody fished it. White efts came up to the lamps, blind and tame, and the net menders threw them the heads of the catch. One of them never stopped growing. When it took a boat they called it Netbreaker, and that autumn the last crew hung up their nets and walked out by the stair. The jetty still stands, and so does the hut half way along it. I am told the trick is to watch the water and not your feet.

Start at the market grate, or ask at the inn about the hatch in its floor. The upper drains are a fine first outing. The deep is where the city's old hands still go, and some of them come back with stories I have had to put in the vault.

> "Dropped a copper down there forty years ago. Still waiting for the splash." The old goblin who says this fishes through the market grate most mornings. He is my uncle. He has not caught anything, and he has not stopped.

### The Concord Span {#concord_span places=concord_abutment}
*A Concord bridge over the caldera channel at Cinderwick · broken in Year 0 AS · mended by goblins*

The Concord built the Span around 1,500 BS, during one of the brief centuries when it was pretending to like Cinderwick. It is a bridge of pale stone, seventeen arches long, that crosses the sea channel between the Outer Isle and the landing of Solkara, high enough for a galleon to pass under at full sail. The Concord built it so that its customs-house could watch every ship that came into the caldera, and so that its tax collectors would not have to take a boat.

The surge of Year 0 broke three of the piers and dropped the middle of the Span into the channel. For three hundred years the two halves stood apart. In 402 AS the Cartels, in a rare moment of agreement, mended the gap with goblin iron trusswork, and the Span has been half Concord stone and half goblin iron ever since. It is free to cross on foot. Carts pay, which the Cartels regard as a generous compromise.

The gangs hung a gallery under the eastern side of their ironwork, so that a fitter could reach every rivet. Nobody has paid a fitter in years. Canyon drakes nest down there now, thieves strip the old winch for its brass, and the stumps of the three lost piers still stand in the surf below. Farther south a ship's foremast lies across the parapet where a winter gale left it. The harpies on the lamp tower consider it theirs.

Below the Span, on the western stair, is a sea window with a bronze tide dial, a Concord instrument that reads the tides of Vespera and the old pull of Orelis together. The harbour pilots of Cinderwick have used it for centuries to time the channel. It is also, by Cinderwick law, a place of witness: a pilot accused of misjudging the channel may call the dial to testify, and more than one licence has been saved, or lost, by what was seen from that window.

Cinderwick people call the Span the Concord's apology. It was never offered as one, but it is the only Concord work in the city that everyone uses every day, so the name has stuck.

> The ironwork in the middle of the Span is signed by every goblin who worked on it, about four hundred names. My great-great-grandfather's is the ninth from the left on the western truss. He spelled it wrong.

### Cinderwick Under-Vaults {#cinderwick_under_vaults}
*Concord hydro-vaults beneath the caldera · a smugglers' harbour · breached in 597 AS*

Long before the goblins built the city above, Concord engineers bored tidal vaults beneath the caldera to cool the arcane condensers of their customs-house and lens-works. The sea ran in and out of the vaults with the tide, turning great bronze gears that pumped cold water up to the works. It was elegant engineering, and the Concord built it entirely without telling Cinderwick, which is why nobody in the city knew it existed until 211 AS, when a goblin digging a cellar broke through into it.

The Cartels took over the vaults during the First Lanterns, bolted steam turbines onto the Concord gears and used them to power half the foundries of the Brass Quays. The lower cisterns, which nobody wanted, were taken by smugglers and Red-Sail corsairs, who turned them into a harbour beneath the harbour, with a sea-gate out under the Emerald Reef. For three hundred years the arrangement suited everyone: the Cartels got power, the smugglers got privacy, and the Admiralty got to complain.

In 597 AS an ancient tidal vault, sealed by the Concord for reasons nobody had recorded, gave way. The sea came in; and so did what the seal had been keeping out. Bronze automatons of the Concord woke in the gear-works. The drowned dead of the smugglers' harbour began to walk. And tentacled things from the volcanic trenches came up the sea-gate. The sewer grates under the city were sealed by Cartel order the same year. The ways in now are on the headland east of the Brass Quays: the Bilge Grate, and the Smugglers' Sea-Arch where the corsairs used to come and go. The Cartels pay adventurers to go down and see what can be saved.

Expect company. Bilge-Baron Skrixx, a goblin with a steam-fired swivel-cannon and more ambition than sense, holds the smugglers' brig in the drydock cove; the ship ran aground on a beacon, and the captain's orders, still in his cabin, were false. The Tide-Clock Automaton, four metres of ley-bronze, keeps the shaft floor of the gear-works as if the Concord were coming back to inspect it. And past the coin steps at the bottom, the Governor's Drowned Treasury still holds Concord gold. The Cartels would very much like it back. So would Captain Marlowe the Drowned, who considers it his.

> The Concord's sealing order for that vault was found in 599 AS, too late. It gives the reason in one word, "listening". We still do not know what was.

### Solkara {#solkara places=sun_terrace,solkara_landing}
*Drakeborn capital on the Ember Terraces · founded about 5,100 BS · a Concord founder in 3,200 BS*

The drakeborn are the descendants of mortal champions who swore blood-oaths with Scalebound dragons around 5,200 BS to guard the ley-ziggurats of the Verdant Rim. When their patrons withdrew to the Frozen Crown at the end of the Elder War, the oath-bound stayed behind with the fire in their blood and nothing to guard. Around 5,100 BS they gathered on a volcanic ridge above the sea and raised Solkara, a city of crimson sandstone and black basalt, terraced down the slope so that the volcano's heat would warm every house.

Solkara was one of the four realms that swore the Silver Concord in 3,200 BS, and for three thousand years it was the Concord's southern anchor, with colonies on half the islands of the Archipelago. The drakeborn built in terraces wherever they went, and they built for water: on the Ember Terraces hot springs run from pool to pool down the coils of the city, and every household draws its bath from the rock below.

The Sundering hit Solkara hard. The volcanic surges of the Centuries of Ash sank its outer island colonies one by one; the Drowned Temple off the coast is all that is left of the largest. By 200 AS the drakeborn held only the city and a few ziggurat-citadels of the Archipelago, and the Scale-Kin cults of the jungle, who still worship the dragons as gods, were openly calling the Ember-Blood Houses traitors to the oath.

The lava that runs down beside the great stair is older than the stair. In the first years a vein in the crag opened every spring and burned whatever stood below it, so the Houses stopped rebuilding and built it a road instead: a channel of black basalt bound in bronze, stepped like the terraces, from a dragon's mouth in the rock to a second one over the sea. They call it the First Flame's Run. One small stair crosses it, and every child of the Houses is walked over it once, holding somebody's hand. It has never been mended by anyone who was not from Solkara, and the masons are vain about that.

The red fin on the Sun-Terrace is a sundial. The Houses set it up in 230 AS, after a debate that had been called for noon began at four different times. The paving was laid on nine mornings and nine afternoons: a mason stood at the tip of the shadow, somebody rang the bath bell, and a bronze mark was set down where he stood. It keeps the hours from eight to four. The drakeborn say that anything decided outside those hours was decided tired.

Solkara today is proud, disciplined and divided. The Ember-Blood Houses reject the Scale-Kin and keep their oaths as a matter of honour rather than worship. But since 598 AS, when the Elder Dragons began to stir in the north, every drakeborn has felt the blood-oath burning, and the Houses argue in the Sun-Terrace about whether to answer it, negotiate it or break it. It is the oldest argument in Solkara, and for the first time in five thousand years it matters.

> My guide at Solkara could tell the hour from the smell of the baths. By dusk the wind turns and the steam blows inland, and she said the city then smells like her grandmother's kitchen. I asked what her grandmother cooked. "Everything," she said, "with sulphur."

### The Drowned Temple {#drowned_temple}
*Off the coast of Solkara · temple of the drakeborn colony of Isk-Haran · sunk about 46 AS*

The columns standing in clear water off Solkara belonged to Isk-Haran, the largest of the drakeborn island colonies, and to its great temple of the First Flame. Isk-Haran was a low island of terraced gardens and harbours that fed half of Solkara, and its temple was famous across the Concord for a floor of polished black basalt inlaid with gold, laid so that at noon on the summer solstice the sun shone straight down through the open roof onto a golden dragon in the centre.

In about 46 AS, in the worst decade of the Centuries of Ash, the sea-bed under Isk-Haran sank in a volcanic surge. The island went down in a single afternoon. Most of its people got to the boats; the temple priests, by every account, stayed to keep the fire, and the temple went down with them, still burning. Solkaran fishermen say you could see the glow under the water for a year.

Today the temple stands on the sea floor in water so clear that from a boat at noon you can look straight down between the columns to the golden dragon in the floor. Boatmen from Solkara will row you out for a fee. They will also, if you let them, charge you for the return trip and for admission to the temple, which I can confirm from experience.

The drakeborn regard the temple as a grave and a shrine, and do not dive there. Others do, now and then, for the gold. The Ember-Blood Houses pay a reward for any diver who brings back a piece of the temple: the reward is that they do not hang the diver. This has proved very effective.

> At noon a boat crossing the old threshold casts its shadow on the temple floor, right over the dragon. The boatmen say the priests below see it and think the sun has gone out. They row quickly.

### The Ashen Isles {#ashen_isles}
*The Ashen Archipelago · islands split by Scalebound fire in the First Sculpting*

The islands of the Archipelago lie in broken chains because the Elder War broke them. The Scalebound dragons fought the Stoneborn here for centuries, and dragon-fire split the volcanic ridge of the south into the chains we know. The black reefs that shelter every harbour are cooled lava from those eruptions, and the sheltered anchorages behind them are the reason the Archipelago has been a crossroads of the sea since ships were invented.

In the Concord the isles were Solkara's: terraced, irrigated and dotted with drakeborn colonies and ziggurat-citadels, with goblin Cinderwick at the edge, tolerated for its workshops. The Sundering sank the low islands and their colonies, and the Centuries of Ash buried the rest under grey dust. The name of the Ashen Archipelago comes from those years, when the ash lay so thick that the sea turned the colour of iron.

It still does, now and then. The isles are volcanic and alive. Fresh falls of ash come down every few years from the Soot-Glass Caldera, and the reefs grow a little every time. Ship captains who sail the Archipelago carry charts that are out of date before the ink is dry, and they mark new reefs on the back of whatever paper comes to hand.

Today the isles are shared, uneasily, between Solkara, Cinderwick, the Red-Sail Corsairs and the Scale-Kin of the jungle rim. Each claims more than it holds. The sea, as ever, holds the rest.

> The ship that brought us the first sketch of the isles had a new reef marked on the back of it by the captain. I paid for a painting and got a chart as well. The reef is on the official charts now. It is named after our clerk, who was seasick the whole way.

### The Soot Mother {#soot_mother}
*The volcano of the Soot-Glass Caldera · awake since the First Sculpting*

The Soot Mother stands on the south shore of the Caldera, a cone of black ash three hundred and twenty metres high with her feet in the sea. The drakeborn say that she is the last fire of the Scalebound still burning, the one nobody came back to put out. The goblins of Cinderwick say that she is a chimney, and that somebody ought to find out what the furnace is for.

Her rim broke on the north side in 431 AS, and since that year the lake of fire in her crater has spilled through the gap and down towards the Glass Road. The road was moved twice. The second time, the surveyors asked the keepers of the Way-Spire how far the lava would come, and the keepers said that it would stop where it liked. It has stopped a stone's throw short of the ditch ever since. Another stream comes out low on her south side and goes straight into the sea, where it has built a whole new shore since the first charts were drawn. The steam can be seen from Cinderwick on a clear morning.

She breaks out about every nine minutes, day and night, and has done so for as long as the keepers have kept a clock. Smoke goes black, a fountain stands up out of the lake, and burning stones as big as barrels fly over the rim and roll. It is over in less than a minute. Prospectors time their walk to the crater by it, up between two fires and down before the third, and the keepers sell them the clock.

> A prospector sold the Athenaeum a stone that he had caught in his hat, he said, on the rim. We have the hat as well. There is not much of it.

### The Ziggurat of the Shattered Fang {#shattered_fang places=ziggurat_of_the_shattered_fang,third_fire_circle}
*Scale-Kin temple-city in the Veil-Scarred Basin · torn open by a Veil-Tear in Year 0 AS*

Long before the drakeborn, the jungles of the southern rim were ruled by the Scale-Kin, a serpent people who worshipped the echoes of the Scalebound dragons. Their empire was at its height in the First Sculpting and the early Concord, and its grandest work was the ziggurat in the volcanic basin: a stepped temple of dragon-carved basalt, draped in waterfalls, with a fang of black glass at its summit that the Scale-Kin said was a tooth of the first dragon.

On the night of Year 0 a Veil-Tear opened directly over the ziggurat. The fang shattered; the summit burned with emerald fire; and the empire, already old and quarrelling, collapsed into ruin within a generation. For five hundred years the ziggurat stood empty but for the rift above it, a jagged green wound in the sky that bathes the basin in eerie light and fills it with storms.

In the last fifty years the Scale-Kin have come back. A new order of blood-priests has reclaimed the ziggurat and begun channelling the raw Veil-fire into the Rift-Altar at its summit. They are trying to summon a draconic avatar through the tear: a god, they say, to replace the dragons who abandoned them. The drakeborn of Solkara, who know a great deal about dragons, believe the priests will summon something and are very worried about what.

They do it a little at a time. A priest sings over a bronze bowl of green water until a light stands in it as high as the roof, and then something steps out of the light. It is never the god. The priests thank it and begin again. The rangers of Verdant Landing count the lights on the terraces at night, and have learned that a priest who is hit with a stone loses the place in the song.

Solkara's forward post is Verdant Landing, the drakeborn rain-garden village on the jungle rim, and the walk from there runs by the Third Fire star-circle to the serpent gate. The priests have a temple's worth of help. High Hierophant Ssketh keeps the Hall of Shed Scales and feeds something on the summit; the skins it sheds grow larger every week, and wash down the falls to the Landing, where the outfitter cuts cloaks from them. The priests hang the best of them in the hall, and behind its west wall they keep all the others in the order they were shed. The first is as long as a hand. Somebody has numbered them, and has stopped sleeping. Kaelor the Rift-Scarred, a drakeborn warlord who went over to the priests, holds the siphon wheels. The metal he brought them was weighed in a small house behind the vault, and weighed again, and is no longer in the house. On the summit something already answers: Azzaroth, an echo of the Shattered Fang itself. Outside, by the old crossing, Gorge-King Vorak, a crocodile the size of a barge, waits for whoever comes out. Solkara pays veteran adventurers very well to storm the terraces, and nobody does it twice.

> A shard of the fang is in the Athenaeum's vault. It is warm to the touch and always faces south. I keep it in a drawer with the names of the twelve. The drawer is getting crowded.

### Verdant Landing {#verdant_landing}
*A drakeborn village on the Verdant Rim · Solkara's forward post against the Scale-Kin since 563 AS*

When the Scale-Kin priests came back to the ziggurat, Solkara needed eyes on the basin, and in 563 AS the Ember-Blood Houses sent a company of rangers and gardeners to the jungle rim with orders to build a post that could feed itself. They built Verdant Landing in terraces, as the drakeborn build everything, and caught the jungle's rain in glazed cisterns from roof to roof down the slope, so that every terrace waters the garden below it. Visitors call it the rain garden. The rangers call it the post, and keep the watch.

It is a place where people go out and come back with things. The outfitter, Kett Shard, cuts cloaks from the serpent skins that wash down from the temple and keeps a shard from the summit that will not cool. The Keeper of Names at the inn records every adventurer who goes up the basin road, and crosses them off when they come back. Nemi, the rim ranger, follows the basilisks to the Sloughing Ground, where they shed their skins, and finds her mother's mark on them: her mother fed the young ones fish cut in the shape of a flame. Nobody at the Landing thinks this odd.

The Glass Road runs from the Landing to the Soot-Glass spire, past the Third Fire star-circle, and on to the sea-cliffs at Auntie's Acre. The Third Fire is a druids' circle, but every traveller on the road counts its three stones as they pass, for luck.

> Kett Shard sent the Athenaeum one of the serpent cloaks as a gift. It was too large for the cloakroom, so it hangs in the stairwell. It is warm in winter. It also moves when nobody is near it, which our porter has asked me to stop mentioning to visitors.

### Auntie's Acre {#aunties_acre}
*A shipwrights' village on the Emerald Reef sea-cliffs · founded about 488 AS*

The Acre was a widow's garden before it was a village. In about 488 AS Merope Galt, a ship's cook out of Cinderwick, came ashore here with the timber of her husband's wrecked cutter and a sack of plum stones, and refused to leave. She planted the stones on the only level acre of the cliff top, built a slip from the timber, and fed every crew that put in to wait out the reef-winds. Crews came back for the cooking. Some stayed to build boats on her slip, and the village grew round the plum trees. Everybody called her Auntie. When she died, her niece took the name with the orchard, and the custom has held: there is always an Auntie at the Acre.

The shipwrights of the Acre build for the reef, low and shallow and quick to turn, and Cinderwick's salvage crews buy their boats when they can afford them. The old Cartel galley the Good Aunt was built here, and the name is not a coincidence.

The Acre is the end of the Glass Road from Verdant Landing, and travellers who come down it bring the Auntie whatever they found on the way, because she has the best eyes on the coast and will tell them what it is. The present Auntie, Auntie Mer, keeps the stores and the orchard. She says the salt wind has most of the acre now. She is right: the cliff loses a little every winter, and the plum trees stand closer to the edge than they did.

> The Auntie gives every visitor a plum. I asked what happens when the orchard reaches the cliff. "Then we plant on the other side," she said. "That's what the other side is for."

---

## The Far Shores: the Frozen Crown

### Kraghold {#kraghold places=winter_moot}
*Giantkin capital on the South Rim Fjord · taken from the Stoneborn about 5,150 BS*

The giantkin were slaves before they were a people. In the First Sculpting the Stoneborn giants of the Frozen Crown bred mortal thralls with mountain blood to work their forges and haul their rune-sledges, and collared them with runes. Around 5,200 BS the thralls of the southern rim rose, broke their collars, and over fifty years of war drove their masters north. In about 5,150 BS they took the Stoneborn fortress on the South Rim Fjord and made it their own. They called it Kraghold, "the Rock We Keep", and they have kept it ever since.

Kraghold is built at giantkin size: halls cut into the basalt rim, ramparts of dry stone sized for three-metre frames, longhouses roofed with mammoth bone, and hearths over vents where the rock itself gives off heat. The fjord below never freezes, warmed by hot springs. The Standing Stones of Korrath on the headland were there before the giantkin came, and they leave them alone.

Kraghold never signed the Silver Concord. It traded at the Concord's edges, sold glacial iron and furs, and trusted nobody large. The Sundering hardly touched it. In 418 AS, pressed by frost giants waking in the north, it made the Kraghold Pact with Valenport and Khaz-Dûrn, opening its Warm-Water Wharf to southern ships for the first time.

Since 598 AS the Elder Thaw has split the city. The Stoneborn, their old masters, have sent emissaries offering reunion against the dragons, and some of the traditionalist clans are listening. The free-clans would rather die. The Winter Moot, where all the clans meet each year to argue, has not ended an argument since 600 AS. The giantkin are slow to anger. They are angry now.

> A trader sent me the measure of a door in Kraghold. I thought he had written down the height of the roof. Then I met the carpenter, who had to bend to come into the Athenaeum. He was very polite about it.

### The Last Fire {#the_last_fire}
*A fishing village in the Sundered Fjord · founded 471 AS · the last hearth before the Elder battleground*

The Last Fire was founded in 471 AS by a whaling family from Kraghold, the Hrafnsdottirs, who followed the whales north into the Sundered Fjord and found a sheltered cove on the western shore with good water and a hot spring. They built a longhouse and a hearth, and they built the hearth on the point, so that the fire could be seen from the black water and boats coming home in the dark could steer for it.

The fjord was quiet then. The Elder War had been frozen for three thousand years, and the cyclopean fortress walls of the Stoneborn on one side and the dragon roosts on the other were ruins, as far as anyone knew. The village grew to a dozen households. Whalers and sealers came up from Kraghold for the season, and the hearth on the point never went out. Every family that settled there swore to keep it lit, and it became the custom that a boat out after dark is counted at supper, and a bowl set for it until it comes in.

Since 598 AS the fjord has woken. The Stoneborn fortress walls blaze with furnace-braziers again; dragons fly from the eastern crags; and the fjord between them has become the battleground of the Elder Thaw. The Last Fire is now the last mortal hearth before the war. Adventurers come through on their way to Camp Star-Ash and the Brazier-Gate, and the village feeds them, counts them and sets a bowl for them until they come back.

Up the hill the war has come to dinner. The nearest of the Stoneborn fortresses is the Hall of the Frost-Thane, and since its braziers were lit again its masters have remembered the old tribute of the fjord. Every frost the smith, the jarlkona and the king each demand a place at the village table. The village sets three empty plates and carries half its stores up the hill. Lately a runner came down for a fourth. Varr Coal, who keeps the stores, says this ends now, and I believe her.

The village has been asked to leave many times, by Kraghold, by the Scholars, by the expedition captains. It always says the same thing. The fire is for the boats. The boats still go out.

> A whaler asked us to hang the painting of the Last Fire low enough for his daughter to find the whale in it. She saw it before we had the wrapping off. She also found two seals and a boat we had missed.

### The War of the Flats {#frozen_war places=kettle_camp,first_perch,bell_camp_of_the_thanes,windward_perch,anvil_camp,cold_nest}
*The Stoneborn Thanes against the Scalebound Broods · the Frozen Crown · since 598 AS*

When the Elder Thaw began in 598, it opened the high valleys of the Crown, and two peoples who had sat and stared at each other for three thousand years found, on standing up, that both had been promised the same ones. The giants wanted the valleys for their mammoths. The dragons wanted them for their eggs, because snow that lies deep and never moves is as good as a wall. Each side sent somebody to explain this to the other. The giants sent a thane, who speaks slowly. The dragons sent an elder, who does not wait. After that nobody was sent.

They fight on three fields, and all three are flat, which in the Crown is rare enough to be worth a war. On the Skirmish Flats, in the Glacial Spine, the Broods hold the First Perch and the Thanes the Kettle Camp, whose kettle was on the fire before the war and has not been off it since. East of there, in the Sundered Fjord, lie the Furrows, where a single flight of dragons killed eleven mammoths with a whole winter on their backs. The bones still stand, and the claw marks in the ice are filled with fresh snow every night and are there again in the morning. The Cold Clutch is the last and the highest, below the Aurora Peaks. There was a nest there, with eleven eggs. The giants came through it in a snowstorm with their hammers over their shoulders and did not see what they were walking on. They have said so ever since, and the dragons believe them, and it has made no difference.

Small people fight on both sides. Giantkin who found Kraghold too quiet walk in the giants' front rank, and drakeborn who take their name for a promise guard the nests. The Thanes turn away any friend of the dragons. The dragons turn away every giantkin, being of the opinion that they are giants who have not finished.

The smith at the Anvil Camp cuts a stone every spring for the Cold Nest and has it carried over under a white cloth. He has never been asked to, and has never been thanked. The stones are very good.

> I asked a thane what they would do with the valley if they won it. He thought about it for the whole of dinner. Then he said that he would show it to the mammoths. There are no mammoths left on this side of the Spine. I did not say so, and he did not either.

### The Hall of the Frost-Thane {#hall_of_the_frost_thane}
*A Stoneborn fortress above the Sundered Fjord · raised in the First Sculpting · manned again since 598 AS*

The Stoneborn built the hall in the First Sculpting, when the giants of the Frozen Crown fought the Scalebound dragons for the ley of the north, and they built it to be seen from the dragon roosts across the fjord: ramparts of black basalt crowned with brazier-cups each the size of a cottage, a gate hung with the skulls of drakes, a mead-hall for a thousand, barracks and a rune-forge, and at the top the throne of the Frost-Thane, the war-king of the giants on this shore. When the Elder War froze into the Long Stare in 3,200 BS, the giants put out the braziers and slept in their halls, and for three thousand years the fortress was a ruin that whalers used as a landmark.

In 598 AS the braziers were lit again, and the Thane woke with his court. King Torvald, the Frost-Thane, is a runic monarch twelve metres high who has not forgotten a single insult of the Elder War. Under him the hall has split into two feasting companies that face each other across the ramparts. War-Smith Hrungnir, an obsidian giant, keeps the north furnace lit in the Rune-Anvil Barracks and forges for the coming war. Jarlkona Skadi, the Glacier-Breaker, a storm-shaman of the frost giants, drinks to the south in the Great Mead-Hall of the Jotun and argues for striking first. The king listens to both, which the giantkin of Kraghold say is the only reason the dragons have not yet been attacked.

This winter he stopped listening. Below the throne lies the hall in which the old thanes sat out the Long Stare, with a window cut through the ice toward the roosts. Most of them never got up. One night the king took his axe, went down the stair and stood among them, and he has not looked away from the dragons since, because whoever looks away first has lost. His chair is empty, and nobody has moved it. Skadi’s giants have come in from the south and Hrungnir’s berserkers from the north, each to keep it warm for somebody, and they meet in front of it most evenings.

The giantkin know these people. The Stoneborn were their masters before Kraghold was Kraghold, and the emissaries who come to the Winter Moot offering reunion against the dragons come from this hall. Adventurers who go up the hill go through the Brazier Ramparts and the Gate of Skulls, and most of them pass through the Last Fire first, where the village counts them and sets a bowl.

> Torvald's runes are carved on the gate in letters a metre high. The giantkin scholar who read them for me translated them as "Hall of the Frost-Thane", then, after some thought, as "Wipe Your Feet". She said both were correct.

### The Sky-Roost of Vaelryx {#sky_roost_of_vaelryx places=last_table_circle}
*The crown of the Frozen Crown, above the Last Table · a dragon roost since the First Sculpting · awake since 598 AS*

The Last Table is a slab of white stone on the Crown Rim, a druids' star-circle now, where in 3,200 BS the Elder Dragons and the Stoneborn sat down for the last time to end their war. The parley lasted eleven days and ended without a treaty. Neither side would leave the table first, so both stayed where they were, staring at each other across the Crown, and that is the Long Stare that froze the Elder War for three thousand years. The giantkin say the table is still laid.

Above it, under the crown of the mountain, is the roost of Vaelryx the Pale-Crowned, eldest of the Scalebound dragons who stayed in the north. The roost is a split in the mountain with two drafts. The hot one climbs west to the Hoard-Caverns of Frozen Gold, where Aurelion the Cinder-Wing, a molten elder, lies on a hoard that has been accumulating since before there were coins. The cold one runs east to the Gallery of Fallen Titans, where the Stoneborn who stormed the roost in the Elder War still stand frozen where they fell. They were waiting for a second company, which was to come up out of the floor behind the dragon when somebody struck a drum. The giantkin of Kraghold still send that company its soup. Wyverns nest along the Wind-Bridge that leads up to it all, and rime-winged drakes sit on its crags and sweep down on whoever is on it. On the Crown-Rim Perch at the top, Vaelryx watches the south.

Since the Thaw of 598 AS the roost has been awake, and the storm-dragon Kaelithra, the Warden of the Veil-Gate, guards something there that the Scholars of Mirelle want very badly to look at. Every drakeborn in Solkara feels the pull of the blood-oath when Vaelryx turns its head. That is the most dangerous fact I know.

> I am often asked what is in the hoard. The honest answer is: everything anybody ever lost in the north, and three Concord treasury ships. The dishonest answer, which I give to Cartel bankers, is: not enough to be worth the trip.

### Sulfur Basin Outpost {#sulfur_basin}
*A giantkin outpost in the Steam-Vent Valleys · Kraghold's sulphur works since 522 AS*

Kraghold's alchemists need sulphur, and the Steam-Vent Valleys east of the fjord have more of it than anywhere in the north. In 522 AS a Kraghold clan built a longhouse beside the hottest springs of the basin, roofed it with whalebone, and started cutting yellow crust out of the vents. The work is miserable and pays well, which describes most of the Frozen Crown. The outpost has never grown beyond a few longhouses, a store and the springs, and it takes its water upstream of the vents, because below them it tastes of bad eggs.

The largest of the vents, west of the houses, is called the Kettle. It fills, mutters and boils over every few minutes, as high as a watchtower, and the clans have never seen it miss. The first cutters built a stand with a rail to watch it from, because work stopped anyway. The stone beside the stand shows what happened to the first of them to look in. He lived. He is said to have described it as warm.

The crust-cutters are free-clan giantkin, and proud of it. They came out here to work for wages instead of for a clan-hall, and the outpost has never sent a speaker to the Winter Moot, on the grounds that it would only be asked to agree with someone. In winter the hot springs keep the longhouses warm and the store full of travellers waiting out the passes, and Kraghold's alchemists, who like the sulphur and dislike the smell, pay well for loads delivered to the fjord.

Since the Thaw the vents have been behaving oddly. Some have gone cold. The heat has to go somewhere, and the giantkin say a sleeping dragon is turning over under the basin. One of them came down from the hills, put his thumb against the wall of the store and said "that high", pointing above the roof. Pella Salt, who keeps the store, has asked the outpost to think about the high road.

> The outpost's tally of sulphur loads is cut into a post by the door, one notch a load, since 522 AS. The notches stopped for a week in 598 AS. The post has a single word cut beside the gap. It means "shaking".

---

## The Far Shores: the Emerald Reach and the Under-Roots

### Sylvaris {#sylvaris places=prism_ascent}
*Elf capital on the Emerald Reach · founded about 7,400 BS · a Concord founder in 3,200 BS · held by the Second Tuning since the spring of 612 AS*

The elves awakened at the silver ley-springs of the Emerald Reach under Mirelle's starlight, and Sylvaris grew up around the greatest of those springs, on a white cliff above an emerald bay. The elves say the city was not built but grown, and that is partly true: the first towers were raised by singing the white stone up out of the cliff, and the silver-barked trees of the city were planted beside them in the same years, so that tree and tower grew together. Most of the towers are seven thousand years old. Some of the trees are older.

Sylvaris was one of the four realms that swore the Silver Concord in 3,200 BS, and its mages of the Spire of the Star-Weaver were the ones who worked out the weave of the Way-Spires. For three thousand years it was the Concord's university, its observatory and, the other realms sometimes complained, its conscience. Several of the twelve archmages of the Shattered Conclave were trained in its halls. Sylvaris has never entirely forgiven itself for that.

The Sundering cracked the city's spire and silenced its wells for a century. Sylvaris survived on its gardens and its fleet, and in the First Lanterns its galleons were the first to sail again. In 341 AS its ley-weavers, with Valenport's artificers and a box of goblin lenses, re-lit the first spire since the Sundering. Sylvaris regards that as its finest hour, and mentions the lenses only when pressed.

Until last winter I would have told you that Sylvaris was aloof, beautiful and suspicious of almost everyone, that its High Council had a long memory for academies that harbour cults, and that its libraries were the only ones in the world I would trade for mine. The Council's memory, it turns out, was not long enough.

In the spring of 612 AS a cell of the Shattered Conclave, the cult that keeps the twelve archmages' memory the way other people keep a saint's, got into the Spire of the Star-Weaver with a case of Star-Ash lenses. Their leader was Orelian, an Arch-Tuner of the spire who had been passed over for the Council and had never stopped saying so. They retuned the city's ley-network through the spire. The elves call it the Second Tuning, the first being the one that wove the Way-Spires. It was meant to give the cult the city's wells and wards. What it gave them was a city that obeys a single order, the last one the spire understood: preserve every name. The spire repeats it day and night, and Sylvaris does its best to obey. Wardens who kept the peace for centuries now treat the citizens as intruders. The choir in the Hall of Faith has held the same phrase for weeks, and in the breaths between, Cantor-Prelate Syril crosses names out of the register. Warden-Captain Caleth sends the living bills for their own burials. In the Mirror Archives a Refracted Curator files false copies of the records under honest seals. And House Drath, which never misses a fire it can loot, is hauling the city's archives out through the roots while nobody is counting.

The upper city is lost for now, district by district, and the higher you climb the worse it gets: the Bleached Quarter and its briar-keepers, the Prism Ascent and the bank gatehouses, the feral Sky-Orchards in the old training courts, the Cataract Gorge where Siphon-Lord Vexis works the pumps for Drath, Crown Crossing and its choir, the Mirror Archives, and at the top the Dusk Lodge under the Hollowed Spire. The lower town holds: the market, the trainers, the bank's night vault turned into a dormitory, and Moon-Tide Harbor, where the post still goes out. The light-wells still lift travellers, and nothing can touch you while you ride in the light. But every well has guards on the ground before it, and the guards are the honest warning. What stands at the foot tells you what waits at the top.

Every quarter of an hour or so the city remembers itself. The rain-bowls sound up the hill, an amber line climbs the spire, the choir falls silent, and broken arches rise back into place. The elves call it the Eclipse. While it lasts, a magistrate who was hostile can speak sense, a bridge of light completes itself, and beneath the court a palace hangs upside down, with the queen's audience hall at the bottom of a chandelier chain. Then the choir takes up its phrase again, one voice at a time.

I do not know how this ends. The surviving Council keeps to the archive stair behind a choir school's ward, the people who stay do so because the city still works well enough to live in, and somebody will have to climb to the Crown Observatory and stop Orelian reading that order to the city. Whoever does, I hope they bring back the libraries.

> An elf taught me the trick of the light-wells: jump again while you are still in the air, and when you want to come home, stand quite still. She wrote last month. The guards at the foot of her own well no longer know her. Read the guards before you ride, she says. She thinks it is also good advice for life. Elves say that sort of thing.

### Moon-Tide Harbor {#moon_tide_harbor}
*Sylvaris's harbour on the west coast of the Emerald Reach · a Concord port from about 2,900 BS · the city's lifeline since 612 AS*

Moon-Tide is older than the name. The elves have moored ships in the lee of the white cliff since before the Concord, but the quays we know were laid around 2,900 BS, when the Concord made Sylvaris its western port and needed somewhere to put the galleons. The Concord's harbour-masters timed the bar by the tides of Orelis and Vespera together, and called the place Moon-Tide for that. After Year 0 there was only one moon to time it by, and the harbour-masters spent a generation relearning their own bar.

The harbour has its own little customs. The post goes up into the city by water: letters ride in wooden fish, which are dropped into the falls and turn themselves on their fins towards the right sluice. The post loft above the quay has its own short column of light, and every porter in Sylvaris learned to ride a well there. The Way-Spire stands a short walk inland, and its keeper, Oris Reed, will send you on to Valenport at the city's expense, a courtesy the Council has kept up through everything.

Since the Second Tuning the harbour is how Sylvaris breathes. The galleons still come in, the trainers and the bank keep their doors open in the lower town, and Erel the harbour copyist still sorts the post at the quay. The fish have been coming back empty lately. Erel believes Drath has a man behind the split falls, and would like him out of her sorting room. North of the town the poachers of the Glade of Fallen Leaves have taken to stealing ledgers, which tells you what is worth more than venison in Sylvaris this year.

> Erel keeps the original of every letter and sends the copies up. Someone above the barricades still answers them. She will not tell me who. I respect that, and I have not stopped asking.

### Vael-Root {#vael_root places=bough_ascent}
*Sylvan capital in the Golden Canopy · grown from Sylvara's First Grove · a Concord signatory*

The sylvans sprouted from Sylvara's First Grove in the heart of the Emerald Reach, bark-furrowed and crowned with living leaves, and Vael-Root is the First Grove still. Its three great redwoods, the World-Boughs, were already ancient when the sylvans woke beneath them, and the sylvans have lived in their crowns ever since, sixty to ninety metres above the forest floor. Root stairs spiral up from the ground; rope-and-living-root bridges run between the crowns; and at night amber sap-lanterns trace the paths between them.

The sylvans joined the Silver Concord within a millennium of its founding, and their Root-Singers gave the world the Star-Circles as an answer to the Way-Spires. Vael-Root was never a city in the Concord's sense. It had no walls, no taxes and no council the Concord could find. It had the Singers of the Deep Root, who decide things by singing until they agree, and who once took nine years to agree to sign a trade treaty, by which time the other party had died.

The Sundering shook the World-Boughs, and the Centuries of Ash browned their crowns for a hundred years. Vael-Root sang them back to health, branch by branch. The worst damage came from below. The deepest taproots of the World-Boughs reach down through the floor of the Reach into the Under-Roots, and in the Centuries of Ash something down there began to poison them. The Root-Maw Abyss is the result.

Today Vael-Root is the heart of the Verdant Compact, peaceful and stubborn. Its singers oppose logging, reckless fire-magic and anything coming up from below. Its children grow up walking the bridges in the wind, and it is very hard to frighten a sylvan with heights.

> Our surveyor drew the bridges of Vael-Root in summer. When he came back the trees had grown, and the ropes needed letting out again. A map with a birthday! I have it framed.

### Khaz-Dûrn {#khaz_durn places=iron_gate,low_shift}
*Dwarf capital in the Ironspine · its first vaults cut about 7,300 BS · a Concord founder in 3,200 BS*

The dwarves were tempered by Vaelor from living ore and hearth-fire beneath the mountain spines, and they began cutting the vaults of Khaz-Dûrn into the flank of Mount Ironspine almost as soon as they woke, around 7,300 BS. The dwarves date the city's founding to the striking of the first forge, the Founders' Fire, which they say has burned in the deep halls ever since. The two stone kings who flank the Great Gate are the Founders, Durn and Khaz, a married pair; the dwarves are mildly annoyed that every other people assumes they were brothers.

Khaz-Dûrn swore the Silver Concord in 3,200 BS, and its runemasons cut the iron of every Way-Spire. The Concord made it rich: star-metal went out of its forges to every realm, and the bronze mirrors that carry the glow of the magma flues across whole tiers of workshops were a Concord gift, ground by elven opticians. Khaz-Dûrn's hammers paid for them in a single year.

When the Sundering came, Khaz-Dûrn did what dwarves do. It shut the door. The Great Bronze Gates closed in Year 0 and did not open for a hundred and twenty years. The city lived on its forges, its mushroom farms and its cisterns, and the outside world assumed it was dead. When the gates opened again in about 121 AS, the dwarves came out, looked around, and asked what they had missed. The answer took several decades to explain.

The closed gates are also why there is a mine in the great hall. In the sixtieth year of the shutting the outer shafts lay beyond the doors and the forges were going hungry, so the smiths took their picks to the side wall of their own hall, behind the anvil, where the masons had always said there was only good plain rock. There was iron as thick as a man is tall, and gold beside it. They call it the Indoor Seam. The gates have been open for five hundred years, and nobody has suggested putting the wall back.

The rails beside the ore bucket still lead down to the sorting floor of the Low Shift. Six hands work there. Lately, whenever the lamp keeper gives them six lamps, he gets seven back. The little seventh lamp is beautifully mended with bits of copper wire, and its wick smells of rat fat. The keeper has put a seventh pay packet on the books. He says a good repair is worth a wage. The watch would like a word with him. It is busy at the moment. Goblins have come up through the lower galleries, taken the lamps off their pegs and moved into the pay office, where one of them, who signs as Paymaster Dross, has opened books of its own. Nobody on them has been paid yet. The six hands sit in the hall and wait, and the chandler, who has seen three owners of this mine go bankrupt, sells rope to both sides.

Khaz-Dûrn today is the bastion of the east: staunch ally of Valenport and Sylvaris, bitter enemy of orcs, goblins and umbrals, and the uneasy partner of the Under-Roots Accord, which it signed in 489 AS with an expression the Accord's scribe described as "like a man swallowing a bolt".

> A mason told me the hardest part of the stone kings was making both of them look down at the same traveller. He said it took eleven years. I asked how they knew it was right. "We stood there," he said, "and felt looked at."

### The Sunken Forge of Bel-Khaz {#bel_khaz places=sunken_forge_of_bel_khaz}
*The deepest foundry in the Ironspine · Clan Bel-Khaz, about 600 BS to Year 0 AS*

In the golden twilight of the Concord, Clan Bel-Khaz did something no dwarf had dared: it dug down to the mountain's own fire. Their foundry, begun around 600 BS, followed a magma vent into the roots of the Ironspine and built a great crucible around it, tiered down a shaft deeper than any mine in the world. The heat of the mountain fired their furnaces with no fuel at all, and the star-metal weapons they tempered there were carried by the finest warriors of elves and dwarves alike.

The clan were proud of their forge, and their pride was in the hoists. To move ore, metal and smiths up and down a shaft of that depth, Bel-Khaz built a great cage-hoist, counterweighted and run by a clockwork of the clan's own invention. Its timing was so exact that a smith could step off at any station without breaking stride.

The Sundering shook the peaks and cracked the foundry floor. Glacial meltwater came down the upper shafts and magma came up from below, and where they met, the lower tiers became a scalding hell of steam and slag. Most of the clan escaped up the hoist. Its runesmiths did not. Runesmith Thorek Ash-Beard had sworn an oath to his anvil, and his smiths with him, and they kept it. Ash-charred revenants with eyes like furnace coals, they are still hammering at the bottom of the shaft.

Today the forge is a three-way war between goblin scavengers stripping the brass, fire and steam elementals born from the vent, and the dead smiths who will not leave. Foreman Rust-Spanner, a goblin engineer, runs the scavengers from the Clockwork Sluice-Gates and keeps the only key to them; Pour-Master Halgrum still pours on the Great Crucible Floor; a slag colossus walks Furnace Four; and Runesmith Thorek Ash-Beard keeps his anvil at the bottom of the shaft, beside the Keeper of the Fourth Mold. The ledgers down there hold one puzzle nobody has solved: a docket for twelve nursery lamps, stamped with an open hand, and an order to divert the nursery copper to Furnace Four. Khaz-Dûrn pays well for any dwarf of Bel-Khaz laid to rest. The clan's descendants, who now live in Khaz-Dûrn, go down with the adventurers, to hear what the dead have to say.

One of them has stayed. Dagna Stonelist sits in a side room behind the wheel house with a stack of slates, and writes down every smith who has been laid to rest, by the number on the apron. A hundred and six stayed behind when the clan went up, and she has about thirty so far. Neither side troubles her. The smiths take her for the shift clerk, and the goblins for somebody from the Cartel.

The forge has more rooms than its plans show. The smiths had places of their own behind the walls: a pool where they washed, a workshop, a room for guests. The goblins have dug a few more, to get round the smiths, and the foreman has one his crew does not know about. The slag that broke in has closed the old flues with a crust, and what lives in the vent sits behind it and comes out when it hears steps.

> The hoist still runs, on its own clockwork, six hundred years after the last smith wound it. The dwarves say it runs because the dead wind it. The goblins say it runs because it was very well made. I suspect both.

### The Ironspine Highlands {#ironspine}
*The high road east of Khaz-Dûrn · dwarven mountain frontier since the Concord*

East of Khaz-Dûrn the mountains climb into the Ironspine Highlands, a country of switchback roads, stone-arch bridges over dizzying gorges, abandoned ore-hoists and slate scree. The Concord's great east road threaded these heights to reach the mines and the Bel-Khaz forge, and the dwarves built a garrison at every bridge. The Stone-Bridge Garrison, still manned, is the last of them.

The highlands were the dwarves' treasure-house. The Old Quarry Tramway carried ore down from the high mines on iron rails, and in the Concord's last centuries the hoists and tramways ran day and night. When the Great Bronze Gates closed in Year 0, the highlands were abandoned in an afternoon. For a hundred and twenty years the mines stood open to whoever wanted them, and orc and goblin war-parties took most of them. Some still hold them.

Since the gates opened, the dwarves have been taking the highlands back, mine by mine. The Ironspine Delvers, an order of prospectors and engineers, lead the work, and they have reopened the tramway as far as the old quarry. Above it, wyverns nest in the crags, crag-trolls hunt the passes and the snow lingers well into spring.

The pass holds snow longer than anyone expects. Ask a caravan before you try it. Better still, travel with one.

> There are twelve people in the caravan in our painting of the Ironspine. I have had letters from thirteen claiming to be the one who led it over the bridge. One of the letters is from a mule-driver. I believe him.

### Nyx-Vael {#nyx_vael}
*Umbral city in the Under-Roots · the Deep-Seekers' enclave from about 4,100 BS · Umbral since Year 0 AS*

Around 4,100 BS a circle of elven and mortal arcane seekers, tired of the surface and drawn by strange ley-currents beneath the Emerald Reach, went down into the bioluminescent caverns of the Under-Roots and stayed there. For four thousand years they lived quietly in obsidian sanctuaries above the fungal seas: pale, studious and almost forgotten. The surface called them the Deep-Seekers, when it called them anything at all.

The Sundering changed them. The shockwave of Year 0 cracked open seams of raw shadow-essence beneath the Reach, and the Deep-Seekers, rather than perishing, took it into themselves through a bargain with Nyssara. Their skin paled to moon-grey and violet; veins of light lit beneath it; their eyes began to glow. Within twelve years they had become the umbrals, and they had raised the obsidian spires of Nyx-Vael over a pitch-black abyss, lit by amethyst shadow-vein braziers and drifting spores.

Nyx-Vael is a city of Shadow Houses, noble families who compete for favour under Nyssara and Malakor with poison, contract and occasionally knives. House Drath is the most feared of them, and the one most often blamed for whatever goes wrong in the deep. The city is the heart of the Shadow Pact and openly hostile to the surface alliances. Since 489 AS the Under-Roots Accord has allowed neutral deep-markets where umbral alchemy, dwarven steel and goblin clockwork change hands, and that is as friendly as it gets.

The surface paints the city under a moon. There is no moon in the Under-Roots. The glow is the city's own, and very bright.

> An umbral visitor to the Athenaeum told us our painter had the glow right and the sky nonsense. We kept both the picture and her letter. Her letter is longer than most of the books in the vault. It is also much better written.

### Morrow Post {#morrow}
*An umbral village in the Chasm of Falling Roots · the surface gate of Nyx-Vael · founded 489 AS*

Morrow is the door of Nyx-Vael, the one place where the umbral city comes up to meet the daylight. It was founded in 489 AS under the Under-Roots Accord, which allowed the Shadow Houses one neutral post on the surface for trade and letters, and the houses chose the floor of the Chasm of Falling Roots, where Vael-Root's roots come down through the cavern roof and bring a little light with them. The post is a ferry across the chasm river, a gate-hold facing south into the deep, a few slate houses, and a rolling register of every name that goes down and every name that comes back.

The umbrals of Morrow are not like the umbrals of the Houses. They are keepers: the Keeper of Quiet Ways, who will teach you to walk down the stairs of the deep without being heard; the Keeper of Seals, whose seals remember the warmth of their owners; and the Keeper of the Last Lamp, who gathers the daylight that falls down the roots and saves it for those going home. The post is also the end of the line for the wooden-fish letters from Sylvaris, and a post carver here cuts names back onto the roll when the deep has rubbed them out.

Morrow has been neutral for more than a century, which in the Under-Roots is a kind of miracle. It has managed it by keeping very careful records and never reading them aloud. Since House Drath began its work in the Root-Maw, a few hundred paces away, the keepers have been reading a little more of them than usual.

> The Keeper of Quiet Ways told me to count the echoes of my heel on the slate, and take another step only when the last one was gone. It took me a long time to get anywhere. I suspect that was the point.

### The Root-Maw Abyss {#root_maw places=root_maw_abyss}
*Where Vael-Root's taproots break into the Under-Roots · a sung frontier, poisoned by House Drath*

Where the deepest taproots of Vael-Root's World-Boughs punch through the cavern roof of the Under-Roots, a living vertical frontier was born: a sinkhole of braided redwood root, plunging from the golden canopy far above into the teal fog of the deep. For thousands of years the sylvans walked down the roots on bridges of their own growing and sang along them, songs of peace to keep the dark below where it belonged. The Concord called the place the Singing Stair.

The singing kept the peace until the Centuries of Ash, when House Drath of Nyx-Vael found that the sap of the taproots could carry shadow upward. Drath's shadow-binders poisoned the lower sap-veins with captured shadow, and the poison rose. The root-wardens of the sylvans, the singers who lived on the stair, went mad one by one. Eyeless horrors woke in the fungal deep and climbed. By the time Vael-Root understood what was happening, the lower stair was lost.

The sylvans now call it the Root-Maw, and they no longer sing on it. It is a war zone: corrupted bark-wardens, Drath assassins, crystal-spiders, mind-leeches and, at the bottom, coiled around the deepest taproot, the Mycelial Leviathan, which the Drath may have woken and certainly cannot control. Drath's shadow-binders answer to Arch-Weaver Vexis, an umbral enchanter who works the lower stair like a loom. The ways in are the Crown, at the top of the roots, and the Spore Drain on the eastern wall; across the chasm the umbrals of Morrow Post keep the ferry and an eye on both. Vael-Root and Sylvaris pay for every Drath agent stopped; rival umbral houses pay for the same thing, for their own reasons.

The Thorn-Warden Briarsong, once the Root-Maw's chief singer, still walks the Sap-Weeping Gallery. She was the last to go mad, and the sylvans say she held out for forty years. Her old songs are still sung in Vael-Root, by children who do not know where they came from.

Two sides hold the place now, and they are at war. House Drath has the middle: a binding post beside the crown, a tap in the scar, a store of thread and the loom. Its assassins hunt in twos, under veils that Vexis weaves. Nothing shows of them but a glitter in the air, until they strike. The creatures of the roots have the rest. They hate the smell of the violet cords, and they fight the house on the great root and below the drain. Neither side touches Isk Dimmet, who sells mushrooms beside the snares, because both of them need the wares.

The singers did not walk down the great root to their work. They had a stair of their own inside the bark, from the great knot to a hall where they learned their verses, and on down to a well. When the sap turned, the roots closed over it, and House Drath has never found it. One root-warden did what no other did: he shut himself in with his own hands while he still knew what they were for, and counted the days on a cord of knots. He heard Briarsong through the wall for three years, and when she stopped, he sang her the rest.

> I asked a Vael-Root singer if the stair could be sung back. "Everything can be sung back," she said. "It just takes longer than the singer." I think about that more than I would like.

## Beyond the Veil

### The Veil of Flame {#veil_of_flame}
*Behind the ring of ice in the dragons' gallery · before 0 AS as the Conclave saw it, 612 AS as those say who came back*

The mages of the Pale Conclave knew that there were countries on the other side long before they broke the Moon to get there. They had looked. The index of the drowned Vault lists a lens of clear star-ash, and under it four drawings, one for each wind of the world. The one marked *flame* shows a lake of gold, black bridges on stone columns, and a city of domes and chimneys. Beside it, in a small neat hand, somebody has written: *everything falls the wrong way here. They do not seem to mind.*

The people of the lens were smiths. The Conclave watched them pour bridges, gates and bells, and gave them names, since they could not hear theirs: Orrun, who weighed whatever came over the bridge, and Kharn, who had a hammer for each of his four hands. What they never saw was a king. The city worked because it had always worked, and the drawings of a hundred years show the same lamps lit in the same windows.

In the year of the breaking a door was opened, and shut again from the far side. Whoever holds a door needs something to hold it by. Four chains were made that night, one in each of the four countries, and the smiths of the flame made theirs of the gold they had. They hung it from the anvil above the city, and set a drake of slag to lie on the last link, which the Conclave's last page calls **Aurkath**, *Keeper of the Chain*. Nobody ever told them that the night was over.

There is a chair, all the same. It stands in a room under the quench house, where no lens would have found it, and a smith goes down every day to take the sheet off and rub the arms. Nobody knows who ordered it. It has been ready for so long that being ready has become the work.

Those who have been there since tell it all alike. The sparks rise from the gold and do not come down. A bridge leads from the ring to the scales, a street of hammers leads up from the scales, and behind the last hall the gold itself climbs the rock to the anvil. It is hot, they say, but not unkind. The ring opens from that side for anybody.

> I have drawn a map of a place I shall never see, from the word of people who were too busy to look. It is the best map of it there is. I find that I am very proud of it.

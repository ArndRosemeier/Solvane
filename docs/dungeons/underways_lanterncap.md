# Lanterncap Wood (Underways, level 6 to 10)

**In one sentence:** a wood of glowing mushrooms is full of things that hop, crawl and spit.
**The danger:** some caps swell and burst into golden dust that blinds whoever breathes it, friend and foe.

Ways in: the broken aqueduct west of Cinderwick (into the big hall), or the market grate and west at
the sluices. It is one of the two parts of the Underways that newcomers see early.

## How it plays

- **The first room shows the rule.** In the dew step two puffballs swell and burst beside a lone ooze,
  and the growers' board says what to do: step back, and let the others have it.
- **A puffball is a clock.** It swells for a quarter of its time, then the cloud stands for a quarter. Who
  stands in it is blinded for 6 s: 40 % less damage and slower blows and spells, foes just the same. So
  wait beside one and let the enemy come through it. ([steam.md](steam.md), `of: dust`)
- **Three kinds of foes, told apart at a glance.** Hoppers leap at you. Spitters, crickets with yellow
  mushrooms on their backs, stay away and spit; every mouthful can be stepped out of. Cap tenders walk
  upright under an orange cap, shake dust on the floor before them and mend whoever fights beside them.
- **Spiders wait under the roof** in the passages between glassroot and the hall ([hangs.md](hangs.md)).
- **The Gillmother calls her young.** Closed caps stand round her. Once she is hurt she calls (2.5 s, an
  interrupt stops it), and one of them stands up. Cut the caps before the fight, or come from behind.

## Shape

| Room | What is there |
| --- | --- |
| Dew step | the lesson: two puffballs, the board. Behind the wet stone a spring to rest at |
| Blue run | hoppers; from normal density something scratches behind a plug of earth |
| Moth nest | hoppers for the old quest; a burrow with a spitter and a brood in the wall |
| Glassroot | The Glassweaver. Behind the silk her larder: eggs, and a bundle that no longer moves |
| The hall | giants nine metres tall, the rare bloom, two pairs at its edges. Its middle is safe |
| Milk vein | Milkdrop. The shelves in the west wall are a door |
| Spore rim | Old Cap Walker on his round, a loose stone |
| Gill throne | the Gillmother before her fan of gills, two to four closed caps, three puffballs |
| Growers' loft | secret: the growers' pots, trunk and last words; their stair ends behind the Gillmother |

Density adds pairs, broods, eggs and closed caps, never a bigger fight. Gillmother, The Glassweaver,
Milkdrop and Old Cap Walker stay, with their quests.

## Where it lives

Enemies `data/encounters/underways.json` (`uw_`), finds and puffballs `data/dungeons/underways.json`
(`wood_`), trades `spitter` and `cap_tender` in `data/mob_trades.json`. The mushrooms stand in one table,
`game/src/dungeon/landmarks/lanterncap.rs`, which gives them their light as well. Models without any
image-to-3D service: `tools/creatures/cap_folk.py` (caps on the briar spriggan and the cave cricket)
and `tools/mushroom_props.py`. Pictures aimed at: `calibration/underways/lanterncap/`.

## Numbers

`combat-sim --dungeon underways`: every ordinary fight of the wood is won by each class in 8 of 10 or more,
but for the shadowknight at the cut reeds (73 %). The Gillmother alone is won by all but the shadowknight, whom
the simulator plays badly from level 8 up. Milkdrop, a veteran, is hard alone for half the classes, as before.

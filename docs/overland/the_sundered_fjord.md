# The Sundered Fjord: some of the stones are trolls

**A stone here has snow on its back. A troll is warm, has none, and breathes.** By day the trolls sit where boulders would lie and
hope. At night and in falling snow they go about, and in the morning the stones are somewhere else. Everybody up here counts: the
village its boats, the hill its plates, the traveller the stones.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| Sitting trolls | One stone among others that gets up when somebody comes within 8 m. By day | `fjord_sitter`, `statue` in its recipe ([how](../dungeons/statues.md#in-the-open)) |
| Trolls going about | One or two, at night and in snow. Wherever they stop they sit down | `fjord_night_trolls`, `awakening` of `stone_sitter` |
| War-bears, griffins | One at a time, by day | `fjord_ice_bear`, `fjord_griffin` |
| A frost drake | On the high rock, always | `fjord_drake` |
| Rimelights | A cold light at the height of a lantern, in snow, fog and dark. Only its own light | `fjord_rimelight` |
| Tribute carriers | Kraghold exiles who carry half the village's stores up the hill | `fjord_tribute`, `fjord_tribute_fire` |
| The Sitting Stones | Ten dead trolls in a half circle that watch for a boat. On most days there are eleven | `sitting_stones` in `pockets.json`, `holders` |
| The Whale's Strand | Half a whale and half a hall of ribs, on its own beach. By day a bear eats there, at night trolls, at times a drake | `stranded_whale`, `holders` |
| The Boat That Is Counted | A longboat that came home upright in a piece of ice, with nobody aboard and a bowl on the bench | `iced_longboat` |
| Things that cross | The eleven mammoths of the Furrows at night, dead these many years; the Dinner Guest on his way down for a fourth plate; a flight of drakes | `great` |
| Trails | A dragged barrel (easy, buried), fat paws (easy, to a bear), the furrow of **Sits-Longest** (sharp), the sledge that never came (sharp, buried), boots that came out of the sea (rare, buried) | `trails` |

Named ones: Sits-Longest (53) at the end of his furrow, Second Helping (war-bear, 50) and Gull-Taker (griffin, 51) now and then, the
Dinner Guest (55) on some evenings.

## How it was made

- All of the land is a plateau 80 m over the sea with cliffs on every side: nobody could reach the water. Two strips with levels of
  their own (`flats` with `levels_m` in `map.json`) lead down: the Boat Way beside the road, so that one sees the fjord open between
  its walls, and the Whale Way behind the war's eastern perch.
- `rugged.share` 0.35 and a longer foot of the crags (`crags_m`) opened the shoulders: a quarter of the region can be walked now, it
  was 18 percent. The rest is wall and water, on purpose.
- Bands of three frost trolls became one or two trolls of the fjord's own. The war on the Furrows, the village and the Hall are as they were.

## Measured

Twenty walks (`tools/region_walk.py`, a level 45 to 48 cleric): 13 break no rule. A walk meets 4 to 11 groups in five minutes across the wild,
never more than two at once, and half to all of them are others the next day. The one dull stretch (four minutes) is the war's ground,
where nobody is an enemy at first. Every class wins alone, in four of five fights or better; only the wizard wins two or three of four
against a griffin or a troll, and does better to keep them at a distance.

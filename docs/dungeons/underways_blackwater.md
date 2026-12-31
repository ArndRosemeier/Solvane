# Blackwater (Underways, level 12 to 16)

**In one sentence:** the old fishery under the city, whose fishermen left when what they fed grew too big.
**The danger:** Netbreaker swims under the jetty. Where the water swells, it comes up.

Ways in: the towpath from the Below Market, the long stair from the farm well, or the siphon in the sea cave,
which ends at the net pier. The pier is safe. West of it lies the lake.

## How it plays

- **Blind efts** teach themselves one at a time, on the towpath and in the float house: long, white, no eyes.
  They rear up before they snap at an ankle or swing the tail. Step back and both miss. Badly hurt, one sweats
  a coat of slime that closes its wounds: interrupt it.
- **Grown efts** are half as big again and spit the lake at you from afar, or suck you in. Get close.
- **The spawn** lies in lost nets. It trembles when somebody is near, and opens a moment later. Walk away, or
  cut it before it is done.
- **The jetty** is the short way over the lake. A wake runs along it, the water stands up in a dome beside the
  planks, and then Netbreaker snatches. Keep to the other side of the planks. ([lurkers.md](lurkers.md))
- **Netbreaker** lies on its shore in the northwest, among carcasses, two anchors and somebody's best boots.
  Tail, bite and the great wave are all rearing first. While you are there the lake is quiet, and when it is
  dead the jetty is only a jetty.

## Shape

| Room | What is there |
| --- | --- |
| Float house | the first eft and the first spawn, in a room full of drying nets |
| Eel pens, drowned net | one eft each, eel pots, the great net that hangs from the roof |
| Net pier | safe. A board says what to do when the water swells. The ferry mark for Tess Reed |
| The lake | the jetty with the net menders' hut half way, and the lights of the fishing line |
| Brood shore | down a short stair from where the towpath and the shore stair meet: spawn on the shingle and the one that stays with it |
| Wet ledge | the third way to the lair, from the brood shore round the lake |
| Fisher gate, bait house | the dry way: left at the gate, past the hooks |
| Netbreaker's shore | Netbreaker |
| Last ferry | the Last Fare, and the stair down to the Buried City |
| Net loft | secret: a painted wall behind an old net on the way to the lair. A window over the lake |
| Diver's cave | secret: wet footprints on the dry bank, or a dive under the north wall of the lake |
| Toll room | secret: the tariff stone at the last ferry swings in. A lamp burns there and nobody fills it |

Three ways lead to the lair: over the jetty (short, and it bites), by the gate and the bait house (dry), or over
the brood shore. Density opens more spawn and puts a second eft here and there, never a third in one fight.

## How it is made

Set pieces and the table of props: `game/src/dungeon/landmarks/blackwater.rs`. Creatures: `tools/creatures/eft_spawn.py`
for the spawn, fal.ai from our own pictures for the two efts. Trades `snatcher` and `gulper` (`data/mob_trades.json`).
Concept pictures: `calibration/underways/blackwater/`.

# The Below Market (Underways, level 10 to 14)

**In one sentence:** a gang of goblin debt collectors, the Dues, rules Halfpenny Row, the only street under the city.
**The danger:** a crier walks the street. When his whistle ends, the next door opens and somebody comes out with a club.

Ways in: the farm well southwest of Cinderwick (the short way), Lanterncap Wood, or down the flumes from
the Rustworks. The stalls and Nettle's inn are safe. Halfpenny Row begins on the southeast steps.

## How it plays

- **The toll gate teaches it.** One collector at his booth, alone. Beside him stands Quill Threepenny, who
  has paid until Tuesday, sells, and tells you about the whistle and the beams.
- **Collectors** first read out what you owe (an interrupt stops it), then bring the club down for the whole
  sum: two seconds, step aside. Without the reading there is no blow.
- **The crier** blows for 2.4 seconds. Break the whistle and he is a thin fellow with a lamp. Let him finish
  and the nearest house opens at once. A loud fight brings the houses out too, one after the other and slower
  ([crews.md](crews.md), neighbours).
- **The beams.** Each door has a beam to shut debtors in. Drop it before you start and whoever lives there
  stays inside and knocks.
- **Vetch**, Master of the Dues, at his false scales. The big stamp lands where you stood.
- **The Rent Collector** at the debtors' gate has been dead for a hundred years and still keeps the book.
- **The lantern bridge** has a toll pair walking it and nine metres of air under it. Whoever falls lands in
  water, with an ooze, and walks out by the drain.

## Shape

| Room | What is there |
| --- | --- |
| Toll gate | the booth, the first collector, Quill Threepenny |
| Halfpenny Row | five households (two on low density, five on high) and the crier. Number four is to let |
| Tally house | two collectors at the week's takings |
| Number four | nobody. Behind the wide hearth the way by which the family left |
| Back lane | secret: from number four behind the houses to the pledge store, past Vetch and his street |
| Pledge store | secret: Lightfinger Pritt among everything that was ever seized. Its other door is the tariff board at the scales |
| The false scales | Vetch |
| Oil cellar | Pitchpot between the vats. A butt that turns: the lamp boiler's still |
| Lantern bridge and its pit | the toll pair, the ooze, homes on the pillars |
| Debtors' gate | the Rent Collector. The seal in the marble opens a room for those who had paid |

Density opens more doors and adds a second collector here and there, never a bigger fight.

## Where it lives

Enemies and the crew `dues` in `data/encounters/underways.json`, trades `dunner` and `crier` in
`data/mob_trades.json`, doors, finds and secrets (`dues_`) in `data/dungeons/underways.json`. Houses, scales,
gate and what stands about: `game/src/dungeon/landmarks/below_market.rs`; the fronts and rooms are built with
what builds the street of Vane's Crossing. Goblins, the Rent Collector and six props are fal models from
pictures (AssetGenerator, `creature_goblin_dunner`, `prop_toll_booth` and their like). Pictures aimed at:
`calibration/below_market/concept/`.

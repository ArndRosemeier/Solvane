# The Buried City (Underways, level 18 to 23)

**In one sentence:** the dead clerks and soldiers of a drowned port still hold its bridges and collect its tolls.
**The danger:** every two and a half minutes two strokes sound, the canals rise over their quays, and the drowned watch that lies there gets up.

Ways in: the ferry stairs north of Blackwater (the first canal), or down the final peal from the belfry of the Inverted Towers.

## How it plays

- **The ferry toll shows all of it.** One soldier walks the bridge. Below, a watchman lies on the quay. A board by the stairs says what
  two strokes mean, and before long one sees it.
- **Streets and bridges are always dry, and held.** The grand bridge has a guard with a shield and a bowman, the toll bridge a guard
  and a chaplain who raises him again.
- **The quays are the quiet way at low water**, under the bridge and past its post. One has about a hundred seconds. At high water one
  swims there among the watch, who wade.
- **The watch lies down again** when the water goes and nobody fights it. Struck down in its sleep it does not get up.
- **Clerks** read out what you owe, then bring the club down for all of it ([trades](../../systems/BESTIARY.md)). Interrupt the reading or step aside.
- **Justice Flint** sits before the bench, **the Pallbearer** waits in the grand street, and **the Last Toll** counts in the tax vault.

## Shape

| Room | What is there |
| --- | --- |
| Ferry toll | first canal: the bridge, Knuckles at the farebox, one or two of the watch on the quay |
| Boathouse | secret, at the dry end of the first quay: the harbour master's chest. Its stair leads round the bridge and comes out behind the judge's bench |
| Law court | Justice Flint |
| Marble street | quiet. The Keeper's stair begins here, the lit window is his |
| Grand bridge | second canal, the largest: guard and bowman, the Pallbearer, up to three of the watch |
| Watermen's road | secret, from the last ring of the second quay to the last ring of the third, under the procession. The Tenth Finger lives there, whom the Nine miss |
| Procession | quiet. Down to the Heart, north to the vault |
| Toll bridge | third canal: guard and chaplain |
| Nine Fingers, tithe hall | on the way round to the vault |
| Tax vault | the Last Toll. The coin in the wall behind him opens what he kept for himself |

Density adds sleepers on the quays, never a bigger fight.

## Where it lives

Camps and the watch in `data/encounters/underways.json` (`uw_quay_` are the sleepers), the water in `data/dungeons/underways.json`
(`high_water`, [how it works](high_water.md)), finds and secrets there too (`city_`). Fronts, kerbs, water gates and the court:
`game/src/dungeon/landmarks/canals.rs`. The procession and its warders: `game/src/dungeon/underways/deep/city.rs`.

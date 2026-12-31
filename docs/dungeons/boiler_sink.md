# Boiler Sink

Level 3, west of Salvage Beach. **Vermin has moved in around an old boiler, because it is warm there.** The boiler blows off steam: it hisses first, and it burns them as well as you.

```text
        mouth → landing (room_0) ─── coal store (room_1) ─── BOILER HALL ─┬─ engine room (room_2) ─ door ─ counting house (room_4)
                   ┊                       │                               │                                      ┊
                   ┊                       └──────── warmest corner ───────┘                                      ┊
                   ┊                                  (room_3) ┄┄ stokers' bunk room                              ┊
                   └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄ strongroom ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘
        ┄┄ behind a wall that gives way
```

- **Who lives here.** Shaft rats round the warm grates and in two or three nests, by the monster density. Two kilns' worth of sparks: one in the firebox, the others on their round of the engine. Mother Scald, the rats' mother, in the warmest corner. A pit boss and Pennywick the Counter behind the counting-house door; they come out and shut it behind them.
- **Steam** ([how it works](steam.md)): six valves, one of them on the landing with less force, where the first two rats show what it does.
- **What nobody shows you.** The slag beside the landing swings on a pin: boot prints end at it, and it leads by the strongroom straight into the counting house. In the warmest corner a patch of wall is too clean, with a draught: the stokers walled up their bunk room in 604 AS.
- **Kept:** the camps' ids, the quests *Steam by the Spoonful*, *The Whistling Kettle* and *Proof of Pressure*, the wonder at the exhaust.
- **Built by** `game/src/dungeon/landmarks/boiler.rs` (`entrance_style: boiler`); concept and pictures in [`calibration/boiler_sink`](../../calibration/boiler_sink/README.md).

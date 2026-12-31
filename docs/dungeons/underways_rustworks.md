# The Rustworks (Underways, level 8 to 12)

**In one sentence:** the works closed sixty years ago, nobody told the machines, and they keep out whoever has no tag.
**The danger:** an alarm bell hears a fight and calls machines out of their stalls in the next hall, unless somebody breaks it first.

Ways in: the abandoned factory over the inspection walk, or the cellars of the Cinderwick inn (freight
grille from below, long vat ramp). Lamp Street lies below its last room.

## How it plays

- **Every way in begins with one boiler hand on its round**, seen from far along a straight way: walk past
  behind it, or fight it alone. A round never changes, and rails lie where it goes.
- **Boiler hands and riveters.** A hand hits slowly and hard and lets off steam round itself: step out of it.
  A riveter stays away, nails you down and plates the machine beside it; it is poor at arm's length. Loose
  gears are quick and weak.
- **Machines wait in stalls** along the walls, between dead ones ([statues.md](statues.md)). A living one's grate glows.
- **Bells** ([nests.md](nests.md), An alarm bell) hang on posts in the four big halls. A fight in the hall winds
  one up (6 s, seen and heard). Then it rings and one machine of the next hall comes; again every 25 s while the
  fight lasts. The rules on the wall of the drive say so. Break it, fight beyond its hearing, or lure the round away.
- **Steam** from valves in the quench and at Rivetjaw's furnace hurts machines more than you ([steam.md](steam.md)).
- **Rivetjaw** has a bell of its own with two stalls. Below three quarters of its health it opens all valves
  (3 s, 6.5 m: step out). Afterwards it is out of steam for 7 s, slow and easier to hurt.

## Shape

| Room | What is there |
| --- | --- |
| Factory landing | the tag board, a dead hand |
| Chain loft | the freight lever, one hand on its round |
| Drive | two furnaces and their wheels, one hand, one or two stalls, the first bell and its rules |
| Quench | Hiss between its tanks, two valves of steam. The quiet way round the drive |
| Wheel pit | Split Pin at the great belt, a tile with something under it. Behind a loose sheet the fitters' way |
| Belt room | loose gears, two stalls, a bell. Behind a riveted plate the foreman's office |
| Foreman's office | secret: his desk, his trunk, the last page of the shift book, and a window over the stamping hall |
| Stamping hall | five drop hammers, Dent on its rails, a pair at the entrance, two stalls, a bell |
| Fitters' den | secret: bunks, a lunch tin, a rest. Its way comes out behind the dead gauge and skips two halls |
| Upper gauge | a riveter and a hand before the boards |
| Smelter | Rivetjaw before the furnace, its bell, two stalls, two valves of steam |
| Pattern store | secret: the strongbox, and a riveter that never stopped guarding it |
| Flumes | one or two machines each on the way down to Lamp Street |

Density adds a stall in the drive and a pair of gears, never a bigger fight.

## Numbers

Simulated alone at the level of the enemy (`combat-sim`, 1.215). Bodvar Rivetjaw at level 12: warrior,
bard and cleric 100 %, ranger, monk and necromancer 98 %, wizard 96 %, rogue 76 %, druid 59 %,
enchanter 54 %, paladin 12 %, shaman 0 % (a draw: it cannot out-damage him). The pairs on the way are
won by most classes; druid, ranger and shaman are weak from level 9 up here as everywhere. That is a
matter of the classes, not of this place, so nothing here was made weaker for them.

## Where it lives

Enemies and bells `data/encounters/underways.json` (`uw_`), finds, steam and secrets `data/dungeons/underways.json`
(`works_`), trades `stamper` and `riveter` in `data/mob_trades.json`. What stands in the halls is one table in
`game/src/dungeon/landmarks/rustworks.rs`, with its light. Models without any image-to-3D service:
`tools/creatures/works_machines.py` (machines on the rigs of older creatures) and `tools/works_props.py`.
Pictures aimed at: `calibration/rustworks/concept/`.

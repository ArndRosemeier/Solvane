# Faction camps in the game (0.233, 2026-12-10)

Verify runs (`tools/verify.py solvane_game --frames 2400 --shots 900,1500,2100`) with `SOLVANE_CAMP`:
the camera stands off the camp, no bot plays. All four runs passed, muted.

| folder | SOLVANE_CAMP | what it is in the game |
|---|---|---|
| a | `suncoast_downs_43:200,14,3.5` | Cliff-Bandit hideout (site) |
| b-warparty | `grom_vash_the_red_crags_41:200,14,3.5` | Blood-Fang war party (patrol); one side of the planned clash |
| b | `grom_vash_the_red_crags_40:200,14,3.5` | Blood-Fang outcamp (site) |
| c | `the_eastern_bloodsteppe_21:200,18,4` | Iron Tusk outriders (patrol); the other side of the clash |

Camp ids are the game's: `game/examples/world_camps.rs` plans the continent at a 16 m step without
dungeons and pockets, so its ids differ from the game's (238 camps there, 226 in the game).

Runs a and b-warparty shared the GPU with another test run; their hitch.log frame times are not
the game's own. Run c overlapped another run for part of its time.

## clash (d4045e5): Iron Tusk outriders vs Blood-Fang war party

`SOLVANE_CAMP=the_eastern_bloodsteppe_21:200,18,4`, `--frames 24000 --shots 3000,9000,15000,19000,21000,23000`.
Failed: "nobody of the camp was pulled" and "the camp in front of the camera woke". A wild Redjaw
war-hyena attacked the waiting player from about frame 10000 and killed them several times; the
war party never came into view and `faction_fight_seen` stayed false. Another test run
(flatpools) started during this one, so the hitch.log frame times from about frame 12000 on are not the game's own.

## clash2 (bbfe7da): the same, with a GM player and fewer patrol stops

`--frames 30000 --shots 3000,9000,15000,21000,25000,29000`, alone on the GPU. Passed, but no
faction fight (`faction_fight_seen` false, 0 hits, 0 kills); from shot 15000 on, nobody is in view.
Frame 5697: a 7.2 s freeze in `mobs`, humanoid models (character.glb, hair, beards, weapons) read on
the main thread when a camp woke.

## clash3 (0bc081d): humanoids dressed ahead, the clash patrols kept awake

Same run as clash2, alone on the GPU. Passed; the camera stays with the outriders throughout. The
freeze is gone (56 frames of 25 ms or more after loading, worst 44 ms, none in `mobs`); both
factions were dressed around the end of loading. Still no faction fight: no Blood-Fang in any shot,
`faction_fight_seen` false, 0 kills.

## clash4 (72fd15d): the patrols walk towards each other

`--frames 18000 --shots 3000,7000,9000,10000,11000,13000,17000`, alone on the GPU. **The factions
fight** (`faction_fight_seen` true, from about frame 8350): the Iron Tusk outriders kill all 3
Blood-Fang raiders and lose nobody. The run fails two checks that count the faction fight as the
player's: "kills gave experience" (from frame 8383) and "nobody of the camp was pulled" (from 8346).
11 frames of 25 ms or more after loading, worst 37.6 ms.

## clash5 and a2 (02a0601, Engine b046cfa, 430 camps)

- **clash5**: `SOLVANE_CAMP=grom_vash_the_red_crags_70:200,18,4` (Iron Tusk outriders, 4 at level 5)
  against the Blood-Fang war party `grom_vash_the_red_crags_69` (6 at levels 4 to 6), 24000 frames.
  Passed. They fight from before frame 8000 until between 12000 and 14000. 6 kills: all 4 Iron Tusk
  and, going by the shots, 2 Blood-Fang (a raider and the bonecaller); 4 Blood-Fang left standing.
- **a2**: `SOLVANE_CAMP=suncoast_downs_82:200,14,3.5` (4 Cliff-Bandits), 2400 frames. Passed. The
  name labels no longer cover each other. The bandits sit and stand behind the fire as seen from the
  camera, and a lean-to hides the fire. Several bandits look bare-chested, as if undressed.

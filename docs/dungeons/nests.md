# Nests, egg sacs, graves, loose walls and panels

For creatures without a mind: something that enemies come out of, and that one can destroy. A place's file `data/encounters/<map>.json` names them; there is nothing to program.

```json
"nests": [{
  "id": "root_sac_1", "name": "Spiders", "source": "egg_sac", "level": 3,
  "at": [12.0, -31.5, 40.0], "yaw_deg": 30, "from": "normal", "wakes_m": 6,
  "broods": [
    [{ "creature": "cave_spiderling", "level": 3, "at": [1, 0] }, { "creature": "cave_spiderling", "level": 3, "at": [-1, 0] }],
    [{ "creature": "cave_spiderling", "level": 3 }]
  ]
}]
```

- **`source`** is the thing itself: `nest`, `egg_sac`, `bone_heap`, `ash_sleeper` (somebody under ash), `loose_earth` (somebody under rubble, one hand and a pick sticking out), `sand_ring` (a scorpion under the sand), `shrouded` (somebody sewn into linen), `sickbed` (somebody under a sheet on a pallet; the same without a body are the props `veyn/prop_sickbed` and `veyn/prop_pallet`), `barrow_boat` (the lid of a log boat), `heather_mound` (an old bear asleep), `clutch` (a crocodile's eggs), `eft_spawn` (clear eggs in a lost net, something white in each), `mud_blister` (a blister of gas in [deep mud](mire.md)), `floater` (a drowned sailor in knee-deep water, one arm with a cutlass above it: lay it in a pool; the water foams), `living_glass` (a tall mirror with somebody in it: stand it with its back to a wall, `yaw_deg` is where it looks; broken, it lets nobody through), `loose_wall`, `hot_slag` (a flue closed by slag that still glows in its cracks), `wall_panel`, `censer` ([nothing comes out of that one](censers.md)) or `libation_bowl` ([priests sing over it](rites.md)) (`data/mobs.json`, `sources`). It is a target like any enemy, does nothing, and pays no experience and no loot.
- **`from`** is the lowest monster density at which it is there: `low` (the default), `normal` or `high`. So density changes how many there are, never what comes out of one.
- **`wakes_m`**, 1.5 to 20: somebody this near wakes it, if nothing is in between. Whoever sneaks gets nearer. A noise in earshot (`Host::raise_alarm`, for example blows on a door) wakes it too.
- **`broods`**: who comes out, those of one list together, one to three. The next list follows after 12 s while somebody is about, but never more than three are out at once.
- **`creeps`**: rot spreads out of it over the floor while somebody is near ([creeping_rot.md](creeping_rot.md)). `broods` can stay away then.
- **`rises`: true** for the dead: whoever of them falls gets up once more after 6 s with half its health, as long as the bones are whole. So one breaks the bones first, or fights twice.

- **`gets_up`: true** for somebody who lies there: one brood of one. That one gets up in the place of the thing (its own fall, played backwards, 1.6 s in which it is held), and nothing is left behind. Lay the thing with its feet along `yaw_deg` and set the one who gets up about 0.85 m that way, where the feet are. Struck down where it lies, it never gets up. Examples: `ash_sleeper` in the Ash Vault, `loose_earth` in the Lost Assay. A body on more than two legs, or on none, digs itself out of the ground instead (`bodies/gets_up.rs`, `digs_out`), so set it right on the thing (`at` 0, 0) with the same `yaw_deg`. Example: `sand_ring` in Redstinger's Hollows.
- **`by_water`: true** with `gets_up`: only [high water](high_water.md) wakes that one, for a visitor within `wakes_m` (up to 40) on whatever floor. It keeps its watch, so it has to see somebody before it fights, and lies down again when the water has gone. Struck down while it lies there, it stays down. Source `silt_sleeper`.
- **`called_by`**: the id of a camp of the same file whose alarm wakes it (an ability with `"alarm": true`: a bell, a whistle). Every call wakes one more of them, the nearest to whoever the caller fights first, at any distance. A noise wakes only the nearest of them as well, so a tripwire in a hall of ten brings one. Break the cast, kill the caller, or destroy those who still lie, and nobody comes. Give the caller's ability a `cooldown` that leaves a lone player time for one of them between two calls (34 s for a keeper of level 7), and few enough to run out. Example: the rows and the bell house of Bellkeeper's Rest.
- **Somebody whom a blow wakes** (`wakes_struck` of the source, `heather_mound`): an arrow from the far end of the hall gets it up as well, and it comes for whoever shot. Give such a source more health than anybody can strike off while it stirs. A model that has a clip `gets up` of its own uses that. A beaten kinsman who reaches home raises the alarm, and that wakes it too: this is how the young of Greybough Deep wake Heatherback.

**It warns.** Before anything comes out, the thing stirs for three to four seconds (`warns_s` of its source; two seconds for somebody under ash, who needs another to get up): it shakes, dust or drops come off it, one hears it, and the log says so (`stirs`). That is time to step back, to turn round, or to destroy it, and then they stay inside. If everybody leaves while it stirs, it calms down and begins anew the next time. All of this comes by itself; a place has nothing to add.

Destroyed before anything came out, it stays empty: that is what a ranged attack, a quiet approach or a quick hand gains. Everybody who came out of it is an ordinary enemy with ordinary experience and loot.

The dead return with everybody else's: not while a player is inside, and not until five minutes after the last one left. Whoever came out and lives goes back inside when nobody is near.

## A captain and his crew

`"captain": "<camp id>"` on a nest whose dead `gets_up` makes it a grave beside its captain, the first mob of that camp in the same file:

- Nobody there wakes by themselves, by nearness or by a noise. While the captain fights, and is within `wakes_m` of the grave, he pipes one of them up. The next one follows when that one has fallen, so it is never more than the captain and one of his crew.
- With `rises` whoever fell gets up once more, for as long as he stands.
- When he falls, all of them fall with him, also those who still lie there. When he was beaten on an earlier visit, nothing lies there.
- Whoever breaks the bones before he notices has less to do. So leave a way to get at them: a second entrance behind his back, or a corner he does not see.

Give more graves a `from` of `normal` and `high`: density then changes how long he can go on, never how many fight at once. Lay the first captain in the first room with one of his crew, and everybody knows the rule for the rest of the place. The simulator counts him and one of them as a pair. Example: Old Mariner's Barrow. The code is `game/src/host_nests/captain.rs`.

## A loose wall

Something digs behind the rock, breaks through and attacks. `"source": "loose_wall"` is a plug of broken stones 4.8 m wide and 4.7 m high (`loose_clay`: the same in striped clay).

- Carve a short blind passage beside the way, 4 m wide, 4.5 m high and at least 5 m deep, and put the wall in its mouth: `at` in the middle of the mouth, `yaw_deg` along the passage. It fills the mouth to a depth of 1.2 m, and nobody gets past it, no player, pet or enemy, until it breaks (`blocks` of the source).
- Whoever comes stands inside: `at` of the brood is metres east and south of the wall as everywhere (`x`, `z`; `yaw_deg` does not turn it), so point it into the blind passage, about 2.5 m behind the wall.
- It has exactly one brood, of one or two, and nobody of it `rises`: the wall breaks (`breaks`) as they come through, and the way behind it is open from then on.
- `wakes_m` of 6 to 8 lets it burst beside whoever walks past. Whoever hears it in time can bring it down, and then the passage has buried what was in it.

Give more of them a `from` of `normal` and `high`, so that density changes how many there are. In the first room, let one burst where everybody sees it: after that a trickle of dust is enough.

## A wall panel

Servants come through the walls. `"source": "wall_panel"` is a pair of panelled oak leaves, 4.4 m wide and 4.5 m high, that rattle and then fly open into the passage behind them. It obeys the rules of the loose wall: in the mouth of a passage 4 m wide, `yaw_deg` along the passage, one brood of one or two inside, and the way is open afterwards. A passage that leads on is better than a blind one: whoever looks where they came from is rewarded. With `called_by` it opens for a cook or a steward who calls. Example: Duskhollow Keep. `tools/creatures/wall_panel.py` builds it.

## An alarm bell

A bell is a nest out of which nobody comes. It hears a fight and calls somebody else's guards.

```json
{ "id": "uw_bell_drive", "name": "The bell over the drive", "source": "alarm_bell", "level": 9, "at": [-1408.6, -43, 3506.1],
  "yaw_deg": 60, "wakes_m": 16, "broods": [], "rings": ["uw_belt_stall_2", "uw_belt_stall_1"] }
```

- **`wakes_m`** is how far it hears a fight (not blows on itself). It winds itself up for `warns_s` (6 s, `data/mobs.json`), which
  one sees and hears, and stops when the fight is over by then.
- **`rings`** are camps of the same file, called one at a time in this order: the first of them whose people have nothing to do. Statues
  leave their places. It rings again after `rings_every_s` (`data/ai.json`, 25 s) while the fight lasts. Name single guards or a pair,
  no boss, and nobody farther than 70 m away, else they turn back.
- It breaks like any nest, with about a third of a foe's health, and is whole again when nobody has hurt it for a while.
- Say what it does before the first one, and let it hang where one sees it from the door. First used in [the Rustworks](underways_rustworks.md).

Code: `game/src/host_nests/bell.rs`.

### A great anvil

`"source": "great_anvil"` is a bell that a hand keeps silent: while a living visitor stands within 4 m of it (`held` in `data/mobs.json`), it neither winds up nor rings, and one that was humming falls still. So the place of the fight matters: pull the fight to the anvil, or be quick. It takes more blows than a bell. Everything else is as above, `rings` too. Give it 5 m of clear floor to fight on. Any other source with `rings` can have `held` as well. Example: [the Veil of Flame](veil_of_flame.md).

## A hatch

Somebody comes out to help whoever fights near it. `"source": "mend_hatch"` is a round door in a slab of marble, 2.6 m wide.

```json
{ "id": "uw_hatch_pistons", "name": "Menders’ hatch", "source": "mend_hatch", "level": 22, "at": [-1603.6, -172, 3333], "yaw_deg": 180,
  "wakes_m": 17, "broods": [[{ "creature": "uw_heart_mender", "level": 22, "at": [0, -1.8] }]] }
```

- Nobody's nearness and no noise wakes it (`hears` of the source). It hears a fight within **`wakes_m`**, turns its wheel for
  `warns_s` (5 s, seen and heard), and one brood comes. The next comes when nobody of it is left, as long as somebody
  who did not come out of it still fights there. When the guards have fallen, nobody comes after them.
- Stand it with its back to a wall, `yaw_deg` looking into the room, and let the brood step out in front of it.
- One mender beside one guard is an ordinary fight. Give broods of one, one or two of them, and no hatch within hearing of a pair.
- Broken before a fight, it stays shut. So let one see it from the door, and give a careful visitor a way to get at it.

First used in [the Heart of the Machine](underways_heart.md). Code: `fight_in_hearing` in `game/src/host_nests/bell.rs`.

## Another kind

**Another thing** (a hive, a coffin): `python3 tools/creatures/thing_body.py <prop> creature_<name>` makes its body from a prop of the game. Then give it a line in `sources` of `data/mobs.json`, `data/fx.json` and `data/sounds.json`, and in `data/looks/creatures.json`. `tools/creatures/loose_wall.py` builds the wall. `tools/creatures/shrouded.py` builds a body in linen from nothing, `tools/creatures/barrow_lid.py` a lid that slides off the boat under it ([Barrow-Hill](barrow_hill.md#the-boats)). Its pictures must be PNG or JPEG: Engine refuses WebP in a `.glb`, and no fast test sees it. It needs a portrait too (`game/ui/img/portraits/creatures/<glb>.webp`).

The numbers are in `data/ai.json` under `nests`.

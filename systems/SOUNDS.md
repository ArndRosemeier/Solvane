# Sound effects

Everything you hear that is not music: blows, voices, spells, footsteps, the HUD, animals, the
air of a place. Music is its own system (`systems/MUSIC.md`, the bard; the
soundtrack) and is only mixed here.

## The idea

- **A set, never a single file.** A kind of sound (`combat/hit_slash_plate`, `step/grass`) is a
  set of variants, `assets/sounds/<set>_<1..n>.ogg`. The game never plays the same file of a
  set twice in a row and varies the pitch a little, so a fight or a walk does not repeat itself.
- **Which sound plays when is data**: `data/sounds.json`. A weapon sounds by its item base kind,
  a blow by what it lands on (the armour on a player's chest, a creature family's hide) and the
  weapon's damage type, a creature by its bestiary family, a spell by its damage type, a status
  by its tags, a step by the ground, the HUD by name, a place by its bed.
- **Sounds follow the game's event stream.** `SoundBook::cues` turns one staged event
  (`host::Event`, with the fight's `FightEvent`s delayed to the moment the blow or bolt is seen
  to land, the same stream the spell effects draw from) into cues: which set, where, how loud.
  That function is pure, with no Engine in it, so it is tested without sound.
- **No stand-ins.** The game checks at start that every set the data names has its files and
  that every weapon kind, creature family, damage type, ground and HUD moment has a sound
  (`SoundBook::problems`). Anything missing is an error that lists all of it; the same check is
  a fast test. A set in the data that nothing plays is an error too.

## Where things are

| What | Where |
| --- | --- |
| The data: sets, tables, beds, mix | `data/sounds.json` |
| The files, the prompt of each (`manifest.json`), the licence note | `assets/sounds/` |
| Deciding (pure) and playing | `game/src/sounds.rs` (`SoundBook`, `Cue`, `Cast`; `Sounds`) |
| The catalogue of prompts and the tool that makes the files | `tools/sounds/catalogue.py`, `tools/sounds/make.py` |

## What plays

- **Fights**: a swing by weapon and, sometimes, the attacker's effort; a blow by weapon on
  surface, quieter under a block (the shield sounds instead), with a crunch on a crit and
  sometimes a cry; parries, dodges, resists; a death cry and the body's fall. Spells: the
  gathering when a cast starts (a loop while it lasts), the strike by damage type, a small tick
  for damage or healing over time, a sound when a status lands (stun, root, fear, ward ...).
  Songs make no sound here: they are the bard's music. What an ability does can give it a
  release of its own at the user, never its id (Arnd, 2026-12-20: an ability is a combination
  of effects): a bow's string and arrow (`spells.shot`), a wave from the caster by its kind
  (`caster_pulses`), the user's shout for a taunt, a threat skill without a blow, a charge or a
  rally of the party (`shout_wave` when it reaches all round), playing dead (`feign`), a leap
  away (`leap`) and the stat changes of a status it gives (`mods`, first rule met).
- **Footsteps** by ground (grass, dirt, gravel, stone, wood, sand, mud, water, snow, leaves),
  with the creak or clink of the armour worn; jumps and landings. They are meant to be subtle
  (Arnd, 2026-12-15): soft, close foley, ten variants a ground, polished by `make.py`'s
  `soften` (`soft=True` in the catalogue), played quietly. A step sounds where the foot really
  plants in the walk or run clip (Engine `AnimatedModel::footfalls`, events set in
  `bodies.rs`), not at fixed points of the loop.
- **Hoofbeats** of a ridden horse (any rider's), by the same grounds (`steps.hooves`), louder at
  the gallop than the walk (`gaits`). They are ambience, not a fight sound (Arnd, 2026-12-17):
  quiet, on the ambience bus. Each clip of the horse's walk, trot and gallop carries a
  `hoofbeat` event where a hoof comes down (`bodies/riding/hooves.rs` finds it in the clip);
  the sounds are cut to start on their hit (`hit=True`, make.py `on_hit`), soft grounds keep the
  dullest cuts (`dark=True`). A set's `gap_s` lets a gallop's beats fall closer together than
  `hearing.same_set_gap_s`.
- **HUD**: clicks, windows, loot by rarity, coins, equipping by armour weight, quests, errors.
  Only for the player at this screen.
- **Animals and idle mobs** call now and then when in earshot (`animals.calls`): farm stock
  (the yard dog too: barks come only from a dog that is there), cats by what they are doing,
  wild animals, a gnoll camp's noises and its far howl.
- **Townsfolk at work**: gone since 0.254 with the working townsfolk (Arnd's NPC rule in
  `data/townsfolk.json`). Their files (`assets/sounds/ambience/wood_chop_*`, `saw_*`,
  `well_*`) stay for when someone works there again; `git log -S Sounds::workers` has the code.
- **Places**: one **bed** per kind of place and time of day (`ambience.scenes`: open land,
  wood, sea shore, river and lake at dawn, day, dusk and night (`sounds::wild_land`: near a lake is always the lake, never the sea, even where the coast is close; a lake has still air with frogs and the odd duck, since every lapping-water loop the model made sounded of a stream or surf); town by day and night; a room (inn, shop),
  a hall (temple); cave), crossfaded as you move. A bed is only the plain, even air of the place,
  quiet: no voice, no animal call, no bell, no single event (Arnd, 2026-12-08: a bark baked
  into a loop comes back every round, and when the loop stops the rest of its air goes too).
  Beds are named `ambience/bed_<place>` and nothing else is. Over the bed, `spots`: small
  unseen life from somewhere around, now and then (a blackbird, an owl, a frog, a drip in a
  cave). Anything that is a thing in the world (a dog, a hen, a smith, a bell) sounds from where
  it is, never as a spot. No speech or chatter anywhere (Arnd, 2026-12-08: no attempts at
  speech unless it is done well). The beds have no wind in them.
- **World events** (`events`, sets `event/*`): a star falling, heard overhead at once, and its
  landing, heard from where it came down after the time sound takes to get there; the sea
  drawing back at the lowest tide, and coming in again; a great herd setting out, and its hooves near the ear.
- **Things that sound where they stand** (`ambience.emitters`): forge (with hammer blows in
  working hours), oven, hearth (the fires inside a town's open buildings, the inn's too), the
  temple bell (a toll now and then by day), campfire, cookpot, torch, war drum
  (the camps of a war front, heard far off, with a horn now and then), fountain, brook, travel
  node. The nearest few in earshot play.
- **Portals**: the channel, the doorway's hum at both ends, the step through, a fizzle.

An effect file (`game/assets/fx/`) plays only what belongs to that one effect: the fireball's
flight loop, a portal opening, the level-up chime. Cast, impact, tick and status sounds are
sets here; do not add them to an effect file as well, or they sound twice.

## The mix

Engine has four buses. Everything here plays on effects, ambience and ui; the soundtrack, the
bard's weave play on music. `mix` in `data/sounds.json` sets all four bus
volumes at start (`Sounds::mix`), so the balance between music and the rest is one line of
data. The files are levelled when they are made (one-shots to about -18 to -24 dB over their
loudest 300 ms, beds to -34 dB), so a set's `volume` in the data is a small correction, not
a rescue. The life round the player (beds, spots, animal calls, work, things that sound where
they stand) is all on the ambience bus, which sits well under the fight (`mix.ambience`).

## Mute

Test runs are silent: a demo (`SOLVANE_DEMO`) or verify run mutes Engine's whole output at the
first frame, music included; `SOLVANE_MUTE=1` mutes any run, `SOLVANE_MUTE=0` lets a test run
be heard (`muted()` in `game/src/main.rs`; verify reports `muted`). Everything still loads and
plays, so the checks on sounds hold in a mute run.

## Hooks for other systems

`Sounds` lives in `game/src/main.rs` beside the other presenters:

- `sounds.on_event(world, &event, &host, own, &where_is)` for each staged event.
- `sounds.step(world, feet, ground, armour, gain)` when a foot lands.
- `sounds.hoof(world, at, ground, gait)` when a horse's hoof lands (the `hoofbeat` event).
- `sounds.ui(world, "click")` for a HUD moment by name (`UI_SOUNDS` lists them).
- `sounds.add_emitter("campfire", at)` for something that sounds where it stands (a camp's
  fire and cookpot, a hearth, a torch, a fountain). `sounds.town_drawn(plan, fires, ground)`
  adds a town's forges, ovens, inside fires (`NearTowns::fires_inside`) and temple bells, and
  learns its rooms.
- `sounds.update(world, ear, &place, dt)` every frame: the bed of the place, spots, emitters.
- `sounds::callers(...)` and `sounds.calls(...)`: who may call, twice a second.

Decoding never happens on the main thread: a worker decodes every short sound while the
loading screen is up (`Sounds::loading`), and loops when they are first wanted. A file that
does not decode is an error that names it.

## Adding or changing a sound

1. Add or change its line in `tools/sounds/catalogue.py`: `S` (one sound per take), `SPLIT`
   (several events in a take, cut apart: footsteps, hammer blows), `LOOP` (a loop that stands
   somewhere: a fire, a brook) or `BED` (the air of a place). The prompt says what is heard, one
   event, and what must not be in it.
2. `python3 tools/sounds/make.py generate --raw <a folder for the takes> --only <set>` (needs
   `OPEN_ROUTER_KEY`; about 1 to 2 cents a take), then
   `python3 tools/sounds/make.py process --raw <that folder>`. To replace a take you do not
   like, delete its `.mp3` and generate again. The takes of 0.105 are in project files
   `sounds/raw/`.
   A bed needs more: `make.py` cuts the model's quiet tail off every loop (it often stops a
   few seconds early; a loop with that in it goes silent once a round), and keeps a bed's take
   only when it is calm (`CALM_DB`: nothing more than 4 dB over its middle level most of the
   time, 8 dB at most, no dip deeper than 8 dB) and when `python3 tools/sounds/listen.py --raw
   <folder>` heard it as plain: an audio-understanding model listens to each take as the loop
   will be and names any voice, bark, bell or other event (answers in
   `tools/sounds/heard.json`). Ask for more takes than you need (`BED(..., takes=9)`).
3. Give the set a line in `data/sounds.json` `sets` (`n` files, `volume`, a `pitch` range, how
   far it carries) and name it where it should play. `process` writes only sets the data
   names, and says when the data and the catalogue disagree.
   A creature that sounds like its family but for one thing gets a line under `creatures`: another
   `family`, a `pitch`, or a `far` call of its own (the horn of a horn blower, heard in the next hall).
4. `cargo test -p solvane_game sounds::` checks the data against the rules and the files.

The catalogue has more sets than the game plays yet (a crossbow, paws and hooves, item sounds
by kind, a cat's purr): their takes exist, they need a place to play. The old beds with life
baked in (meadow, forest, village, inn chatter, market) are gone from the game; their takes
stay in the raw folder only.

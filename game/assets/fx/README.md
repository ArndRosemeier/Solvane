# Spell effects

The timelines here use Engine's built-in FX layers. `data/fx.json` maps
abilities, damage types, statuses and moments to them. `game/src/fx.rs`
loads them at startup and plays the staged combat events. A separate rift
behind the caster shows the spell's plane during a timed cast. Its size and
opacity live in `data/planes.json`.

## Composing effects

Start with the [ability record](../../../docs/ARCHITECTURE.md#ability-execution).
The shared `fx::delivery` selector gives each cast one source and flight
time. Summons use the summoned kind, including pet-specific formation at
the actual feet. Damage uses the resolved type, including a living pet's
element. A hostile periodic effect can supply its own element. Knockback
with an interrupt uses a gust. A heal uses its recipient. Remaining enemy
spells use a hex, and friendly magic can open its ward plane without a bolt.
The same selector feeds rifts and cast audio. Reserve `fx.json` ability
overrides for signature art such as a boss warning.

For example, a fire hit with a self-heal, Burning, Frostbitten and Warding
shows one projectile. The heal pulses on the caster. The two periodic
effects appear on the enemy and the absorb on the caster. Each status
can also carry control. Shared visuals live until the last source ends.
The actual hit, heal and status events supply the recipients. An extra
damage type or an area hit gets a small contact pulse. A stat or resource
change alone can stay quiet.

Use `orbit` on a timeline layer to bend its motion. Radius and phase set
the starting position around the anchor. Turns, bow and advance carry it
through the phase. A short wake gives moving volumes depth. Use
`ember_flight.json` and `arrive_water.json` as examples. See the
[motion samples](../../../calibration/elementals/reference/README.md#summoning).

## What lasts settles to a hint

A look that stays on somebody for minutes must not go on glowing (Arnd,
2026-12-29). `lasting` in `data/fx.json` is the one rule for all of them, by how
long they stay and never by what they are: a toggle, a status longer than
`from_s`, or a look renewed without a break for that long (a rune's effect, worn
gear, a buff of half an hour) shows in full for `moment_s`, then settles in
`settle_s` to `hint` of its strength. All settled looks on one body share that
one hint, and by night, when the picture shows light many times brighter, it is
turned down by as much. `SpellFx::settle` tells Engine every frame
(`World::set_fx_strength`): rims, veins, seals, sparks and mist fade, while a
lamp to see by goes on giving light and invisibility goes on hiding its body.
Control over somebody and the tags in `kept` (a boss's rage) are warnings and
stay in full. So draw a status look for its first moment, at full strength.
`EFFECTS_LASTING=1` in [`spell_effects`](../../../calibration/README.md) shows a
look in full and settled side by side, `EFFECTS_LIGHT` by day, by night and in a
dungeon.

## Looks come from effects, never from an ability

An ability is a combination of effects, used through one function, so what it
looks like is worked out from those effects too (Arnd, 2026-12-20). There is no
table of looks by ability or status id, and there must not be one: a new
ability made of existing effects looks right without a line here, and art for
one ability would be a special case at the level that keeps them all alike.

- **Delivery** (`fx::delivery`): a summon by its kind, a wave from the caster
  by `caster_pulses`, a bow's blow by `shots`, damage by its type, a hostile
  spell without damage by its `school` (an ability's `effects.school`: a stun of
  light, a root of ice) else `hex`, a heal by `heal`, a cleanse by `cleanse`.
- **Statuses** (`FxTable::auras`), each a channel of its own: control and the
  first matching tag in `tags`, damage or healing over time, a timed pulse round
  its holder (`fields`, by the pulse's damage type or `heal`; songs show by their
  tag instead), an absorb (`shield`), its stat changes (`mods`: the first rule
  in the list that one of its changes meets, so put the stronger looks first)
  and its procs (`procs`: trigger and kind of effect). A rule with an empty look
  keeps that kind quiet on purpose.
- **Area**: an area ability's look lands on the unit aimed at and spreads from
  there to every other unit its hits, heals or statuses reach (`SpellFx::spread_on`).
- **A blow from afar**: a skill with magic damage aimed at a foe twice arm's
  reach away or more that doesn't move its user flies like a bolt (`fx::is_lance`).
- **Forms and objects**: a status with a `form` draws its holder as that
  creature while it lasts (`game/src/forms.rs`); an ability with an `object`
  plants that thing for its duration (`game/src/objects.rs`,
  `data/looks/objects.json`). Both are named by the data alone.

When an ability needs a look the table cannot give it, change its effects (give
it a `school`, or add a rule for a kind of effect), never its id. The fast guard
`every_spell_and_status_shows_an_effect_that_exists` fails on a status that
shows nothing; only a bare marker (no tags, changes, procs or control) may.
Elemental pets have no skinned body, so a status look carries its weight in
particles and sigils, not only a body layer. Fields set `power_size` 0 so their
rings keep the spell's real radius.

## Animated accents and trails

The eight grayscale masks in Engine are baked with twelve poses and seven
mip levels each. Pick one with `silhouette` and tint it in the timeline.
Try `leaf` or `crystal` for tumbling fragments, `droplet` for venom,
`cinder` for fire, `feather` for healing, `glyph` for runes, `wisp`
for curls of shadow and `glint` for a sharp reflected light.

Use `"trail": true` on a moving projectile particle stream. Engine spreads
births between updates according to the emission rate. Set the rate for
the spacing you want at flight speed. The fast guard budgets 64 particles
per flying spell at maximum power, counting every burst and a full
lifetime of each continuous stream. Leave the sustained motion quiet.

## Readability in a fight

- A cast gathers at the hand. A bolt has a short, directional trail and an
  impact that resolves at the target. Preserve the flight speed when
  adjusting the look. The game also uses it to time hits.
- Give schools distinct motion and silhouettes. Arcane sheds runes, psychic
  sends two waves along a lilac core, nature flutters, poison drips, and
  shadow leaves a dark wake. Healing rises from the recipient.
- Keep the face and weapon visible. Mesmerize, silence and stun use
  `target_top` with the recipient's height. Mesmerize contracts to one
  halo with drifting glyphs. Ward catches the body's edge. Roots stay low.
  A status can have an opening burst and a sustained layer. The latter
  lasts until the final source of the same visual ends on that actor.
- Periodic hits use short local pulses and a handful of particles. Keep
  sustained auras and ticks free of lamps and volumes. Check the effect at
  the highest unlock power as well as on a new character.
- The two travel portals supply light, particles and sound for their opening.
  The portal geometry is separate. Level-up gets a short warm shaft,
  expanding ring, eight-point seal, rising sparks and a chime.

## Sound and review

Keep unique sounds here, including the fireball flight loop, portal opening
and level-up chime. Cast, impact, tick and status sounds come from
`data/sounds.json` and the sound sets in `systems/SOUNDS.md`. Duplicating
them in a timeline plays them twice.

See [the spell checks](../../../docs/TESTING.md#spell-effects) for a live
enchanter encounter and a sorted reel of every file with overlapping casts.

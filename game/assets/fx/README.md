# Spell effects

The 31 timelines here use Engine's built-in FX layers. `data/fx.json` maps
abilities, damage types, statuses and moments to them. `game/src/fx.rs`
loads them at startup and plays the staged combat events. A separate rift
behind the caster shows the spell's plane during a timed cast. Its size and
opacity live in `data/planes.json`.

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

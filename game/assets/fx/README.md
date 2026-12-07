# Spell effects

Engine `Fx` files (README "Spell effects" in Engine): layers on a timeline of cast, travel,
impact and status, anchored on the caster's hand, the target, its feet or the bolt; `power`
scales size and light. `data/fx.json` says which file each ability and status shows; the game
plays them from the combat events (`game/src/fx.rs`, `SpellFx`).

- Spells (cast, flight, impact): `fire_bolt`, `frost_bolt`, `lightning` and `heal`
  come from Engine's `examples/spell_fx` (Engine 0.112, made against the reference pictures in
  project files `vfx/`). `shadow_bolt` and `hex` are its shadow curse and mesmerize without the
  status part. The glowing bolts (`radiant_bolt`, `arcane_bolt`, `psychic_bolt`, `astral_bolt`,
  `nature_bolt`, `poison_bolt`) share one recipe in their own colours.
- Auras (`aura_*`, status phase only, no duration): they last until the status ends.
  mez lattices, stun star, dread mist and veins, real roots that burst from the soil and coil round the body (Engine `roots` layer), silence seal, rot mist and
  veins, chill frost, holy light, ward lattice.

Sounds: an effect file plays only what belongs to that one effect (the fireball's flight loop,
a portal opening, the level-up chime: `sounds/README.md`). Cast, impact, tick and status sounds
come from the game's sound sets (`data/sounds.json`, `systems/SOUNDS.md`), in several variants
by damage type; do not add them here as well, or they sound twice. To try one effect on its own, copy it into
Engine's `examples/spell_fx/fx/` and run that example with `SPELL_FX=<name>`.

Moments (`data/fx.json` moments, played on the player's own body by `SpellFx::moment`):
`level_up` is a column of warm light, a ring that runs out over the ground, a turning
twelve-point seal at the feet, rising sparks, a warm light above the head and a chime
(`sounds/level_up.mp3`, Seed Audio 1.5, prompt in `sounds/README.md`).

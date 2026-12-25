# Sounds that belong to one effect

The sounds an effect file plays itself: a flight loop that follows the projectile, a portal
opening, the level-up. What a spell sounds like when it is cast, strikes, ticks or lands a
status is not here: those are sets of variants in `assets/sounds/`, chosen by damage type in
`data/sounds.json` (see `systems/SOUNDS.md`), so an effect file must not play them too.

Made with ByteDance Seed Audio 1.5 (`bytedance-seed/seed-audio-1-5`) through
OpenRouter, 2026-12-06. Leading silence trimmed, loudness normalised to
-16 LUFS, mono 44.1 kHz MP3 at 96 kbit/s. Each prompt, to make it again:

| File | Prompt |
| --- | --- |
| fire_flight.mp3 | The sound of a fireball flying past, a roaring rushing whoosh of fire, no voices |
| level_up.mp3 | The sound of a hero reaching a new level in a fantasy game: a bright rising shimmer of glassy chimes and a warm bell swell that blooms and rings out softly, magical and uplifting, no voices, no melody (2026-12-07, the second of three takes; all three in project files levelling/) |
| portal_ley_open.mp3 | The sound of a magical gateway tearing open in the air: a rising crystalline shimmer, a deep resonant hum swelling, glassy chimes and a soft whoosh of air, then a steady humming of ley energy (Seed Audio 1.5, 2026-12-07, leading silence trimmed) |
| portal_grove_open.mp3 | The sound of a druid's living portal opening: wooden roots creaking and growing, leaves rustling, a soft airy breath, then gentle silvery wind chimes and a deep calm hum (Seed Audio 1.5, 2026-12-07) |
| portal_close.mp3 | The sound of a magical portal collapsing shut: a descending glassy shimmer, a soft implosion of air and a fading hum (Seed Audio 1.5, 2026-12-07) |
| spire_voice.mp3 | The sound of a huge crystal tower beginning to sing: one deep glassy bell-like hum that swells, higher glass harmonics joining one after another into a single clear bright chord, held, then one soft metallic click and a long shimmering fade, no voices, no melody, no drums (Seed Audio 1.5, 2026-12-25, the second of two takes, 8.5 s to 24 s; the click at 10.8 s is when the Loom-Key is whole, and `spire_voice.json` is timed by it) |

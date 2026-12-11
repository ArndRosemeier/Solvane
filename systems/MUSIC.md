# Music: the bard's weave and the town musicians (crate `song`)

A bard in Solvane is a song weaver, and that is audible: every song the bard keeps up is a
part of ONE improvised piece, not a loop of its own. The same crate writes the pieces town
and inn musicians play. Everything is synthesized by the crate itself; there are no recordings.
The numbers, rhythms, modes, instruments and the mix are in [`data/music.json`](../data/music.json);
how a style improvises is code.

Listen: the page in `song/web/` runs this crate and this data in the browser
(see [`song/web/README.md`](../song/web/README.md)).

## The weave (`song/src/weaver.rs`)

- **One frame for all songs.** 80 beats a minute, 4 beats a bar, so one bar is 3 seconds:
  the pulse of the bard songs in the rules (a test holds the two together). A *movement*
  fixes a key, a mode and an 8-bar chord progression for 16 to 24 bars, then the next one
  moves the key (`movements`). Fights take the darker modes.
- **A style and a lane per song** (`songs`, `styles`):

  | Song | Style | What plays |
  |---|---|---|
  | Chant of Flame | fire dance | frame drum (low and rim), jingles, a drone |
  | Hymn of Restoration | chorale | a choir in long chords |
  | Selo's Accelerando | reel | a whistle in running eighths |
  | Anthem of Alacrity | fanfare | horns, call and answer |
  | Psalm of the Four Veils | canon | a harp, up to four voices one after the other |

- **The spotlight.** Each 4-bar phrase one melodic song leads, and the lead is played on
  the instrument the bard holds (`held`: lute, wind flute, brass horn, drum). The others
  back it. Sometimes nobody leads (`spotlight.nobody_*`). With empty hands there is no lead.
- **More songs are richer, not louder.** Each song's backing thins as songs are added
  (`spotlight.thinning`, `backing_floor`), long notes are moved onto chord notes, and the
  drone steps aside when a chord would rub against it.
- **Travel and combat.** `intensity` says how much of each pattern plays: sparse on the road,
  full in a fight. Each bar it moves `approach` of the way there, so the change takes a few bars.
- **Abilities.** Resonant Thrust is a run on the held instrument (a roll on a drum, nothing
  with empty hands); Vexing Chord is a dissonant stab that resolves.
- A song that stops falls silent at the next bar line; its notes ring out.

In code: `Weaver::new(music, sample_rate, seed)`, then `set_song(style, on)`, `set_combat`,
`set_held(Some(music.held_index("lute")?))`, `thrust()`, `vex()` and `process(&mut left,
&mut right)` for the next samples. `music.style_of("chant_of_flame")` gives a song's style.
`listen()` and `take_events()` give bars, beats and notes as they sound (for a HUD or a
dancing crowd).

## Pieces for town musicians (`song/src/piece.rs`)

A musician in a town does not play without end: they play a piece, it ends, they rest.

```rust
let music = Music::load(Path::new("data/music.json"))?;
let piece = Piece::compose(&music, &["fiddle", "lute", "drum"], "tavern_lively", seed)?;
piece.seconds();                 // the whole length, the ring-out after the last note included
piece.beat_seconds();            // one beat; the tempo is steady, so beat n is at n times this
for (i, part) in piece.parts.iter().enumerate() {
    let samples = piece.render_part(&music, i, 44_100.0); // mono, for a sound at the player
    let onsets = part.onsets(&piece);                     // when each note starts, in seconds
}
```

- **Players** are instruments by the item a musician holds: `lute`, `wind_flute`,
  `brass_horn`, `drum`, and the inn's `lyre` and `fiddle` (`held`, up to 4 in a piece).
  The same players, mood and seed give the same piece.
- **Moods** (`pieces.moods`): `tavern_lively`, `market_calm`, `evening_slow`. A mood sets
  the tempo range, the modes, the form and how busy the tune is.
- **Form**: a 2-bar intro, a tune (A, 8 bars), often a second tune (B), A again, and a
  2-bar ending that walks down to the key note and holds a last chord. A tune is a two-bar
  idea, answered, repeated and closed, with long notes at the ends of its halves.
- **Groups**: melodic players take the tune in turns, the others back it in the way of
  their instrument (`backing`: strum, arpeggio, drone, long notes, beat). A lute or lyre
  alone plays its own bass.
- A part takes about a second to make at 44.1 kHz, so pieces can be made on a thread when
  a town loads. `render_mix` gives all parts together in stereo, for listening.

## The sound (`song/src/voice.rs`, `patch.rs`, `mixer.rs`, `dsp.rs`)

One synth voice plays every instrument: an instrument is a `Patch`, data in `instruments`
(oscillators, FM, a plucked string, noise, filter, envelopes, formants, vibrato). The mixer
has ten lanes, a reverb, an echo in time with the beat, a gentle compressor and a limiter (`mix`,
`lanes`).

## Wrong data is an error

`data/music.json` is read strictly: unknown keys, values out of range, a song without a
style, an instrument nobody uses, a mood without a form are errors that name the value.
A piece for nobody, for an unknown instrument or an unknown mood is an error too.

## Checking it

- `cargo test -p solvane_song` (13 tests, about 3 seconds): same seed same sound, five songs
  in a fight stay below full scale, more songs are not louder, notes of different songs
  rarely rub (semitones on a beat under 1.5%), the spotlight goes round, pieces begin, end
  and fade to silence.
- `cargo run --release -p solvane_song -- <out dir> [--pieces]` writes WAV files of set
  scenes (travel, a fight, five songs, a drum bard, empty hands) with their measurements,
  and with `--pieces` every instrument alone and some groups in every mood.
- `cargo run -p solvane_song --example piece_text -- tavern_lively 3 fiddle lute drum`
  prints a piece bar by bar.
- Nobody but a person can say whether it sounds good: the listening page is for that.

## In the game (`game/src/bard_music.rs`)

- A player bard who keeps songs up is heard. Each frame the game reads what the music
  should be doing from the state of the fight, not from a memory of events: the songs the
  bard has on themselves (statuses with a style in `songs`, put there by the bard), whether
  they fight, and the instrument they wear (`held`). A death or a loaded save cannot leave a
  song sounding.
- In the rules a song stays up until the bard uses it again (it is a switch), the pool runs
  dry (the newest song ends first) or a sixth one pushes out the oldest (`combat.json`
  `songs.max_songs` 5): songs cost mana to keep up, so a bard keeps a few while travelling
  and chooses which to keep in a long fight.
- Resonant Thrust and Vexing Chord are heard when used (`gestures`).
- Each bard has one weave. It is made on the audio thread as an Engine live sound
  (`LiveSound`, Engine 0.175) and told what changed through a channel. Your own bard plays
  straight to the speakers; another player's comes from where they stand (`world`: volumes,
  reach, how long a weave rings on after its last song).
- Town musicians: the game has no town bands since 0.254 (Arnd, 2026-12-11: no NPC without a
  function until there is an utterly robust NPC behaviour pass). The pieces stay in the crate and
  on the listening page; `pieces.world` is the level they would play at in a town.

## Open

- In co-op every screen makes its own improvisation of another player's bard from the
  same songs: friends hear the same styles and intensity, not the same notes.
- A weave starts on its own bar line, close to but not locked to the rules' song pulse.
- Styles per people, a second bard joining the same frame, recorded instruments as an option.

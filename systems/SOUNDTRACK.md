# The background music (soundtrack)

Recorded pieces play quietly under the game: a piece that fits where the player is, then
silence, then another. They are for long sessions, so there are over four hours of music and none comes back before the others of its place have been heard.

This is not the bard's music ([MUSIC.md](MUSIC.md)): that is made while it plays, by the
`song` crate, and it comes first. The background music makes room for it.

Everything that decides is data: [`data/soundtrack.json`](../data/soundtrack.json). The
pieces are in [`assets/music/`](../assets/music/README.md), the code is
`game/src/soundtrack.rs`.

## What plays where

Each piece is in one **list** (`tracks[].list`). A place names the lists it plays, in order
of choice (`places`):

| Where | Lists |
|---|---|
| Under the sky, by map region (`lands`) | one for each phase of the world's day: dawn, day, dusk, night |
| Under a roof outside a town: a cave, a barrow, a dungeon (`lands.<region>.under`) | cave, crypt, vault |
| A settlement, by its culture (`towns`), within its footprint and `town_edge_m` more | day and night |
| A fight (`lands.<region>.combat`, `under_combat`) | combat, combat_dark, combat_dry |
| The front end (`menu`) | title_orrery, then title_heroic after a short pause (`gap_s.menu`), and on in turn (each list holds one piece, so the freshest-first rule alternates them) |
| The way in (`travel`): from the title room's turn to the passage, through the loading, and `travel.linger_s` (25 s) after arrival | travel_folk_road (Arnd's pick of eight, 2026-12-11). The theme fades under it; the land's music waits while it plays (it counts as live music); a fight, or the piece ending, ends it early, and if it runs out while the world still loads another piece of the list follows. `game/src/soundtrack.rs` `TravelSong` |

The lands share pieces with their neighbours as second choices (the downs play their own
five, then the riverlands' and the vale's), so a land sounds like itself first and still
has an hour without a repeat. A culture without a `towns` entry (camp, ruin) keeps the
land's music.

**Which piece next** (`play.fresh_min`): the place's lists are tried in order; the first
list with a piece that was not begun in the last `fresh_min` minutes gives one, by chance
among those. If all have been heard that recently, the one heard longest ago plays. The
order differs every session.

## When it changes

- A piece plays to its end while the player stays where it fits. The hour moving on never
  cuts a piece; the next one comes from the new hour's lists.
- After a piece: silence (`gap_s`, by kind of place, drawn between two numbers).
- Going somewhere the piece does not belong (into a town, into a cave, into a land with
  other music) and staying `change.settle_s` seconds fades it out (`play.fade_out_s`); the
  new place's music begins `change.gap_s` later. A short visit changes nothing. A roof
  must last `change.under_settle_s` (an arch is not a cave).
- **A fight** that lasts `combat.after_s` brings battle music in fast; the piece that was
  playing steps aside and waits. `combat.hold_s` after the fight the battle music fades and
  the piece goes on from where it stopped. A new fight within `combat.resume_within_s`
  goes on with the same battle piece from where that stopped, so a chain of pulls is one
  piece of music and not eight beginnings.
- **Live music comes first** (`live`). The game says how much live music is heard at the
  player, 0 to 1 (`Now::live_music`): a bard's weave is 1, a playing town band gives how much of it
  reaches the player (`Folk::band_heard`: 1 within the band's `near_m`, 0 at its `range_m`,
  `pieces.world` in `data/music.json`). The
  background music is turned down by that much, and from `live.silent_at` on it fades out
  and waits, to go on afterwards. The dead hear no music.

## Loudness

Every file is levelled to the same loudness (`made_with.loudness_lufs`, -20 LUFS) with one
gain for the whole piece, so the two volumes in the data mean the same for every piece:
`play.volume` (0.30, about -30 LUFS at the speakers) and `combat.volume` (0.38). The pieces
play on Engine's music bus, like the bard's weave; the bus volumes are the sound mix's
business, not this file's.

## In code

`Director` (engine-free) is told the game's state each frame (`Now`: the spot, the phase of
the day, fight, dead, live music) and tells a `Deck` what to begin, stop and turn down. It
follows the state, not a memory of events, so a death, a load or a teleport cannot leave
the wrong piece playing for long. `Soundtrack` is the deck on Engine: a piece is opened on
a thread of its own and read while it plays (`SoundStream`, Engine 0.181; 96 decoded pieces
would be 6 GB), so the frame never waits for a disk. A piece that is missing or cannot be
played stops the game with the file's name: there is no stand-in.

The verify report has `music` (the id of the piece that sounds, or `silence`) and
`music_battle`. `cargo test -p solvane_game --lib soundtrack` runs the director against a
deck that plays in its head, and one piece through Engine's mixer without a sound card.

## City scores

In `places.towns`, a settlement ID takes priority over the market culture.
The market, approach and district share a score. The town boundary follows
the surveyed grove or hold even under a stone roof. Morrow Post and Nyx-Vael
share the key `morrow`. A fight still uses the local region's combat list.

The first choice for each phase is its own theme. The companion arrangement
is available when the first one has played recently. A change of hour lets
the current piece finish. The game streams the Ogg files through its usual
mixer. Synthesis and loudness matching happen offline.

| Cities | Render from the repository root |
| --- | --- |
| Sylvaris and Vael-Root | `python3 tools/music/canopy.py` |
| Khaz-Dûrn, Kraghold and Nyx-Vael | `python3 tools/music/holds.py` |

Both scripts share `tools/music/ensemble.py` and need NumPy, SciPy and ffmpeg.
Each bar gives the melody in eighth notes. Digits are scale degrees, a dash
sustains the last note and a dot is a rest. Keep the track ID, description
and measured duration in `data/soundtrack.json` and the listener headings
in `tools/music/page.py`. Check the files with `python3 tools/music/make.py check`.

## Making other pieces

[`tools/music/make.py`](../tools/music/make.py) makes them with Google Lyria (3 Pro, through
OpenRouter, about $0.08 a piece). A piece is an entry in `tracks` with its `prompt`; the
frames around the prompts (`made_with.frames`: no vocals, a soft beginning, and so on) are
shared by kind.

```bash
python tools/music/make.py generate --raw <a folder for the MP3s Lyria sends>
python tools/music/make.py encode --raw <that folder>     # levels, trims, writes assets/music/<id>.ogg and `seconds`
python tools/music/make.py check
```

To replace a piece, delete its raw file and its `.ogg` and run both again. To add one, add
its entry (`"seconds": 0`) to a list. Nobody but a person can say whether a piece is good:
the listening page plays every piece by list.

## Not done

- In co-op another player's bard silences the music wherever they are; it should go by how
  far away they play.
- Dungeons have no list of their own yet beyond cave, crypt and vault by land.
- No volume setting in the game's menu.

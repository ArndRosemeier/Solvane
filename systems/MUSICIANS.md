# Town musicians (`game/src/musicians.rs`, `data/townsfolk.json` `musicians`)

A town has a band: three people who play finished pieces and rest between them (Arnd: pieces,
never endless music). By day they stand beside the market. Of an evening one player (`alone`,
with one of the band's instruments, picked by the day) comes to the inn's hearth on some
nights only (`days` 0.3: Arnd 2026-12-08, a musician in an inn should feel special), indoors
(`inside`; before the inn where it does not stand open or has no place for a bard). The
music is the `song` crate's (`systems/MUSIC.md`, "Pieces for town musicians"): each player's
part is its own sound at the place where that player stands, and the note starts of the part
move that player's hands.

## What happens

- `Folk` (townsfolk.rs) dresses the band's players with each people's looks and puts a
  `Band` out at every post a town has (`bands`: post, `aside_m`, hours, mood, instruments).
- Which days a band comes is fixed by the town, the post and the world's day
  (`BandSpec::who`), so a night with music stays one when asked again.
- A band comes out resting: the instruments lie on the floor beside the players
  (`handling.down_at`, on their flattest side) and each player does one of the band's
  `rest_clips` (drinks, warms their hands, stands about). Nobody stands holding an instrument
  without playing it (Arnd 2026-12-08).
- When someone is within `start_m` and the rest is over, the players crouch to their
  instruments (`handling.clip`), take them up at `swap_s`, stand at `seconds`, and the piece
  (composed and rendered on a thread meanwhile, about a second per part) starts. After it they
  crouch again, lay the instruments down and rest `rest_s` seconds (a seeded pick in the
  range). Past its hours a band ends its piece, puts the instruments down and goes.
- Nothing plays when nobody is near: a piece starts only for a listener.
- The main thread stays clear: one player comes out per frame (`Band::add_next`), the piece is
  made on a thread marked `background_thread()`, and the bands are the part `musicians` in
  `hitch.log`.

## How an instrument is held (`holds`)

No clips of people playing exist, so a hold is data, fitted in the `musicians` calibration
scene (`calibration/musicians`, twelve close shots in about four minutes):

- **The instrument** hangs on the chest (`anchor: body`: its `pin` mark `at` metres from the
  pelvis, its +Y along `up` and +Z along `front`, body axes x left, y up, z forward) or on the
  head (`anchor: head`: its `mouth` or `chin` mark `at` from the head joint, turned by
  `turn_deg`). Metres are a human's; the body's own size is taken out, so a dwarf holds the
  same lute as a human.
- **A hand** goes to a mark (`grip`, `grip2`) plus `point`, in the instrument's axes, with
  the `fingers` pointing and the `palm` facing as said and the fingers closed by `curl`.
  The wrist is put so that what is held lies at the knuckles. `motion` and `stroke` say how
  the notes move it: `strum`, `pluck`, `beat`, `bow`.
- **A tool** (the drum's beater, the fiddle's bow: the model part its `grip` mark lies on) is
  placed on the instrument, not in the hand: its grip `at`, pointing `along`, its `edge`
  toward the strings. The notes move the tool by its `stroke`, and the right hand follows
  its grip. So the bow meets the strings whatever the arm does.
- In the engine this is one still clip per instrument on the player's own model
  (`hold_clip`: arms bent, hands turned, fingers closed; layer `hands` over the arms that
  hold) and hand IK to a place on the bone the instrument hangs on (`set_hand_ik`), moved
  each frame by `stroke_at(motion, onsets, t)`.
- The test `every_instrument_is_held_within_the_arms_reach` prints where each hold puts the
  instrument and the wrists and fails when a wrist is past 93% of the arm.

## How it is heard

Quiet, part of a place's ambience (Arnd, 2026-12-07): the volume and reach are the song
crate's `music.pieces.world` (`data/music.json`), one place for every band.

## Not there yet

- Everyone stands, in the townsfolk's standing clip (a wide stance); the lute player of the
  concept views sits. Faces look ahead, not at the instrument or the listeners.
- Between pieces the players keep their instruments up and stand still.
- No listeners gather, no hat with coins (see `calibration/musicians/concept`).
- Indoors (0.114) the band stands in a row from the hearth's bard place (`townsfolk::band_inside`:
  free floor 1.1 m apart, clear of seats and of the keeper's ways), no one sits on a stool to play.
- A horn or a pipe is not seen to be blown (no cheeks, no breath); the fingers on a pipe do
  not move.

# Townsfolk: what one person does at their post

`game/examples/folk.rs` stands people of the quest book on a paved floor, dressed and moved by the
game's own `Folk`, and nothing else of the world. It is ready in half a minute where the game takes
ten. Use it to judge a gesture; the room round them is for `sights` and the game itself.

The rule of the game is a plain idle at the post. The ghosts of the Palace of the Thirteenth Hour are
the exception (Arnd, 2026-12-29): they died at their work and go on with it. That is data, never a
name in the code: `gesture` of a giver in `data/townsfolk.json`.

```bash
cd game && FOLK=th_baker,th_usher FOLK_HOLD=10 FOLK_SKIP=19 FOLK_SOLID=1 ENGINE_FIXED_DT=0.05 \
  python <Engine>/tools/verify.py folk --manifest-path Cargo.toml --frames 20 --shots 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19
```

That is a picture a second, so ten of them show a whole round. For the steps between two pictures (a
hand through a table, a foot that slides) leave `FOLK_SKIP` out.

| Switch | What it does |
| --- | --- |
| `FOLK=<id>,...` | who, side by side; all who have a gesture by default. `th_baker=kitchen chop` plays another clip of the libraries on them instead |
| `FOLK_LIST=1` | prints the names of all clips there are, and ends |
| `FOLK_HOLD` | frames the camera stays with each of them (60) |
| `FOLK_SKIP` | steps that pass between two pictures (0) |
| `FOLK_NEAR`, `FOLK_YAW`, `FOLK_UP`, `FOLK_AT` | how far off the camera is, how far to the side of their front (degrees), how high it is and looks |
| `FOLK_FOLLOW=1` | the camera goes along with whoever swims about |
| `FOLK_ROW=1`, `FOLK_APART` | all in one picture, so many metres apart |
| `FOLK_SOLID=1` | ghosts have a body one can judge |
| `FOLK_TALK=from,to` | the onlooker talks to them between these seconds |
| `FOLK_DONE=th_supper` | quests the onlooker has done (what follows on `after`) |
| `FOLK_CLOCK` | the second the world's clock begins with |
| `FOLK_JOINTS=1` | prints where their hands, head and feet are |
| `FOLK_EVENING=<second>` | Thornwall's last evening instead, from this second of its round |
| `FOLK_STEP_S` | seconds of the evening between two pictures |
| `FOLK_HALL=1` | the evening in the estate's own hall (loads the land, a minute) |
| `FOLK_FROM`, `FOLK_TO` | where the camera stands and looks, `u,height,v` of the estate; several with `;`, one for each picture |

## A gesture

- `clip`: one of the libraries (`FOLK_LIST=1`) or one of `made` in the same file; `listens`: what they
  stand in while the player talks to them. They turn to the player and back; whoever is `seated` turns
  only the head. `at` moves and turns them from their post.
- `made`: a piece of work no library clip shows. The legs and the breath of `body`, and keys for the
  fists (where the middle of the fist is, which way the thumb's side points), the back and the head.
  The arms are worked out for a body of any size (`game/src/clipbake/gesture.rs`). Metres are those of
  the body itself: to its left, up, ahead. Its right hand is on the minus side.
- `things`: what they handle, models of `game/assets/props`. One on a `bone` goes with the hand; one
  with `moves` goes by the keys of the same round, about its `pivot`; `gives` squeezes it; `carried`
  goes along when they turn to somebody.
- `swims`: laps through the room instead (Pip Tally), by the world's clock, and back to the desk when
  somebody comes near.
- `after`: another gesture once the player who looks has done a quest. A friend may see the other one.

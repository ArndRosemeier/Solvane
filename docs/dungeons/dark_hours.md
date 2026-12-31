# A light that turns from time to time (`dark_hour`)

Every few minutes the lamps of a place falter, turn red one after the other and burn red for half a minute. Whatever serves
the place is stronger until it is over. One sees it coming, one can wait it out, and some rooms are safe from it.

## In a dungeon's file

In `data/dungeons/<place>.json`:

```json
"dark_hour": {
  "every_s": 180, "lasts_s": 32, "warns_s": 6,
  "wings": ["The Water Clock", "The Burnt Ephemeris"],
  "spared": ["dripstone", "index"],
  "color": [255, 44, 24],
  "says": "The light is turning red. Whatever serves the clock grows stronger.",
  "over": "The light is as it was."
}
```

- `every_s` is from one to the next, `lasts_s` how long it lasts, `warns_s` how long the lamps falter first (4 s at least).
  At least 60 % of the time stays calm, or the game does not load.
- `wings` are the parts it comes to, `spared` rooms and passages of them that it never reaches.
- How much stronger the foes are stands in `data/ai.json` under `dark_hour`, once for all places.

## What makes it fair

- **It is announced twice**: the lamps flutter for `warns_s`, with a sound, and a line says what it means. While it lasts the
  screen says how long it still does.
- **It is the clock's, not the player's fault.** It hangs on the host's time alone, the same for everybody in the group.
- **There is a way to use it.** A spared room has white lamps. A foe that follows a player into one loses its strength there
  at once. Put one within reach of every hard fight, and let somebody have written down what white light does.
- Bosses are stronger too. A boss's hall is not spared, but the calm between two hours is longer than such a fight.

## In the code

`areas/src/dungeon/dark_hour.rs` holds the rule (`Warren::dark_hour`, `dark_at`), `game/src/host_dark_hour.rs` gives and takes the
status `dark_hour`, and `game/src/dungeon/dark_light.rs` colours lamps and air. Only lamps that burn (a flicker of 0.1 or more) and
stand turn; what a player carries, a spell's light and steady lamps stay. Tests: `who_lives_there_is_stronger_until_the_light_is_as_it_was`
and `lamps_turn_with_the_hour_and_come_back_to_what_they_were`. To see it in the picture scene set `GNOLL_TIME` to a second in which it is on.

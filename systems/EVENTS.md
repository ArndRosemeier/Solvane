# World events

Things that happen out in the land for whoever cares to look. They are gentle on purpose (Arnd,
2026-12-24: "I do not want anything too disruptive though"):

- At most one at a time.
- Announced by one sound and one mark on the map. No banner, no quest, no timer.
- Nothing is lost by leaving one alone.
- None attacks a town, blocks a road or closes a shop, and none comes near a story place.

## How one runs

| Step | Where |
| --- | --- |
| Which day brings what: a deck of days, shuffled anew each round from a seed | `data/events.json` → `EventsFile::due` (`rules/src/happenings.rs`) |
| Where: a worker looks for open land near a player | `host_events.rs` `Planner`, driven by `OverlandStreamer::sync` (solo, host and game server) |
| What everyone must agree on: the event under way, the last day that had one, the craters | `EventsState`, in the world save (`WorldSave::events`), the snapshot and the ticks |
| What is seen and heard | `game/src/events.rs`, from that state and the world clock alone, so a guest who joins late sees the same |
| The mark | `events::mark` → `MapView::event` (minimap and map) |

The calendar needs no message: host, guests and saves reach the same answer. Only the place is the
host's choice.

`clear` in the data keeps events away from places (the war front at the Shattered Pillar).

## Fallen star

Between 18 and 23 o'clock a star streaks down for six seconds and lands 420 to 900 m from a player.
Its crater is real land (`Continent::craters`, a change of the land's height): it is walked in, grass
is burnt round it, and it stays after the star is gone. The last six craters are kept.

In the crater lies the star's shell with 2 to 4 pieces of star metal (goods to sell) and one piece of
treasure for the level of the land. A starfall warden stands beside it. After 25 minutes, once nobody
is within 120 m, the metal and the warden go.

## Trying it

Cheat menu, World page: the button with the event's name. For the look alone, without the game:
[`calibration/world_events`](../calibration/world_events/README.md).

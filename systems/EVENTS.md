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

Between 18 and 21 o'clock a star streaks down for six seconds and lands 420 to 900 m from a player.
Its crater is real land (`Continent::craters`, a change of the land's height): it is walked in, grass
is burnt round it, and it stays after the star is gone. The last six craters are kept.

In the crater lies the star's shell with 2 to 4 pieces of star metal (goods to sell) and one piece of
treasure for the level of the land. A starfall warden comes with it and
stands beside it. A star never falls on farmland. After 25 minutes, once nobody
is within 120 m, the metal and the warden go.

## Lowest tide

Between half past seven and one o'clock the sea draws back from one of seven wild beaches (`tide.shores`), the one
nearest a player within 2.6 km. It falls 2.4 m in two and a half minutes, stays away for 23 and comes back as slowly:
nobody is caught by a wave, and who stays out on the bed swims.

On the bed lie a cave of tilted slabs and an old ship on her side (`game/src/events/shore.rs`). They are always there,
under water at any other time, so a diver may know them already. In the cave stands a chest with 2 to 4 sea pearls
(goods to sell) and one piece of treasure for the land's level. Two ebb crabs keep it.

The sea falls near the shore only: whole within 260 m of the cave, not at all beyond 700 m, so no harbour loses its
water (`solvane_base::tide::Ebb`, `Continent::tide`, Engine `World::set_tide`). A shore must fall dry, have a way to
the beach without a step and lie far enough from every town: `every_shore_falls_dry_at_the_lowest_tide_and_no_harbour_does`
(slow). Run it after adding one.

## Great migration

Between half past seven and half past two a herd of 125 aurochs, 30 calves and 55 wild horses crosses open country: the downs, the
Vale, the Riverlands, the Bloodsteppe, the Red Crags, the Harbour Wards and the Ironspine. Its way is 1500 to 1900 m
long and comes within 420 m of a player, half of the time within 230 m. It takes 40 minutes, walking and grazing in waves, and ends by grazing
where it arrives until nobody looks.

The host finds the way (`game/src/host_herd.rs`): the cheapest line over a lattice laid along a heading, round woods,
water, steep ground, camps, pockets and everything of a place. It keeps the width of the column and some room off all
the land a settlement works (farmsteads, paddocks and strips reach 350 to 560 m beyond the houses) and off the walled and
hedged fields in the country (`by_field` and `by_settlement`), and looks far to both sides (`HERD_SIDE`) for a way round them. The stag keeps
off settlements and their farms, not off a field. It travels with the event (`Happening::way`). Where
every beast is follows from the way and the world clock (`Herd::stride`, `rules/src/happenings/herd.rs`), so no seat
has to be told. `game/src/events/herd.rs` gives them their bodies (Engine crowds, one for every coat), dust and
hooves. They step aside for whoever walks among them; they are no creatures of the fight and cannot be hurt.

A pack of hunters rests beside the way, wolves, lionesses or pumas by the level of the land (`herd.hunters`). There is
no treasure: the herd is the sight.

## Moon night

No card of the deck brings it, the sky does: when Vespera and the Pale Crown stand together at night, both at least half
lit (`moons` in the data, the moons' paths in `data/looks/light.json`), about every ninth night. It takes the place of
that day's card.

From eight o'clock until dawn a glade of 64 moonflowers opens 90 to 380 m from a player, round one as tall as a man, and
every wonder in the world shines nearly twice as bright (`Wonders`, `shine`). In the great flower lie 3 to 5 moon petals
(goods to sell). At dawn the flowers close.

## White stag

Between half past seven and three o'clock a white stag stands 90 to 160 m from a player and looks their way. It waits
until somebody comes within 24 m, runs on 62 m and waits again. After eight of these it stands beside an old stone
chamber, whose chest holds 2 to 4 coins of the old kingdom and one piece of treasure for the land's level. The map
shows the stag, never the hoard. It is no creature of the fight and cannot be hurt.

The host finds the way with the herd's lattice (`Country::stag_way`). What changes is one number, the stand it goes to
and when it left the last (`Happening::leg`); where it is follows from that and the clock (`rules/src/happenings/stag.rs`).

## Whale passage

Between half past seven and two o'clock five great whales, 13 to 22 m long, swim along a coast, 270 to 460 m from a
player: as near as the water is deep enough for them. They breathe and blow three times, dive with the fluke up, and
one round in five a whale leaps clear of the water. They need sea at least 22 m deep all along their way
(`Country::pod_way`) and keep clear of the Concord's piers. After 25 minutes they go down and are gone. There is
nothing to win: they are there to be seen.

Every pose follows from the clock (`Pod::pose`, `rules/src/happenings/whales.rs`): the moves are short tables of height,
pitch and roll, in metres of a whale of 14 m. `game/src/events/whales.rs` gives them bodies, breath, white water and voices.

## Merchant ship

Between half past seven and one o'clock the *Magpie* from the far shore comes in under striped sails and anchors off a
strand near one of the harbours (`ship.landings`), another each time and never in a harbour itself. Her boat rows
ashore, a stall opens on the sand, and Captain Solenne Vantry sells there for about 25 minutes: rare and exquisite
Loom-Forged pieces two levels under to three over the land's, by odds of her own (trade `voyager` in `economy.json`),
which no vendor in a town has. Then the stall closes, the boat rows back and she sails.

Her way in and out is looked for when the event is planned (`game/src/host_ship_way.rs`): through deep water, never under
the Concord span, and it travels with the event. Where the ship and its boat are and whether the captain sells follow from the clock (`rules/src/happenings/ship.rs`).
The captain is a person of `quests.json` with the post `event:merchant_ship`: `Host::keep_captain` puts them at the stall
on every seat, `Folk::captain_near` gives them a body. A new strand needs deep water all along her way, dry sand and room
from the Concord; the slow test `every_landing_has_deep_water_all_the_way_and_dry_sand` says what is wrong with one.

## Adding a kind

A `Kind` with its lines in `data/events.json`, a place from `Planner::look`, its look in `game/src/events/`, a moment in
`EventMoment` with its sounds, and a scene in `game/examples/world_events`. A card more in the deck needs a quiet day
beside it: the calendar refuses two of a kind running, and its test refuses an event that runs into the next day's.

## Trying it

Cheat menu, World page: the button with the event's name; it takes the place of one that is under way, and the menu
says so when there is no place for it near you (`needs` in `data/events.json`). The tide needs one of its
beaches within 2.6 km, a herd and the stag open country, the whales a coast with deep water before it, the merchant ship a
harbour town within 2.6 km. For the look alone, without the game:
[`calibration/world_events`](../calibration/world_events/README.md).

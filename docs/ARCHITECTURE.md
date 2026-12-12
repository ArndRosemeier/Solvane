# Solvane gameplay paths

## Canonical spine

| Task | Use | Guard |
| --- | --- | --- |
| Apply a player action | `Host::apply_intent` | `running_forward_goes_where_the_player_faces` |
| Check whether a session has a party | `Host::in_party` | `party_chat_reaches_the_companion_and_its_reply_returns_through_the_host` |
| Send a guest action | `GuestSide::act` | `party_chat_reaches_the_companion_and_its_reply_returns_through_the_host` |
| Interpret an addressed travel request | `Travel::hear` on the guest | `party_chat_bounds_and_addresses` |
| Route window input | Engine `ui.window` | `windows_go_through_ui_window`, `party_chat_keyboard_focus_send_and_cancel` |

## Party chat

The host owns the roster. A second seated character forms a party. Each guest
uses the same seat for movement, combat and conversation. The host resolves
the name and seat when it accepts a message. The wire intent contains only text.
The host emits one `Event::PartyChat` for the local HUD and the ordinary co-op
tick. Guests display the event when it arrives. Chat stays out of the replay log
and character saves.

`BotGuest` reads only its guest mirror. A request can change its travel preference.
It sends acknowledgements and steering through `GuestSide::act`. While waiting it
can still assist in a fight it is already engaged in. The current demo movement
uses ground height and direct steering. It has no route planner for buildings,
cliffs or water. See [the test guide](TESTING.md#party-chat-and-bram).

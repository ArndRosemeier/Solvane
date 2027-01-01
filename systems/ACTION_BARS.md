# Action bars

Arnd (2026-12-10): limited action bars, changeable only out of a fight; two
bars, switchable, never shown together; a very intuitive, beautiful screen to arrange them.
Ten actions a bar since 2027-01-01 (eight before).

## Rules (`rules/src/bars.rs`)

- `ActionBars`: `slots[2][10]` of ability ids, plus `known` (abilities already given a place
  once). Kept in the character save (`CharacterSave::bars`) and the host's `Kit::bars`.
- **Settling:** whenever the host builds the player's sheet (joining, a level-up, the GM switch,
  a refit) every learned ability not yet in `known` takes the first free slot, bar I first, then
  bar II. One that finds no room stays off, and the game says so ("No free slot for ...: open the
  action bars"). An ability the player took off a bar is known and never comes back by itself.
  An old save (no bars yet) fills bar I and then bar II in learning order the first time it loads.
  Bars saved with eight slots (before save format 12) keep their places and gain two empty ones.
- **Arranging** goes to the host as `Intent::SetBars` (`game/src/host_bars.rs`): refused while
  fighting or dead, or with an ability the character does not have (`Event::BarsRefused`).
  An ability on a bar that the sheet lacks for now (a GM power with the switch off) may stay.

## In the game

- **HUD:** the ability arc always shows the ten sockets of the bar shown, empty ones as dark
  glass, each labelled with its real key (Settings, Controls). A small plaque at the arc's left
  end shows I or II; clicking it, or **Z**, switches bars, also in a fight.
- **Keys:** `Action::Ability(1..=10)` (1 to 9, then 0), `Action::SwitchBar` (Z), `Action::ActionBars` (N), `Action::Sit` (X: sit down or stand up, meditation).
  A player who had put something else on 9 or 0 keeps it: the new slot takes a free key
  (`Controls::make_room`).
- **The window, "Action Bars (N)"** (`game/src/bar_ui.rs`; concept `action-bars/concept/` in
  the project files): every ability on the left as a medallion with its place ("Bar I · slot 3",
  "Not on a bar"), the bar being arranged as an arc of ten sockets at the bottom with Bar I /
  Bar II plaques above it, and a card on the right for the ability under the pointer (price,
  cooldown, range, level, note, where it sits). Drag an ability onto a socket (or click it, then
  a socket); drag a socket onto another to swap, or off the arc to empty it; right-click a socket
  to empty it. Undo goes back to the bars as they were when the window opened; Empty bar clears
  the bar shown. Every change goes to the host at once. In a fight the bars are locked and the
  window says so. Escape or N closes it.
- **Checks:** rules tests in `bars.rs`; host test
  `a_level_60_character_fills_both_bars_and_arranges_them_out_of_a_fight`; `SOLVANE_DEMO=bars`
  (a level 60 paladin: the window opens, the last ability is dragged onto bar I's last slot,
  bar II is shown, it closes; check "the demo's last ability is on bar I's last slot").

# Inventory screen and the paper doll (alpha M2)

The inventory screen (I or B in the game) with the live player in the orrery, shot by
`SOLVANE_DEMO=items python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 900 --width 1376 --height 768 --shots 600`.

- Concepts: the UI theme concepts (`inv_b_orrery`, project files `ui-theme/concepts/`) and Engine's
  `examples/ui_skin` inventory (project files `ui-theme/engine/eng-inv.png`).
- `shots/pass1-f600.png`: pass 1, the stand-in character (no private assets in the cloud), after the
  items demo looted a rare mace and wore it.
- `reference/paint-f600.webp`: Meta Muse (`meta/muse-image`) repaint of pass 1 with `--ref`, prompt:
  "Repaint this same frame, same camera, keep every shape and every UI element in place ... the
  character is a paladin in fitted steel plate armour over a padded gambeson, gauntlets, steel
  greaves and leather boots, a rare iron mace in the right hand and a red and white kite shield on
  the left forearm ... Moon-glass UI ... Background softly blurred so the UI reads."

Work list from pass 1 against the paint-over:

1. Armour on the body (the biggest gap): the worn plate as garments on the player (Engine 0.118
   outfits, wardrobe export).
2. The shield on the forearm, face out, as in the paint-over (today it hangs edge-on).
3. No combat HUD under the screen (done in pass 2: the target frame and ability bar hide).
4. The background softer behind the screen (Engine depth of field would do it).
5. Weight: the plate kit encumbered a level 10 paladin (81.5 of 77): carry base raised to 90.
6. A corpse can stand between the camera and the player; the camera should step past it.

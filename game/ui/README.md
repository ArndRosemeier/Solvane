# Game UI files

The skin (`skin.json`) is Engine's moon-glass skin (Engine `examples/ui_skin/ui`), with its fonts
(Cinzel, Alegreya Sans, IM Fell English; SIL Open Font License, texts in `fonts/`) and pictures
(`img/`: ability icons `ab_<id>.webp`, portraits `po_*.webp`, the vellum texture) copied from there.

- `img/po_lorenzo.webp`: the player portrait for Lorenzo, Meta Muse (`meta/muse-image` via
  OpenRouter, 2026-12-06), with two reference pictures: a close-up of the MetaHuman Lorenzo in
  Engine (project files `calibration/metahuman/metahuman-lorenzo-closeup.png`) and the mock's
  `po_player.webp` for the painted style. Prompt: "A painted fantasy game character portrait of
  THIS man (keep his face, long grey hair parted in the middle, grey moustache, older weathered
  face, brown eyes) as a paladin: a worn steel gorget and dark leather, warm low sun from the
  side, soft dark painterly background. Head and shoulders, centred, square, in the same
  painterly style as the second picture. No text, no frame." Scaled to 256 px.

Ability icons made for Solvane go in `icons/abilities/<class>/<ability id>.webp`; the HUD takes
them before the mock's `img/ab_<id>.webp`.

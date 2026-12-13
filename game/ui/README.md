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

## Portraits (alpha M3)

Painted with Meta Muse (`meta/muse-image` via OpenRouter, 2026-12-07), 1:1, scaled to 256 px. Each
has two reference pictures: the subject, and the mock's `img/po_player.webp` (or `po_gnoll.webp`
for creatures) for the painted style.

- `img/portraits/player/actors-player.webp`: the Actors-made MetaHuman player
  (`actors-player.glb`), from a face close-up in the game (`SOLVANE_SHOT=face SOLVANE_DEMO=0`, a
  verify run). Prompt: "A painted fantasy game character portrait of THIS man from the first
  picture (keep his face: young, light olive skin, short dark stubble beard, full lips, dark
  eyes) as a paladin: an open-faced steel helmet with cheek guards, mail coif and dark steel
  pauldrons, warm low sun from the side, soft dark painterly background. Head and shoulders,
  three-quarter view, the face in the centre, in the same painterly style as the second picture.
  Square. No text, no frame." The game picks `img/portraits/player/<model file>.webp` for the
  player's model.
- `img/portraits/people/<people>.webp`: one per people of `data/races.json`, from the head
  renders of Actors 0.47 (project files `races/renders/races-0.47.0.jpg`). Prompt: "A painted
  fantasy game character portrait of THIS person from the first picture, <a dwarf with a
  braided grey beard, ...> (keep the face, skin colour, eyes, hair and features exactly), as an
  adventurer in worn leather and a simple cloak, head and shoulders, three-quarter view, warm
  low sun from the side, soft dark painterly background, in the same painterly style as the
  second picture. Square, centred. No text, no frame." These cover party members, players
  without an individual painting, and the actual people of dressed humanoid variants.
- `img/portraits/creatures/<model>.webp`: one per creature model in `data/looks/creatures.json`,
  from AssetGenerator's `assets/sources/<model>/concept.jpg`. Prompt: "A painted fantasy game
  portrait of THIS creature from the first picture (keep its species, face, markings, ornaments
  and colours exactly), head and shoulders, three-quarter view facing slightly left, warm low
  light from the side, soft dark painterly background, in the same painterly style as the
  second picture. Square, centred. No text, no frame." (Ashpelt adds its grey fur and slate-blue
  paint; the bone cackler keeps its antlered skull.) `combat_hud::Portraits` indexes portraits
  at load time. The target frame prefers the exact model, then its underlying GLB file stem
  (including hyphens), then art named for the creature ID, then its people's portrait.
  The second slate gargoyle and giant canyon scorpion share their original paintings unless
  given their own. If no painting exists the frame shows a gold target reticle
  (`icons/abilities/ranger/hunters_mark.webp`). Add a painting under the model ID to replace it.

## The augment screen (2026-12-10)

- `icons/augments/<id>.webp`: one emblem per augment, a hexagonal gem (moonstone for the free
  ones, amber for the priced ones), Meta Muse via OpenRouter, made by
  `tools/icons/make_augment_emblems.py` from the motifs in `tools/icons/augments.json`.
- `img/augments/backdrop.webp`: the screen's backdrop, Meta Muse (`meta/muse-image`), 16:9,
  scaled to 1920x1080. Prompt: "Background painting for a fantasy RPG menu screen, 16:9, no UI,
  no text: a dark moonlit chapel ruin at night seen from inside, broken gothic arches and stone
  walls in deep midnight blue, a crescent moon and drifting clouds through a gap high up, faint
  brass astrolabe rings and star charts etched faintly into the dark stone, motes of light. Very
  dark and calm overall, low contrast in the centre so menus read on top, darker vignette at the
  edges. Painterly premium game art."
- Concepts the screen follows: project files `augments/concept/` (a_orbit is the layout).

## The top bar (2026-12-10)

- `icons/menu/<window>.webp`: the top bar's window buttons (game/src/top_bar.rs), 128 px, a gold
  symbol on dark moon-glass, Meta Muse via OpenRouter, made by `tools/icons/make_menu_icons.py`
  from the motifs in `tools/icons/menu.json` (raw pictures in project files
  `items/icons/raw/menu/`). A missing one stops the game at start.
- Target: project files `top-bar/concept/paintover_1.webp` (Muse repaint of a 0.135 town frame,
  "add a slim engraved brass rail with eight small moon-glass buttons, key letters under them");
  the game keeps the compass, so the rail sits between the portrait and the compass.

## The trading window (2026-12-11)

- `icons/coin/{gold,silver,copper}.webp`: the coins prices are drawn with, 64 px with alpha,
  cut from Meta Muse (`meta/muse-image` via OpenRouter) coin paintings ("a single old gold /
  silver / copper coin with a worn moon-and-star stamp, painted game icon, dark background").
  `TradeUi::new` refuses to start without them.
- `icons/items/bag.webp`: the Traveller's Satchel vendors sell, Meta Muse with
  `icons/items/saddlebags.webp` as reference ("a leather satchel with a brass buckle and a
  shoulder strap, same painted icon style").
- `img/portraits/vendors/<person id>.webp`: one per vendor of `quests.json` (16), Meta Muse,
  1:1, scaled to 256 px, with two references: `img/portraits/people/<their people>.webp` and
  `img/po_player.webp` for the painted style. Prompt: "A painted fantasy game character portrait
  of a <people> <smith / outfitter / bowyer / provisioner / curio dealer>, <their look from
  townsfolk.json: apron, tunic, mantle ...>, of the same people as the first picture, head and
  shoulders, three-quarter view, warm low light from the side, soft dark painterly background,
  in the same painterly style as the second picture. Square, centred. No text, no frame." A
  vendor without one shows their people's portrait.

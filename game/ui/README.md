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

## Cinderwick drakes · 2026-12-16

The original Slag-wing concept in AssetGenerator #284 provided the anatomy for a
two-by-two OpenAI portrait sheet. From the upper left in reading order, the four
coats are copper and charcoal, frost, juvenile lava and amethyst. Pack the tiles
as 256 px WebP with a three-pixel inset. Oxblood uses the adult Slag-wing portrait.

## Creature portraits · 2026-12-13

The 73 additional paintings in `img/portraits/creatures` use the built-in OpenAI image generator.
These are original species illustrations from descriptions. Variants share art according to
the rendered model unless an exact painting is present. The five source sheets were split
into square tiles with a three-pixel inset and packed as 256 px WebP. The four original
Redjaw portraits remain unchanged.

### Prompts

Append the rows of each sheet to this common prompt. For sheet E replace 4 by 3
and sixteen by nine.

> A perfectly square 4 by 4 sprite atlas of sixteen separate, richly detailed, hand-painted realistic fantasy RPG bestiary head portraits. EXACT 4 columns, EXACT 4 rows, sixteen equal SQUARE tiles, full bleed edge to edge, no gutters, no border lines, no gridlines, absolutely no text or symbols. Each tile an individual dramatic close-up (only head and shoulders) in three-quarter view facing slightly left, face centered in middle 70% so it can be cropped into a circle. Beautiful oil painting with warm amber rim light from upper left, cool blue fill, glints on eyes, sculptural anatomy, deep moody charcoal midnight-blue shadow backgrounds. Use distinctive silhouettes that read at small size. No object crosses tile boundaries. The subjects in strict left-to-right reading order are:

#### Sheet A

> Row 1: a large brown wharf rat, a black rat, a pale cavern rat, a scruffy feral dog.
>
> Row 2: a wild boar, a warthog, a grey wolf, a spotted hyena.
>
> Row 3: a brown bear, a black bear, an ear-tufted lynx, a golden puma.
>
> Row 4: a maned lion, a lioness, a honey badger, a small striped wild boar piglet.

#### Sheet B

> Row 1: a long narrow snouted crocodile, a broad dark alligator, a red rock crab, a mossy snapping turtle.
>
> Row 2: dark forest spider with many black eyes, red forest spider, pale cave cricket, desert scorpion with claws and stinger raised.
>
> Row 3: fiery young copper drake, stony basilisk lizard, leonine monstrous manticore with horns, stone grey winged gargoyle.
>
> Row 4: a cliff harpy with a sinister woman's face surrounded by dark wing feathers, a grizzled crowned elder harpy, a fluffy eagle griffin chick, a majestic adult eagle griffin.

#### Sheet C

> Row 1: a green long-eared goblin scavenger, a one-eyed cyclops, a shaggy hill giant, a gnoll elite guard with a striped hyena face in black plate armor.
>
> Row 2: a risen human skeleton with a rusty chainmail coif, a drowned bog skeleton with hanging swamp moss, a bleached chalk white risen skull with a cracked iron circlet, a hooded spectral wraith.
>
> Row 3: a banshee queen in a jagged pale crown, a glowing pale green ghostly highland spirit, a floating blue grave wisp of cold fire, a swirling sentient dust devil of yellow desert sand.
>
> Row 4: a towering earth elemental of granite boulders, a cresting translucent aqua water elemental, a white-blue wind elemental formed of cloud spirals, a living fire elemental made entirely of orange flame. All elementals abstract surging spirits with glowing eyes and no horns.

#### Sheet D

> Row 1: a mossy woody antlered tree spriggan, a delicate green forest sprite in leaves, a floating many-eyed purple swamp monster with tendrils, a dripping dark green ooze with translucent bubbles.
>
> Row 2: an amber jelly slime monster, a purple jelly slime monster, a luminous blue jelly slime monster, a murky brown jelly slime monster. Slimes are unsettling translucent organic living goo with a glowing core and no face.
>
> Row 3: a gnoll warrior with a grizzled hyena face and metal eyepatch, snarling tawny hyena gnoll with long fangs, huge hyena warlord with iron armored jaw, black dusky hyena gnoll with red warpaint.
>
> Row 4: a gnoll scryer (hyena face with a shaman cowl and glowing eyes), a snarling rabid grey wolf, a dark thorny wild boar, a spotted hyena matriarch.

#### Sheet E

> Row 1: a red fox, a male ring-necked pheasant, a brown field rabbit.
>
> Row 2: a female red deer hind without antlers, a noble red deer stag with antlers, a small grey wolf pup.
>
> Row 3: a young warthog piglet, a pale fluffy spider hatchling, a small tawny field rat.

#### Relic expeditions (2026-12-18)

These four target portraits use the same OpenAI image generator and common prompt, adjusted
to two rows of two tiles. The species descriptions follow the [model recipes](../../tools/creatures/relics/).
Each tile has the usual three-pixel inset and a 256 px WebP export. Its filename follows the GLB stem.

| Sheet position | Character and distinguishing features |
| --- | --- |
| Top left | Brakk, a reddish woolly mammoth with bronze hoop earrings and gold cuffs on her curved ivory tusks |
| Top right | Ssketh, an emerald naga with a flared cobra hood, a crown of gold rays and a bronze gorget |
| Bottom left | The indigo naga priestess with a turquoise throat, fine fangs and hoop earrings |
| Bottom right | The olive Scale-Kin spear-guard with an amber crest, jade armor and an obsidian spearhead |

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

#### Murkwatcher and blood wraith (2026-12-23)

Painted by Meta Muse (`meta/muse-image` through OpenRouter) from the murkwatcher's concept and a
shot of the blood wraith in the bestiary, with the spectral wraith's portrait for the style, cropped
to the face and saved as 256 px WebP. Prompt: "A painted fantasy game bestiary portrait of THIS
creature from the first picture (keep its species, face, eyes, markings and colours exactly).
Dramatic close-up of head and shoulders in three-quarter view, face centred, richly detailed oil
painting, warm amber rim light from the upper left, cool blue fill light, glints on the eyes, deep
moody charcoal midnight-blue background, the painting style of the second picture. Square. No text,
no frame."

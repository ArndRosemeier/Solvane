# Wardrobe

Whole sets of clothes and armour on the peoples' bases, dressed as the game dresses a player, side
by side on worn paving. Judge garments here, from near and far, before they go into the game.

    WARDROBE_KITS=plate:1,chain:3 WARDROBE_BASES=orc-m,elf-f \
      python <Engine>/tools/verify.py wardrobe --manifest-path Cargo.toml --frames 20

| Switch | What |
| --- | --- |
| `WARDROBE_KITS=<weight>:<tier>,...` | `base`, `cloth`, `leather`, `chain`, `plate`; default one of each |
| `WARDROBE_BASES=<people>-<f\|m>,...` | default `human-m`; every base wears every kit |
| `WARDROBE_HOLD=<main>[+<off>],...` | held items by base and metal, one entry per figure: `longsword_1h:3+kite_shield:3` |
| `WARDROBE_STYLE=<style>` | how the hands hold them (the fighting style of `data/`) |
| `WARDROBE_WEAR=<garment>+<garment>,...` | outfits by garment, briefs added: `tailored/hose+tailored/tunic+tailored/jerkin` |
| `WARDROBE_CLIP=<clip>` | `idle` (default), `walk`, `jog` or any clip of `data/looks/clips.json` (`2h slash`); the clothes are checked in it too |
| `WARDROBE_YAW`, `WARDROBE_NEAR`, `WARDROBE_EYE`, `WARDROBE_HOUR` | turn, camera distance, height looked at, time of day |

`reference/ref_front.jpg` is the target: the old clothes in this very frame, repainted by Meta Muse
(`reference/ref_prompt.txt`). `shots/before.jpg` is where we came from, the others are now.

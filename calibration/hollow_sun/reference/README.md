# Eclipse chamber

[The paint-over](eclipse.png) is an OpenAI ImageGen reference from the [first Engine frame](../shots/eclipse-blockout.png), camera `04_eclipse`. The processional arches in that first pass crossed the lens from the fighting floor. End them at the chamber lip. Light the rim from the sides, keep the disc dark and pick out the vault behind the chains. Give the cloth a stitched hem and the metal a hammered surface.

## Prompt

Repaint this same game frame, same camera, keep every shape. Art direction for Solvane's Hollow Sun, grounded, finely textured late medieval fantasy. Copper reflecting hand beaten marks, gilt hairline engravings set against almost-black cold basalt stone courses, deep ochre side lights, turquoise embroidered fabric, near-black convex eclipse disc with thin gold rim and brass rings. Lift the darkness on the floor and distant vaulted stone wall with faint cool bounce light. Restrained use of glow. No text or people. Keep the aspect ratio.

## Reproduce the Engine views

Run from the root of Solvane with an adjacent Engine checkout. The camera names are in `data/looks/dungeons/hollow_sun.json`. This calibration includes the streamed cave, lights, water and dressing. Enemies and the journal discoveries run in the full game.

```sh
WARREN_ID=hollow_sun GNOLL_VIEW=tour:01_pick,02_clock,03_approach,04_eclipse,05_return,06_watch GNOLL_FRAMES=40 \
  python3 ../Engine/tools/verify.py gnollcrag --manifest-path Cargo.toml --frames 240 --shots 40,80,120,160,200,240
```

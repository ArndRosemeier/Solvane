# The sights of Valenport's Harbor Wards

The Tip, Give-Back Strand and the Drovers' Pound (`data/world/veridia/pockets.json`), and the bull Breakgate.

- `concept/`: drawn from the words alone before anything was built (`meta/muse-image-2`, 2026-12-31). They taught: the Tip is
  several heaps with trodden ways between them, not one hill; the strand needs one big thing to walk to (the figurehead) among many small ones; the
  pound tells its story by the splinters lying outwards. `bull.jpg` and `heap.jpg` were the pictures the models were made from.
- `shots/*_first.jpg`: the first pass. `reference/*_paintover.jpg`: the same frames painted over ("Repaint this same frame of a realistic
  fantasy game: same camera, same light, keep every large shape where it is ...", then what the place is). The difference made the list: shells and shards round and on the
  heaps, a gap in the fence as wide as a third of it with splinters outside, straw in the mud, driftwood and wreckage on the beach.
- `shots/*.jpg`: as it is in the game.

To shoot them: `CONT_VIEW=pocket_tour CONT_POCKETS=valenport_tip,give_back_strand,drovers_pound CONT_HOUR=15.5 CONT_HERO_FRAMES=40 SOLVANE_MUTE=1 python3
../Engine/tools/verify.py continent --manifest-path Cargo.toml --width 1376 --height 768 --frames 120 --shots 40,80,120`.

Not reached: the painted mud has deep hoof prints and the painted beach has nets; the game has neither yet.

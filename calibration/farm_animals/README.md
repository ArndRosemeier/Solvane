# Farm animals round the towns

- `concept/`: views from the description alone (see its README), made before any herd code.
- `shots/paddock_cows.png`: the game at Oakhaven, Solvane 0.085, Engine 0.159.
  `SOLVANE_START=oakhaven SOLVANE_HERD=0 python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 200 --width 1376 --height 768 --shots 100`
  (`SOLVANE_HERD=<n>` looks at the n-th nearest planted herd from 14 m off, 5 m up).
- `reference/po_paddock_cows.webp`: paint-over of that frame, model `meta/muse-image` (OpenRouter), `--ref shots/paddock_cows.png`,
  prompt: "Repaint this same frame: same camera, keep every shape ... dairy cows grazing in a fenced paddock, a calf resting by
  the farmhouse ... cows with clear form, soft fur sheen, legs grounded with contact shadows, trodden grass and bare earth where
  the cattle stand and by the gate, cow pats, a water trough, lush varied meadow sward with clover, warm low sun ...".

## Work list (shot vs paint-over)
1. Ground under stock: trodden bare earth round where cattle stand, at gates and troughs (ground paint from the herd pens).
2. A water trough in each paddock at the herd's draw point (herds already walk to their `draws`).
3. Cows sit too dark and flat: sunlit fur sheen, contact shadows under hooves.
4. Cow pats and clover in the paddock sward.
5. Variety: per-animal tint (all cows share one coat now), horse coats.

## Pass 2 (Solvane 0.089, Engine 0.162)
- `shots/paddock_cows_coats.png` (`SOLVANE_HERD=0` at Oakhaven), `shots/sheep_oakhaven.png` (`SOLVANE_HERD=sheep`), `shots/pigs_brambleford.png` (`SOLVANE_START=brambleford SOLVANE_HERD=swine`).
- Done from the work list: trough draws, trodden earth in paddocks, brighter cows, coats (2), real sheep and pigs.
- Left: cow pats, sheep fleece reads tan in evening light (could be brightened like the cows), contact shadows under hooves.

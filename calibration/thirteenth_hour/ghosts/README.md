# The people in the glass

Drawings of those who are only a picture in the palace's glass walls
(`game/src/towns/palace/life/panes.rs`). `python3 tools/palace/ghosts.py` lays them out for the
game; what it wipes off, closes and scales is listed there. The shader
(`panes/ghost.wgsl`) then bends them as they walk.

Made with `meta/muse-image-2` through OpenRouter (2026-12-29), 1024 x 1536 (the leg 512 x 1536;
boot, cats and frost 1024 x 1024). `walk` came first, from text alone. All others but `frost` had
`walk` as their reference picture, which is why Ada is one and the same woman in all of hers.

Every prompt began with the style:

> Fine white line etching on a completely flat pure black background, like a living drawing engraved
> in glass: crisp thin luminous white contour lines, slightly stronger along the outer silhouette,
> delicate thinner lines for the folds of cloth, lace edges, seams and hair strands. No grey shading,
> no fill, no background, no floor, no shadow, no frame, no text. Whole figure from the crown of the
> hair to the hem, centred, with a narrow black margin all round.

Ada: *An elegant grown woman of about forty in a late-Victorian day dress with a high lace collar,
fitted bodice with a row of tiny buttons, long narrow sleeves with lace cuffs, and a very long bustle
skirt with draped swags and pleated flounces that sweeps the ground and trails behind. Her hair is
pinned up in a soft loose bun with a few curls. A kind, calm, slightly amused face with few lines.*
With a reference: *The very same woman as in the reference picture: same face, same pinned-up hair,
same high lace collar, buttoned bodice and draped bustle skirt, same line weight and drawing
technique, same scale.*

| Drawing | What was asked for |
| --- | --- |
| `walk` | Strict side view, profile facing right, walking slowly, arms hanging, near arm slightly bent, the tip of one buttoned boot under the hem |
| `hurry` | Side view, hurrying, leaning forward, both hands lifting the front of her skirt, its back flying, no legs or shoes below the hem (they are drawn by themselves) |
| `front` | Stands still, body three quarters to the right, head turned to us, hands folded, a shy small smile |
| `hand` | Faces us close to the pane, right palm flat on the glass at the height of her shoulder, tender and a little sad |
| `sit` | Upright on a plain chair, three-quarter view, looking down to the right, lovingly, at someone beside her |
| `foot` | *Another person:* a tall dignified elderly footman in livery, profile facing right, tray with teapot on his raised hand, legs together |
| `leg` | One straight leg in a narrow pressed trouser leg with a polished shoe, side view |
| `boot` | One buttoned ladies' ankle boot of 1890 with a stockinged ankle, side view |
| `lady` | A stout, proud, elderly grand lady in a very wide ball gown, feathered hat, fan, profile facing left |
| `danceA`, `B`, `C` | A waltzing couple in close hold: from the side, from behind him, from behind her |
| `cat_sleeps`, `cat_stretches`, `cat_sits` | A slender house cat, side view: curled up asleep, stretching and yawning, sitting with its tail over an edge |
| `frost` | Frost flowers on a window pane, feathery ice ferns growing outwards in a loose wreath, a hand-sized empty patch in the middle |

A new pose of Ada: ask with `walk.webp` as the reference and the same two paragraphs, look whether
the head has the size it has in `walk` (that gives its scale), and add a line to `CELLS`.

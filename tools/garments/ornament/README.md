# Ornament of the higher tiers

Where each garment's gilded borders and emblems lie: three views of the piece (front, its left side,
back), white where there is ornament. `../ornament.py` makes the views and keeps what was painted on
them; `../tailor.py <id> --dyes` lays it back on the piece, as the blue of its dye mask. The game shows
it in the trim's colour from `armour.ornate` on (`data/looks/items.json`: a tier, or a rarity).

    python3 ornament.py shoot cuirass --work <folder>
    # paint <folder>/cuirass.png with the image model, save as <folder>/cuirass.painted.webp
    python3 ornament.py keep cuirass --work <folder>
    python3 tailor.py cuirass --dyes

Painted with Meta Muse (`meta/muse-image-2`, 3:2, the shot as `--ref`), 2026-12-23. The prompt:

> Edit this exact picture: three views of one piece of game armour on a flat grey background. Keep the
> same camera, every shape, every position, every pixel of the outline and the background unchanged.
> Only ADD ornament on its surface, painted in pure flat bright green (#00ff00), opaque, crisp, no glow,
> no shading, no other colour. (What the ornament is.) The three views show the same piece, so the
> ornament must agree between them. Nothing outside the piece may be green. No text.

The theme is one per weight: plate has suns and acanthus scrolls, mail shells and waves, leather leaves
and briars. Robes, hoods and capes have their borders from their own sheets.

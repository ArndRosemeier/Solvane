# Wild plants in every region (Solvane 1.017)

Fifty-one kinds of Engine's `wild_plant_model`, laid by `game/src/land/understory.rs` from
`scatter.understory` of each region's recipe: on the woods' floor (`kinds`), in the sun (`open`), at fresh
water (`shore`) and as small trees (`trees`). The jungle's own round is in
[`verdant_understory`](../verdant_understory/README.md).

The pictures to compare with are the regions' concepts, `calibration/regions/concepts/<region>.jpg`: how much
of the ground is grown over and in which colours.

`shots/before-after.jpg`: the same places without and with the new plants.

    CONT_VIEW=shot_list CONT_HOUR=10 CONT_HERO_FRAMES=12 ENGINE_WIDTH=960 ENGINE_HEIGHT=540
    CONT_SHOTS="ex,ez,eye_m,lx,lz,look_m;..."

The slow test `no_wild_plant_hangs_flickers_or_is_walked_through` prints a planted spot for every region and
list (`spot <region> <list>: x,z`): stand 9 m before one and look over it. A view takes about a minute in the
cloud.

"Before" needs no other build: the recipes are read at the start, so take the `understory` lists out of them,
shoot, and put them back.

What the rounds taught:

- What is ankle high (moss, saxifrage, crowberry) is a speck at five paces. It stands on a cushion of sprigs.
- Colour does the work. One bush of broom or heather every ten metres changes a hill; thirty small white
  flowers don't.
- Few pieces blown up to stand for many turn slender plants into clubs (the thistle): give those more
  triangles at middle distance instead.
- Heather and juniper take the region's snow by themselves and look right on closed snow.
- Shadows are the dearest part of small plants. Flowers cast them only at the near level and bushes at the near
  and middle one (`understory::spare_shadows`): over six places the plants' share of the drawing time fell from
  16 % to 10 %, and no picture changed to the eye.

Drawing time with the plants against without them, in the cloud's software renderer (only the ratio says
anything; not measured on a real card): Suncoast +7 %, Red Crags +12 %, Duskhollow Fen +12 %, Cinderwick +23 %,
Steam Vent Valleys +27 %, Sylvaris +4 %.

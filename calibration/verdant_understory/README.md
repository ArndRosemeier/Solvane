# The Verdant Rim's undergrowth (Solvane 1.000)

Broad-leaved plants between the jungle's trees: Engine's `jungle_plant_model`s, laid by
`game/src/land/understory.rs` from `scatter.understory` of the region's recipe.

The picture to compare with is the region's concept, `calibration/regions/concepts/the_verdant_rim_jungles.jpg`:
paddle leaves as long as an arm crowd the way on both sides, ferns lie lower between them, and the earth shows
in the middle.

`shots/before-after.jpg`: the same four places with bracken only (0.999) and with the new plants.

    CONT_VIEW=shot_list CONT_HOUR=10 CONT_HERO_FRAMES=26 ENGINE_WIDTH=960 ENGINE_HEIGHT=540
    CONT_SHOTS="1068,6496,2.0,1062,6538,1.5;1290,6500,2.0,1302,6540,1.2;640,6560,2.0,672,6584,1.2;1500,6300,2.0,1530,6330,1.2"

(`--frames 104 --shots 26,52,78,104`; two to three minutes a view in the cloud.)

What the first round taught: at life size a monstera bed is a roof at chest height, and nobody finds a foe
under it. So most kinds stand at a little over half their size, in beds with open floor between.

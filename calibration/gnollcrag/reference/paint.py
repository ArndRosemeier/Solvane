#!/usr/bin/env python3
"""Paint-over targets for the Gnollcrag Warrens calibration views: Meta Muse repaints each
Engine frame (same camera, same shapes) with the art direction. Usage:
    python paint.py <frames dir> <out dir> view=shot-N.png [view=shot-N.png ...]"""
import subprocess, sys
from pathlib import Path

OR = "/mnt/project-files/tools/openrouter/or.py"
BASE = ("Repaint this exact game screenshot as a finished, high-end real-time game frame (third-person "
        "fantasy RPG, realism just below the uncanny valley, clearly game graphics but very good). Keep "
        "the camera, the perspective and the shape of every wall, tunnel, opening, pool, floor and "
        "light exactly where they are, at the same size; the openings stay where they are. Do not add "
        "rooms, tunnels or large new shapes. Upgrade the surfaces, the light and the small dressing. "
        "The place: the Gnollcrag Warrens, a hyena-gnoll (Redjaw clan) lair dug into an old pale "
        "limestone crag (#C9BEA9) in a misty pine forest: rough natural limestone with strata, cracks, "
        "damp streaks and soot above every fire; the gnolls build only in rough timber lashed with "
        "rope and hide into the rock, never their own masonry; smoke-blackened bone totems, skulls, "
        "red-dyed hide banners, bones and filth on the floors. Light: warm 2400 K firelight pools "
        "from torches and braziers against cool grey misty daylight where the sky is open; dark "
        "places stay genuinely dark, no grey ambient fill; a faint haze in the air. ")
SCENE = {
    "approach": "The gorge up to the lair: limestone crag walls, pines on the rims, a trampled mud and "
                "stone path; ahead, a palisade of sharpened pine logs with skull totems and red hide "
                "banners across the gorge.",
    "yard": "The yard in front of the cliff: trampled mud, a camp fire with spits, hide lean-tos, the "
            "ravine edge in front; beyond it the cave mouth in the cliff, framed by rough timber "
            "posts hung with skulls and bones.",
    "bridge": "The rope-and-plank bridge across the ravine to the cave mouth; timber posts and skull "
              "totems at the mouth, torches on poles.",
    "gate": "A burrow tunnel just inside the mouth: rough rock propped with timber frames, bone charms "
            "hanging from the beams, torches in iron brackets, bones and straw on the floor.",
    "shaft_rim": "The Spiral Watch-Shaft from its rim: a round well cut down through the limestone, "
                 "a ramp spiralling down its wall with a rough timber railing, scaffolds, ladders and "
                 "side burrows, braziers on the ramp, a pool far below, misty daylight falling in from the top.",
    "shaft_up": "Looking up the Spiral Watch-Shaft to the open sky: the ramp and timber scaffolds "
                "spiralling up the wall, ropes and ladders, misty daylight shafts falling in.",
    "shrine": "Fang-Caller Grizzak's watch shrine: a chamber with bone totems of stacked skulls and "
              "vertebrae wrapped in red cord, hide hangings, a rough stone altar with candles and "
              "offerings, faint grey smoke.",
    "cistern": "The Cistern Vats: an old Silver Concord limestone cistern with worn arches and "
               "pillars (old fine masonry the gnolls moved into), half flooded with dark still water, "
               "rickety plank walkways, kegs and mash barrels, hanging lanterns.",
    "vats": "Snarltooth's brewing pit: big wooden brewing vats and kegs of gnoll mash, cauldrons over "
            "fires, sticky brown spills, sacks, ladles, a crude timber rack of kegs.",
    "kennel": "The war-hyena kennels: cages of lashed timber poles, chains on stakes, straw, gnawed "
              "bones, feeding troughs, torches.",
    "door_out": "The cave mouth from close by: rough timber posts and a lintel framing the dark "
                "opening, skulls and bone charms hanging, trampled earth.",
    "door_out_side": "The cave mouth from the side: rough timber posts framing the opening, skulls, "
                     "trampled earth.",
    "door_in": "Inside the cave mouth looking out at the bright misty yard; timber posts framing the "
               "opening, torches.",
    "hall": "The Deep Hall, the war-chief's hall: a vast cavern, a throne of bones and iron on a rise, "
            "bone totems, hide banners, war-hyena cages, braziers, a pale skylight far off.",
}


def main():
    frames, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    for arg in sys.argv[3:]:
        view, shot = arg.split("=")
        prompt = BASE + SCENE[view]
        cmd = [sys.executable, OR, "image", prompt, "--model", "meta/muse-image", "--aspect", "16:9",
               "--ref", str(frames / shot), "--out", str(out / f"po_{view}.png")]
        r = subprocess.run(cmd, capture_output=True, text=True)
        print(view, r.stdout.strip().splitlines()[-1:] if r.returncode == 0 else r.stderr[-400:])


if __name__ == "__main__":
    main()

"""Bel-Khaz Deep-Iron, using AssetGenerator's original weapons kit.

python tools/items/deep_iron.py /path/to/AssetGenerator /tmp/iron-specs
Run AssetGenerator's look and generate --no-preview on each written spec, then
ship the built tier with ship_weapons.py <AssetGenerator>/assets/out --tier 3.

Metres, +Z along the grip, -Y towards the edge. Keep the kit's grip, secondary
grip, sheath and tip frames. The stepped wings and open lozenges repeat the
lintel and keystone on the gates of the mountain holds.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def alloy(colour, high, rough=0.36):
    return {
        "base_color": [*colour, 1],
        "metallic": 0.88,
        "roughness": rough,
        "pattern": {"layers": [
            {"mottle": {"color": [c * 0.57 for c in colour], "scale": 42, "coverage": 0.38,
                        "stretch": [1, 1, 3], "contrast": 1.4, "amount": 0.65}},
            {"edges": {"color": high, "radius": 0.002, "breakup": 0.25, "roughness": 0.2}},
        ]},
    }


def lozenge(y, z, w, h):
    return [[y - w, z], [y, z - h], [y + w, z], [y, z + h]]


def plate(outline, z, thickness, slot="head", *, holes=(), face=None, front=False):
    """Prism in YZ, or XZ on the shield. An explicit face adds mirrored inlay."""
    shape = {"outline": outline, "height": thickness}
    if slot == "stone":
        shape["bevel"] = thickness * 0.4
    if holes:
        shape["holes"] = holes
    if front:
        return {"extrude": shape, "at": [0, -face, z], "rotate": [90, 0, 0], "slot": slot}
    x = -thickness / 2 if face is None else face
    p = {"extrude": shape, "at": [x, 0, z], "rotate": [90, 0, 90], "slot": slot}
    if face is not None:
        p["mirror"] = "x"
    return p


def crest(z, face, w, h, *, front=False):
    """Polished copper surround, dark reveal and a cut blue-green stone."""
    return [
        plate(lozenge(0, 0, w, h), z, 0.004, "fitting", face=face - 0.001, front=front,
              holes=[lozenge(0, 0, w * 0.72, h * 0.72)]),
        plate(lozenge(0, 0, w * 0.54, h * 0.54), z, 0.024 if front else 0.006, "stone",
              face=face - 0.002, front=front),
    ]


def sword(k, kind):
    old, marks = k.WEAPONS[kind]()
    z = marks["sheath"]["at"][2]
    reach = marks["tip"]["at"][2] - z
    span = {"short_sword": 0.097, "longsword": 0.13, "greatsword": 0.175}[kind]
    # Two upswept stepped quillons enclosing a void on either side of the hilt.
    shoulder = [[0, -0.022], [0.30, -0.014], [0.69, -0.003], [0.69, 0.006],
                [0.88, 0.006], [1, 0.048], [0.78, 0.025], [0.29, 0.019], [0, 0.064]]
    guard = [[x * span, y] for x, y in shoulder] + [[-x * span, y] for x, y in shoulder[-2:0:-1]]
    arm = [[x * span, y] for x, y in [(0.23, -0.008), (0.63, 0.002), (0.84, 0.015),
                                       (0.69, 0.013), (0.32, 0.012)]]
    w = 0.032 if kind != "greatsword" else 0.041
    blade = k.sword_blade(z, reach, 2 * w, 0.009, tip=reach * 0.18, taper=0.77, fuller=0.71)
    blade["blade"]["stations"].insert(2, [z + reach * 0.20, w * 0.79, w * 0.79, 0.008])
    return [
        *old[:3], old[-1], blade,
        plate(guard, z, 0.026, holes=[lozenge(i * span, 0.006, span * 0.067, 0.0048) for i in (-0.47, 0.47)]),
        *[plate([[sign * u, v] for u, v in arm], z, 0.004, "fitting", face=0.012,
                holes=[lozenge(sign * 0.47 * span, 0.006, span * 0.079, 0.006)])
          for sign in (1, -1)],
        *crest(z + 0.008, 0.013, 0.023, 0.028),
        *[plate(lozenge(0, 0, 0.003, 0.009), z + reach * t, 0.006, "fitting")
          for t in (0.25, 0.31, 0.37)],
    ], marks


def banded_haft(k, end):
    return [
        k.haft(-0.12, end, 0.033, 0.028), k.grip(0.137, 0.036, 0.031, z=-0.024),
        k.ferrule(-0.11, -0.094, 0.021, 0.017), k.ferrule(0.044, 0.055, 0.018, 0.017),
        k.ferrule(0.286, 0.398, 0.017, 0.022, "head"),
        *[k.ferrule(z, z + 0.007, 0.022, 0.022) for z in (0.31, 0.33, 0.35)],
    ]


def axe(k):
    _, marks = k.hand_axe()
    z = 0.41
    outline = [[-0.017, 0.041], [-0.072, 0.054], [-0.099, 0.084], [-0.118, 0.046],
               [-0.118, -0.079], [-0.093, -0.126], [-0.089, -0.061], [-0.061, -0.029],
               [-0.037, -0.029], [-0.017, -0.003]]
    return [
        *banded_haft(k, 0.475), k.eye_block(0.375, 0.479, 0.04, 0.057),
        k.shaped_bit(outline, z, 0.018, -0.088, -0.118, holes=[lozenge(-0.06, 0.012, 0.017, 0.028)]),
        plate(lozenge(-0.06, 0.012, 0.024, 0.034), z, 0.003, "fitting", face=0.008,
              holes=[lozenge(-0.06, 0.012, 0.019, 0.03)]),
        plate([[0.016, 0.046], [0.081, 0.024], [0.046, 0.012], [0.017, -0.019]], z, 0.02),
        *crest(0.43, 0.019, 0.019, 0.032),
    ], marks


def hammer(k):
    _, marks = k.warhammer()
    z = 0.46

    def block(y, length, side, slot):
        r, t = side / 2, side * 0.33
        octagon = [[t, r], [r, t], [r, -t], [t, -r], [-t, -r], [-r, -t], [-r, t], [-t, r]]
        return plate(octagon, z, length, slot, front=True, face=-y - length / 2)

    return [
        *banded_haft(k, 0.499),
        block(0.011, 0.084, 0.069, "head"), block(-0.033, 0.009, 0.081, "fitting"),
        block(-0.043, 0.014, 0.093, "head"), block(0.057, 0.011, 0.082, "fitting"),
        block(0.07, 0.019, 0.088, "head"),
        plate([[0.073, 0.028], [0.132, 0], [0.073, -0.028]], z, 0.029),
        *crest(z, 0.0345, 0.027, 0.031),
        k.ferrule(0.48, 0.506, 0.02, 0.015),
    ], marks


def shield(k):
    old, marks = k.shield("kite")
    outline = [[-0.021, -0.575], [0.021, -0.575], [0.21, -0.195], [0.267, 0.207], [0.218, 0.29],
               [0.115, 0.29], [0, 0.39], [-0.115, 0.29], [-0.218, 0.29],
               [-0.267, 0.207], [-0.21, -0.195]]

    def border(scale):
        return [[x * scale, z * scale] for x, z in outline]

    pieces = [
        *old[3:], plate(outline, 0, 0.02, face=0.055, front=True),
        plate(border(1.015), 0, 0.012, "fitting", face=0.069, front=True, holes=[border(0.92)]),
        plate(border(0.86), 0, 0.006, "fitting", face=0.072, front=True, holes=[border(0.84)]),
        *crest(0.014, 0.075, 0.097, 0.169, front=True),
    ]
    # A pair of stepped gateposts either side of the keystone.
    for sign in (-1, 1):
        for coords in (
            [(0.018, 0.282), (0.165, 0.153), (0.145, -0.159), (0.119, -0.212),
             (0.119, 0.126), (0.018, 0.232)],
            [(0.096, -0.069), (0.096, -0.229), (0.009, -0.425), (0.009, -0.214)],
        ):
            pieces.append(plate([[x * sign, z] for x, z in coords], 0, 0.014,
                                "fitting", face=0.071, front=True))
    return pieces, marks


BUILDERS = {"hand_axe": axe, "warhammer": hammer, "kite_shield": shield}


def build(k, kind):
    spec = k.spec(kind, 3)
    pieces, marks = BUILDERS[kind](k) if kind in BUILDERS else sword(k, kind)
    spec["params"].update(pieces=pieces, marks=marks)
    metals = {
        "head": alloy([0.048, 0.075, 0.113], [0.37, 0.43, 0.51]),
        "steel": alloy([0.15, 0.24, 0.31], [0.45, 0.66, 0.78], 0.25),
        "fitting": alloy([0.73, 0.32, 0.095], [0.95, 0.71, 0.33], 0.29),
        "stone": {"base_color": [0.017, 0.53, 0.49, 1], "roughness": 0.16, "metallic": 0.34},
    }
    spec["materials"] = {s: metals[s] if s in metals else k.MATS[s](2) for s in k._slots(pieces)}
    if "wood" in spec["materials"]:
        wood = spec["materials"]["wood"]["pattern"]
        wood["layers"] = [layer for layer in wood["layers"] if "cavities" not in layer]
    if "steel" in spec["materials"]:
        spec["materials"]["steel"]["pattern"]["layers"][1]["edges"]["radius"] = 0.004
    spec["textures"]["max_size"] = 512
    return spec


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("generator", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(args.generator.resolve() / "tools/weapons"))
    import kit

    args.out.mkdir(parents=True, exist_ok=True)
    for kind in ("short_sword", "longsword", "greatsword", *BUILDERS):
        spec = build(kit, kind)
        (args.out / (spec["id"] + ".json")).write_text(json.dumps(spec, indent=1) + "\n")


if __name__ == "__main__":
    main()

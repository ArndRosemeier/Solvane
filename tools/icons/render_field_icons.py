#!/usr/bin/env python3
"""Paint the combat and pastime emblems in field_icons.json, without a network.

    python -B tools/icons/render_field_icons.py [--only bard/encore ...]

The first motif fills the field. The smaller, warmer sign in front distinguishes
actions on a small bar. The drawings are paths on a hundred-unit square. Each
line is a separate piece of cut glass, '-' carves a hollow and '+' lays a glint.
"""
import argparse
import json
import math
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageColor, ImageDraw, ImageFilter, ImageOps

ROOT = Path(__file__).resolve().parents[2]
SIDE = 512
DARK = (5, 10, 30)
WHITE = (255, 255, 246)

GLASS = {
    "blade": """21 70 78 7 96 4 91 23 30 77
        +31 68 96 4 35 71
        7 49 24 56 48 78 51 94 32 77 19 70
        21 68 30 76 12 95 3 87""",
    "boot": """12 8 61 8 54 46 72 62 94 67 97 82 92 90 44 87 30 79 27 88 8 86 9 61 22 50
        +14 7 63 8 59 22 21 26
        -16 65 34 68 57 78 96 76 95 81 53 83 32 74 13 70
        -26 33 51 29 49 35 28 40
        -26 45 49 40 48 46 26 51""",
    "note": """28 15 88 3 88 70 83 80 67 85 55 80 56 69 65 63 78 62 78 28 38 39 38 82 30 93 13 96 4 88 7 78 17 73 28 72
        +31 16 88 3 80 14 32 24""",
    "shield": """50 3 73 14 94 16 89 56 78 76 50 98 21 75 11 57 6 16 28 13
        -50 14 80 25 77 54 68 70 50 84 32 70 23 54 20 25
        50 20 74 30 69 58 50 77 31 58 26 30
        +50 21 50 77 34 46""",
    "drum": """9 29 27 14 71 6 91 16 93 67 70 84 35 93 12 83
        -14 30 34 17 72 12 86 18 65 30 28 36
        -19 44 39 44 31 72
        -45 43 66 38 56 73
        -71 36 85 26 81 59
        +17 76 76 63 89 54 84 65 36 84 17 82""",
    "wing": """8 93 14 57 28 36 47 29 95 4 87 25 65 41 35 49 87 34 76 50 40 62 70 58 57 73 29 79
        +12 86 28 46 88 13 34 53""",
    "heart": """49 94 10 54 4 34 11 17 29 10 49 25 67 9 85 13 97 31 91 52
        +11 36 17 20 28 17 39 22 24 23
        +48 90 78 35 90 32 85 51""",
    "bolt": """58 3 92 3 57 40 85 39 17 98 39 57 10 59
        +60 5 79 5 34 48 63 46 24 88 46 53 22 53""",
    "arrow": """44 36 95 5 70 60 62 43 31 75 29 87 4 97 14 78 3 83 11 64 25 64 57 35
        +29 67 95 5 34 69""",
    "axe": """12 71 75 5 85 14 32 70 18 96 1 88
        22 30 51 10 70 10 93 28 91 55 75 75 56 83 69 53 59 33 47 27
        +91 28 83 49 61 77 75 71 91 51""",
    "hook": """43 4 61 4 59 60 68 75 81 68 79 48 70 47 87 27 98 59 92 79 75 91 58 90 44 75 34 89 15 89 1 73 3 32 23 49 14 50 14 64 24 74 38 67
        +44 5 51 6 46 66 31 80 43 61""",
    "horn": """7 60 33 51 57 32 72 5 90 14 97 46 96 74 79 92 62 77 22 67 7 70
        -79 16 86 23 92 54 85 78 76 70 70 41
        +15 60 66 33 34 58""",
    "bell": """44 9 50 3 61 10 60 18 77 28 84 61 97 78 3 78 16 59 23 31 41 18
        40 84 60 84 56 94 44 94
        +22 60 31 32 47 24 34 42 32 57
        -23 60 79 60 82 66 18 66""",
    "fire": """49 97 21 83 10 66 9 39 23 52 33 36 29 3 55 19 66 45 79 22 91 58 80 83
        +44 94 31 70 45 53 50 35 64 66 71 54 69 81 53 96""",
    "cross": """37 3 63 3 60 32 91 26 91 53 60 51 65 96 35 96 40 51 9 53 9 26 40 32
        +50 3 52 36 90 40 53 43 50 95 46 43 10 40 46 36""",
    "crown": """5 16 31 43 50 5 69 43 95 16 82 78 18 78
        -49 33 58 49 49 65 40 49
        20 84 80 84 77 92 23 92""",
    "drop": """48 2 62 27 78 44 86 61 80 81 63 94 36 95 18 80 12 57 24 39
        +42 26 26 67 36 85 20 73 20 56""",
    "eye": """1 49 24 25 50 14 75 24 99 49 74 74 48 85 22 75
        -10 49 35 33 55 30 82 44 90 50 68 64 45 71 27 63
        28 51 34 33 50 28 68 36 72 51 61 69 40 69
        -48 29 58 49 49 70 42 49""",
    "mirror": """15 48 22 19 48 4 73 15 84 44 70 70 51 79 55 96 40 94 45 77 29 71
        -24 45 33 21 48 15 66 22 75 45 61 65 42 69 30 59
        +32 45 60 20 65 26 30 57
        42 60 71 30 71 41 52 60""",
    "leaf": """4 94 23 61 19 41 39 19 94 6 80 61 58 82 29 72
        +9 91 45 40 40 22 53 34 86 12 54 45 76 49 48 54
        -34 55 28 37 39 47""",
    "candle": """24 47 77 47 73 94 25 94
        53 41 39 37 35 28 59 1 58 14 67 25 63 36
        -26 55 55 56 55 73 49 65 36 65 32 81
        +58 57 68 53 64 88""",
    "staff": """10 94 36 42 30 25 40 9 58 3 82 9 89 29 81 44 65 48 46 48 22 97
        -41 26 51 12 73 13 80 29 68 41 52 40
        60 12 73 27 58 40 49 25
        +14 94 43 41 21 90""",
    "vial": """32 5 67 5 67 17 61 19 61 35 88 61 87 80 73 94 27 94 12 80 12 61 39 35 39 19 32 17
        -46 19 54 19 54 40 79 64 56 61 22 67 46 41
        +25 73 34 86 59 88 31 89 22 82""",
    "seal": """16 21 33 5 68 5 85 21 85 55 66 72 35 72 16 55
        -30 39 50 13 70 39 50 63
        24 68 45 77 31 97 21 87 8 89
        75 68 54 77 70 97 80 87 93 89""",
    "hat": """4 60 32 47 34 14 49 3 87 9 62 18 69 44 96 60 88 73 58 80 17 76
        -28 48 51 53 70 44 72 53 47 63 24 55
        +39 18 73 9 49 18 36 41""",
    "lantern": """51 2 89 25 80 33 75 74 87 79 49 98 12 79 24 74 20 33 9 25
        -29 34 72 34 66 72 34 72
        50 35 62 58 51 70 40 59
        +19 26 50 5 43 24""",
    "arch": """12 93 12 31 29 12 50 4 71 12 88 31 88 93 65 93 65 38 51 26 35 38 35 93
        -12 32 32 36 30 41 13 39
        -68 36 87 32 87 39 69 41
        42 92 48 45 53 52 59 92""",
    "mountain": """1 85 28 33 40 49 59 8 99 88 66 84 39 94
        +43 53 60 10 73 49 58 38 52 54
        +8 79 28 35 27 64
        -29 81 58 42 50 76""",
    "tower": """18 7 35 7 35 23 44 23 44 7 56 7 56 23 65 23 65 7 82 7 82 37 72 43 84 94 16 94 28 43 18 37
        -23 33 77 33 68 39 32 39
        -39 95 40 70 50 60 60 70 61 95
        -45 43 55 43 54 56 46 56""",
    "hourglass": """10 3 90 3 82 23 60 50 82 76 90 97 10 97 18 76 40 50 18 23
        -24 16 76 16 50 47
        -24 84 50 54 76 84
        +35 28 65 28 50 46
        +27 84 50 66 72 84""",
    "tree": """50 1 80 32 65 31 89 57 76 57 98 79 58 71 64 96 36 96 42 71 2 79 24 57 10 57 37 31 20 32
        +45 56 50 5 52 57 74 48 50 66 26 45
        -37 36 15 52 44 44""",
    "anvil": """2 12 74 12 74 21 99 21 83 40 70 44 58 65 86 77 86 89 18 89 18 77 37 65 22 46 8 44
        +7 18 74 18 13 32
        -24 42 59 42 44 50""",
    "scythe": """9 95 41 33 37 6 65 11 88 30 98 63 81 43 57 35 51 39 20 96
        +49 13 77 24 93 48 72 28 48 22""",
    "rat": """5 49 12 19 29 10 43 18 48 32 64 30 95 70 87 81 49 89 27 80 21 62
        -13 45 18 25 29 19 38 25 33 42 21 51
        -51 50 66 52 63 64 53 60
        -82 75 94 69 88 81
        65 68 90 44 79 64 97 61 72 72""",
    "wolf": """6 6 36 24 61 24 94 6 88 44 96 65 79 58 76 74 68 68 56 96 43 96 29 68 21 76 18 57 3 65 10 43
        -15 21 30 29 20 40
        -85 21 70 29 80 40
        -17 40 39 47 45 62 25 55
        -83 40 61 47 55 62 75 55
        -38 77 61 77 50 90
        +50 28 56 42 50 71 44 41""",
    "cat": """5 12 35 24 64 24 95 12 85 43 94 59 81 74 56 93 43 93 17 74 6 58 15 43
        -20 43 42 49 46 61 24 56
        -80 43 58 49 54 61 76 56
        -42 67 58 67 50 75
        -45 24 56 24 50 46
        +3 74 39 71 10 81
        +97 74 61 71 90 81""",
    "bear": """5 26 15 11 28 9 36 20 64 20 72 9 85 11 95 26 86 43 94 70 76 90 50 96 22 89 5 69 14 45
        -19 40 41 46 40 56 20 51
        -81 40 59 46 60 56 80 51
        +24 72 42 56 57 56 76 72 60 89 40 89
        -34 64 66 64 59 74 49 80 39 73""",
    "boar": """3 14 23 30 42 11 59 11 79 30 97 14 86 41 74 83 58 92 42 92 26 83 14 41
        -25 36 42 44 39 50 29 49
        -75 36 58 44 61 50 71 49
        +31 58 69 58 65 82 35 82
        -38 62 45 64 47 77 40 75
        -62 62 55 64 53 77 60 75
        +32 81 13 73 4 43 30 66
        +68 81 87 73 96 43 70 66""",
    "skull": """8 28 25 10 49 4 75 10 92 28 92 53 84 68 68 71 69 92 29 92 31 71 16 67 8 53
        -19 35 43 43 40 58 20 54
        -81 35 57 43 60 58 80 54
        -50 53 59 71 41 71
        -40 77 45 77 44 94 39 94
        -55 77 60 77 61 94 56 94""",
    "helmet": """10 68 9 32 23 11 49 3 76 11 91 32 87 78 63 96 66 55 82 47 56 50 50 74 43 50 17 47 34 55 38 96 13 79
        +50 4 62 23 49 67 38 23
        -17 40 23 26 39 37
        -83 40 77 26 61 37""",
    "mask": """3 16 41 26 50 39 59 26 97 16 90 57 75 70 62 68 50 86 36 68 25 70 10 57
        -16 35 36 42 44 58 27 55
        -84 35 64 42 56 58 73 55
        +50 42 55 52 50 78 45 52""",
    "eagle": """7 96 31 62 17 65 31 39 9 27 32 28 4 5 50 16 70 32 92 43 98 67 79 58 66 71 57 89 45 79
        -36 32 70 36 56 49 42 44
        +74 39 90 44 96 62 68 52
        -15 85 46 55 28 81""",
    "dragon": """5 4 42 20 62 4 58 25 83 23 66 38 94 64 86 82 66 77 53 62 40 69 73 93 39 86 16 90 29 57 9 64 20 41 4 34 30 35
        -37 36 61 43 49 50 35 45
        +41 53 67 56 76 73 61 60
        -75 66 84 61 86 71""",
    "paw": """11 75 19 59 35 47 50 41 65 47 82 60 89 76 77 92 51 84 24 93
        2 34 10 24 20 30 24 45 13 53
        23 15 34 4 44 9 47 29 36 37 26 31
        53 29 56 9 68 4 78 14 73 32 65 37
        76 45 80 30 90 24 98 34 87 53""",
    "crab": """18 52 38 42 61 42 83 52 72 75 29 75
        28 55 4 44 3 18 12 29 26 6 33 29 17 40
        72 55 96 44 97 18 88 29 74 6 67 29 83 40
        38 62 11 61 1 77 18 69 27 73 16 91 43 71
        62 62 89 61 99 77 82 69 73 73 84 91 57 71
        -30 53 45 57 41 64 32 62
        -70 53 55 57 59 64 68 62""",
    "spider": """28 48 33 22 50 14 67 22 72 48 60 67 40 67
        39 64 60 64 66 78 50 94 34 78
        38 48 17 33 23 3 8 35 26 53 7 47 2 80 14 57 30 63 17 70 18 94 26 77 45 68
        62 48 83 33 77 3 92 35 74 53 93 47 98 80 86 57 70 63 83 70 82 94 74 77 55 68
        -36 31 64 31 50 45 60 56 40 56 50 45""",
    "fist": """3 54 7 28 17 21 22 27 28 14 39 13 44 19 52 7 61 11 66 16 76 12 92 26 97 48 76 84 45 96 25 76 14 74
        -14 46 38 38 61 42 55 50 30 54 17 66
        -22 22 32 38 21 40
        -43 13 54 39 44 40
        -63 15 82 41 71 48
        +33 65 65 50 42 78""",
    "bag": """24 6 39 10 57 5 78 7 61 30 79 44 95 68 86 87 50 96 13 87 5 68 17 45 37 30
        -22 25 76 25 76 34 22 34
        +14 70 32 42 25 69 35 87""",
    "lyre": """15 5 29 15 22 29 34 67 50 78 67 66 77 29 69 15 86 5 95 17 83 62 61 83 76 94 24 94 38 82 16 62 5 17
        18 28 83 28 80 36 21 36
        36 32 41 32 41 72 36 72
        47 32 52 32 52 81 47 81
        58 32 63 32 63 72 58 72""",
    "wave": """2 74 17 55 28 24 49 9 75 11 92 30 91 54 78 44 62 42 51 55 62 69 85 73 97 64 75 88 29 95
        +11 70 32 45 40 25 69 17 41 38 33 66
        -36 74 49 48 49 70 69 80 49 82""",
    "thorns": """9 97 23 63 4 51 29 52 32 18 43 45 61 24 56 5 72 14 95 9 82 33 98 50 76 45 72 68 88 89 59 75 42 94 47 64 69 34 45 49
        +21 78 31 59 56 38 38 60""",
    "moon": """75 6 43 10 18 27 8 56 22 83 49 96 79 88 96 66 72 78 46 67 37 45 48 20
        +13 50 22 29 53 11 32 35 23 62""",
    "bone": """9 91 3 77 11 68 23 68 66 26 64 10 75 4 85 11 84 19 95 18 98 32 85 39 75 36 35 77 34 92 23 97 17 87""",
    "chain": """5 74 8 58 37 32 52 33 66 49 62 65 32 94 18 92
        -15 71 41 43 54 53 51 62 26 82
        37 32 65 5 81 6 95 20 96 36 66 64 52 60 80 29 71 18 46 41
        +26 68 67 27 74 34 34 75""",
    "die": """8 20 59 4 93 27 89 77 41 97 6 68
        -7 25 42 45 93 27 49 54 41 97 39 54
        -13 34 25 40 24 54 12 47
        -26 58 36 64 35 77 25 70
        -58 62 76 55 76 70 56 77
        -33 25 52 20 67 28 44 34""",
    "totem": """5 8 36 24 50 5 64 24 95 8 86 57 68 61 66 94 34 94 32 61 14 57
        -15 23 42 35 36 48 22 44
        -85 23 58 35 64 48 78 44
        +50 30 61 53 50 68 39 53
        -39 73 60 73 56 80 43 80""",
    "stone": """10 67 16 27 47 4 75 14 94 58 76 89 30 94
        -15 29 49 38 75 14 54 43 64 84 44 45
        +16 26 44 8 66 15 41 16""",
    "root": """47 6 67 9 56 43 81 58 93 85 68 64 72 93 49 60 44 96 36 63 7 93 20 62 2 69 25 46 39 42""",
    "fang": """14 14 53 2 84 22 80 58 60 87 25 98 41 71 38 42
        +30 24 45 10 75 23 70 48 52 69 55 36""",
    "grow": """9 39 50 2 91 39 69 39 50 23 31 39
        9 86 50 46 91 86 71 86 50 70 29 86""",
    "shrink": """9 12 31 12 50 30 69 12 91 12 50 54
        9 60 31 60 50 77 69 60 91 60 50 98""",
    "claw": """3 79 18 33 46 6 25 45
        19 94 37 41 72 7 48 50
        44 97 62 41 97 12 75 51""",
}

def radial(turns, inner, outer=45, phase=0):
    return [(50 + r * math.sin(phase + math.pi * n / turns),
             50 - r * math.cos(phase + math.pi * n / turns))
            for n in range(2 * turns) for r in [inner if n % 2 else outer]]


def paths(motif):
    motif = {"blood": "drop", "bloom": "rose"}.get(motif, motif)
    if motif in GLASS:
        for path in GLASS[motif].splitlines():
            path = path.strip()
            coords = iter(map(int, path.lstrip("+-").split()))
            yield path[0], list(zip(coords, coords, strict=True))
    elif motif in ("star", "snow", "sun", "wheel", "web", "rose"):
        turns, inner = {"star": (4, 12), "snow": (6, 12), "sun": (10, 25),
                        "wheel": (8, 15), "web": (8, 12), "rose": (6, 27)}[motif]
        yield "", radial(turns, inner, 49)
        if motif in ("web", "wheel"):
            yield "", radial(8, 38, 40)
            yield "-", radial(8, 34, 34)
            yield "", radial(8, 8, 39)
        if motif == "rose":
            yield "-", radial(6, 17, 34, .55)
            yield "", radial(6, 14, 21)
        yield "+", radial(turns, 7, 45 if motif in ("snow", "star") else 17)
    elif motif == "spiral":
        points = [(50 + r * math.cos(t), 50 + r * math.sin(t))
                  for n in range(70) for t, r in [(n * .16, 3 + .58 * n)]]
        yield "", points + [(50 + (r + 9) * math.cos(t), 50 + (r + 9) * math.sin(t))
                            for n in reversed(range(70)) for t, r in [(n * .16, 3 + .58 * n)]]
    else:
        raise ValueError(f"No glass pattern for {motif}")


def mix(a, b, weight):
    return tuple(round(x + (y - x) * weight) for x, y in zip(a, b))


def emblem(motif, side, color, angle):
    glass = Image.new("RGBA", (side, side))
    draw = ImageDraw.Draw(glass)
    k = side / 100
    c, s = math.cos(angle), math.sin(angle)
    edge = mix(color, WHITE, .67)
    for symbol, points in paths(motif):
        pts = [(round(k * (50 + c * (x - 50) - s * (y - 50))),
                round(k * (50 + c * (y - 50) + s * (x - 50)))) for x, y in points]
        if symbol in ("+", "-"):
            draw.polygon(pts, WHITE if symbol == "+" else DARK)
            continue
        # Flat planes catch different amounts of the light from the upper left.
        surface = Image.new("L", (side, side))
        ImageDraw.Draw(surface).polygon(pts, 255)
        facets = Image.new("RGBA", glass.size, color)
        centre = tuple(sum(v) // len(v) for v in zip(*pts))
        faces = ImageDraw.Draw(facets)
        for i, (p, q) in enumerate(zip(pts, pts[1:] + pts[:1])):
            mid = (p[0] + p[1] + q[0] + q[1]) / (4 * side)
            light = (.48 - mid) * .85 + (.16, -.22, .1, -.4, .04)[i % 5]
            shade = mix(color, WHITE if light > 0 else DARK, min(abs(light), .8))
            faces.polygon((p, q, centre), shade)
        glass.paste(facets, mask=surface)
        draw.line(pts + pts[:1], edge, max(2, round(k * .95)), joint="curve")
    return glass


def flash(draw, x, y, d, color):
    draw.polygon([(x, y-d), (x+d*.16, y-d*.16), (x+d*.65, y), (x+d*.16, y+d*.16),
                  (x, y+d), (x-d*.16, y+d*.16), (x-d*.65, y), (x-d*.16, y-d*.16)], color)


def sky(rng, color, accent):
    # A backlit eddy, comet tails, scattered flecks of starlight.
    bg = Image.new("RGB", (SIDE, SIDE), (3, 5, 23))
    ink = ImageDraw.Draw(bg)
    for i in range(350, 0, -4):
        ink.ellipse((250-i, 231-i, 250+i, 231+i), mix((3, 5, 23), color, .34*(1-i/350)**2))
    phase = rng.uniform(-1.5, 1.5)
    for i in range(58):
        start = i % 2 * math.pi + phase + rng.random()
        radius = rng.uniform(130, 254)
        length = rng.uniform(.25, 1.75)
        pts = [(256 + radius * math.cos(start + t * length / 36) * (1 - .007 * t),
                250 + radius * math.sin(start + t * length / 36) * (1 - .006 * t)) for t in range(37)]
        ink.line(pts, mix(DARK, rng.choice([color, accent]), rng.uniform(.15, .55)), rng.randrange(1, 5))
    blur = bg.filter(ImageFilter.GaussianBlur(12))
    bg = ImageChops.add(bg, blur, scale=1.3)
    ink = ImageDraw.Draw(bg)
    for _ in range(190):
        x, y = rng.randrange(SIDE), rng.randrange(SIDE)
        tone = mix(DARK, rng.choice([accent, color, WHITE]), rng.uniform(.25, .92))
        if rng.random() < .08:
            flash(ink, x, y, rng.randrange(6, 19), tone)
        else:
            ink.ellipse((x, y, x + rng.randrange(2, 6), y + rng.randrange(2, 6)), tone)
    return bg


def icon(key, recipe, pair):
    rng = random.Random(key)
    color, accent = (ImageColor.getrgb("#" + recipe[tint]) for tint in ("ice", "flame"))
    canvas = sky(rng, color, accent)
    # A second stroke of colour. Its dark rim stays legible when the two overlap.
    for motif, hue, side, x, y in [(pair[0], color, 394, 31, 29), (pair[1], accent, 182, 308, 308)]:
        art = emblem(motif, side, hue, rng.uniform(-.12, .12))
        mask = Image.new("L", canvas.size)
        mask.paste(art.getchannel("A"), (x, y))
        glow = mask.filter(ImageFilter.GaussianBlur(29))
        canvas = ImageChops.add(canvas, ImageOps.colorize(glow, (0, 0, 0), mix(DARK, hue, .85)))
        canvas.paste(DARK, mask=mask.filter(ImageFilter.GaussianBlur(6)).point(lambda n: min(255, n*8)))
        canvas.paste(art, (x, y), art)
    glow = canvas.point(lambda n: max(0, n-158)).filter(ImageFilter.GaussianBlur(8))
    return ImageChops.add(canvas, glow).resize((256, 256), Image.Resampling.LANCZOS)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", nargs="+", help="one or more class/id pairs")
    options = parser.parse_args()
    recipes = json.loads(Path(__file__).with_name("field_icons.json").read_text())
    count = 0
    for name, recipe in recipes.items():
        for ability, pair in recipe["motifs"].items():
            key = f"{name}/{ability}"
            if options.only and key not in options.only:
                continue
            result = icon(key, recipe, pair)
            path = ROOT / "game/ui/icons/abilities" / f"{key}.webp"
            path.parent.mkdir(parents=True, exist_ok=True)
            result.save(path, quality=91, method=5)
            count += 1
    print(f"Painted {count} field icons.")


if __name__ == "__main__":
    main()

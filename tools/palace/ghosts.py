"""Lays the drawings of the people in the palace's glass out in one picture.

    python3 tools/palace/ghosts.py [--look sheet.png]

Reads the drawings in calibration/thirteenth_hour/ghosts (white lines on
black; how they were made: the README there) and writes, for
game/src/towns/palace/life/panes.rs:
  game/assets/props/palace_glass/lines.jpg   the lines, 3072 x 4096
  game/assets/props/palace_glass/bodies.png  a quarter of that size: red how
      much of the figure is there, green the arm that
      swings (128 none, 255 all of it; under 128 skin), blue how deep inside the outline a spot lies.
Every person stands in a cell of 768 x 1024 at 560 (540) pixels a metre, on a floor
24 pixels over its lower edge. The cells are named again in panes/ghost.wgsl.
"""
import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "calibration/thirteenth_hour/ghosts"
OUT = ROOT / "game/assets/props/palace_glass"
SIZE = (3072, 4096)
PEOPLE = 560.0
# The tall ones, with their hats.
TALL = 540.0
FLOOR = 1000

# name: cell x, y, w, h; pixels a metre in the drawing and in the cell; the
# spot of the drawing that comes to the spot of the cell.
CELLS = {
    "walk": ((0, 0, 768, 1024), 823, PEOPLE, (560, 1455), (430, FLOOR)),
    "hurry": ((768, 0, 768, 1024), 823, PEOPLE, (560, 1455), (430, FLOOR)),
    "front": ((1536, 0, 768, 1024), 823, PEOPLE, (490, 1466), (430, FLOOR)),
    "hand": ((2304, 0, 768, 1024), 830, PEOPLE, (520, 1476), (430, FLOOR)),
    "sit": ((0, 1024, 768, 1024), 1000, PEOPLE, (560, 1459), (430, FLOOR)),
    "foot": ((768, 1024, 768, 1024), 780, TALL, (500, 1469), (330, FLOOR)),
    "lady": ((1536, 1024, 768, 1024), 793, TALL, (510, 1463), (384, FLOOR)),
    "danceA": ((2304, 1024, 768, 1024), 757, TALL, (540, 1459), (384, FLOOR)),
    "danceB": ((0, 2048, 768, 1024), 733, TALL, (526, 1444), (384, FLOOR)),
    "danceC": ((768, 2048, 768, 1024), 765, TALL, (503, 1466), (384, FLOOR)),
    "frost": ((1536, 2048, 768, 768), 1024, 768, (505, 505), (384, 384)),
    "cat_sits": ((2304, 2048, 768, 1024), 1800, 1650, (500, 697), (384, 680)),
    "leg": ((0, 3072, 256, 1024), 1286, 900, (280, 1432), (128, FLOOR)),
    "boot": ((256, 3072, 512, 512), 1680, 840, (440, 857), (200, 480)),
    "cat_sleeps": ((768, 3072, 768, 512), 2185, 1650, (515, 735), (384, 430)),
    "cat_stretches": ((1536, 3072, 768, 768), 1620, 1300, (520, 897), (384, 730)),
}

# What the drawings hold too much of: outlines (drawing pixels) wiped out.
WIPE = {
    # Her boots are a drawing of their own: they walk.
    "walk": [[(600, 1457), (642, 1450), (696, 1437), (724, 1424), (760, 1409), (796, 1391), (838, 1382), (900, 1370), (900, 1500), (600, 1500)]],
    # So do his legs.
    "foot": [
        [(604, 668), (566, 650), (558, 662), (500, 850), (425, 1070), (412, 1096), (330, 1112), (330, 1536), (760, 1536), (760, 668)],
    ],
    "cat_sleeps": [
        [(0, 700), (74, 700), (100, 731), (175, 748), (260, 764), (560, 742), (900, 736), (1024, 724), (1024, 1024), (0, 1024)],
        [(905, 700), (1024, 700), (1024, 760), (880, 760)],
    ],
    "cat_sits": [
        [(560, 700), (770, 690), (770, 720), (560, 720)],
        [(200, 680), (258, 680), (252, 710), (200, 720)],
        [(640, 0), (643, 0), (643, 1), (640, 1)],
    ],
}
# Lines that only close a body off where something was wiped.
CLOSE = {
    "foot": [[(604, 668), (566, 650), (558, 662), (500, 850), (425, 1070), (396, 1090)]],
    "walk": [[(642, 1446), (724, 1420), (796, 1387), (834, 1378)]],
    "leg": [[(130, 95), (330, 95)]],
    "boot": [[(323, 178), (512, 178)]],
}
# (how far it swings, outline)
ARMS = {
    "walk": [
        (127, [(445, 345), (500, 325), (548, 345), (556, 560), (610, 680), (640, 760), (650, 885), (560, 885), (500, 760), (445, 560)]),
    ],
}
# Ada's face, and the hand she lays on the glass: a little light is in the skin.
SKIN = {
    "walk": [[(622, 108), (700, 100), (700, 262), (600, 254), (575, 240), (560, 212), (568, 196), (578, 168), (610, 146)]],
    "hurry": [[(695, 127), (760, 130), (760, 275), (660, 264), (612, 234), (632, 205), (645, 180), (668, 150)]],
    "front": [[(600, 118), (570, 130), (532, 160), (523, 200), (535, 240), (560, 258), (590, 266), (650, 265), (660, 118)]],
    "hand": [
        [(510, 107), (480, 118), (467, 145), (467, 190), (480, 235), (510, 256), (540, 250), (565, 210), (568, 160), (550, 125)],
        [(172, 142), (292, 142), (292, 215), (258, 230), (205, 230), (172, 195)],
    ],
    "sit": [[(580, 148), (550, 165), (520, 185), (490, 215), (500, 255), (540, 295), (570, 302), (620, 250), (605, 150)]],
}


def poly(shape, points, value=255):
    m = np.zeros(shape, np.uint8)
    cv2.fillPoly(m, [np.array(points, np.int32)], value)
    return m


def drawing(name):
    lines = np.asarray(Image.open(SRC / f"{name}.webp").convert("L")).copy()
    lines = np.clip((lines.astype(np.float32) - 9) * 255 / 246, 0, 255).astype(np.uint8)
    for points in WIPE.get(name, []):
        lines[poly(lines.shape, points) > 0] = 0
    # The body: all that the outside cannot reach between the lines.
    wall = (lines > 45).astype(np.uint8) * 255
    for points in CLOSE.get(name, []):
        cv2.polylines(wall, [np.array(points, np.int32)], False, 255, 3)
    round_ = lambda r: cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * r + 1, 2 * r + 1))
    pad = 24
    wall = cv2.copyMakeBorder(wall, pad, pad, pad, pad, cv2.BORDER_CONSTANT, value=0)
    wall = cv2.dilate(wall, round_(6))
    flood = np.zeros((wall.shape[0] + 2, wall.shape[1] + 2), np.uint8)
    cv2.floodFill(wall, flood, (0, 0), 128)
    body = cv2.erode((wall != 128).astype(np.uint8) * 255, round_(6))[pad:-pad, pad:-pad]
    n, label, stats, _ = cv2.connectedComponentsWithStats(body)
    if name != "frost":
        keep = stats[:, cv2.CC_STAT_AREA] > 400
        keep[0] = False
        body = keep[label].astype(np.uint8) * 255
    arms = np.full(lines.shape, 128, np.float32)
    for way, points in ARMS.get(name, []):
        arms += cv2.GaussianBlur(poly(lines.shape, points).astype(np.float32) / 255, (0, 0), 26) * way
    for points in SKIN.get(name, []):
        arms -= cv2.GaussianBlur(poly(lines.shape, points).astype(np.float32) / 255, (0, 0), 5) * 127
    return lines, body, np.clip(arms, 0, 255).astype(np.uint8)


def main():
    lines = np.zeros((SIZE[1], SIZE[0]), np.uint8)
    bodies = np.zeros((SIZE[1] // 4, SIZE[0] // 4, 3), np.uint8)
    bodies[..., 1] = 128
    for name, ((x, y, w, h), per_m, cell_m, spot, to) in CELLS.items():
        a, body, arms = drawing(name)
        k = cell_m / per_m
        if k < 1:  # (Averaged, or a thin line breaks into dots.)
            blur = 0.42 * np.sqrt(1 / k**2 - 1)
            a = cv2.GaussianBlur(a, (0, 0), max(blur, 0.01))
        move = np.float32([[k, 0, to[0] - k * spot[0]], [0, k, to[1] - k * spot[1]]])
        warp = lambda m, move, w, h, out: cv2.warpAffine(m, move, (w, h), flags=cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC, borderValue=out)
        a = warp(a, move, w, h, 0).astype(np.float32)
        top = max(np.percentile(a[a > 40], 97), 1) if (a > 40).any() else 1
        a = np.clip(a * 240 / top, 0, 255).astype(np.uint8)
        a[:4], a[-4:], a[:, :4], a[:, -4:] = 0, 0, 0, 0
        lines[y : y + h, x : x + w] = a
        body = cv2.GaussianBlur(body, (0, 0), 1.6 / k)
        small = move / 4
        b = warp(body, small, w // 4, h // 4, 0)
        g = warp(arms, small, w // 4, h // 4, 128)
        deep = cv2.distanceTransform((b > 127).astype(np.uint8), cv2.DIST_L2, 5) * 4 / cell_m
        blue = np.clip(cv2.GaussianBlur(deep, (0, 0), 1.0) / 0.10, 0, 1) * 255  # (10 cm)
        bodies[y // 4 : (y + h) // 4, x // 4 : (x + w) // 4] = np.dstack([b, g, blue.astype(np.uint8)])
    OUT.mkdir(parents=True, exist_ok=True)
    for name in ("lines.jpg", "bodies.png"):
        (OUT / name).unlink(missing_ok=True)
    Image.fromarray(lines).save(OUT / "lines.jpg", quality=93, optimize=True)
    Image.fromarray(bodies).save(OUT / "bodies.png", optimize=True)
    if "--look" in sys.argv:
        big = cv2.resize(bodies, SIZE, interpolation=cv2.INTER_LINEAR)
        see = np.dstack([np.maximum(big[..., 0] // 4, lines), np.maximum(np.abs(big[..., 1].astype(int) - 128).astype(np.uint8), lines), np.maximum(big[..., 2] // 3, lines)])
        Image.fromarray(see).resize((SIZE[0] // 2, SIZE[1] // 2), Image.LANCZOS).save(sys.argv[sys.argv.index("--look") + 1])


main()

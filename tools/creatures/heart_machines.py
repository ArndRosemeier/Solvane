#!/usr/bin/env python3
"""The machines round the heart of the Underways: wardens, the menders that patch them up, the
hatch a mender comes out of, and the Pressure Regent. Older and better made than the Rustworks'
own: bronze, marble, and the heart's teal light where those have fire.

    python3 tools/creatures/heart_machines.py

Built like works_machines.py, from its parts. Writes creature_heart_*.glb, creature_mend_hatch.glb
and creature_pressure_regent.glb into game/assets/creatures, and what stands about there into
game/assets/props/heart (then run tools/prop_feet.py). Needs numpy and Pillow, no Blender."""
import math

import numpy as np

from works_machines import BRASS, BRONZE, GRATE, HERE, IRON, JOINTS, MARBLE, TEAL, arm, claw, legs, machine, mirrored, spider_legs, still, trunk

# The slots of works_machines' parts, cut from other plates: its iron is bronze here, its rust is
# iron, its fire is teal. The fifth slot is only ever the front of a box.
KINDS = (BRONZE, BRASS, IRON, TEAL, GRATE, MARBLE)
SKIN, TRIM, DARK, EYE, FIRE, STONE = range(6)
Z = (0, 0, 1)


def ram(m, bone, s, side):
    """An arm that ends in a piston: the drum stays, the ram has shot out of it."""
    fore = arm(m, bone, s, side, 1.25)
    x = 0.47 * s
    m.turn((x, 0.98, 0), (x, 0.62, 0.02), [(0, 0.1), (0.1, 0.15), (0.9, 0.15), (1, 0.12)], SKIN, fore, 18)
    for y in (0.93, 0.68):
        m.turn((x, y - 0.02, 0.01), (x, y + 0.02, 0.01), [(0, 0.168), (1, 0.168)], TRIM, fore, 18)
    m.rod((x, 0.64, 0.02), (x, 0.5, 0.02), 0.075, TRIM, fore, 12)
    m.turn((x, 0.52, 0.02), (x, 0.38, 0.02), [(0, 0.12), (0.2, 0.165), (0.9, 0.165), (1, 0.14)], DARK, fore, 16)
    m.rod((x + 0.12 * s, 1.05, -0.08), (x + 0.13 * s, 0.72, -0.07), 0.022, TRIM, fore, 8)


def warden(m, bone):
    legs(m, bone, 1.12)
    trunk(m, bone)
    claw(m, bone, 1, "L")
    ram(m, bone, -1, "R")
    chest, hips = bone("chest"), bone("hips")
    # A guard's plates: a collar, a pauldron on either side, an apron.
    m.turn((0, 1.62, 0), (0, 1.76, 0), [(0, 0.36), (0.6, 0.31), (1, 0.21)], TRIM, chest, 24, caps=False)
    for s in (1, -1):
        m.turn((0.34 * s, 1.62, 0), (0.56 * s, 1.66, 0), [(0, 0.2), (0.5, 0.215), (0.9, 0.14), (1, 0.05)], SKIN, bone("upper_arm.L" if s > 0 else "upper_arm.R"), 18)
        m.box((0.13 * s, 0.82, 0.2), (0.22, 0.3, 0.04), SKIN, hips, turn=(-10, 8 * s, 0), edge=0.012)
        m.rivets((0.06 * s, 0.94, 0.215), (0.07 * s, 0, 0), 3, 0.012, hips)
    m.rod((0.17, 1.3, -0.33), (0.17, 1.86, -0.36), 0.055, DARK, chest, 12, TRIM)


def mender(m, bone):
    """A cylinder on eight legs, one lamp in front, two arms with a torch and tongs, a spool of wire on its back."""
    spider_legs(m, JOINTS, bone, 0.019, SKIN)
    body, back = bone("body"), bone("abdomen")
    m.turn((0, 0.37, -0.02), (0, 0.37, 0.29), [(0, 0.1), (0.15, 0.135), (0.85, 0.135), (1, 0.115)], SKIN, body, 18)
    m.turn((0, 0.37, 0.28), (0, 0.37, 0.335), [(0, 0.14), (0.7, 0.14), (1, 0.115)], TRIM, body, 18)
    m.turn((0, 0.37, 0.333), (0, 0.37, 0.345), [(0, 0.1), (1, 0.1)], EYE, body, 14)
    for s in (1, -1):
        m.ball((0.085 * s, 0.5, 0.26), 0.03, EYE, body, 8)
    m.rod((0, 0.36, -0.02), (0, 0.42, -0.14), 0.07, DARK, body, 10)
    # The spool, on its side, wire of brass between two flanges.
    m.turn((-0.13, 0.45, -0.28), (0.13, 0.45, -0.28), [(0, 0.135), (1, 0.135)], TRIM, back, 18)
    for x in (-0.15, 0.13):
        m.turn((x, 0.45, -0.28), (x + 0.02, 0.45, -0.28), [(0, 0.2), (1, 0.2)], SKIN, back, 18)
    m.turn((0, 0.6, -0.16), (0, 0.74, -0.15), [(0, 0.055), (0.7, 0.055), (1, 0.02)], DARK, back, 12)
    left, right = bone("palp.L"), bone("palp.R")
    m.rod((0.1, 0.36, 0.3), (0.12, 0.33, 0.45), 0.022, TRIM, left, 8)
    m.turn((0.12, 0.33, 0.44), (0.1, 0.26, 0.58), [(0, 0.035), (0.6, 0.026), (0.62, 0.04), (1, 0.03)], DARK, left, 10)
    m.turn((0.1, 0.262, 0.576), (0.099, 0.258, 0.584), [(0, 0.022), (1, 0.022)], EYE, left, 8)
    m.rod((-0.1, 0.36, 0.3), (-0.12, 0.3, 0.45), 0.022, TRIM, right, 8)
    for dx in (-0.03, 0.03):
        m.box((-0.12 + dx, 0.26, 0.51), (0.018, 0.035, 0.14), DARK, right, turn=(18, 9 if dx > 0 else -9, 0))


def hatch(m, _):
    """A round door in a slab of marble, a wheel on it, a lamp over it. Stands with its back to a wall."""
    m.box((0, 0.98, -0.12), (2.1, 1.96, 0.34), STONE, 0, edge=0.05)
    m.box((0, 0.1, -0.02), (2.3, 0.2, 0.6), STONE, 0, edge=0.04)
    m.turn((0, 0.98, 0.02), (0, 0.98, 0.12), [(0, 0.86), (0.6, 0.86), (1, 0.8)], DARK, 0, 32)
    m.turn((0, 0.98, 0.1), (0, 0.98, 0.2), [(0, 0.7), (0.5, 0.7), (1, 0.62)], SKIN, 0, 32)
    m.turn((0, 0.98, 0.19), (0, 0.98, 0.25), [(0, 0.34), (0.5, 0.33), (1, 0.27)], TRIM, 0, 24)
    for i in range(16):
        a = 2 * math.pi * i / 16
        m.rivets((0.78 * math.cos(a), 0.98 + 0.78 * math.sin(a), 0.125), (0, 0, 0), 1, 0.034, 0)
    # The wheel that opens it, from within too.
    for i in range(12):
        a, b = (2 * math.pi * k / 12 for k in (i, i + 1))
        at = [np.array([0.42 * math.cos(t), 0.98 + 0.42 * math.sin(t), 0.36]) for t in (a, b)]
        m.rod(*at, 0.032, TRIM, 0, 8)
        if i % 3 == 0:
            m.rod((0, 0.98, 0.34), at[0], 0.024, TRIM, 0, 8)
    m.rod((0, 0.98, 0.2), (0, 0.98, 0.42), 0.06, DARK, 0, 12)
    for y in (0.62, 1.34):
        m.box((-0.8, y, 0.17), (0.34, 0.16, 0.12), DARK, 0, edge=0.02)
        m.rod((-0.86, y - 0.13, 0.22), (-0.86, y + 0.13, 0.22), 0.05, TRIM, 0, 10)
    # Its lamp, and the tube the orders come through.
    m.box((0, 2.06, 0.02), (0.5, 0.24, 0.24), DARK, 0, front=EYE, edge=0.02)
    m.box((0, 2.2, 0.05), (0.6, 0.05, 0.34), TRIM, 0)
    m.rod((0.86, 0.3, 0.14), (0.86, 2.3, 0.14), 0.055, SKIN, 0, 12, TRIM)
    m.ball((0.86, 2.3, 0.14), 0.085, TRIM, 0)


def regent(m, bone):
    """A pump that governs: the boiler with its fire for a chest, a dome for a head, and over it the
    governor, six balls on arms that a safe pressure holds low. They stand out wide."""
    hips, chest, head = bone("hips"), bone("chest"), bone("head")
    m.turn((0, 0.68, 0), (0, 1.08, 0), [(0, 0.2), (0.3, 0.32), (0.75, 0.34), (1, 0.27)], DARK, hips, 22)
    m.turn((0, 0.9, 0), (0, 0.98, 0), [(0, 0.365), (1, 0.365)], TRIM, hips, 22)
    m.rod((-0.34, 0.8, 0), (0.34, 0.8, 0), 0.085, TRIM, hips, 12)
    for s in (1, -1):
        m.box((0.17 * s, 0.7, 0.27), (0.27, 0.4, 0.05), SKIN, hips, turn=(-9, 14 * s, 0), edge=0.015)
        m.rivets((0.08 * s, 0.86, 0.305), (0.09 * s, 0, 0), 3, 0.016, hips)
    # The boiler.
    m.turn((0, 1.06, -0.03), (0, 1.98, -0.03), [(0, 0.3), (0.08, 0.43), (0.45, 0.52), (0.8, 0.5), (0.94, 0.38), (1, 0.24)], SKIN, chest, 28)
    for y, r in ((1.17, 0.46), (1.5, 0.535), (1.8, 0.505)):
        m.turn((0, y - 0.028, -0.03), (0, y + 0.028, -0.03), [(0, r), (1, r)], TRIM, chest, 28)
        for i in range(14):
            a = 2 * math.pi * (i + 0.5) / 14
            out = np.array([math.sin(a), 0, math.cos(a)])
            m.rivets(np.array([0, y, -0.03]) + out * r, (0, 0, 0), 1, 0.017, chest, out)
    m.box((0, 1.42, 0.45), (0.5, 0.4, 0.14), DARK, chest, front=FIRE, edge=0.015)
    m.box((0, 1.645, 0.475), (0.58, 0.05, 0.18), TRIM, chest)
    m.box((0, 1.2, 0.47), (0.58, 0.05, 0.18), TRIM, chest)
    # A dial on its breast, two flues behind.
    m.turn((0, 1.77, 0.4), (0, 1.79, 0.49), [(0, 0.12), (1, 0.12)], TRIM, chest, 18)
    m.turn((0, 1.79, 0.488), (0, 1.791, 0.498), [(0, 0.09), (1, 0.09)], EYE, chest, 14)
    for s in (1, -1):
        m.rod((0.26 * s, 1.3, -0.52), (0.26 * s, 2.24, -0.55), 0.085, DARK, chest, 14, TRIM)
        m.turn((0.26 * s, 2.2, -0.55), (0.26 * s, 2.38, -0.55), [(0, 0.12), (0.6, 0.12), (1, 0.05)], SKIN, chest, 14)
        m.rod((0.26 * s, 1.34, -0.52), (0.2 * s, 1.3, -0.36), 0.08, DARK, chest, 10)
    m.gear((0, 1.5, -0.56), Z, 0.24, 0.08, 14, TRIM, chest)
    # The head, sunk between the shoulders.
    m.turn((0, 1.94, 0.06), (0, 2.02, 0.07), [(0, 0.25), (1, 0.22)], TRIM, head, 20)
    m.turn((0, 2.0, 0.07), (0, 2.3, 0.07), [(0, 0.215), (0.4, 0.22), (0.75, 0.15), (1, 0.05)], SKIN, head, 20)
    m.box((0, 2.09, 0.275), (0.27, 0.065, 0.06), DARK, head, front=EYE, edge=0.008)
    m.box((0, 2.145, 0.285), (0.33, 0.035, 0.1), TRIM, head)
    m.rod((0, 2.28, 0.07), (0, 2.66, 0.07), 0.028, TRIM, head, 10)
    m.turn((0, 2.62, 0.07), (0, 2.72, 0.07), [(0, 0.05), (0.5, 0.06), (1, 0.01)], TRIM, head, 12)
    for i in range(6):
        a = 2 * math.pi * i / 6
        d = np.array([math.sin(a), 0, math.cos(a)])
        top, ball = np.array([0, 2.6, 0.07]), np.array([0, 2.46 if i % 2 else 2.54, 0.07]) + d * 0.42
        m.rod(top, ball, 0.016, TRIM, head, 6)
        m.rod(np.array([0, 2.36, 0.07]) + d * 0.04, top + (ball - top) * 0.55, 0.011, DARK, head, 6)
        m.ball(ball, 0.068, TRIM, head, 12)

    def one(s, side):
        upper, fore = bone(f"upper_arm.{side}"), bone(f"forearm.{side}")
        m.turn((0.46 * s, 1.6, -0.02), (0.88 * s, 1.62, -0.02), [(0, 0.17), (0.3, 0.27), (0.75, 0.24), (1, 0.09)], SKIN, upper, 20)
        m.turn((0.6 * s, 1.608, -0.02), (0.65 * s, 1.611, -0.02), [(0, 0.285), (1, 0.28)], TRIM, upper, 20)
        m.rod((0.64 * s, 1.48, -0.02), (0.67 * s, 1.24, -0.02), 0.1, DARK, upper, 14)
        m.ball((0.68 * s, 1.21, -0.02), 0.135, TRIM, fore)
        m.turn((0.68 * s, 1.16, 0.0), (0.74 * s, 0.76, 0.16), [(0, 0.11), (0.12, 0.17), (0.88, 0.19), (1, 0.15)], SKIN, fore, 18)
        for t in (0.2, 0.82):
            at = np.array([(0.68 + 0.06 * t) * s, 1.16 - 0.4 * t, 0.16 * t])
            d = np.array([0.0555 * s, -0.37, 0.148])
            m.turn(at - d * 0.06, at + d * 0.06, [(0, 0.2), (1, 0.2)], TRIM, fore, 18)
        m.rod((0.74 * s, 0.77, 0.155), (0.755 * s, 0.67, 0.2), 0.09, TRIM, fore, 12)
        m.box((0.76 * s, 0.57, 0.23), (0.33, 0.24, 0.36), DARK, fore, turn=(-20, 0, 0), edge=0.045)
        thigh, shin, foot = (bone(f"{b}.{side}") for b in ("thigh", "shin", "foot"))
        m.rod((0.2 * s, 0.8, 0), (0.28 * s, 0.47, 0.07), 0.125, DARK, thigh, 14, TRIM)
        m.ball((0.28 * s, 0.46, 0.08), 0.135, TRIM, shin)
        m.turn((0.285 * s, 0.44, 0.06), (0.29 * s, 0.1, 0.05), [(0, 0.12), (0.2, 0.16), (0.9, 0.19), (1, 0.17)], SKIN, shin, 16)
        m.box((0.3 * s, 0.075, 0.1), (0.4, 0.15, 0.54), DARK, foot, edge=0.035)
        m.rivets((0.19 * s, 0.155, 0.28), (0.11 * s, 0, 0), 3, 0.02, foot, (0, 1, 0))

    mirrored("LR", one)


# --- what stands about: each on y = 0, looking toward +Z ----------------------------------------


def cylinder(m, _):
    """The house of a great piston on its block of marble. What moves in it, the game hangs there."""
    m.box((0, 0.6, 0), (3.4, 1.2, 3.4), STONE, 0, edge=0.06, taper=0.95)
    m.box((0, 0.14, 0), (3.8, 0.28, 3.8), STONE, 0, edge=0.05)
    m.box((0, 1.24, 0), (3.5, 0.2, 3.5), STONE, 0, edge=0.05)
    m.turn((0, 1.32, 0), (0, 4.0, 0), [(0, 1.38), (0.05, 1.38), (0.06, 1.2), (0.93, 1.2), (0.94, 1.36), (1, 1.36)], SKIN, 0, 36)
    for y in (2.1, 3.1):
        m.turn((0, y - 0.06, 0), (0, y + 0.06, 0), [(0, 1.27), (1, 1.27)], TRIM, 0, 36)
    for i in range(20):
        a = 2 * math.pi * i / 20
        m.rivets((1.28 * math.sin(a), 4.0, 1.28 * math.cos(a)), (0, 0, 0), 1, 0.06, 0, (0, 1, 0))
    m.turn((0, 3.98, 0), (0, 4.3, 0), [(0, 0.6), (0.3, 0.6), (0.4, 0.5), (1, 0.44)], TRIM, 0, 24)
    # The valve chest in front, lit from within, a pipe up either flank.
    m.box((0, 2.35, 1.3), (0.95, 1.5, 0.5), DARK, 0, front=EYE, edge=0.04)
    m.box((0, 3.16, 1.32), (1.1, 0.12, 0.66), TRIM, 0)
    m.box((0, 1.56, 1.32), (1.1, 0.12, 0.66), TRIM, 0)
    for s in (1, -1):
        m.rod((1.5 * s, 1.3, 0.3), (1.5 * s, 3.5, 0.3), 0.16, DARK, 0, 14, TRIM)
        m.rod((1.5 * s, 3.5, 0.3), (1.05 * s, 3.75, 0.2), 0.15, DARK, 0, 14)
        m.ball((1.5 * s, 3.5, 0.3), 0.21, TRIM, 0)


def railing(m, _):
    """Two metres of handrail."""
    for x in (-0.94, 0.94):
        m.turn((x, 0, 0), (x, 1.12, 0), [(0, 0.09), (0.05, 0.09), (0.07, 0.035), (0.9, 0.035), (0.93, 0.06), (1, 0.03)], DARK, 0, 10)
    for y, r in ((1.04, 0.032), (0.56, 0.022)):
        m.rod((-1.0, y, 0), (1.0, y, 0), r, TRIM, 0, 8)


def valve_stand(m, _):
    """A plinth with a hand wheel and two dials: somebody was meant to stand here and watch."""
    m.box((0, 0.42, 0), (1.3, 0.84, 0.8), STONE, 0, edge=0.05, taper=0.94)
    m.box((0, 0.88, 0), (1.4, 0.1, 0.9), STONE, 0, edge=0.03)
    m.rod((0, 0.9, 0), (0, 1.35, 0.06), 0.09, SKIN, 0, 12, TRIM)
    for i in range(12):
        a, b = (2 * math.pi * k / 12 for k in (i, i + 1))
        at = [np.array([0.36 * math.cos(t), 1.4 + 0.1 * math.sin(t), 0.1 + 0.34 * math.sin(t)]) for t in (a, b)]
        m.rod(*at, 0.026, TRIM, 0, 8)
        if i % 3 == 0:
            m.rod((0, 1.38, 0.08), at[0], 0.02, TRIM, 0, 6)
    for s in (1, -1):
        m.rod((0.5 * s, 0.9, -0.15), (0.5 * s, 1.5, -0.15), 0.04, DARK, 0, 8)
        m.turn((0.5 * s, 1.6, -0.2), (0.5 * s, 1.6, -0.06), [(0, 0.15), (1, 0.15)], TRIM, 0, 18)
        m.turn((0.5 * s, 1.6, -0.062), (0.5 * s, 1.6, -0.05), [(0, 0.115), (1, 0.115)], EYE, 0, 14)


def lamp(m, _):
    """A standing lamp of the heart: a cage of bronze round a teal glass."""
    m.box((0, 0.16, 0), (0.56, 0.32, 0.56), STONE, 0, edge=0.04)
    m.turn((0, 0.3, 0), (0, 2.1, 0), [(0, 0.12), (0.06, 0.06), (0.92, 0.045), (1, 0.12)], SKIN, 0, 12)
    m.turn((0, 2.1, 0), (0, 2.5, 0), [(0, 0.09), (0.2, 0.13), (0.8, 0.13), (1, 0.09)], EYE, 0, 14)
    m.turn((0, 2.48, 0), (0, 2.66, 0), [(0, 0.19), (0.3, 0.17), (1, 0.02)], SKIN, 0, 14)
    for i in range(6):
        a = 2 * math.pi * i / 6
        m.rod((0.155 * math.cos(a), 2.1, 0.155 * math.sin(a)), (0.155 * math.cos(a), 2.5, 0.155 * math.sin(a)), 0.014, TRIM, 0, 6)


def main_pipe(m, _):
    """Six metres of main along a wall, two pipes over each other, a valve on the lower one."""
    for y, z, r, p in ((0.62, 0.42, 0.36, SKIN), (1.62, 0.3, 0.24, DARK)):
        m.rod((-3, y, z), (3, y, z), r, p, 0, 20)
        for x in (-2.8, -0.95, 0.95, 2.8):
            m.turn((x - 0.07, y, z), (x + 0.07, y, z), [(0, r * 1.2), (1, r * 1.2)], TRIM, 0, 20)
    for x in (-1.9, 1.9):
        m.box((x, 0.2, 0.42), (0.36, 0.4, 0.8), STONE, 0, edge=0.04)
        m.box((x, 1.0, 0.18), (0.14, 1.2, 0.2), DARK, 0)
    m.rod((0, 0.62, 0.7), (0, 0.62, 1.0), 0.07, TRIM, 0, 10)
    for i in range(10):
        a, b = (2 * math.pi * k / 10 for k in (i, i + 1))
        at = [np.array([0.3 * math.cos(t), 0.62 + 0.3 * math.sin(t), 0.98]) for t in (a, b)]
        m.rod(*at, 0.026, TRIM, 0, 8)
        if i % 5 == 0:
            m.rod((0, 0.62, 0.98), at[0], 0.02, TRIM, 0, 6)


def main():
    machine("creature_heart_warden", "creature_sun_guard", warden, 21, 2.6, KINDS)
    machine("creature_heart_mender", "creature_forest_spider", mender, 23, 3.4, KINDS)
    machine("creature_pressure_regent", "creature_earth_elemental", regent, 25, 2.8, KINDS)
    still("creature_mend_hatch", hatch, 27, 2.6, HERE, as_thing=True, kinds=KINDS)
    out = HERE.parent / "props/heart"
    out.mkdir(exist_ok=True)
    still("warden_cold", warden, 21, 0, out, kinds=KINDS)
    for i, (build, glows) in enumerate(((cylinder, 1.8), (railing, 0), (valve_stand, 2.0), (lamp, 4.0), (main_pipe, 0))):
        still(build.__name__, build, 200 + i, glows, out, kinds=KINDS)


if __name__ == "__main__":
    main()

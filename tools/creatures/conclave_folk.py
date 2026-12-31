"""Makes the dead of the Vault of the Pale Conclave (needs numpy).

    python3 tools/creatures/conclave_folk.py

Both are the risen skeleton of crypt_folk.py without its sword and shield: the academy's proctor
(creature_risen_proctor.glb) in a scholar's flat cap and a short gown, with the long hook he put lamps out
with and a lantern; the lector (creature_risen_lector.glb), the ritualist, in a violet cowl and a stole with
the twelve hours, with an open book and a rod that ends in a crescent. Prints where the lights are.
"""
import math

import numpy as np

import crypt_folk
import risen_miner as folk
from forge_folk import box

folk.LOOKS |= {"gown": ([0.02, 0.05, 0.075], 0, 0.95), "violet": ([0.06, 0.035, 0.16], 0, 0.95), "stole": ([0.34, 0.31, 0.24], 0, 0.9),
               "silver": ([0.36, 0.38, 0.42], 0.85, 0.35), "page": ([0.5, 0.44, 0.31], 0, 0.9), "pane": ([0.2, 0.62, 0.72], 0, 0.3)}
folk.GLOWS |= {"pane": [0.35, 1.5, 1.8]}
X, Y, Z = np.eye(3)
LIGHTS = {}


def gown(p, look):
    """An academic gown: over the shoulders, open in front, torn off at the knee."""
    arc = [math.radians(-150 + 300 * k / 14) for k in range(15)]
    round_ = lambda y, w, d: [np.array([math.sin(t + math.pi) * w, y, math.cos(t + math.pi) * d - 0.02]) for t in arc]
    crypt_folk.sheet(p, look, [
        ("chest", round_(1.5, 0.15, 0.13)), ("chest", round_(1.42, 0.27, 0.18)), ("chest", round_(1.2, 0.28, 0.2)),
        ("hips", round_(1.0, 0.27, 0.21)), ("hips", round_(0.82, 0.3, 0.24)),
        ("hips", [v - Y * (0.07 * (k % 2) + 0.05 * (k % 3)) for k, v in enumerate(round_(0.62, 0.34, 0.29))]),
    ])


def flat_cap(p, crown):
    """The scholar's square cap, with a tassel."""
    p.rod("gown", "head", crown - Y * 0.1, crown + Y * 0.005, 0.128, 0.115, 14)
    turn = math.radians(38)
    a, b = np.array([math.cos(turn), 0, math.sin(turn)]), np.array([-math.sin(turn), 0, math.cos(turn)])
    tip = np.array([0, 0.99, 0.12])
    box(p, "gown", "head", crown + Y * 0.02, (a, tip / np.linalg.norm(tip), np.cross(a, tip / np.linalg.norm(tip))), (0.17, 0.008, 0.17))
    p.rod("silver", "head", crown + Y * 0.026, crown + Y * 0.045, 0.014, 0.01, 8)
    edge = crown + a * 0.17 + Y * 0.02
    p.rod("silver", "head", crown + Y * 0.036, edge, 0.005, 0.005, 5)
    p.rod("silver", "head", edge, edge - Y * 0.13, 0.006, 0.014, 6)


def proctor(p, body):
    hand, axis, crown = body["hand"], body["axis"], body["crown"]
    flat_cap(p, crown)
    gown(p, "gown")
    top = hand + axis * 0.86
    p.rod("haft", "sword", hand - axis * 0.62, top, 0.016, 0.018)
    p.rod("silver", "sword", top - axis * 0.03, top + axis * 0.07, 0.026, 0.022, 10)
    p.rod("silver", "sword", top + axis * 0.07, top + axis * 0.21, 0.017, 0.004, 8)
    side = np.cross(axis, X)
    side /= np.linalg.norm(side)
    ring = [top + axis * (0.05 + 0.1 * math.sin(t)) + side * (0.1 - 0.1 * math.cos(t)) for t in (math.radians(-10 + 24 * k) for k in range(10))]
    for k, (u, v) in enumerate(zip(ring, ring[1:])):
        p.rod("silver", "sword", u, v, 0.016 - 0.0012 * k, 0.0148 - 0.0012 * k, 7)


def lantern(p, grip):
    """A proctor's lantern by its ring, with panes the colour of the drowned lamps."""
    grip = np.array(grip, float)
    ring = [grip + [0, -0.045 + 0.05 * math.cos(t), 0.05 * math.sin(t)] for t in (math.tau * k / 10 for k in range(10))]
    for k in range(10):
        p.rod("silver", "hand.L", ring[k], ring[(k + 1) % 10], 0.006, 0.006, 5)
    p.rod("silver", "hand.L", grip - Y * 0.16, grip - Y * 0.09, 0.1, 0.02, 6)
    p.rod("pane", "hand.L", grip - Y * 0.34, grip - Y * 0.16, 0.066, 0.074, 6)
    p.rod("silver", "hand.L", grip - Y * 0.37, grip - Y * 0.34, 0.095, 0.09, 6)
    for k in range(6):
        t = math.tau * (k + 0.5) / 6
        q = np.array([math.cos(t), 0, math.sin(t)]) * 0.08
        p.rod("silver", "hand.L", grip + q - Y * 0.35, grip + q - Y * 0.15, 0.006, 0.006, 5)
    LIGHTS["proctor"] = ("hand.L", grip - Y * 0.25)


def lector(p, body):
    hand, axis = body["hand"], body["axis"]
    crypt_folk.cowl(p, body["crown"], "violet")
    folk.apron(p, "violet")
    for x in (-0.075, 0.075):
        box(p, "stole", "chest", [x, 1.22, 0.178], (X, Y, Z), (0.034, 0.17, 0.007))
        box(p, "stole", "hips", [x, 0.94, 0.17], (X, Y, Z), (0.036, 0.12, 0.007))
    top = hand + axis * 0.62
    p.rod("haft", "sword", hand - axis * 0.5, top, 0.014, 0.016)
    p.rod("silver", "sword", top - axis * 0.02, top + axis * 0.05, 0.022, 0.03, 10)
    side = np.cross(axis, X)
    side /= np.linalg.norm(side)
    middle = top + axis * 0.16
    moon = [middle + axis * (-0.11 * math.cos(t)) + side * (0.11 * math.sin(t)) for t in (math.radians(-128 + 23.3 * k) for k in range(12))]
    for k, (u, v) in enumerate(zip(moon, moon[1:])):
        thick = lambda i: 0.004 + 0.018 * math.sin(math.pi * i / 11)
        p.rod("silver", "sword", u, v, thick(k), thick(k + 1), 7)
    p.rod("pane", "sword", middle - axis * 0.03, middle + axis * 0.03, 0.028, 0.028, 8)
    LIGHTS["lector"] = ("sword", middle)


def book(p, grip):
    """An open book on the left hand, with its pages up."""
    grip = np.array(grip, float) + [0, 0.045, 0.05]
    for s in (-1, 1):
        lean = math.radians(16) * s
        along = np.array([math.cos(lean), math.sin(lean) * s * s, 0])
        up = np.cross(Z, along)
        mid = grip + along * s * 0.115 + [0, 0.02, 0]
        box(p, "gown", "hand.L", mid, (along, up, np.cross(along, up)), (0.115, 0.008, 0.16))
        box(p, "page", "hand.L", mid + up * 0.02, (along, up, np.cross(along, up)), (0.105, 0.014, 0.148))


proctor.holds = lantern
lector.holds = book

if __name__ == "__main__":
    folk.make("creature_risen_proctor", proctor, crypt_folk.BASE)
    folk.make("creature_risen_lector", lector, crypt_folk.BASE)
    for who, (bone, at) in LIGHTS.items():
        print(who, "light in", bone, [round(float(x), 3) for x in crypt_folk.in_bone(bone, at)])

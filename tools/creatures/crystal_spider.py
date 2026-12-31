#!/usr/bin/env python3
"""The crystal spider: a cave spider so old that quartz has grown out of its back.

    python3 tools/creatures/crystal_spider.py

Reads creature_forest_spider.glb and sets six-sided crystals on it, in clusters on the abdomen, a few on the
body and one behind each knee. Each hangs on one bone, so every clip carries it. Writes
creature_crystal_spider.glb in game/assets/creatures. Needs numpy and Pillow, no Blender."""
import math

import numpy as np

import thing_body
from cap_folk import Flesh, attach, jpeg, noise
from crowned_rat import HERE, read, rows

SIZE = 256


def paint(seed):
    """A face of quartz from foot (below) to tip (above), and what of it glows."""
    rng = np.random.default_rng(seed)
    v, u = np.mgrid[0:SIZE, 0:SIZE] / (SIZE - 1)
    up = 1 - v
    cloud = noise(rng, 7, SIZE) * 0.7 + noise(rng, 23, SIZE) * 0.4
    # Growth lines run across a face, cracks run through it, the edges catch the light.
    lines = 0.05 * np.sin(up * 90 + 3 * noise(rng, 5, SIZE))
    crack = np.clip(1 - np.abs(np.sin(u * 5 + up * 7 + 9 * noise(rng, 6, SIZE))) / 0.05, 0, 1) * 0.3
    edge = np.clip((np.abs(u - 0.5) - 0.44) / 0.06, 0, 1)
    light = np.clip(0.34 + 0.6 * up ** 0.8 + cloud * 0.5 + lines + crack + 0.3 * edge, 0, 1.1)[..., None]
    deep, pale = np.array([52.0, 74, 120]), np.array([226.0, 244, 255])
    skin = deep * (1 - light) + pale * light
    glow = np.array([90.0, 190, 255]) * np.clip(0.16 + 0.5 * up ** 2 + crack + cloud * 0.4, 0, 1)[..., None]
    return jpeg(skin), jpeg(glow)


def crystal(flesh, rng, foot, along, long, thick, bone):
    """Six flat faces and a point set a little off the middle; every face has corners of its own."""
    along = along / np.linalg.norm(along)
    x = np.cross(along, [0.3, 0.1, 1.0])
    x /= np.linalg.norm(x)
    z = np.cross(along, x)
    turn, tip = rng.random() * 6, foot + along * long + (x * rng.uniform(-0.4, 0.4) + z * rng.uniform(-0.4, 0.4)) * thick
    wide = rng.uniform(0.75, 1.2, 6) * thick
    a = turn + np.arange(6) * math.pi / 3
    side = [x * math.cos(t) * w + z * math.sin(t) * w for t, w in zip(a, wide)]
    shoulder = rng.uniform(0.6, 0.82, 6) * long
    for i in range(6):
        k = (i + 1) % 6
        low, mid = [foot + side[n] * 0.8 for n in (i, k)], [foot + side[n] + along * shoulder[n] for n in (i, k)]
        for lower, upper, y in ((low, mid, (0.98, 0.35)), (mid, [tip, tip], (0.35, 0.02))):
            uv = np.array([[[0.02, y[0]], [0.98, y[0]]], [[0.02, y[1]], [0.98, y[1]]]])
            flesh.grid(np.array([lower, upper]), uv, bone, flip=True)


def main():
    doc, blob = read(HERE / "creature_forest_spider.glb")
    at = doc["meshes"][0]["primitives"][0]["attributes"]
    skin, normal = rows(doc, blob, at["POSITION"]), rows(doc, blob, at["NORMAL"])
    joints, weights = rows(doc, blob, at["JOINTS_0"]), rows(doc, blob, at["WEIGHTS_0"])
    owner = joints[np.arange(len(joints)), weights.argmax(1)]
    names = [doc["nodes"][j]["name"] for j in doc["skins"][0]["joints"]]
    rng, flesh = np.random.default_rng(17), Flesh()

    def cluster(on, near, n, long, thick, spread):
        """`n` crystals out of the skin of `on` round the point `near`, the longest in the middle."""
        bone = names.index(on)
        mine = np.flatnonzero(owner == bone)
        gap = np.linalg.norm(skin[mine] - np.array(near), axis=1)
        heart = mine[gap.argmin()]
        out = normal[heart] + np.array([0, 0.5, 0])
        out = out / np.linalg.norm(out)
        round_it = mine[(np.linalg.norm(skin[mine] - skin[heart], axis=1) < spread) & (normal[mine] @ normal[heart] > 0.3)]
        for i in range(n):
            k = heart if i == 0 else rng.choice(round_it)
            away = (skin[k] - skin[heart]) / spread
            size = (1 - 0.55 * np.linalg.norm(away)) * rng.uniform(0.7, 1.0) if i else 1.0
            crystal(flesh, rng, skin[k] - out * thick * 1.2, out + away * 0.9 + rng.normal(0, 0.08, 3), long * size, thick * (0.55 + 0.45 * size), bone)

    cluster("abdomen", (0.02, 0.7, -0.26), 13, 0.36, 0.05, 0.15)
    cluster("abdomen", (-0.13, 0.62, -0.38), 8, 0.22, 0.036, 0.1)
    cluster("abdomen", (0.15, 0.6, -0.16), 8, 0.24, 0.036, 0.1)
    cluster("abdomen", (0.05, 0.5, -0.52), 7, 0.18, 0.03, 0.1)
    cluster("body", (0.0, 0.6, 0.12), 6, 0.13, 0.024, 0.09)
    for leg in "1234":
        for s in "LR":
            bone = names.index(f"tibia{leg}.{s}")
            mine = skin[owner == bone]
            knee = mine[mine[:, 1].argmax()]
            cluster(f"tibia{leg}.{s}", knee, 3, 0.12, 0.018, 0.04)
    n = attach(doc, blob, flesh, paint(3), True, 0.7)
    doc["materials"][-1]["name"] = "quartz"
    doc["materials"][-1]["pbrMetallicRoughness"]["roughnessFactor"] = 0.16
    thing_body.write(HERE / "creature_crystal_spider.glb", doc, blob)
    print(f"creature_crystal_spider: {n} triangles of quartz")


if __name__ == "__main__":
    main()

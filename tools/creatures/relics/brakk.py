"""Brakk. A high woolly shoulder, split crown, swept tusks and the Winter Herd torc."""

from math import cos, pi, sin
from random import Random

from recipe import Model, bone, clip, finish, key, pose, stride, turn


def pelt(base, light, dark):
    return finish(
        base,
        0.86,
        layers=[
            dict(mottle=dict(color=light, scale=3.5, stretch=[1, 1, 2.8], coverage=0.36)),
            dict(mottle=dict(color=dark, scale=23, stretch=[1, 1, 7], contrast=4, coverage=0.43, relief=-0.005)),
        ],
    )


def round_profile(rings, passes=2):
    """Chaikin subdivision keeps radii positive, centreline monotone and tips sharp."""
    for _ in range(passes):
        smooth = [rings[0]]
        for a, b in zip(rings, rings[1:]):
            smooth.extend([[x + w * (y - x) for x, y in zip(a, b)] for w in (0.25, 0.75)])
        smooth.append(rings[-1])
        rings = smooth
    return rings


def coat(m):
    # Main trunk of the chest and the high hump between the shoulder blades.
    m.loft(
        "ochre",
        "spine",
        [
            [1.01, 0.42, 0.24, -0.1],
            [1.17, 1.12, 0.66],
            [1.52, 1.51, 0.84, 0.04],
            [2.05, 1.6, 0.89, 0.04],
            [2.4, 1.52, 0.87, 0.01],
            [2.67, 1.27, 0.73, -0.13],
            [2.91, 0.94, 0.61, -0.34],
            [3.15, 0.55, 0.4, -0.74],
            [3.26, 0.26, 0.22, -0.8],
            [3.28, 0, 0, -0.81],
        ],
        26,
    )
    rng = Random(23)
    for count, z, drop, spread, length in [
        (47, 1.68, 0.68, 0.82, 1.38),
        (41, 2.16, 0.63, 0.89, 1.55),
        (29, 2.61, 0.5, 0.76, 1.32),
    ]:
        for i in range(count):
            angle = 2 * pi * (i + rng.uniform(-0.31, 0.31)) / count + z
            x, y = sin(angle) * spread, cos(angle) * length
            root = z + rng.uniform(-0.16, 0.14)
            fringe = root - drop * rng.uniform(0.84, 1.37)
            flow = rng.uniform(-0.02, 0.16)
            m.loft(
                rng.choice(["ochre", "ochre", "mane"]),
                "spine",
                [
                    [fringe, 0, 0, y * 1.04 + flow, x * 1.06],
                    [root - 0.23, 0.125, 0.094, y + flow * 0.4, x * 1.02],
                    [root - 0.058, 0.139, 0.097, y * 0.96, x * 0.97],
                    [root + 0.083, 0.115, 0.072, y * 0.857, x * 0.89],
                    [root + 0.214, 0, 0, y * 0.63, x * 0.61],
                ],
                7,
            )
    m.rod("mane", "tail", [0, 1.4, 2.31], [0, 1.84, 1.04], 0.109, 0.055)
    m.loft("hide", "tail", [[0.69, 0, 0, 1.99], [1.0, 0.11, 0.13, 1.84], [1.12, 0.055, 0.05, 1.81]])


def face(m):
    m.loft(
        "ochre",
        "head",
        [
            [1.54, 0.26, 0.29, -1.87],
            [1.78, 0.44, 0.44, -1.85],
            [2.25, 0.66, 0.64, -1.7],
            [2.72, 0.68, 0.68, -1.58],
            [3.08, 0.53, 0.52, -1.55],
            [3.32, 0.3, 0.32, -1.55],
            [3.38, 0, 0, -1.54],
        ],
        20,
    )
    rng = Random(31)
    for i in range(-8, 9):
        x = i * 0.061
        z = rng.uniform(2.51, 2.77) - abs(x) * 0.21
        y = -2.302 + x * x * 0.91
        m.loft(
            rng.choice(["ochre", "mane"]),
            "head",
            [
                [z, 0, 0, y, x * 1.13],
                [z + 0.18, 0.071, 0.082, y + 0.062, x],
                [3.018, 0.126, 0.069, y + 0.268, x * 0.95],
                [3.211, 0, 0, -1.62, x * 0.67],
            ],
            7,
        )
    # Segmented prehensile trunk, turned up clear of the ground.
    m.loft(
        "hide",
        ["head", "trunk", "curl"],
        round_profile(
            [
                [0.21, 0.085, 0.087, -2.72],
                [0.3, 0.235, 0.142, -2.67],
                [0.43, 0.225, 0.154, -2.57],
                [0.67, 0.17, 0.15, -2.48],
                [0.94, 0.173, 0.16, -2.46],
                [1.22, 0.185, 0.19, -2.44],
                [1.51, 0.208, 0.215, -2.4],
                [1.85, 0.253, 0.259, -2.26],
                [2.14, 0.28, 0.31, -2.19],
                [2.53, 0.22, 0.34, -2.14],
                [2.74, 0.11, 0.216, -2.06],
                [2.83, 0, 0, -2.0],
            ],
            1,
        ),
        16,
    )
    m.loft(
        "hide",
        "curl",
        round_profile(
            [
                [0.26, 0.089, 0.08, -2.84],
                [0.39, 0.142, 0.135, -2.86],
                [0.48, 0.127, 0.12, -2.94],
                [0.59, 0.092, 0.106, -3.03],
            ],
            1,
        ),
        12,
    )
    m.oval("mane", "curl", [0, -3.03, 0.59], [0.082, 0.075, 0.016])
    for s, side in [(1, ".L"), (-1, ".R")]:
        m.oval("mane", "ear" + side, [0.64 * s, -1.48, 2.39], [0.39, 0.16, 0.562], 16, rotate=[10, 7 * s, 42 * s])
        m.oval("hide", "head", [0.393 * s, -2.09, 2.24], [0.187, 0.146, 0.122])
        m.oval("amber", "head", [0.472 * s, -2.197, 2.244], [0.056, 0.044, 0.036])
        m.oval("mane", "head", [0.489 * s, -2.235, 2.246], [0.031, 0.024, 0.031])
        m.oval("ochre", "head", [0.43 * s, -2.167, 2.345], [0.207, 0.115, 0.085], rotate=[0, -21 * s, 20 * s])
        # Tusk profile runs from the socket forward, scooping out and then in.
        m.loft(
            "ivory",
            "head",
            round_profile(
                [
                    [1.78, 0.17, 0.15, 1.92, 0.308 * s],
                    [2.14, 0.178, 0.166, 1.79, 0.344 * s],
                    [2.52, 0.162, 0.154, 1.49, 0.49 * s],
                    [2.91, 0.145, 0.131, 1.21, 0.703 * s],
                    [3.26, 0.123, 0.104, 1.16, 0.816 * s],
                    [3.5, 0.102, 0.084, 1.3, 0.82 * s],
                    [3.67, 0.091, 0.064, 1.58, 0.77 * s],
                    [3.81, 0.066, 0.038, 1.93, 0.652 * s],
                    [3.84, 0, 0, 2.26, 0.48 * s],
                ]
            ),
            16,
            rotate=[90, 0, 0],
        )
        m.rod("torc", "head", [0.36 * s, -2.14, 1.78], [0.414 * s, -2.29, 1.665], 0.202, 0.192)
        m.ring("torc", "ear" + side, [0.79 * s, -1.4, 1.91], 0.127, 0.023, "y")
    m.ring("torc", "head", [0, -1.855, 1.91], 0.57, 0.05, scale=[1.0, 0.92, 1])


def feet(m):
    for name, y in [("fore", -0.92), ("hind", 0.92)]:
        x = 0.5
        m.bones[name + ".L"] = bone("spine", [x, y, 1.97], [x, y, 1.11])
        m.bones[name + "_shin.L"] = bone(name + ".L", [x, y, 1.11], [x, y, 0.28])
        m.bones[name + "_foot.L"] = bone(name + "_shin.L", [x, y, 0.28], [x, y - 0.26, 0.19])
        for s, side in [(1, ".L"), (-1, ".R")]:
            leg, shin, foot = (name + k + side for k in ("", "_shin", "_foot"))
            m.loft(
                "ochre",
                [leg, shin],
                [
                    [0.23, 0.216, 0.197],
                    [0.48, 0.24, 0.225],
                    [0.86, 0.263, 0.241],
                    [1.1, 0.29, 0.263],
                    [1.32, 0.336, 0.283],
                    [1.67, 0.45, 0.35],
                    [2.07, 0.42, 0.36],
                    [2.53, 0.34, 0.28],
                    [2.75, 0, 0],
                ],
                14,
                at=[x * s, y, 0],
            )
            m.loft(
                "hide",
                foot,
                [[0, 0.281, 0.234], [0.11, 0.295, 0.244], [0.231, 0.257, 0.219], [0.38, 0.216, 0.195]],
                at=[x * s, y - 0.04, 0],
            )
            for i in [-1, 0, 1]:
                m.oval("ivory", foot, [x * s + i * 0.119, y - 0.299 + i * i * 0.044, 0.079], [0.07, 0.04, 0.069], 8)


def animate(m):
    m.clips["Idle"] = clip(
        4,
        turn("head", roll=3),
        turn("ear.*", yaw=16, cycles=3),
        turn("trunk", roll=9),
        turn("curl", pitch=13, cycles=2),
        turn("tail", roll=18, cycles=2),
    )
    for name, secs, travel, h, duty in [("Walk", 1.6, 2.2, 0.61, 0.62), ("Run", 1, 3.8, 0.83, 0.46)]:
        legs = {"fore": (1.97, 1.11, 0.28, 0.25 if name == "Walk" else 0.32), "hind": (1.97, 1.11, 0.28, 0)}
        m.clips[name] = clip(
            secs,
            stride(legs, travel, h, duty),
            turn("head", pitch=3, cycles=2),
            turn("tail", roll=20),
            turn("ear.*", yaw=14, cycles=2),
            turn("trunk", pitch=5, cycles=2),
            turn("curl", roll=17),
            turn("trunk", roll=8, phase=0.22),
        )
    m.clips["Attack"] = clip(
        1.2,
        pose(
            key(0),
            key(0.2, dict(head=dict(pitch=-9))),
            key(0.45, dict(head=dict(pitch=28, yaw=12), trunk=dict(pitch=16), curl=dict(pitch=26))),
            key(0.58, dict(head=dict(pitch=19, yaw=-10), trunk=dict(pitch=8))),
            key(1),
        ),
        loop=False,
    )
    m.clips["Death"] = clip(
        2,
        pose(
            key(0),
            key(0.3, dict(head=dict(pitch=11))),
            key(0.73, {"spine": dict(roll=54), "head": dict(yaw=6)}, [0, 0, -0.34]),
            key(0.94, {"spine": dict(roll=88), "head": dict(yaw=9)}, [0, 0, -1.01]),
            key(1, {"spine": dict(roll=84), "head": dict(yaw=6)}, [0, 0, -0.98]),
        ),
        loop=False,
    )


def brakk():
    m = Model(
        "tusk_mother_brakk",
        {
            "ochre": pelt([0.215, 0.096, 0.045], [0.34, 0.169, 0.071], [0.067, 0.026, 0.014]),
            "mane": pelt([0.074, 0.039, 0.022], [0.19, 0.081, 0.043], [0.016, 0.008, 0.004]),
            "hide": finish(
                [0.11, 0.066, 0.048],
                0.71,
                layers=[
                    dict(grain=dict(color=[0.036, 0.025, 0.02], spacing=0.047, axis="z", warp=0.8, relief=-0.006))
                ],
            ),
            "torc": finish([0.67, 0.33, 0.083], 0.35, 0.82),
            "ivory": finish(
                [0.78, 0.61, 0.362],
                0.46,
                layers=[dict(mottle=dict(color=[0.46, 0.28, 0.14], scale=11, amount=0.6))],
            ),
            "amber": finish([1, 0.57, 0.047], 0.14),
        },
    )
    m.bones.update(
        spine=bone(None, [0, 0, 2], [0, -1, 2.4]),
        head=bone("spine", [0, -1.27, 2.41], [0, -2.14, 2.1]),
        trunk=bone("head", [0, -2.27, 1.79], [0, -2.46, 0.94]),
        curl=bone("trunk", [0, -2.46, 0.94], [0, -2.82, 0.29]),
        tail=bone("spine", [0, 1.4, 2.31], [0, 1.84, 1.04]),
    )
    m.bones["ear.L"] = bone("head", [0.49, -1.59, 2.69], [0.69, -1.39, 1.93])
    coat(m)
    face(m)
    feet(m)
    animate(m)
    return m

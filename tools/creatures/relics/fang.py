"""Shattered Fang. The same segmented crest and funerary bronze on two body plans."""

from math import cos, pi, sin

from recipe import Model, bone, clip, finish, key, pose, stride, turn


def temple(name, skin, accent):
    return Model(
        name,
        {
            "scales": finish(
                skin,
                0.48,
                layers=[
                    dict(mottle=dict(color=accent, scale=12, coverage=0.33, contrast=3, amount=0.58)),
                    dict(
                        cells=dict(color=[0.013, 0.028, 0.017], size=0.05, width=0.006, relief=-0.002, amount=0.7)
                    ),
                ],
            ),
            "throat": finish(
                accent,
                0.5,
                layers=[dict(grain=dict(color=skin, spacing=0.044, axis="z", warp=0.18, relief=-0.002))],
            ),
            "solar": finish(
                [0.72, 0.38, 0.09],
                0.33,
                0.77,
                layers=[dict(mottle=dict(color=[0.27, 0.125, 0.043], scale=21, coverage=0.27))],
            ),
            "jade": finish(
                [0.037, 0.134, 0.112],
                0.33,
                0.48,
                layers=[dict(mottle=dict(color=[0.03, 0.28, 0.18], scale=9, coverage=0.47))],
            ),
            "obsidian": finish([0.019, 0.015, 0.025], 0.29, 0.33),
            "ivory": finish([0.92, 0.74, 0.43], 0.4),
            "ember": finish([1, 0.393, 0.019], 0.18),
        },
    )


def torso(m):
    m.bones["chest"] = bone("hips", [0, 0, 1.08], [0, 0, 1.57])
    m.bones["head"] = bone("chest", [0, -0.045, 1.62], [0, -0.18, 1.89])
    m.loft(
        "scales",
        ["hips", "chest"],
        [
            [0.88, 0.126, 0.163],
            [1, 0.124, 0.184],
            [1.15, 0.103, 0.127],
            [1.28, 0.116, 0.148],
            [1.44, 0.152, 0.206],
            [1.52, 0.144, 0.244],
            [1.59, 0.094, 0.18],
            [1.66, 0.08, 0.094],
        ],
        16,
    )
    m.loft(
        "throat",
        ["hips", "chest"],
        [[0.967, 0.061, 0.084, -0.077], [1.16, 0.045, 0.086, -0.072], [1.42, 0.09, 0.133, -0.071]],
    )
    for z, steel, width in [(1.025, "solar", 0.197), (1.071, "jade", 0.181), (1.12, "solar", 0.167)]:
        m.loft(steel, "hips", [[z - 0.021, width * 0.77, width], [z + 0.024, width * 0.74, width - 0.005]], 16)
    # A segmented pectoral above the cutaway belly.
    for i in range(4):
        z = 1.269 + i * 0.064
        w = 0.171 + i * 0.024
        m.loft(
            "jade",
            "chest",
            [
                [z - 0.012, 0.116 + i * 0.013, w - 0.013],
                [z + 0.028, 0.136 + i * 0.011, w],
                [z + 0.089, 0.134 + i * 0.008, w + 0.018],
            ],
            14,
            2.45,
        )
        for s in (-1, 1):
            m.rod(
                "solar",
                "chest",
                [0, -0.146 - i * 0.011, z + 0.018],
                [s * w * 0.86, -0.091, z + 0.057],
                0.012,
                0.008,
                7,
            )
    m.loft("solar", "chest", [[1.521, 0.178, 0.255], [1.584, 0.142, 0.233], [1.64, 0.108, 0.122]], 16)
    m.oval("solar", "chest", [0, -0.174, 1.457], [0.065, 0.032, 0.099], 8)
    m.oval("ember", "chest", [0, -0.197, 1.457], [0.046, 0.021, 0.079], 8)
    for s in (-1, 1):
        m.loft(
            "jade",
            "hips",
            [
                [0.671, 0, 0, -0.142, 0.149 * s],
                [0.791, 0.022, 0.066, -0.129, 0.116 * s],
                [1.088, 0.039, 0.071, -0.102, 0.109 * s],
            ],
            8,
        )
        m.rod("solar", "hips", [0.149 * s, -0.142, 0.68], [0.095 * s, -0.15, 1.07], 0.007, 0.01, 7)


def jaws(m):
    # Recessed mouth, flared cheek shields and a heavy overhanging brow.
    m.loft(
        "scales",
        "head",
        [
            [1.54, 0.06, 0.076],
            [1.68, 0.112, 0.129, -0.052],
            [1.81, 0.193, 0.162, -0.106],
            [1.926, 0.163, 0.148, -0.094],
            [1.975, 0.11, 0.103, -0.057],
            [2, 0, 0, -0.031],
        ],
        16,
    )
    m.oval("throat", "head", [0, -0.236, 1.715], [0.121, 0.158, 0.056])
    m.oval("obsidian", "head", [0, -0.26, 1.744], [0.122, 0.152, 0.043])
    m.loft(
        "scales",
        "head",
        [
            [1.753, 0.133, 0.132, -0.276],
            [1.803, 0.142, 0.119, -0.274],
            [1.849, 0.111, 0.113, -0.252],
            [1.894, 0.07, 0.092, -0.198],
        ],
        12,
        3,
    )
    for s in [-1, 1]:
        m.oval("obsidian", "head", [s * 0.068, -0.386, 1.822], [0.015, 0.027, 0.014], 8)
        m.rod("ivory", "head", [s * 0.088, -0.354, 1.776], [s * 0.09, -0.353, 1.65], 0.022, 0)
        m.oval("obsidian", "head", [0.112 * s, -0.247, 1.855], [0.051, 0.041, 0.039])
        m.oval("ember", "head", [0.121 * s, -0.262, 1.855], [0.042, 0.036, 0.027])
        m.oval("obsidian", "head", [0.141 * s, -0.287, 1.855], [0.007, 0.009, 0.021], 8)
        m.oval("solar", "head", [0.128 * s, -0.225, 1.896], [0.044, 0.124, 0.028], rotate=[-15, 0, -19 * s])
        m.loft(
            "solar",
            "head",
            [
                [1.764, 0.035, 0.038, -0.163, 0.131 * s],
                [1.825, 0.086, 0.049, -0.086, 0.16 * s],
                [1.876, 0, 0, 0.126, 0.236 * s],
            ],
            9,
        )
        m.ring("solar", "head", [s * 0.178, -0.075, 1.728], 0.067, 0.009, "y")
        m.loft(
            "ivory",
            "head",
            [
                [1.877, 0.065, 0.048, -0.057, 0.126 * s],
                [1.971, 0.06, 0.039, 0.018, 0.169 * s],
                [2.043, 0.044, 0.032, 0.123, 0.186 * s],
                [2.116, 0, 0, 0.293, 0.165 * s],
            ],
            11,
        )
    m.loft(
        "solar",
        "head",
        [[1.84, 0, 0, -0.309], [1.925, 0.102, 0.049, -0.182], [2.051, 0.045, 0.035, -0.086], [2.118, 0, 0, -0.025]],
        8,
    )
    m.oval("ember", "head", [0, -0.263, 1.932], [0.021, 0.018, 0.031], 9)


def arms(m):
    m.bones["arm.L"] = bone("chest", [0.246, 0, 1.517], [0.399, -0.072, 1.224])
    m.bones["wrist.L"] = bone("arm.L", [0.399, -0.072, 1.224], [0.435, -0.346, 1.18])
    for s, side in [(1, ".L"), (-1, ".R")]:
        arm, wrist = "arm" + side, "wrist" + side
        m.loft(
            "scales",
            arm,
            [
                [1.163, 0.055, 0.052, -0.07, 0.393 * s],
                [1.29, 0.087, 0.068, -0.057, 0.374 * s],
                [1.39, 0.098, 0.084, -0.036, 0.328 * s],
                [1.53, 0.094, 0.091, 0, 0.261 * s],
                [1.589, 0, 0, 0, 0.245 * s],
            ],
        )
        m.oval("jade", arm, [0.284 * s, 0, 1.536], [0.166, 0.189, 0.118], 12, rotate=[0, 24 * s, 0])
        m.ring("solar", arm, [0.298 * s, 0, 1.506], 0.167, 0.019, scale=[1, 1.09, 1], rotate=[0, 24 * s, 0])
        m.rod("solar", arm, [0.308 * s, -0.054, 1.414], [0.321 * s, -0.067, 1.38], 0.104, 0.099)
        m.rod("scales", wrist, [0.394 * s, -0.046, 1.23], [0.434 * s, -0.342, 1.18], 0.076, 0.056)
        m.rod("jade", wrist, [0.402 * s, -0.141, 1.21], [0.429 * s, -0.312, 1.19], 0.09, 0.065)
        for y, r in [(-0.146, 0.092), (-0.302, 0.069)]:
            x, z = (0.403, 1.21) if y > -0.2 else (0.427, 1.19)
            m.rod("solar", wrist, [x * s, y, z], [x * s, y - 0.022, z], r)
        m.oval("scales", wrist, [0.44 * s, -0.357, 1.178], [0.068, 0.077, 0.089])
        for i in range(3):
            m.oval("throat", wrist, [0.427 * s, -0.399, 1.138 + 0.039 * i], [0.05, 0.037, 0.021], 8)


def hood(m, hierophant):
    # The scale hood lives on the chest so the head can sight independently.
    for s in (-1, 1):
        edge = 0.53 if hierophant else 0.416
        m.loft(
            "scales",
            "chest",
            [
                [1.44, 0.063, 0.071, 0.068, 0.143 * s],
                [1.69, 0.105, 0.167, 0.112, 0.204 * s],
                [1.92, 0.109, edge * 0.49, 0.153, edge * 0.51 * s],
                [2.05, 0.091, edge * 0.47, 0.163, edge * 0.49 * s],
                [2.16, 0.047, edge * 0.32, 0.147, edge * 0.38 * s],
                [2.184, 0, 0, 0.133, 0.092 * s],
            ],
            16,
        )
        for i in range(6):
            z, x = 1.66 + i * 0.086, edge * (0.7 + 0.24 * sin(i * 0.59))
            m.rod("solar", "chest", [0.135 * s, 0.042, z - 0.08], [x * s, 0.137, z + 0.019], 0.014, 0.03)
        m.oval("solar", "chest", [0.345 * s, 0.057, 1.94], [0.066, 0.03, 0.096])
        m.oval("obsidian", "chest", [0.345 * s, 0.033, 1.94], [0.045, 0.024, 0.072])
        m.oval("ember", "chest", [0.345 * s, 0.012, 1.94], [0.016, 0.011, 0.046])
    if hierophant:
        for i in range(-4, 5):
            x = i * 0.11
            m.loft(
                "solar",
                "chest",
                [
                    [1.96 - 0.12 * abs(x), 0.044, 0.061, 0.172, x * 0.82],
                    [2.13 - abs(x) * 0.24, 0.041, 0.058, 0.151, x],
                    [2.43 - abs(x) * 0.6, 0, 0, 0.112, x * 1.41],
                ],
                7,
            )


def coil(m):
    # Elliptical sections run along +Y. The rolling lateral wave follows this
    # centreline, keeping the belly close to the floor as the tail changes side.
    sections = [
        [-0.45, 0, 0, -0.37, 0],
        [-0.3, 0.227, 0.28, -0.295, 0],
        [0, 0.291, 0.331, -0.291, 0],
        [0.26, 0.251, 0.302, -0.256, 0.08],
        [0.52, 0.22, 0.266, -0.222, 0.183],
        [0.83, 0.183, 0.212, -0.188, 0.264],
        [1.07, 0.151, 0.172, -0.153, 0.183],
        [1.33, 0.133, 0.133, -0.134, 0.034],
        [1.59, 0.11, 0.12, -0.112, -0.129],
        [1.82, 0.094, 0.108, -0.097, -0.186],
        [2.07, 0.073, 0.078, -0.075, -0.166],
        [2.31, 0.048, 0.053, -0.058, 0.033],
        [2.58, 0, 0, -0.021, 0.336],
    ]

    def point(j):
        return [sections[j][4], sections[j][0], -sections[j][3]]

    chain = ["hips"]
    for i, (a, b) in enumerate([(2, 4), (4, 6), (6, 8), (8, 10), (10, 12)]):
        name = f"tail{i}"
        m.bones[name] = bone(chain[-1], point(a), point(b))
        chain.append(name)
    m.loft("scales", chain, sections, 18, rotate=[-90, 0, 0])
    m.loft(
        "scales",
        "hips",
        [
            [0.134, 0.163, 0.21, -0.062],
            [0.357, 0.26, 0.295, -0.05],
            [0.56, 0.209, 0.242, -0.083],
            [0.814, 0.157, 0.198, -0.044],
            [1.078, 0.123, 0.161],
        ],
        16,
    )
    m.loft(
        "throat",
        "hips",
        [
            [0.214, 0.07, 0.061, -0.237],
            [0.366, 0.097, 0.141, -0.239],
            [0.56, 0.086, 0.139, -0.223],
            [0.814, 0.081, 0.114, -0.143],
            [1.07, 0.059, 0.082, -0.081],
        ],
    )
    for i in range(3):
        m.rod(
            "solar",
            "tail4",
            [0.061 + i * 0.08, 2.351 + i * 0.06, 0.051],
            [0.118 + i * 0.09, 2.395 + i * 0.06, 0.052],
            0.061 - i * 0.009,
        )


def ritual_blade(m, side):
    # Reverse grip with a short, recurved obsidian edge.
    x = 0.443 if side == ".L" else -0.443
    hand = "wrist" + side
    m.rod("solar", hand, [x, -0.356, 1.016], [x, -0.356, 1.338], 0.026)
    m.rod("solar", hand, [x, -0.26, 1.086], [x, -0.472, 1.086], 0.024)
    m.loft(
        "obsidian",
        hand,
        [
            [0.661, 0, 0, -0.469, x],
            [0.83, 0.049, 0.016, -0.366, x],
            [0.98, 0.062, 0.024, -0.371, x],
            [1.074, 0.042, 0.016, -0.354, x],
        ],
        8,
    )
    m.rod("solar", hand, [x, -0.355, 1.057], [x, -0.363, 0.877], 0.022, 0.002, 7)
    m.oval("ember", hand, [x, -0.356, 1.338], [0.034, 0.034, 0.042], 8)


def sceptre(m):
    hand = "wrist.L"
    m.rod("obsidian", hand, [0.441, -0.362, 0.31], [0.441, -0.362, 1.87], 0.031)
    m.rod("solar", hand, [0.441, -0.362, 0.306], [0.441, -0.362, 0.523], 0.033)
    m.rod("solar", hand, [0.441, -0.362, 1.68], [0.441, -0.362, 1.87], 0.038)
    m.ring("solar", hand, [0.441, -0.362, 1.942], 0.122, 0.02, "y", 20)
    m.oval("jade", hand, [0.441, -0.362, 1.942], [0.115, 0.072, 0.118], 14)
    m.oval("ember", hand, [0.441, -0.427, 1.942], [0.045, 0.024, 0.094])
    m.oval("obsidian", hand, [0.441, -0.445, 1.942], [0.013, 0.012, 0.067])
    for s in (-1, 1):
        m.loft(
            "solar",
            hand,
            [
                [1.776, 0.023, 0.023, -0.362, 0.441],
                [1.894, 0.034, 0.051, -0.362, 0.441 + s * 0.123],
                [2.019, 0.02, 0.025, -0.362, 0.441 + s * 0.156],
                [2.214, 0, 0, -0.362, 0.441 + s * 0.099],
            ],
            9,
        )


def serpent_motion(m, master):
    for name, seconds, sway in [("Idle", 3.6, 3), ("Walk", 1.6, 14), ("Run", 1, 21)]:
        m.clips[name] = clip(
            seconds,
            dict(wave=dict(bones=[f"tail{i}" for i in range(5)], yaw=sway, lag=0.207, grow=1.04)),
            turn("chest", roll=sway * 0.43),
            turn("head", yaw=11, phase=0.23),
            turn("arm.*", pitch=6, cycles=2),
            turn("wrist.*", roll=4, phase=0.34),
        )
    if master:
        hit = {
            "chest": dict(pitch=-22, yaw=-11),
            "wrist.L": dict(pitch=-26),
            "arm.L": dict(pitch=6),
            "arm.R": dict(roll=27),
            "head": dict(pitch=29),
        }
    else:
        hit = {
            "chest": dict(pitch=-24),
            "arm.*": dict(pitch=26, roll=13),
            "wrist.*": dict(pitch=-59),
            "head": dict(pitch=22),
        }
    m.clips["Attack"] = clip(
        1 if master else 1.2,
        pose(
            key(0),
            key(0.23, {"chest": dict(pitch=12), "arm.*": dict(pitch=19, roll=-24), "head": dict(pitch=-12)}),
            key(0.45 if master else 0.5, hit),
            key(1),
        ),
        loop=False,
    )
    m.clips["Death"] = clip(
        1.6,
        pose(
            key(0),
            key(0.29, {"chest": dict(pitch=18, roll=16), "arm.*": dict(roll=-35)}),
            key(0.72, {"chest": dict(pitch=-83), "arm.*": dict(pitch=38, roll=-42)}),
            key(1, {"chest": dict(pitch=-101), "arm.*": dict(pitch=49, roll=-49)}),
        ),
        loop=False,
    )


def serpent(master):
    if master:
        m = temple("high_hierophant_ssketh", [0.027, 0.158, 0.061], [0.51, 0.65, 0.16])
    else:
        m = temple("naga_priestess", [0.033, 0.059, 0.18], [0.105, 0.56, 0.47])
    m.bones["hips"] = bone(None, [0, 0, 0.33], [0, 0, 0.79])
    torso(m)
    coil(m)
    hood(m, master)
    arms(m)
    jaws(m)
    ritual_blade(m, ".R")
    if master:
        sceptre(m)
    else:
        ritual_blade(m, ".L")
    serpent_motion(m, master)
    return m


def ssketh():
    return serpent(True)


def priestess():
    return serpent(False)


def spear(m):
    # The arm swings the shaft about the grip. The blade is a leaf of black
    # volcanic glass split by a bronze midrib.
    joint = "wrist.L"
    m.rod("obsidian", joint, [0.441, -0.362, 0.318], [0.441, -0.362, 2.025], 0.026)
    m.rod("solar", joint, [0.441, -0.362, 0.389], [0.441, -0.362, 0.214], 0.046, 0)
    for z in [1.01, 1.275, 1.883, 1.965]:
        m.rod("solar", joint, [0.441, -0.362, z], [0.441, -0.362, z + 0.053], 0.037)
    m.loft(
        "obsidian",
        joint,
        [[1.958, 0.034, 0.033], [2.043, 0.044, 0.094], [2.18, 0.029, 0.064], [2.492, 0, 0]],
        8,
        1.21,
        at=[0.441, -0.362, 0],
    )
    m.rod("solar", joint, [0.441, -0.362, 1.976], [0.441, -0.362, 2.388], 0.036, 0.01, 6)
    for s in (-1, 1):
        m.rod("solar", joint, [0.441, -0.362, 1.989], [0.441 + 0.108 * s, -0.362, 2.133], 0.031, 0)
    m.oval("ember", joint, [0.441, -0.393, 2.053], [0.025, 0.018, 0.036], 8)


def sun_shield(m):
    joint = "wrist.R"
    m.oval("jade", joint, [-0.449, -0.439, 1.203], [0.348, 0.086, 0.35], 20)
    m.ring("solar", joint, [-0.449, -0.449, 1.203], 0.337, 0.018, "y", 24)
    m.ring("solar", joint, [-0.449, -0.512, 1.203], 0.149, 0.014, "y", 18)
    m.oval("solar", joint, [-0.449, -0.513, 1.203], [0.092, 0.057, 0.136], 10)
    m.oval("ember", joint, [-0.449, -0.54, 1.203], [0.071, 0.046, 0.107], 10)
    m.oval("obsidian", joint, [-0.449, -0.57, 1.203], [0.017, 0.025, 0.092], 8)
    for j in range(12):
        a = j * pi / 6
        m.rod(
            "solar",
            joint,
            [-0.449 + 0.157 * sin(a), -0.513, 1.203 + 0.157 * cos(a)],
            [-0.449 + 0.31 * sin(a + 0.24), -0.485, 1.203 + 0.31 * cos(a + 0.24)],
            0.026,
            0.004,
            6,
        )


def guard_legs(m):
    m.bones["leg.L"] = bone("hips", [0.141, 0, 0.95], [0.141, 0, 0.518])
    m.bones["leg_shin.L"] = bone("leg.L", [0.141, 0, 0.518], [0.141, 0, 0.12])
    m.bones["leg_foot.L"] = bone("leg_shin.L", [0.141, 0, 0.12], [0.141, -0.161, 0.04])
    for s, side in [(1, ".L"), (-1, ".R")]:
        x = 0.141 * s
        leg, shin, foot = ("leg" + k + side for k in ("", "_shin", "_foot"))
        m.loft(
            "scales",
            [leg, shin],
            [
                [0.115, 0.064, 0.057],
                [0.288, 0.077, 0.068],
                [0.431, 0.09, 0.071],
                [0.516, 0.081, 0.074],
                [0.632, 0.099, 0.085],
                [0.821, 0.123, 0.119],
                [0.927, 0.116, 0.109],
                [1.032, 0, 0],
            ],
            at=[x, 0, 0],
        )
        m.loft(
            "jade",
            shin,
            [[0.149, 0.066, 0.068], [0.32, 0.098, 0.091], [0.444, 0.104, 0.089], [0.541, 0.09, 0.087]],
            at=[x, -0.011, 0],
        )
        m.rod("solar", shin, [x, 0, 0.146], [x, 0, 0.194], 0.077)
        m.rod("solar", shin, [x, -0.012, 0.476], [x, -0.012, 0.51], 0.102)
        m.oval("solar", shin, [x, -0.091, 0.503], [0.067, 0.046, 0.084], 9)
        m.loft(
            "scales",
            foot,
            [[0, 0.148, 0.085, -0.061], [0.079, 0.148, 0.094, -0.067], [0.154, 0.068, 0.071], [0.185, 0, 0]],
            at=[x, 0, 0],
        )
        for i in (-1, 0, 1):
            m.rod(
                "ivory",
                foot,
                [x + 0.051 * i, -0.165, 0.063],
                [x + 0.073 * i, -0.304 + abs(i) * 0.041, 0.007],
                0.033,
                0,
                7,
            )


def sentry_motion(m):
    m.clips["Idle"] = clip(
        3.2, turn("chest", pitch=2, cycles=2), turn("head", yaw=11), turn("wrist.L", pitch=4), turn("tail", yaw=11)
    )
    m.clips["Watch"] = clip(
        4.4,
        turn("head", yaw=37),
        turn("chest", yaw=11, phase=-0.11),
        turn("tail", yaw=14),
        turn("arm.L", pitch=6, cycles=2),
    )
    for name, seconds, reach, lift, duty in [("Walk", 1, 1.25, 0.214, 0.61), ("Run", 0.7, 2.24, 0.301, 0.44)]:
        m.clips[name] = clip(
            seconds,
            stride({"leg": (0.95, 0.518, 0.12, 0)}, reach, lift, duty),
            turn("chest", yaw=6),
            turn("arm.L", pitch=7, phase=0.21),
            turn("arm.R", pitch=9, phase=0.71),
            turn("tail", yaw=16),
            turn("wrist.L", pitch=-17, wave="constant"),
        )
    m.clips["Attack"] = clip(
        1.2,
        pose(
            key(0),
            key(0.23, {"chest": dict(yaw=14), "arm.L": dict(pitch=-7), "wrist.L": dict(pitch=-46)}),
            key(
                0.45,
                {
                    "chest": dict(yaw=-23, pitch=-14),
                    "arm.L": dict(pitch=53),
                    "wrist.L": dict(pitch=-124),
                    "head": dict(yaw=21, pitch=11),
                },
            ),
            key(0.7, {"arm.L": dict(pitch=19), "wrist.L": dict(pitch=-62)}),
            key(1),
        ),
        loop=False,
    )
    m.clips["Death"] = clip(
        1.4,
        pose(
            key(0),
            key(0.3, {"chest": dict(roll=21)}),
            key(0.74, {"hips": dict(roll=94), "arm.L": dict(pitch=21), "wrist.L": dict(pitch=-73)}),
            key(1, {"hips": dict(roll=87), "arm.L": dict(pitch=12), "wrist.L": dict(pitch=-88)}),
        ),
        loop=False,
    )


def guard():
    m = temple("scale_kin_spear_guard", [0.111, 0.201, 0.054], [0.461, 0.374, 0.108])
    m.bones["hips"] = bone(None, [0, 0, 0.94], [0, 0, 1.097])
    m.bones["tail"] = bone("hips", [0, 0.064, 0.952], [0, 0.893, 0.241])
    torso(m)
    jaws(m)
    arms(m)
    guard_legs(m)
    spear(m)
    sun_shield(m)
    m.loft(
        "scales",
        "tail",
        [
            [0.173, 0, 0, 1.14],
            [0.216, 0.142, 0.054, 0.911],
            [0.343, 0.141, 0.085, 0.646],
            [0.529, 0.131, 0.118, 0.461],
            [0.814, 0.153, 0.144, 0.261],
            [0.994, 0.156, 0.121, 0.109],
            [1.055, 0, 0, 0.096],
        ],
        12,
    )
    for i in range(5):
        z, y = 1.582 - i * 0.092, 0.086 + 0.024 * sin(i * 0.88)
        m.rod("solar", "chest", [0, y, z], [0, y + 0.224, z + 0.152], 0.061 - i * 0.005, 0)
    sentry_motion(m)
    return m

"""Generate the Escaped Apprentice. From the repository root, with NumPy:

    python3 -B tools/creatures/escaped_apprentice.py

All geometry, vertex pigments, skin weights and poses are procedural.
The model is in metres, Y up, +Z forward. Walk advances 1.36 m in 1.6 s
and Run advances 2.16 m in .9 s. The game moves the root. Attack connects
55 percent into the clip. No external images, authoring tool or game data.
"""
import json
from math import cos, sin, tau, pi, sqrt
from struct import pack

import numpy as np

from mirror_duelist import Glb, HERE

DEST = HERE.parents[1] / "game/assets/creatures/creature_escaped_apprentice.glb"
ORIGIN = np.zeros(3)
X, Y, Z = np.eye(3)
SHELL = np.array([0., 1.396, -.39])
HEAD = np.array([0., .925, 1.173])
CLIPS = {"Idle": 3.6, "Walk": 1.6, "Run": .9, "Attack": 1.20, "Death": 1.65,
         "Withdraw": .8, "Lunge": .45}
# Linear-light emissive colours. The feelers have luminous tips.
FINISH = {
    "Mantle": (0., .42, [0., .015, .012]),
    "Whorl": (.12, .285, [0., 0., 0.]),
    "Amber": (.51, .28, [.037, .011, .001]),
    "Phosphor": (.04, .16, [.18, .92, .74]),
}
JOINTS = {
    "root": (None, ORIGIN),
    "shell": ("root", SHELL),
    "tail": ("root", -Z * 1.55),
    "heel": ("root", -Z * .74),
    "sole": ("root", ORIGIN),
    "toe": ("root", Z * .83),
    "throat": ("root", Y * .45 + Z * .57),
    "head": ("root", HEAD),
}
for side, sign in (("L", 1), ("R", -1)):
    JOINTS["stalk." + side] = ("head", HEAD + [sign * .296, .185, .129])
    JOINTS["tip." + side] = ("stalk." + side, HEAD + [sign * .511, 1.019, .373])
INDEX = {name: i for i, name in enumerate(JOINTS)}


def color(code):
    return (np.array(list(bytes.fromhex(code))) / 255.) ** 2.2


JADE = color("20888a")
MINT = color("94e6bb")
GOLD = color("ffb739")
OCHRE = color("ce6015")
PLUM = color("411e3b")
INK = color("141835")
PALE = color("fff5bf")


def unit(p):
    return p / np.linalg.norm(p, axis=-1, keepdims=True)


def weight(joint, second=None, blend=0.):
    return (INDEX[joint], INDEX.get(second, 0), 0, 0), (1. - blend, blend, 0., 0.)


class Skin:
    def __init__(self):
        self.parts = {name: [] for name in FINISH}

    def loft(self, mat, points, paint, joint, caps=True, plate=False):
        """Join cross-sections, using signed volume to orient closed pieces.
        Smooth only within one piece. The rims of plates stay crisp.
        """
        p = np.asarray(points, dtype=float)
        n, m, _ = p.shape
        grid = np.arange(n * m).reshape(n, m)
        prev, cur = grid[:-1], grid[1:]
        across = np.roll(prev, -1, axis=1)
        if plate:
            assert not caps
            prev, cur, across = (x[:, :-1] for x in (prev, cur, across))
        faces = np.stack([prev, cur, across, cur, across + m, across], axis=-1).reshape(-1, 3)
        skin = [weight(joint)] * n if isinstance(joint, str) else joint
        js, ws = [np.repeat(a, m, axis=0) for a in zip(*skin)]
        pigments = np.broadcast_to(paint, p.shape).reshape(-1, 3)
        p = p.reshape(-1, 3)
        if caps:
            for i, loop in enumerate((grid[0], grid[-1][::-1])):
                fan = np.stack([np.full(m, len(p)), loop, np.roll(loop, -1)], axis=1)
                faces = np.vstack((faces, fan))
                p = np.vstack((p, p[loop].mean(0)))
                pigments = np.vstack((pigments, pigments[loop].mean(0)))
                js = np.vstack((js, js[loop[0]]))
                ws = np.vstack((ws, ws[loop[0]]))
        a, b, c = p[faces].transpose(1, 0, 2)
        normals = np.cross(b - a, c - a)
        if caps:
            winding = (a * normals).sum()
        elif plate:
            winding = ((a - HEAD) * normals).sum()
        else:
            winding = np.dot(normals[0], p[0] - p[:m].mean(0))
        if winding < 0:
            faces = faces[:, ::-1]
            normals *= -1
        assert np.min(np.linalg.norm(normals, axis=1)) > 1e-10
        smooth = np.zeros_like(p)
        for corner in faces.T:
            np.add.at(smooth, corner, unit(normals))
        self.parts[mat].append((p, unit(smooth), pigments.clip(0, 1), js, ws, faces))

    def bead(self, mat, joint, centre, radii, paint, sides=10, rows=6):
        a = np.arange(sides) * tau / sides
        rings = [np.column_stack((cos(b) * np.cos(a), np.full(sides, sin(b)),
                                  cos(b) * np.sin(a))) for b in np.linspace(-1.466, 1.466, rows)]
        self.loft(mat, centre + np.array(rings) * radii, paint, joint)

    def wire(self, mat, joint, path, radius, paint, sides=7, loop=False):
        """Transport the first frame along a curved horn, seam or eyestalk."""
        path = np.array(path)
        radius = np.broadcast_to(radius, (len(path),))
        tangent = unit(np.gradient(path, axis=0))
        u = np.eye(3)[np.argmin(abs(tangent[0]))]
        rings = []
        for p, t, r in zip(path, tangent, radius):
            u = unit(u - t * np.dot(t, u))
            v = np.cross(t, u)
            rings.append([p + r * (u * cos(a) + v * sin(a)) for a in np.arange(sides) * tau / sides])
        if loop:
            rings[-1] = rings[0]
        self.loft(mat, rings, paint, joint, caps=not loop)


def shell(skin):
    # Both faces have a raised, expanding spiral. The grooves are darkest
    # at the growth seam. The flared lip opens forward, above the neck.
    def whorl(angle, radius, x):
        r = radius * (1. + .046 * cos(angle + .78) + .022 * sin(3 * angle))
        return SHELL + [x, 1.045 * r * sin(angle), 1.155 * r * cos(angle)]

    points, pigments = [], []
    for lat in np.linspace(-1.552, 1.552, 59):
        row, layer = [], []
        for a in np.arange(88) * tau / 88:
            r = cos(lat)
            run = r * 2.35 - a / tau
            ridge = .5 - .5 * cos(tau * run)
            flutes = .5 + .5 * sin(a * 31 + 3 * r + .32 * sin(7 * a))
            depth = sin(lat) * (.737 + .057 * ridge + .012 * flutes)
            row.append(whorl(a, r * (.998 + .009 * flutes), depth))
            copper = color("c15c34") * (.81 + .19 * flutes)
            t = (.05 + .9 * ridge) * (.68 + .32 * r)
            base = PLUM * (1. - t) + copper * t
            # Paired growth bands run over the back.
            band = abs(sin(lat))
            if .28 < band < .39 or .49 < band < .54:
                base = color("edac57") * (.6 + .4 * flutes)
            layer.append(base * (.67 + .33 * sin(a * .5 + .95) ** 2))
        points.append(row)
        pigments.append(layer)
    skin.loft("Whorl", points, pigments, "shell")
    for s in (-1, 1):
        spiral, widths = [], []
        for r in np.linspace(.035, .96, 142):
            a = r * 2.35 * tau
            spiral.append(whorl(a, r, s * .757 * sqrt(1 - r*r)))
            widths.append(.018 + .021 * r)
        skin.wire("Amber", "shell", spiral, widths, color("dc8138"), sides=8)
        for p in spiral[55::12]:
            skin.bead("Amber", "shell", p + s * X * .027, [.037]*3, PALE, 7, 4)
    # Roll the aperture back into the shell. Its underside should remain
    # dark even when fully extended, with a bright line on the rolled lip.
    def aperture(r, z):
        return [SHELL + [.65*r*cos(a), -.452 + .482*r*sin(a), z + .22*r*sin(a)]
                for a in np.arange(44) * tau / 44]
    rings = [aperture(r, z) for r, z in ((.9, .45), (1., .86), (1., .941), (.89, .93), (.84, .64))]
    skin.loft("Whorl", rings, np.array([PLUM, OCHRE, GOLD, PLUM, PLUM])[:, None, :], "shell")
    for r, tint, width in ((1., OCHRE, .046), (.92, GOLD, .022)):
        path = aperture(r, .941)
        skin.wire("Amber", "shell", path + [path[0]], width, tint, loop=True)


def mantle(skin):
    # Each cross section has a flat sole. A rippled flange spreads nearly
    # a metre either side of the centreline, clear of the shell silhouette.
    stations = [-2.08, -1.87, -1.57, -1.05, -.5, .15, .66, 1.1, 1.47, 1.68]
    widths = [.045, .31, .54, .77, .87, .92, .814, .71, .504, .055]
    heights = [.06, .21, .33, .515, .64, .75, .815, .63, .34, .1]
    points, pigments, skinning = [], [], []
    for z in np.linspace(stations[0], stations[-1], 51):
        w = np.interp(z, stations, widths)
        h = np.interp(z, stations, heights)
        row, paints = [], []
        for i in range(24):
            a = i * tau / 24
            r = .5 + .5 * sin(19 * z + 2.3 * sin(a))
            rim = np.exp(-((sin(a) + .38) / .29)**2)
            x = w * cos(a) * (.967 + .124 * rim * r)
            y = h * max(0., .43 + .57 * sin(a)) + rim * .041 * r
            row.append((x, y, z))
            t = .16 + .6 * rim + .12 * r + .07 * sin(3 * a + z)
            paints.append((JADE * (1 - t) + MINT * t) * (.48 if y < .047 else .96))
        points.append(row)
        pigments.append(paints)
        knots = [-1.55, -.74, 0., .83]
        j = min(2, max(0, np.searchsorted(knots, z) - 1))
        names = ["tail", "heel", "sole", "toe"]
        t = np.clip((z - knots[j]) / (knots[j+1] - knots[j]), 0., 1.)
        skinning.append(weight(names[j], names[j+1], t))
    skin.loft("Mantle", points, pigments, skinning)

    # A tapered neck blends two bones into the articulated head.
    rings, joints = [], []
    for t in np.linspace(0, 1, 15):
        p = np.array([0., .454 + .461*t, .46 + .74*t])
        rings.append([p + np.array([(.607-.175*t)*cos(a), .351*sin(a), -.314*sin(a)])
                      for a in np.arange(22) * tau / 22])
        joints.append(weight("throat", "head", t*t))
    skin.loft("Mantle", rings, JADE, joints)
    for s in (-1, 1):
        for i in range(11):
            z = -1.29 + .209 * i
            w = np.interp(z, stations, widths)
            h = np.interp(z, stations, heights)
            p = np.array([s * .879*w, .673*h, z])
            r = .055 + .019 * sin(i * 2.35)
            skin.bead("Mantle", [skinning[round((z+2.08)*50/3.76)]] * 4, p,
                      [.066, r, .086], MINT, 7, 4)


def face(skin):
    skin.bead("Mantle", "head", HEAD, [.543, .474, .582], JADE, 24, 15)
    skin.bead("Mantle", "head", HEAD + [0., -.157, .259], [.472, .318, .398],
              JADE*.71 + MINT*.28, 20, 10)
    path = [HEAD + [x, -.242 + x*x*.57, .638 - .98*x*x] for x in np.linspace(-.27, .27, 15)]
    skin.wire("Mantle", "head", path, .018, INK)
    for side, sign in (("L", 1), ("R", -1)):
        joint, tip = "stalk." + side, "tip." + side
        base = JOINTS[joint][1]
        centre = JOINTS[tip][1]
        samples = np.linspace(0, 1.04, 12)
        path = [base + (centre-base)*t + [0., 0., -.076*sin(t*pi)] for t in samples]
        skin.wire("Mantle", [weight(joint, tip, max(0., t-.7)*2.) for t in samples],
                  path, .139 - .084*samples, JADE, 12)
        skin.bead("Phosphor", tip, centre, [.114, .142, .116], MINT, 14, 9)
        skin.bead("Phosphor", tip, centre + [.025, .04, .088], [.044]*3, PALE, 8, 6)
        pupil = HEAD + [sign*.338, .042, .469]
        skin.bead("Mantle", "head", pupil, [.115, .108, .104], JADE*.34, 14, 8)
        skin.bead("Mantle", "head", pupil + Z*.039, [.096, .095, .09], INK, 14, 8)
        skin.bead("Mantle", "head", pupil + [.025, .039, .124], [.022]*3, PALE, 8, 6)
        whisker = [HEAD + [sign*(.295+.299*t), -.177+.133*t*t, .348+.369*t]
                   for t in np.linspace(0,1,13)]
        skin.wire("Mantle","head", whisker, np.linspace(.062,.025,13), JADE)
        skin.bead("Phosphor", "head", whisker[-1], [.054]*3, MINT, 8, 5)

    # Three overlapping convex amber plates. A notched leading edge exposes
    # the mouth while the temple plates stop short of the eye stalks.
    for j in range(3):
        path, paints = [], []
        for t in np.linspace(0,1,6):
            row, colors = [], []
            for a in np.linspace(-1.32,1.32,19):
                b = .095 + j*.348 + t*.398 - .13*cos(3*a)
                p = HEAD + [.589*sin(a), (.618-.019*j)*cos(a)*cos(b),
                            (.73-.03*j)*cos(a)*sin(b)]
                row.append(p)
                colors.append(GOLD if t == 1 else OCHRE*(.74+.26*cos(a*6)**2))
            path.append(row)
            paints.append(colors)
        skin.loft("Amber", path, paints, "head", caps=False, plate=True)
        skin.wire("Amber", "head", path[-1], .026, GOLD)
        for i in (2, 6, 12, 16):
            skin.bead("Amber", "head", path[3][i], [.037]*3, PALE, 8, 5)
    skin.bead("Amber", "head", HEAD + [0., .343, .562], [.134,.15,.07], GOLD, 12, 7)
    skin.bead("Phosphor", "head", HEAD + [0., .354, .612], [.077,.09,.047], MINT, 12, 6)


def smooth(u):
    x = max(0., min(u, 1.))
    return x*x*(3-2*x)


def pose(joint, clip, t):
    """The charge layers use exactly the two extremes of the melee gesture."""
    parent, origin = JOINTS[joint]
    p = origin.copy() - (ORIGIN if parent is None else JOINTS[parent][1])
    scale = np.ones(3)
    axis, angle = X, 0.
    # A full stride moves down the soft sole without moving its contact plane.
    stride = {"Walk": .72, "Run": 1.}.get(clip, 0.)
    breath = sin(tau*t) if clip in ("Idle", "Walk", "Run") else 0.
    die = smooth(t*1.35) if clip == "Death" else 0.
    withdraw = lunge = 0.
    if clip == "Attack":
        withdraw = smooth(t/.32) * (1.-smooth((t-.34)/.21))
        lunge = smooth((t-.34)/.21) * (1.-smooth((t-.55)/.45))
    elif clip == "Withdraw":
        withdraw = smooth(t)
    elif clip == "Lunge":
        lunge = smooth(t)
        withdraw = 1.-lunge
    if joint == "shell":
        p[1] += .023*breath + .055*withdraw - .07*lunge - .195*die
        p[2] += -.115*withdraw + .165*lunge - .08*die
        axis = unit(np.array([1.,0.,.28])) if not die else unit(np.array([.22,0.,1.]))
        angle = .042*breath + .153*withdraw + .13*lunge + .56*die
    elif joint in ("tail","heel","sole","toe"):
        wave = sin(tau*t - origin[2]*2.47)*stride
        p[0] += .028*wave
        p[2] += .081*wave + max(origin[2],0.)*(-.36*withdraw + .334*lunge)
        scale += [.028*wave + .048*die, .06*wave - .18*die, -.022*wave]
    elif joint == "throat":
        p += [0., -.096*withdraw - .04*lunge - .082*die + .019*breath,
              -.24*withdraw + .24*lunge]
        scale += [.07*withdraw,-.11*die,.06*lunge]
    elif joint == "head":
        p += [.056*stride*breath + .23*die,
              .045*breath - .292*withdraw - .035*lunge - .442*die,
              .037*stride*breath - .68*withdraw + .614*lunge]
        angle = .048*breath + .21*withdraw + .15*lunge + .306*die
        scale *= 1.-.084*withdraw-.13*die
    elif joint.startswith("stalk."):
        side = 1 if joint.endswith("L") else -1
        axis = unit(np.array([1., .29*side, -.47*side]))
        angle = (.19*breath + .12*side*sin(tau*t*2)*abs(breath)
                 + -.27*withdraw - .29*lunge + .87*die)
        scale *= 1.-.77*withdraw - .18*lunge - .31*die
    elif joint.startswith("tip."):
        axis = Y
        angle = .16*breath
    q = [*(axis*sin(.5*angle)), cos(.5*angle)]
    return p, q, scale


def animations(glb):
    clips = []
    end = {}
    for clip, duration in CLIPS.items():
        ts = np.linspace(0., 1., 41)
        times = glb.accessor(ts * duration)
        channels, samplers = [], []
        for name, j in INDEX.items():
            samples = [pose(name, clip, t) for t in ts]
            for field, frames in zip(("translation", "rotation", "scale"), zip(*samples)):
                values = np.asarray(frames)
                if clip in ("Idle","Walk","Run","Attack"):
                    assert np.allclose(values[0], values[-1])
                if clip == "Withdraw":
                    end[name, field] = values[-1]
                if clip == "Lunge":
                    assert np.allclose(values[0], end[name, field])
                # Keep the charge layers authoritative even where they hold
                # a neutral pose over an underlying walk or attack.
                if np.allclose(values, values[0]) and clip not in ("Withdraw","Lunge"):
                    continue
                channels.append(dict(sampler=len(samplers),target=dict(node=j,path=field)))
                samplers.append(dict(input=times,output=glb.accessor(values)))
        clips.append(dict(name=clip, samplers=samplers, channels=channels))
    return clips


def export(skin):
    # Reuse the mirror's buffer/accessor writer. This rig has local pivots,
    # cross-joint weights and no texture payload.
    glb = Glb()
    mats, primitives = [], []
    total = 0
    bounds = []
    for name, parts in skin.parts.items():
        metal, rough, glow = FINISH[name]
        pbr = dict(metallicFactor=metal, roughnessFactor=rough)
        mats.append(dict(name=name,pbrMetallicRoughness=pbr,emissiveFactor=glow))
        offsets = np.cumsum([0]+[len(p[0]) for p in parts])
        indices = np.vstack([offset + p[-1] for offset,p in zip(offsets,parts)])
        pos, normal, pigment, bones, weights = [np.vstack(col) for col in list(zip(*parts))[:-1]]
        bounds.append(pos)
        assert np.allclose(weights.sum(axis=1),1.) and weights.min() >= 0.
        bones[weights == 0] = 0
        assert bones.max() < len(JOINTS)
        assert indices.max() < len(pos) < 65536
        assert np.allclose(np.linalg.norm(normal,axis=1),1.)
        total += len(indices)
        attr = dict(POSITION=glb.accessor(pos), NORMAL=glb.accessor(normal),
                    COLOR_0=glb.accessor(pigment), JOINTS_0=glb.accessor(bones,True),
                    WEIGHTS_0=glb.accessor(weights))
        primitives.append(dict(attributes=attr,indices=glb.accessor(indices.ravel(),True),material=len(mats)-1))

    bones, matrices = [], []
    for name, (parent, at) in JOINTS.items():
        offset = at - (ORIGIN if parent is None else JOINTS[parent][1])
        bone = dict(name=name,translation=offset.tolist())
        children = [INDEX[k] for k,(ancestor,_) in JOINTS.items() if ancestor == name]
        if children:
            bone["children"] = children
        bones.append(bone)
        bind = np.eye(4)
        bind[3,:3] = -at
        matrices.append(bind)

    mesh = dict(name="The escaped apprentice",mesh=0,skin=0)
    rig = dict(skeleton=0,joints=list(INDEX.values()),inverseBindMatrices=glb.accessor(matrices))
    clips = animations(glb)
    doc = dict(asset=dict(version="2.0",generator="Solvane escaped_apprentice.py"),
               scene=0,scenes=[dict(nodes=[0,len(bones)])],nodes=bones+[mesh],skins=[rig],
               meshes=[dict(primitives=primitives)],materials=mats,animations=clips,
               buffers=[dict(byteLength=len(glb.binary))],bufferViews=glb.views,accessors=glb.accessors)
    meta = json.dumps(doc,separators=(",",":")).encode()
    meta += b" " * (-len(meta)%4)
    header = pack("<4sIII4s",b"glTF",2,28+len(meta)+len(glb.binary),len(meta),b"JSON")
    data = header+meta+pack("<I4s",len(glb.binary),b"BIN\0")+glb.binary
    DEST.write_bytes(data)
    print(DEST.name, len(data), "bytes", total, "triangles", len(bones), "joints")
    print("Metres XYZ",np.round(np.ptp(np.vstack(bounds),axis=0),3))


if __name__ == "__main__":
    snail = Skin()
    shell(snail)
    mantle(snail)
    face(snail)
    export(snail)

"""Bake the reef octopus. Run python3 tools/creatures/reef_octopus.py with NumPy and SciPy.

Metres, +Y up, +Z forward. Idle and Walk keep the feet on the sand.
Jet travels mantle-first (-Z), with the arms trailing behind.
Attack and Die are reserved for later creature variants.
All clips are in place. The caller supplies motion over the ground.
"""
from functools import cache
from math import cos, sin, tau
from pathlib import Path
from random import Random
import sys

import numpy as np
from scipy.spatial.transform import Rotation

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from hair.exports import Writer
from beards.gltf_io import srgb_hex_to_linear

DEST = Path(__file__).resolve().parents[2] / "game/assets/creatures/creature_reef_octopus.glb"
LENGTHS = [.051, .056, .061, .061, .062, .064, .052, .044, .033, .024]
RADII = [.067, .055, .048, .042, .036, .031, .025, .020, .014, .009, .002]
UP = np.array([0., 1., 0.])
ROOT = UP * .095


@cache
def pigment(hue):
    return np.array(srgb_hex_to_linear(hue))


def unit(v):
    return v / np.linalg.norm(v)


def around(angle):
    return np.array([sin(angle), 0., cos(angle)])


class Rig:
    def __init__(self):
        self.nodes = []
        self.pivots = []
        self.vertices = []
        self.faces = []
        self.rng = Random(802)
        self.base = self.bone("Web", ROOT)
        self.head = self.bone("Mantle", .155 * UP, self.base)
        self.arms = []

    def bone(self, name, centre, parent=None):
        index = len(self.nodes)
        offset = centre
        if parent is not None:
            self.nodes[parent].setdefault("children", []).append(index)
            offset = centre - self.pivots[parent]
        self.nodes.append(dict(name=name, translation=offset.tolist()))
        self.pivots.append(centre)
        return index

    def point(self, at, tint, bone, other=0, blend=0.):
        index = len(self.vertices)
        joints = (bone if blend < 1. else 0, other if blend else 0, 0, 0)
        self.vertices.append((at, tint, joints, (1. - blend, blend, 0., 0.)))
        return index

    def join(self, a, b):
        """Stitch two rings counterclockwise about the direction of growth."""
        for j in range(len(a)):
            self.faces.extend([(a[j-1], a[j], b[j]), (b[j], b[j-1], a[j-1])])

    def cap(self, ring, at, color, bone, reverse=False, other=0, blend=0.):
        if reverse:
            ring = ring[::-1]
        pole = self.point(at, pigment(color), bone, other, blend)
        self.faces.extend((ring[k-1], ring[k], pole) for k in range(len(ring)))

    def mantle(self):
        # The mantle hangs back over the neck, leaving the eyes prominent.
        rings = [
            (.012, .094, .090, 0., "e88a60"),
            (.048, .135, .134, 0., "c24b25"),
            (.091, .156, .140, .005, "ec652f"),
            (.133, .130, .119, .009, "d34520"),
            (.181, .125, .120, .004, "bf381d"),
            (.231, .149, .144, -.021, "d94e20"),
            (.279, .169, .157, -.066, "db4f20"),
            (.325, .176, .161, -.091, "dc5727"),
            (.379, .153, .142, -.104, "eb632a"),
            (.419, .113, .103, -.110, "f57e3d"),
            (.442, .073, .065, -.109, "ef6e32"),
        ]
        for k, (height, width, depth, z, hue) in enumerate(rings):
            band = []
            for j in range(24):
                t = tau * (j + .28 * (k % 2)) / 24
                at = around(t) * [width, 0., depth] + [0., height, z]
                shade = self.rng.uniform(.68, 1.06)
                color = pigment(hue) * shade
                if k > 4 and self.rng.random() < .18:
                    color = pigment("982d1a")
                band.append(self.point(at, color, self.base, self.head, min(1., k / 4)))
            if k == 0:
                self.cap(band, .009 * UP, "ffe0a6", self.base, True)
            else:
                self.join(prev, band)
                if k >= 6:
                    self.freckles(prev, band)
            prev = band
        self.cap(band, [0., .456, -.108], "ed7639", self.head)
        for side in (-1, 1):
            self.eye(side)

    def freckles(self, prev, band):
        # Small raised flecks lie in the plane of a particular mantle facet.
        for j in range(len(band)):
            if self.rng.random() > .64:
                continue
            a, b, c = [self.vertices[idx][0] for idx in (prev[j-1], prev[j], band[j])]
            u, v = unit(b-a), unit(c-b)
            n = unit(np.cross(u, v))
            centre = (a+b+c) / 3 + n * .0007
            dark = self.rng.random() < .46
            r = self.rng.uniform(.008, .015) if dark else self.rng.uniform(.003, .009)
            rim = []
            for t in range(5):
                angle = tau*t/5
                pos = centre + r * (u * cos(angle) + v * sin(angle))
                rim.append(self.point(pos, pigment("a0391f" if dark else "ffb065"), self.head))
            self.cap(rim, centre + n * .001, "852626" if dark else "ffe3af", self.head)

    def eye(self, side):
        # Dark folded rim, amber iris, horizontal pupil and a pin of light.
        gaze = unit(np.array([side * .48, .13, 1.]))
        right = unit(np.cross(UP, gaze))
        up = np.cross(gaze, right)
        centre = np.array([side * .098, .215, .069])
        layers = [
            (-.042, .041, .047, "953124"), (-.008, .076, .081, "c03c1a"),
            (.033, .068, .075, "f37930"), (.050, .057, .059, "cd411c"),
            (.050, .050, .052, "572018"), (.056, .048, .050, "ae5208"),
            (.067, .043, .043, "ffb619"), (.076, .035, .026, "ffda5c"),
            (.078, .033, .017, "61230b"), (.079, .032, .016, "1c101d"),
        ]
        for k, (depth, width, height, hue) in enumerate(layers):
            ring = []
            for j in range(16):
                t = tau*j/16
                x, y = cos(t), sin(t)
                if k >= 8:
                    x, y = np.sign([x,y]) * np.abs([x,y]) ** .65
                p = centre + gaze * depth + x * width * right + y * height * up
                ring.append(self.point(p, pigment(hue), self.head))
            if k:
                self.join(prev, ring)
            prev = ring
        self.cap(ring, centre + gaze * .083, "080d19", self.head)
        p = centre + gaze * .082 - right * .011 + up * .012
        rim = [self.point(p + .007 * (right*cos(a) + up*sin(a)), pigment("fff3c3"), self.head)
               for a in np.arange(6)*tau/6]
        self.cap(rim, p + gaze * .003, "ffffff", self.head)

    def arm(self, index):
        # The bind pose fans each arm straight out from the web. Keep bind
        # rotations identity, so local joint angles below use world axes.
        angle = (index + .5) * tau / 8
        forward = around(angle)
        right = np.cross(UP, forward)
        start = ROOT + forward * .065
        joints = []
        lengths = np.cumsum([0.] + LENGTHS)
        for j, d in enumerate(lengths[:-1]):
            parent = joints[-1] if j else self.base
            joints.append(self.bone(f"Arm_{index+1}_{j+1}", start + d * forward, parent))
        self.arms.append((angle, joints))
        for k in range(21):
            t = k / 2
            j = min(9, int(t))
            radius = np.interp(t, range(11), RADII)
            centre = start + np.interp(t, range(11), lengths) * forward
            ring = []
            mix = .5 if k % 2 == 0 and k < 20 else 0.
            for i in range(12):
                a = i*tau/12
                pos = centre + radius * (cos(a)*right + sin(a)*UP)
                hue = "ffd499" if sin(a) < -.6 else "cf411e" if sin(a) < .1 else "f56a31"
                if sin(a) > .3 and self.rng.random() < .09:
                    hue = "ffb563"
                col = pigment(hue) * self.rng.uniform(.72, 1.)
                ring.append(self.point(pos, col, joints[j], joints[j-1] if j else self.base, mix))
            if k:
                self.join(prev, ring)
            prev = ring
            if 1 < k < 18:
                self.cup(centre, radius, right, forward, (-1)**k, joints[j], mix)
        self.cap(ring, centre + .003 * forward, "ffc27c", joints[-1])

    def cup(self, centre, radius, right, forward, side, bone, mix):
        normal = unit(.56 * side * right - UP)
        axis = np.cross(normal, forward)
        size = min(.018, radius * .45)
        for k, (height, width, hue) in enumerate([
            (-.3, .7, "cc5227"), (.33, 1., "ffe1a3"), (.39, .58, "ffbf78")
        ]):
            p = centre + (radius + height * size) * normal
            ring = []
            for j in range(7):
                t = j*tau/7
                rim = p + size * width * (forward * cos(t) + axis * sin(t))
                ring.append(self.point(rim, pigment(hue), bone, bone-1, mix))
            if k:
                self.join(prev, ring)
            prev = ring
        self.cap(ring, p - normal * .005, "832f19", bone, other=bone-1, blend=mix)

    def pose(self, action, step):
        """Arm angles are absolute relative to the web, then reduced to
        parent-relative rotations. This keeps curls out of the substrate."""
        phase = tau * step
        pulse = sin(phase)
        lift, lean = .007, 0.
        turn = .13 * pulse
        breath = 1. + .042 * pulse
        if action == "Jet":
            # Fold the fan into a bundle pointing along +Z and pump the mantle.
            lean = -1.49
            lift = .179
            breath = 1. + .09 * pulse
        elif action == "Die":
            turn = .16 * step
            breath = 1. - .32 * step
        elif action == "Attack":
            lean = .08 * sin(phase)
            turn = 0.
            lift += .03 * sin(phase / 2)
        elif action == "Walk":
            lift += .007 * pulse**2
            turn *= .5
        tracks = {
            (self.base, "translation"): ROOT + UP * lift,
            (self.base, "rotation"): Rotation.from_euler("x", lean).as_quat(),
            (self.head, "rotation"): Rotation.from_euler("yx", [turn, .05 * pulse]).as_quat(),
            (self.head, "scale"): [1./breath, breath, 1./breath],
        }
        for i, (angle, joints) in enumerate(self.arms):
            prev = Rotation.identity()
            for j, joint in enumerate(joints):
                spread, tilt, roll = gesture(action, i, j, phase)
                now = Rotation.from_euler("YXZ", [angle + spread, -tilt, roll])
                now *= Rotation.from_euler("Y", -angle)
                tracks[joint, "rotation"] = (prev.inv() * now).as_quat()
                prev = now
        return tracks

    def clip(self, writer, name, duration):
        time = np.linspace(0., duration, 17)
        frames = [self.pose(name, t/duration) for t in time]
        if name != "Die":
            frames[-1] = frames[0]
        times = writer.accessor(time)
        writer.j["accessors"][times].update(min=[0.], max=[float(np.float32(duration))])
        channels, samplers = [], []
        for joint, path in frames[0]:
            data = np.array([frame[joint, path] for frame in frames])
            if path == "rotation":
                for i in range(1, len(data)):
                    if data[i].dot(data[i-1]) < 0:
                        data[i] *= -1
            channels.append(dict(sampler=len(samplers), target=dict(node=joint, path=path)))
            samplers.append(dict(input=times, output=writer.accessor(data), interpolation="LINEAR"))
        return dict(name=name, channels=channels, samplers=samplers)

    def bake(self):
        doc = dict(asset=dict(version="2.0", generator="Solvane reef_octopus.py"),
                   bufferViews=[], buffers=[{}], accessors=[], scene=0)
        writer = Writer(doc, b"")
        self.mantle()
        for i in range(8):
            self.arm(i)
        points, colours, joints, weights = map(np.array, zip(*self.vertices))
        normals = np.zeros_like(points)
        faces = np.array(self.faces)
        a, b, c = points[faces].transpose(1, 0, 2)
        cross = np.cross(b-a, c-a)
        assert np.min(np.linalg.norm(cross, axis=1)) > 1e-10
        for indices in faces.T:
            np.add.at(normals, indices, cross)
        normals /= np.linalg.norm(normals, axis=1, keepdims=True)
        assert np.all(np.isfinite(normals)) and np.allclose(weights.sum(axis=1), 1.)
        assert len(points) < 65536 and len(self.nodes) <= 128
        attributes = dict(POSITION=writer.accessor(points), NORMAL=writer.accessor(normals),
                          COLOR_0=writer.accessor(colours), JOINTS_0=writer.accessor(joints),
                          WEIGHTS_0=writer.accessor(weights))
        doc["materials"] = [dict(name="Ochre skin", pbrMetallicRoughness=dict(
            metallicFactor=0., roughnessFactor=.58))]
        primitive = dict(attributes=attributes, indices=writer.accessor(faces.flatten()), material=0)
        doc["meshes"] = [dict(name="Reef octopus", primitives=[primitive])]
        inv = np.tile(np.eye(4), (len(self.nodes), 1, 1))
        inv[:, 3, :3] = -np.array(self.pivots)  # glTF stores matrices in column order.
        accessor = writer.accessor(inv.reshape(-1, 16))
        doc["accessors"][accessor]["type"] = "MAT4"
        doc["skins"] = [dict(skeleton=self.base, inverseBindMatrices=accessor,
                             joints=list(range(len(self.nodes))))]
        doc["nodes"] = self.nodes + [dict(mesh=0, skin=0, name="Reef octopus")]
        doc["scenes"] = [dict(nodes=[self.base, len(self.nodes)])]
        doc["animations"] = [self.clip(writer, name, seconds) for name, seconds in
                             [("Idle", 4.8), ("Walk", 1.9), ("Jet", .90),
                              ("Attack", .86), ("Die", 1.45)]]
        return writer.finish()


def gesture(action, i, j, phase):
    """Sweep, pitch and twist of arm i at the j-th segment, in radians."""
    offset = phase + 2.4 * i
    side = 1. if i < 4 else -1.
    wave = sin(offset - j * .7)
    if action == "Jet":
        tilt = [-1.03, -1.51, -1.75, -1.78, -1.73, -1.65, -1.59, -1.5, -1.4, -1.3][j]
        return .17 * wave, tilt + .19 * sin(phase - j*.62), .1 * wave
    # From the web down to the sand, out along it, then a tight scroll.
    bend = [0., -.12, -.18, .04, .19, .32, .76, 1.6, 2.64, 3.82][j]
    tilt = [-.52, -.33, -.10, -.10, -.06, 0., .13, .23, .20, .09][j]
    spread = side * (bend * (.96 + .20 * sin(offset)) + .11 * wave)
    roll = side * .56 * sin(j*.43 + .25 * wave)
    if action == "Walk":
        spread += side * .33 * wave
        tilt += .19 * max(0., sin(offset)) if j < 5 else .07 * wave
    elif action == "Attack" and i in (0, 7):
        reach = sin(.5 * phase)**4
        spread = spread * (1.-reach) - side * .30 * reach
        tilt += .52 * reach
    elif action == "Die":
        spread += side * j * .047 * phase/tau
        tilt *= 1. - (phase/tau if j >= 6 else 0.)
    elif i in (1, 6):
        # The two sentry arms reach up, exposing the pale suction cups.
        curl = [0., 0., .19, .74, 1.25, 1.62, 1.39, .87, .21, .03][j]
        tilt += curl * (.75 + .23 * cos(offset))
        roll -= side * 1.33
    else:
        tilt += .08 * (1. + wave) if j >= 4 else .012 * wave
    return spread, tilt, roll


if __name__ == "__main__":
    rig = Rig()
    binary = rig.bake()
    DEST.write_bytes(binary)
    print(f"{DEST}: {len(binary)} bytes, {len(rig.nodes)} joints, {len(rig.faces)} triangles")

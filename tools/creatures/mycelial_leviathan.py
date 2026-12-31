"""Bake the Mycelial Leviathan of the Root-Maw. Run python3 tools/creatures/mycelial_leviathan.py with NumPy and SciPy.

What drinks the root: a trunk of pale mycelium under a ragged cap, a maw in its front, no eyes, and
eight tendrils over the ground. Its body is its own, its tendrils, clips and the way it is written
are the reef octopus's (reef_octopus.py). Metres, +Y up, +Z forward. Gills, maw and cups shine.
"""
from math import cos, pi, sin, tau
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation

import reef_octopus as octopus
from reef_octopus import UP, Writer, around, unit

DEST = Path(__file__).resolve().parents[2] / "game/assets/creatures/creature_mycelial_leviathan.glb"
SIZE = 9.
AROUND = 96
#: The octopus's own colours in this one's.
SKIN = {
    "ffd499": "9fd8c4", "cf411e": "6f6a72", "f56a31": "b9b2a4", "ffb563": "7fe6cf", "ffc27c": "bff3e0",
    "cc5227": "5d5964", "ffe1a3": "8ff0d8", "ffbf78": "58c9b0", "832f19": "1d3f40",
}


def between(rings):
    """The same rings with another between each two, its colour that of the lower one."""
    out = [rings[0]]
    for a, b in zip(rings, rings[1:]):
        out += [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 * 1.01, a[2], (a[3] + b[3]) / 2), b]
    return out


class Leviathan(octopus.Rig):
    def __init__(self):
        super().__init__()
        self.nodes, self.pivots, self.arms = [], [], []
        self.shines = set()
        self.base = self.bone("Foot", octopus.ROOT)
        self.head = self.bone("Trunk", UP * 1.5, self.base)

    def ring(self, height, radius, hue, blend, gill=0., ragged=0., lump=.05, shines=False, lean=0.):
        band = []
        for j in range(AROUND):
            a = tau * j / AROUND
            wave = 1. + ragged * (sin(3*a + 1.) * .6 + sin(7*a) * .3 + sin(13*a + 2.) * .2)
            wave += lump * (sin(5*a + height*3.1) * sin(2*a - height*2.3) + self.rng.uniform(-.25, .25))
            fold = gill * (1 if j % 2 else -1)
            at = around(a) * radius * wave + UP * (height + fold + ragged * .5 * sin(4*a + .5)) + np.array([0., 0., lean])
            # Fibres run up the trunk and out over the cap, with stains between them.
            fibre = .86 + .16 * sin(23*a + 2.*sin(3*a) + height) * sin(9*a - height * 1.7)
            stain = 1. - .3 * max(0., sin(4*a + height*2.6) * sin(6*a - height*1.9 + 1.)) if not shines else 1.
            shade = octopus.pigment(hue) * fibre * stain * self.rng.uniform(.8, 1.06)
            i = self.point(at, shade, self.base, self.head, blend)
            if shines:
                self.shines.add(i)
            band.append(i)
        return band

    def mantle(self):
        body = [
            (.05, 1.5, "57515a", 0.), (.35, 1.45, "6d6670", 0.), (.8, 1.2, "8d867f", .2), (1.3, 1.08, "a59d90", .5),
            (1.9, 1.12, "b4ab9b", .8), (2.5, 1.0, "aaa195", 1.), (3.1, .92, "9b938d", 1.), (3.6, 1.0, "8a8488", 1.),
        ]
        prev = None
        for k, (height, radius, hue, blend) in enumerate(between(body)):
            band = self.ring(height, radius, hue, blend, lump=.09)
            if prev is None:
                self.cap(band, UP * .02, "3a3540", self.base, True)
            else:
                self.join(prev, band)
            prev = band
        # The gills run out from the neck to the rim, folded like a fan, and shine.
        inner = self.ring(3.68, 1.02, "8ff0d8", 1., .03, lump=.0, shines=True)
        self.join(prev, inner)
        prev = inner
        for height, radius, hue, gill in [(3.86, 1.6, "7be6cf", .09), (3.78, 2.3, "57c9b4", .11), (3.52, 2.85, "3d9f95", .06)]:
            band = self.ring(height, radius, hue, 1., gill, ragged=.05 * radius / 2.85, lump=0., shines=True)
            self.join(prev, band)
            prev = band
        top = [
            (3.36, 3.02, "b7a99a", .1), (3.6, 3.05, "7c5f6e", .09), (4.05, 2.8, "5d4560", .07), (4.5, 2.35, "523c5a", .06),
            (4.9, 1.75, "5f4663", .05), (5.2, 1.1, "6f5470", .04), (5.36, .5, "84687f", .03),
        ]
        for height, radius, hue, ragged in between(top):
            band = self.ring(height, radius, hue, 1., ragged=ragged, lump=.05, lean=-.12 * (height - 3.3))
            self.join(prev, band)
            prev = band
        self.cap(band, UP * 5.42 + [0., 0., -.25], "9b8094", self.head)
        self.warts()
        self.threads()
        self.maw()
        for angle, height, size in [(1.0, 1.5, .55), (1.4, 2.1, .4), (-.95, 1.9, .5), (-1.5, 1.2, .42), (2.6, 2.3, .5), (-2.5, 1.6, .6)]:
            self.shelf(angle, height, size)

    def warts(self):
        """Pale scabs on the cap, as on a fly agaric; some of them shine."""
        for _ in range(46):
            a, t = self.rng.uniform(0., tau), self.rng.uniform(.12, .92)
            radius = 2.95 * t
            height = np.interp(radius, [0., .5, 1.1, 1.75, 2.35, 2.8, 3.05], [5.42, 5.36, 5.2, 4.9, 4.5, 4.05, 3.6])
            at = around(a) * radius + UP * height + [0., 0., -.12 * (height - 3.3)]
            n = unit(around(a) * t * 1.3 + UP)
            u = unit(np.cross(n, around(a + .4)))
            v = np.cross(n, u)
            size, glows = self.rng.uniform(.07, .19), self.rng.random() < .35
            hue = "8ff0d8" if glows else "cbbfae"
            prev = None
            for lift, wide in [(-.06, 1.), (.35, .95), (.62, .55)]:
                band = []
                for j in range(7):
                    b = tau * j / 7
                    p = at + n * size * lift + size * wide * self.rng.uniform(.85, 1.1) * (u * cos(b) + v * sin(b))
                    band.append(self.point(p, octopus.pigment(hue) * self.rng.uniform(.8, 1.), self.head))
                if prev:
                    self.join(prev, band)
                prev = band
            self.cap(band, at + n * size * .68, hue, self.head)
            if glows:
                self.shines.update(range(len(self.vertices) - 22, len(self.vertices)))

    def threads(self):
        """Mycelium that hangs from the rim."""
        for k in range(54):
            a = tau * (k + self.rng.uniform(-.3, .3)) / 54
            top = around(a) * 2.86 + UP * 3.5
            long, r = self.rng.uniform(.4, 1.7), self.rng.uniform(.016, .04)
            sway = around(a + 1.6) * self.rng.uniform(-.16, .16) - around(a) * .12
            prev = None
            for i in range(6):
                t = i / 5
                mid = top - UP * long * t + sway * t * t + around(a * 5 + t * 7) * .02
                band = []
                for j in range(4):
                    b = tau * j / 4
                    band.append(self.point(mid + r * (1. - .8 * t) * around(b), octopus.pigment("c9d8c8"), self.head))
                band = band[::-1]
                if prev:
                    self.join(prev, band)
                prev = band
            self.cap(band, top - UP * (long + .03) + sway, "8ff0d8", self.head)

    def maw(self):
        """A slit in the trunk, lit from within, with splinters of bark for teeth."""
        gaze, right = np.array([0., 0., 1.]), np.array([1., 0., 0.])
        middle = np.array([0., 1.95, .98])
        layers = [
            (-.2, .72, 1.02, "8d867f", 0), (.12, .66, .95, "b9ae9c", 0), (.2, .54, .82, "7a5a66", 0),
            (.12, .45, .72, "57c9b4", 1), (-.06, .38, .62, "2f8f86", 1), (-.3, .3, .5, "123436", 0),
        ]
        prev = None
        for depth, wide, high, hue, shines in layers:
            band = []
            for j in range(28):
                t = tau * j / 28
                x, y = cos(t), sin(t)
                pinch = 1. - .35 * abs(y) ** 3
                p = middle + gaze * depth + x * wide * pinch * right + y * high * UP
                band.append(self.point(p, octopus.pigment(hue) * self.rng.uniform(.85, 1.05), self.base, self.head, .85))
            if prev:
                self.join(prev, band)
            if shines:
                self.shines.update(band)
            prev = band
        self.cap(band, middle - gaze * .36, "061214", self.head)
        for j in range(22):
            t = tau * (j + .5) / 22
            x, y = cos(t), sin(t)
            root = middle + gaze * .14 + x * .52 * (1. - .35 * abs(y)**3) * right + y * .8 * UP
            inward = unit(middle + gaze * .28 - root)
            long = self.rng.uniform(.22, .42)
            side = unit(np.cross(inward, gaze))
            up = np.cross(side, inward)
            band = [self.point(root + .055 * (side * cos(b) + up * sin(b)), octopus.pigment("cfc4a8"), self.base, self.head, .85)
                    for b in np.arange(5) * tau / 5]
            self.cap(band, root + inward * long, "f2ead2", self.head)

    def shelf(self, angle, height, size):
        """A bracket fungus on the trunk, shining from below."""
        out = around(angle)
        side = np.cross(UP, out)
        root = out * .95 + UP * height
        rows = []
        for lift, reach, hue in [(-.16, .5, "7be6cf"), (-.05, 1., "57c9b4"), (.03, 1.03, "d6c8ae"), (.2, .6, "7c5f6e")]:
            band = []
            for j in range(13):
                b = pi * (j / 12 - .5)
                p = root + size * reach * (out * cos(b) * .95 + side * sin(b)) + UP * size * lift
                band.append(self.point(p, octopus.pigment(hue) * self.rng.uniform(.85, 1.05), self.base, self.head, .7))
            rows.append(band)
        for a, b in zip(rows, rows[1:]):
            for j in range(12):
                self.faces.extend([(a[j], a[j+1], b[j+1]), (b[j+1], b[j], a[j])])
        self.shines.update(rows[0] + rows[1])
        for band, lift, over in ((rows[0], -.2, False), (rows[-1], .24, True)):
            pole = self.point(root + UP * size * lift, octopus.pigment("7be6cf" if not over else "7c5f6e"), self.base, self.head, .7)
            if not over:
                self.shines.add(pole)
            for j in range(12):
                self.faces.append((band[j], band[j+1], pole) if over else (band[j+1], band[j], pole))

    def cup(self, *parts):
        before = len(self.vertices)
        super().cup(*parts)
        self.shines.update(range(before + 7, len(self.vertices)))

    def pose(self, action, step):
        tracks = super().pose(action, step)
        phase = tau * step
        pulse = sin(phase)
        lean, nod, breath = .02 * pulse, .03 * sin(phase * 2.), 1. + .028 * pulse
        if action == "Attack":
            # It draws back and throws the whole cap forward.
            lean = -.16 * sin(phase / 2)**2 + .42 * max(0., sin(phase - 1.)) * sin(phase / 2)
        elif action == "Die":
            lean, nod, breath = .34 * step**2, .22 * step, 1. - .62 * step**1.5
        tracks[self.head, "rotation"] = Rotation.from_euler("xz", [lean, nod]).as_quat()
        tracks[self.head, "scale"] = [breath**-.5, breath, breath**-.5]
        return tracks

    def bake(self):
        doc = dict(asset=dict(version="2.0", generator="Solvane mycelial_leviathan.py"),
                   bufferViews=[], buffers=[{}], accessors=[], scene=0)
        writer = Writer(doc, b"")
        self.mantle()
        for i in range(8):
            self.arm(i)
        points, colours, joints, weights = map(np.array, zip(*self.vertices))
        faces = np.array(self.faces)
        a, b, c = points[faces].transpose(1, 0, 2)
        cross = np.cross(b - a, c - a)
        normals = np.zeros_like(points)
        for indices in faces.T:
            np.add.at(normals, indices, cross)
        normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-9)
        assert len(points) < 65536 and len(self.nodes) <= 128
        attributes = dict(POSITION=writer.accessor(points), NORMAL=writer.accessor(normals),
                          COLOR_0=writer.accessor(colours), JOINTS_0=writer.accessor(joints),
                          WEIGHTS_0=writer.accessor(weights))
        shining = np.isin(faces, list(self.shines)).all(axis=1)
        doc["materials"] = [
            dict(name="Mycelium", pbrMetallicRoughness=dict(metallicFactor=0., roughnessFactor=.62)),
            dict(name="Gills", emissiveFactor=[.05, .5, .4], pbrMetallicRoughness=dict(metallicFactor=0., roughnessFactor=.5))]
        parts = [dict(attributes=attributes, indices=writer.accessor(faces[mask].flatten()), material=m)
                 for m, mask in enumerate([~shining, shining])]
        doc["meshes"] = [dict(name="Leviathan", primitives=parts)]
        inv = np.tile(np.eye(4), (len(self.nodes), 1, 1))
        inv[:, 3, :3] = -np.array(self.pivots)
        accessor = writer.accessor(inv.reshape(-1, 16))
        doc["accessors"][accessor]["type"] = "MAT4"
        doc["skins"] = [dict(skeleton=self.base, inverseBindMatrices=accessor, joints=list(range(len(self.nodes))))]
        doc["nodes"] = self.nodes + [dict(mesh=0, skin=0, name="Leviathan")]
        doc["scenes"] = [dict(nodes=[self.base, len(self.nodes)])]
        doc["animations"] = [self.clip(writer, name, seconds) for name, seconds in
                             [("Idle", 6.4), ("Walk", 4.), ("Attack", 1.5), ("Die", 2.6)]]
        return writer.finish()


if __name__ == "__main__":
    octopus.LENGTHS = [x * SIZE for x in octopus.LENGTHS]
    octopus.RADII = [x * SIZE for x in octopus.RADII]
    octopus.ROOT = octopus.ROOT * 3.
    paint = octopus.pigment
    octopus.pigment = lambda hue: paint(SKIN.get(hue, hue))
    rig = Leviathan()
    binary = rig.bake()
    DEST.write_bytes(binary)
    print(f"{DEST}: {len(binary)} bytes, {len(rig.nodes)} joints, {len(rig.faces)} triangles")

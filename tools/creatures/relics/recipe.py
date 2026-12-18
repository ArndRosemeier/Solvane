"""Small vocabulary for AssetGenerator's articulated assembly specs. Metres, -Y forward."""

from math import acos, asin, atan2, degrees, hypot, pi, sin


def finish(color, rough=0.58, metal=0, layers=()):
    material = dict(base_color=[*color, 1], roughness=rough, metallic=metal)
    if layers:
        material["pattern"] = dict(layers=layers)
    return material


def bone(parent, head, tail):
    return dict(head=head, tail=tail, **(dict(parent=parent) if parent else {}))


def key(t, turns=None, move=(0, 0, 0)):
    return dict(t=t, turns=turns or {}, move=move)


def clip(seconds, *motions, loop=True):
    return dict(seconds=seconds, motions=motions, loop=loop)


def turn(bone, **angles):
    return dict(turn=dict(bone=bone, **angles))


def pose(*keys):
    return dict(keys=dict(at=keys))


def stride(legs, distance, height, duty):
    """Two-link IK sampled in place. Body moves distance metres per cycle.
    Foot travels at constant speed through stance, curling under on the return."""
    keys = []
    for frame in range(25):
        t = frame / 24
        turns = {}
        for name, (hip, knee, ankle, phase) in legs.items():
            first, second = hip - knee, knee - ankle
            for side, offset in [(".L", phase), (".R", phase + 0.5)]:
                u = (t + offset) % 1
                swing = max(0, (u - duty) / (1 - duty))
                y = distance * (u - duty / 2 - swing**2 * (3 - 2 * swing))
                # Fold the knee under the body on the return.
                z = hip - ankle - height * sin(pi * swing) ** 2
                d = hypot(y, z)
                a = acos(min(1, (first**2 + d**2 - second**2) / (2 * first * d)))
                b = asin(first * sin(a) / second)
                knee_angle = 1 if name == "fore" else -1
                upper = degrees(atan2(-y, z) + knee_angle * a)
                lower = -degrees(knee_angle * (a + b))
                turns[name + side] = dict(pitch=upper)
                turns[name + "_shin" + side] = dict(pitch=lower)
                turns[name + "_foot" + side] = dict(pitch=-upper - lower)
        keys.append(key(t, turns))
    return dict(keys=dict(at=keys, ease="linear"))


class Model:
    def __init__(self, name, materials):
        self.name = "creature_" + name
        self.materials = materials
        self.bones = {}
        self.clips = {}
        self.pieces = []

    def piece(self, mat, joint, **shape):
        binding = dict(bone=joint) if isinstance(joint, str) else dict(bones=joint)
        self.pieces.append(dict(slot=mat, **binding, **shape))

    def loft(self, mat, joint, sections, n=12, power=2, **kw):
        self.piece(mat, joint, loft=dict(sections=sections, power=power), segments=n, **kw)

    def oval(self, mat, joint, centre, radii, n=12, **kw):
        self.piece(mat, joint, sphere=dict(centre=[0, 0, 0], radius=1), at=centre, scale=radii, segments=n, **kw)

    def rod(self, mat, joint, a, b, r, tip=None, n=10):
        self.piece(mat, joint, cylinder=dict(a=a, b=b, radius=r, radius_b=r if tip is None else tip), segments=n)

    def ring(self, mat, joint, centre, radius, thickness, axis="z", n=16, **kw):
        self.piece(
            mat,
            joint,
            torus=dict(centre=[0, 0, 0], radius=radius, thickness=thickness, axis=axis),
            at=centre,
            segments=n,
            **kw,
        )

    def spec(self):
        return dict(
            spec_version=1,
            id=self.name,
            generator="prop.assembly",
            params=dict(
                pieces=self.pieces, sharp_angle=53, rig=dict(bones=self.bones, clips=self.clips, softness=0.095)
            ),
            materials=self.materials,
            textures=dict(texels_per_metre=256, max_size=512),
            qa=dict(
                max_triangles=32000,
                require_uvs=True,
                require_manifold=True,
                require_origin_at_base=True,
                max_dimension_m=7,
            ),
        )

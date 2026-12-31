"""Makes the blister in deep mud under which something waits: a skin of wet peat, swollen and wrinkled,
with small bubbles round its foot.

    python3 tools/creatures/mud_blister.py

It is the thing `mud_blister` of nests with `gets_up` (docs/dungeons/nests.md). Writes the prop
game/assets/props/fen/prop_mud_blister.glb and game/assets/creatures/creature_mud_blister.glb.
Needs numpy and Pillow, no Blender.
"""
import numpy as np
from PIL import Image

import shrouded
import thing_body

RINGS, ROUND = 72, 96
WIDE_M, HIGH_M = 1.25, 0.72
# Where the mud lies that it swells out of (m over the floor, as `MUD_M` of the game's mire.rs).
MUD_M = 0.2
SIZE = 768


def form():
    """Rings from the crown outward, as (rings, round, 3)."""
    rng = np.random.default_rng(2024)
    t = np.linspace(0, 1, RINGS)
    a = np.linspace(0, 2 * np.pi, ROUND + 1)
    tt, aa = np.meshgrid(t, a, indexing="ij")
    lobes = sum(s * np.cos(n * aa + p) for n, s, p in ((2, .07, .4), (3, .05, 2.1), (5, .025, 1.0)))
    r = tt * WIDE_M * (1 + lobes * tt)
    # Swollen in the middle, drawn into a moat and up into a lip before it lies down in the mud.
    swell = np.clip(1 - (tt / 0.72) ** 2.3, 0, 1) ** 0.62
    y = MUD_M + swell * (HIGH_M - MUD_M) + 0.035 * np.exp(-((tt - .86) / .05) ** 2) - 0.05 * np.exp(-((tt - .745) / .035) ** 2)
    y -= 0.28 * np.clip((tt - .92) / .08, 0, 1) ** 1.5
    # Wrinkles run round it where the skin is pushed together, and down it where it hangs.
    y += 0.012 * np.sin(tt * 74 + 2.5 * np.sin(aa * 3 + 1)) * np.clip(tt * 2 - .5, 0, 1) * (tt < .92)
    y += 0.018 * np.sin(aa * 17 + 3 * np.sin(tt * 6)) * np.exp(-((tt - .58) / .14) ** 2)
    x, z = r * np.cos(aa), r * np.sin(aa)
    for _ in range(15):
        far, turn, wide = rng.uniform(.5, 1.0), rng.uniform(0, 6.28), rng.uniform(.045, .13)
        d2 = (x - far * np.cos(turn)) ** 2 + (z - far * np.sin(turn)) ** 2
        y += wide * 0.75 * np.sqrt(np.clip(1 - d2 / wide ** 2, 0, 1))
    y[:, -1] = y[:, 0]
    return np.stack([x, y, z], -1)


def normals(p):
    du, dv = np.gradient(p, axis=0), np.gradient(p, axis=1)
    dv[:, 0] = dv[:, -1] = (p[:, 1] - p[:, -2]) / 2
    n = np.cross(du, dv)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    n[0] = (0, 1, 0)
    return n * np.where(n[..., 1:2] < 0, -1, 1)


def pictures():
    rng = np.random.default_rng(77)
    size = (SIZE, SIZE)
    v, u = np.meshgrid(np.linspace(-1, 1, SIZE), np.linspace(-1, 1, SIZE))
    far = np.hypot(u, v)
    blot = shrouded.noise(rng, size, (9, 9)) + 0.6 * shrouded.noise(rng, size, (28, 28))
    fine = shrouded.noise(rng, size, (110, 110)) + 0.6 * shrouded.noise(rng, size, (260, 260))
    # Threads of old moss and roots in the peat.
    thread = np.clip(1 - np.abs(shrouded.noise(rng, size, (34, 60)) * 26), 0, 1) * (blot > -0.1)
    base = np.array([50, 40, 31.0]) + (blot * 26 + fine * 16)[..., None] * np.array([1, .86, .7])
    # Stretched thin on the crown, it lets some green through.
    thin = np.clip(1 - far / .5, 0, 1)[..., None]
    base = base * (1 - .45 * thin) + np.array([78, 82, 48.0]) * .45 * thin
    base = base * (1 - .5 * thread[..., None]) + np.array([112, 92, 60.0]) * .5 * thread[..., None]
    albedo = Image.fromarray(np.clip(base, 0, 255).astype("uint8"))
    high = 1.6 * fine + 1.4 * blot + 1.5 * thread
    dx, dy = np.gradient(high, axis=1) * 2.4, np.gradient(high, axis=0) * 2.4
    n = np.stack([-dx, -dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return albedo, Image.fromarray(((n * .5 + .5) * 255).astype("uint8"))


def main():
    p = form()
    uv = np.stack([p[..., 0], p[..., 2]], -1) / (2.5 * WIDE_M) + .5
    prop = thing_body.sheet("fen/prop_mud_blister", "peat", p, normals(p), uv, pictures(), 0.24, __file__)
    thing_body.main("fen/prop_mud_blister", "creature_mud_blister")
    print(prop.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main()

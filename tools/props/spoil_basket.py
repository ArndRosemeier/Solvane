"""Makes the basket of earth that the diggers of Mirelle's Flooded Dig carry on their backs:
wicker, a rim of twisted withies, heaped with wet clay.

    python3 tools/props/spoil_basket.py

Its middle is at x = z = 0 and its foot at y = 0; whoever carries it has its back to +z.
Writes game/assets/props/dig/prop_spoil_basket.glb. Needs numpy and Pillow.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "creatures"))
import thing_body

# (height, radius) from under the foot up the wicker, over the rim and across the earth.
WICKER = [(0, .02), (0, .26), (.02, .29), (.12, .32), (.24, .355), (.36, .38), (.45, .395), (.47, .43), (.51, .435), (.52, .4), (.49, .37)]
EARTH = [(.5, .345), (.56, .3), (.62, .24), (.665, .17), (.69, .09), (.7, .0)]
ROUND, SIZE = 40, 512
SPLIT = .7  # above this the picture is earth


def noise(rng, cells):
    small = Image.fromarray((rng.random((cells, cells)) * 255).astype("uint8"))
    return np.asarray(small.resize((SIZE, SIZE), Image.BICUBIC), float) / 255 - .5


def pictures():
    rng = np.random.default_rng(212)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE
    # Withies go over and under the uprights, row by row.
    rows, posts = y / SPLIT * 22, x * 40
    over = np.where(np.floor(rows) % 2 == 0, 1, -1) * np.cos(posts * np.pi)
    withy = np.abs(np.sin(rows * np.pi)) ** .6 * (.75 + .25 * over)
    fine, mid, big = noise(rng, 170), noise(rng, 26), noise(rng, 7)
    lumps = np.maximum(noise(rng, 34), 0) * 2 + mid + .5 * fine
    earth = y > SPLIT
    wicker = np.array([150, 116, 72.]) * (.45 + .62 * withy + .22 * big + .2 * fine)[..., None]
    clay = np.array([146, 104, 70.]) * (.86 + .35 * lumps + .3 * big)[..., None]
    base = np.where(earth[..., None], clay, wicker)
    high = np.where(earth, 3 * lumps, 3.2 * withy + .4 * fine)
    n = np.stack([-np.gradient(high, axis=1) * 1.6, -np.gradient(high, axis=0) * 1.6, np.ones_like(high)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return [Image.fromarray(np.clip(i, 0, 255).astype("uint8")) for i in (base, (n * .5 + .5) * 255)]


def main():
    rng = np.random.default_rng(3)
    line = np.array(WICKER + EARTH, float)
    a = np.linspace(0, 2 * np.pi, ROUND + 1)
    lump = rng.uniform(-1, 1, (len(line), ROUND + 1)) * .02
    lump[:len(WICKER)] *= .15
    lump[-1] = 0
    lump[:, -1] = lump[:, 0]
    h, r = line[:, :1] + lump, np.maximum(line[:, 1:] + lump * .6, .001)
    p = np.stack([r * np.sin(a), h, r * np.cos(a) * .86], -1)
    along = np.concatenate([np.linspace(.01, SPLIT - .02, len(WICKER)), np.linspace(SPLIT + .02, .99, len(EARTH))])
    uv = np.stack([np.broadcast_to(a / (2 * np.pi), h.shape), np.broadcast_to(along[:, None], h.shape)], -1)
    du, dv = np.gradient(p, axis=1), np.gradient(p, axis=0)
    du[:, 0] = du[:, -1] = (p[:, 1] - p[:, -2]) / 2
    n = np.cross(dv, du)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    n[0], n[-1] = [0, -1, 0], [0, 1, 0]
    out = np.stack([np.sin(a), 0 * a, np.cos(a)], -1)
    if (n[3] * out).sum() < 0:
        n[1:-1] = -n[1:-1]
    thing_body.sheet("dig/prop_spoil_basket", "basket", p, n, uv, pictures(), .92, "tools/props/spoil_basket.py")


if __name__ == "__main__":
    main()

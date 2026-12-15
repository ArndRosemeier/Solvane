"""Bake flowing bark in bind-pose space, shared across UV seams and materials."""
import numpy as np
from scipy.ndimage import distance_transform_edt, map_coordinates
from scipy.spatial import cKDTree

from atlas import png, smooth


def surface(uv, points, size=512):
    """Rasterise each UV triangle and extend its nearest sample into the gutter."""
    tri = uv * size - .5
    lo = np.ceil(tri.min(1)).astype(int)
    extent = np.maximum(0, np.floor(tri.max(1)).astype(int) - lo + 1)
    count = extent.prod(1)
    face = np.repeat(np.arange(len(tri)), count)
    offset = np.arange(len(face)) - np.repeat(count.cumsum() - count, count)
    width = extent[face, 0]
    xy = lo[face] + np.column_stack((offset % width, offset // width))

    def cross(a, b):
        return a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]

    a, b, c = tri[face].transpose(1, 0, 2)
    det = cross(b - a, c - a)
    with np.errstate(divide='ignore', invalid='ignore'):
        u = cross(xy - a, c - a) / det
        v = cross(b - a, xy - a) / det
    inside = (u >= 0) & (v >= 0) & (u + v <= 1)
    x, y = xy[inside].T
    field = np.full((size, size, 3), np.nan)
    bary = np.column_stack((1 - u - v, u, v))[inside]
    field[y, x] = np.einsum('ijk,ij->ik', points[face[inside]], bary)
    nearest = distance_transform_edt(np.isnan(field[:, :, 0]), return_distances=False, return_indices=True)
    return field[tuple(nearest)]


def bark_maps(uv, points, eye_y, female, colour, normal, orm):
    xyz = surface(uv, points) - [0, eye_y, 0]
    x, y, z = xyz.transpose(2, 0, 1)
    rng = np.random.default_rng(928 if female else 271)
    grid = rng.normal(size=(48, 48, 48))

    def noise(scale, offset=0):
        coords = (xyz / scale + offset).transpose(2, 0, 1)
        return map_coordinates(grid, coords, mode='grid-wrap', order=3)

    broad = noise(.035)
    flecks = noise(.003)
    fine = noise(.0012)
    # Bend a field of elongated cells around burls. Adjacent cell boundaries
    # form forks. Break them up with fine grain so they never read as rings.
    warp = .004 * broad + .0009 * noise(.009) + .00038 * flecks
    growth = xyz + np.stack([warp, .007 * noise(.03, 8), .005 * noise(.021, 16)], -1)
    growth /= [.014, .078, .014]
    sites = rng.uniform(-12, 12, (24**3, 3))
    # Tile the field so a single tree also covers the full length of the legs.
    dist, _ = cKDTree(sites + 12, boxsize=24).query((growth + 12) % 24, k=2)
    border = dist[:, :, 1] - dist[:, :, 0]
    groove = np.exp(-(border / .063)**2) * smooth(.84 + .37 * flecks)
    lip = np.exp(-((border - .13) / .064)**2)
    grain = noise([.004, .022, .004])
    moss = smooth((noise(.019, 6) + .43 * flecks + .24 * fine - .42) / 1.24)

    # Keep the central face soft. Let the wood grow in from the temples,
    # jaw and hairline. Keep a little amber stippling across the cheeks.
    edge = np.maximum.reduce([abs(x) - .036, y - .023, -y - .083, .055 - z])
    wood = smooth((edge + .006 * broad + .002 * flecks) / .035)
    amber = smooth((flecks + .6 * fine - 1.15) / .75)
    cheek = np.exp(-((y + .022) / .016)**2 - ((abs(x) - .038) / .021)**2)
    base, target = ([93, 129, 56], [152, 96, 63]) if female else ([83, 47, 32], [164, 129, 88])
    diffuse = target + (colour - base) * [1.04, .94, .88]
    if not female:
        # Preserve lip and socket contrast when lifting the darker scan.
        mouth = np.exp(-((y + .061) / .012)**2 - (x / .025)**4)
        eyes = np.exp(-(y / .019)**2 - ((abs(x) - .029) / .023)**2)
        diffuse -= ((mouth + .56 * eyes) * smooth((z - .055) / .02))[..., None] * [10, 25, 16]
    tone = 4 * broad + 2.2 * fine + wood * (9 * grain + 5 * flecks - 44 * groove + 12 * lip)
    diffuse += tone[..., None] * [1, .84, .64]
    diffuse += (wood * moss)[..., None] * [-44, -7, -21]
    diffuse += (amber * (wood + cheek))[..., None] * [47, 44, 16]

    height = wood * (.25 * grain + .09 * flecks - .55 * groove + .14 * lip)
    dy, dx = np.gradient(height)
    n = normal / 127.5 - 1
    n[:, :, 0] -= dx
    n[:, :, 1] += dy
    n /= np.maximum(.001, np.linalg.norm(n, axis=-1, keepdims=True))
    orm[:, :, 1] += wood * (193 + 16 * groove - orm[:, :, 1])
    return tuple(png(*a.transpose(2, 0, 1)) for a in (orm, diffuse, 127.5 * (1 + n)))

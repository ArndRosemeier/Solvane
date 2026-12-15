"""Fit an underlayer to each head and build solid locks inside the original groom."""
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

from atlas import smooth


def unit(v):
    return v / np.maximum(1e-10, np.linalg.norm(v, axis=-1, keepdims=True))


def ribbons(pos, uv, faces):
    # The export splits some strips at triangle boundaries. Weld for chart
    # discovery only, retaining the actual skinned vertices and split normals.
    ids = np.unique(faces)
    _, remap = np.unique(np.round(np.c_[pos[ids], uv[ids]], 5), axis=0, return_inverse=True)
    remap = remap.ravel()
    triangles = remap[np.searchsorted(ids, faces)]
    _, first = np.unique(np.sort(triangles, axis=1), axis=0, return_index=True)
    graph = coo_matrix((np.ones(triangles.size), (
        triangles.ravel(), np.roll(triangles, 1, axis=1).ravel())))
    count, group = connected_components(graph, directed=False)
    group = group[remap]
    lo = np.full((count, 2), np.inf)
    hi = -lo.copy()
    np.minimum.at(lo, group, uv[ids])
    np.maximum.at(hi, group, uv[ids])
    extent = (hi - lo)[group]
    local = np.divide(uv[ids] - lo[group], extent, out=np.full_like(extent, .5),
                      where=extent > 1e-6)
    # Keep one chart across each whole strip, including its split vertices.
    # A mix of split tips and broad locks breaks the silhouette of the cut.
    flyaway = group % 4 == 3
    uv[ids, 0] = np.where(flyaway, .875 + local[:, 0] * .125,
                          (local[:, 0] + group % 3) / 4)
    uv[ids, 1] = local[:, 1]
    return faces[np.sort(first)], ids, group, local


def sideburns(pos, ids, group, head):
    # The short groom exports end hundreds of strips on the same straight
    # line. Stagger the tips and slope the lower edge towards the cheek.
    vertices, _, _, scale, _ = head
    x, y, z = (pos[ids] / scale).T
    depth = vertices[:, 1].max() / scale - y
    cheek = smooth((abs(x) - .055) / .017) * smooth((depth - .102) / .034)
    cheek *= smooth((z + .004) / .014) * smooth((.049 - z) / .020)
    jitter = .5 + .5 * np.sin(group * 117.41)
    pos[ids, 1] += scale * cheek * (.008 * jitter + .006 * smooth((z - .012) / .015))


def shell(head, scalp, cards, style):
    pos, normals, faces, scale, ear = head
    roots, strength = scalp
    # Match the exported scalp to the base. Its painted falloff controls the
    # temples and the forehead. Some short cuts omit the entire back of the
    # skull, so sample along the head normals for a continuation at the nape.
    distance, idx = cKDTree(roots).query(pos)
    painted = smooth((strength[idx] - .12) / .64) * (distance < .001)
    x, y, z = (pos / scale).T
    depth = y.max() - y
    tree = cKDTree(cards)
    offsets = np.array([0, .003, .007, .012, .018, .025, .033])
    samples = pos[:, None] + normals[:, None] * offsets[None, :, None] * scale
    d = tree.query(samples)[0] / scale
    density = smooth((.009 - d) / .006)
    inside = density[:, :4].max(axis=1)
    rear = smooth((.016 - z) / .036) * smooth((.204 - depth) / .038)
    rear *= smooth((.099 - abs(x)) / .016)
    # Pull the inferred nape in behind the lobe. The head curves inward
    # here, so a ray cast from the neck can hit a distant sideburn.
    rear *= 1 - smooth((depth - .117) / .025) * smooth((z + .049) / .018)
    if style in ('M_Mohawk', 'S_HairLoss', 'S_Cornrows'):
        rear *= smooth((.012 - distance / scale) / .011)
    margin = np.maximum(painted, rear * inside)
    margin *= 1 - smooth((depth - .136) / .016) * smooth((z + .043) / .016)
    # Weld UV seams for smoothing. Do not spread the shell onto the ears or face.
    _, weld = np.unique(pos.round(6), axis=0, return_inverse=True)
    weld = weld.ravel()
    src = weld[faces.ravel()]
    neighbour = np.roll(faces, 1, axis=1).ravel()
    def blur(values):
        return np.bincount(src, weights=values[neighbour])[weld] / np.maximum(1, np.bincount(src)[weld])
    margin = .7 * margin + .3 * blur(margin)
    height = (density @ offsets) / np.maximum(1, density.sum(axis=1))
    height = .55 * blur(height) + .45 * height
    # Comb the relief back over the crown. V follows the arc down the nape.
    v = np.arctan2(-z, .108 - depth)
    sweep = {'S_Casual': .019, 'S_Clean': -.017, 'S_SideSweptFringe': .036,
             'S_Messy': -.013, 'M_Layered': .026}.get(style, .004)
    cross = x + sweep * np.sin(v + 1.2) + .002 * np.sin(5 * v + x * 32)
    if 'Curl' in style or 'Braid' in style:
        cross += .003 * np.sin(13 * v + 80 * x)
    u = cross / .018
    ridge = np.cos(2 * np.pi * u) + .33 * np.cos(4 * np.pi * u + v)
    width = np.clip(.002 + .53 * height, .002, .013)
    width *= (.86 + .15 * ridge) * smooth((margin - .12) / .76)
    # Embed the boundary just below the skin to avoid a visible cut edge.
    offset = width - .001 * (1 - smooth(margin / .45))
    shape = pos + normals * (offset * scale)[:, None]
    faces = faces[(margin[faces].mean(axis=1) > .14) & ~ear[faces].any(axis=1)]
    ids, triangles = np.unique(faces, return_inverse=True)
    triangles = triangles.reshape(-1, 3)
    a, b, c = shape[faces].transpose(1, 0, 2)
    fn = np.cross(b - a, c - a)
    fn *= np.sign((fn * normals[faces[:, 0]]).sum(axis=1))[:, None]
    total = np.zeros_like(pos)
    np.add.at(total, faces.ravel(), np.repeat(fn, 3, axis=0))
    n = unit(normals + unit(total))
    return shape[ids], n[ids], np.c_[u * .25, v * .72][ids], triangles, ids


def locks(pos, ids, group, local, style):
    # Sweep a tapered, oval cross-section along the longest authored guides.
    # Work in UV space so the centreline follows bends in braids and buns.
    order = np.argsort(group, kind='stable')
    starts = np.r_[0, np.cumsum(np.bincount(group))]
    xyz = pos[ids[order]]
    span = np.maximum.reduceat(xyz, starts[:-1]) - np.minimum.reduceat(xyz, starts[:-1])
    rank = np.argsort(-np.linalg.norm(span, axis=1), kind='stable')
    braided = 'Braid' in style or 'Cornrows' in style
    out = []
    sides = 6
    angle = np.arange(sides) * (2 * np.pi / sides)
    for k in rank[:360]:
        sel = order[starts[k]:starts[k + 1]]
        strip = ids[sel]
        u, v = local[sel].T
        if u.min() > .1 or v.min() > .1:
            continue
        rows = np.linspace(0, 1, 7 if braided else 5)
        def rail(mask):
            path = np.flatnonzero(mask)
            path = path[np.argsort(v[path])]
            if len(path) < 2 or np.ptp(v[path]) < .75:
                return None
            return np.stack([np.interp(rows, v[path], val) for val in pos[strip[path]].T], axis=1)
        left, right = rail(u < .25), rail(u > .75)
        if left is None or right is None:
            continue
        centre = (left + right) * .5
        tangent = unit(np.gradient(centre, axis=0))
        up = unit(np.cross(tangent, right - left))
        across = np.cross(up, tangent)
        if np.any(np.linalg.norm(across, axis=1) < .9):
            continue
        radius = np.clip(.42 * np.linalg.norm(right - left, axis=1), .00055, .007)
        radius *= .065 + .935 * np.sin(np.pi * rows) ** .55
        phase = angle[None, :] + (rows[:, None] * np.pi * 1.5 if braided else 0)
        dx = across[:, None] * np.cos(phase)[:, :, None]
        dy = up[:, None] * np.sin(phase)[:, :, None]
        ratio = .82 if braided else .48
        shape = centre[:, None] + radius[:, None, None] * (dx + ratio * dy)
        n = unit(dx + dy / ratio)
        uv = np.stack(np.broadcast_arrays(angle / (8 * np.pi) + (k % 4) / 4, rows[:, None]), axis=-1)
        # One source per ring keeps the cross section intact under morphs.
        nearest = strip[np.argmin(np.linalg.norm(centre[:, None] - pos[strip], axis=2), axis=1)]
        out.append((shape, n, uv, np.repeat(nearest, sides)))
        if len(out) == 128:
            break
    shapes, normals, uv, sources = map(np.stack, zip(*out))
    index = np.arange(sources.size).reshape(shapes.shape[:3])
    nxt = np.roll(index, -1, axis=2)
    a, b, c, d = index[:, :-1], nxt[:, :-1], index[:, 1:], nxt[:, 1:]
    faces = np.stack((a, b, c, b, d, c), axis=-1)
    return (shapes.reshape(-1, 3), normals.reshape(-1, 3), uv.reshape(-1, 2),
            faces.reshape(-1, 3), sources.ravel())

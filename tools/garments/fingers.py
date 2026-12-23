"""Lay a generated gauntlet onto the reference hand, finger on finger.

Both hands are followed from the wrist outward along their surface. Where the
surface runs into a dead end is a fingertip; the middles of the cross sections
behind it are that finger's line. The gauntlet is first moved as a whole so
that the lines lie on each other, then bent the rest of the way.
"""

from itertools import permutations

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components, dijkstra

# Metres behind the tip at which a finger's middle is taken.
STEPS = (0.0, 0.01, 0.02, 0.03)
# Metres up the arm at which the wrist's and the cuff's middles are taken.
SLICES = (0.0, 0.035, 0.07)


def unit(v):
    return v / np.linalg.norm(v)


def net(points, tris):
    """The mesh's edges, each with its length."""
    e = np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]])
    long = np.linalg.norm(points[e[:, 0]] - points[e[:, 1]], axis=1) + 1e-7
    g = coo_matrix((long, (e[:, 0], e[:, 1])), (len(points),) * 2).tocsr()
    return g.maximum(g.T)


def tips(far, edges):
    """Points where the way from the wrist ends, for each finger at least 2.5 cm long."""
    alive, found = {}, []
    for level in np.arange(far.max() - 0.003, 0.015, -0.003):
        on = np.where(far > level)[0]
        count, label = connected_components(edges[on][:, on], directed=False)
        of = dict(zip(on.tolist(), label.tolist()))
        groups = {}
        for tip in alive:
            groups.setdefault(of[tip], []).append(tip)
        for group in groups.values():
            group.sort(key=lambda t: -far[t])
            for t in group[1:]:
                del alive[t]
            if len(group) > 1 and far[group[1]] - level > 0.025:
                found += [t for t in group if far[t] - level > 0.025 and t not in found]
        for c in set(range(count)) - set(groups):
            mine = on[label == c]
            alive[mine[far[mine].argmax()]] = True
    return found


def lines(points, tris, joint, way):
    """The middles of the five fingers, one after the other, and of the wrist."""
    q = points - joint
    along, edges = q @ way, net(points, tris)
    near = np.linalg.norm(q - along[:, None] * way, axis=1)
    start = np.where((np.abs(along) < 0.004) & (near < 0.07))[0]
    far = dijkstra(edges, directed=False, indices=start, min_only=True)
    far[(along < 0) | ~np.isfinite(far) | (np.linalg.norm(q, axis=1) > 0.28)] = 0
    ends = []
    for t in sorted(tips(far, edges), key=lambda t: -np.linalg.norm(q[t])):
        # A finger with a lining ends twice, the lining inside the finger.
        if all(np.linalg.norm(points[t] - points[o]) > 0.011 for o in ends):
            ends.append(t)
    if len(ends) != 5:
        raise SystemExit(f"a hand of {len(ends)} fingers: make the model again")
    out = []
    for tip in ends:
        for back in STEPS:
            level = far[tip] - back
            on = np.where(far > level - 0.004)[0]
            _, label = connected_components(edges[on][:, on], directed=False)
            mine = on[label == label[on == tip]]
            ring = points[mine[far[mine] < level + 0.004]]
            out.append((ring.min(0) + ring.max(0)) / 2)
    for back in SLICES:
        ring = points[(np.abs(along + back) < 0.006) & (near < 0.1)]
        out.append((ring.min(0) + ring.max(0)) / 2)
    return np.array(out)


def similar(a, b):
    """The turn, scale and move that lays points `a` best on `b`."""
    ca, cb = a.mean(0), b.mean(0)
    u, s, v = np.linalg.svd((a - ca).T @ (b - cb))
    flip = np.diag([1, 1, np.sign(np.linalg.det(v.T @ u.T))])
    turn = v.T @ flip @ u.T
    scale = (s * np.diag(flip)).sum() / ((a - ca) ** 2).sum()
    return lambda p: (p - ca) @ turn.T * scale + cb


def in_order(pins, goal):
    """The gauntlet's lines with its fingers in the hand's order: the one that fits best."""
    n = len(STEPS)
    ways = [sum((list(range(f * n, f * n + n)) for f in order), []) for order in permutations(range(5))]
    tail = list(range(5 * n, len(pins)))
    return min((pins[w + tail] for w in ways), key=lambda p: np.linalg.norm(similar(p, goal)(p) - goal))


def onto_hand(points, tris, body, joint, way):
    """How to move the placed gauntlet's points so that its fingers lie on the hand's."""
    joint, way = np.array(joint), unit(np.array(way, float))
    own = (np.linalg.norm(body.points - joint, axis=1) < 0.32) & (np.arange(len(body.points)) < body.body_points)
    goal = lines(body.points, body.tris[own[body.tris].all(1)], joint, way)
    pins = in_order(lines(points, tris, joint, way), goal)
    whole = similar(pins, goal)
    pins = whole(pins)
    left = goal - pins

    def bend(p, reach=0.018):
        # Smooth between the pins, and still at a far cuff.
        d2 = ((pins[:, None] - pins[None]) ** 2).sum(2)
        weigh = np.linalg.solve(np.exp(-d2 / (2 * reach**2)) + 0.05 * np.eye(len(pins)), left)
        out = p.copy()
        for k in range(0, len(p), 100000):
            some = p[k : k + 100000]
            d2 = ((some[:, None] - pins[None]) ** 2).sum(2)
            out[k : k + 100000] += np.exp(-d2 / (2 * reach**2)) @ weigh
        return out

    off = np.linalg.norm(left, axis=1) * 1000
    print(f"fingers: at most {off.max():.1f} mm off before bending")
    return lambda p: bend(whole(p))

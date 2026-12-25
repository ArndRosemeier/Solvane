"""Finds bodies that jerk in a film: python3 motion.py <film.mp4> ...   (needs numpy and opencv-python-headless)

Follows many small points from picture to picture. Where a patch of points
all change their step at once, much more than they did before and after,
something was thrown or snapped. Prints when, where and how far, in pixels of
a picture 1280 wide. Cuts, water and particles can be named too: look at the
pictures round each time before believing it.
"""
import sys
from pathlib import Path

import cv2
import numpy as np

WIDE, CELL, LEAST, POINTS = 1280, 80, 2.0, 5
LK = dict(winSize=(19, 19), maxLevel=3)


def pictures(path):
    film = cv2.VideoCapture(str(path))
    while True:
        ok, picture = film.read()
        if not ok:
            return
        high = round(picture.shape[0] * WIDE / picture.shape[1])
        yield cv2.cvtColor(cv2.resize(picture, (WIDE, high)), cv2.COLOR_BGR2GRAY)


def follow(a, b, points):
    """The points in `b`, and which of them are followed back to where they were."""
    there, _, _ = cv2.calcOpticalFlowPyrLK(a, b, points, None, **LK)
    back, _, _ = cv2.calcOpticalFlowPyrLK(b, a, there, None, **LK)
    return there, np.linalg.norm((back - points).reshape(-1, 2), axis=1) < 0.4


def jerks(path):
    fps = cv2.VideoCapture(str(path)).get(cv2.CAP_PROP_FPS)
    last = []
    for n, picture in enumerate(pictures(path)):
        last = (last + [picture])[-3:]
        if len(last) < 3:
            continue
        a, b, c = last
        points = cv2.goodFeaturesToTrack(b, 1500, 0.01, 7)
        if points is None:
            continue
        before, ok1 = follow(b, a, points)
        after, ok2 = follow(b, c, points)
        ok = ok1 & ok2
        at = points.reshape(-1, 2)[ok]
        if len(at) < 20:
            continue
        # How much the step changes, without what the camera does.
        change = (after + before - 2 * points).reshape(-1, 2)[ok]
        change -= np.median(change, axis=0)
        cells = {}
        for p, d in zip(at, change):
            cells.setdefault((int(p[0] // CELL), int(p[1] // CELL)), []).append(d)
        for cell, ds in cells.items():
            ds = np.array(ds)
            mid = np.median(ds, axis=0)
            size = np.linalg.norm(mid)
            # They go together: a body, not spray.
            if len(ds) >= POINTS and size > LEAST and np.median(np.linalg.norm(ds - mid, axis=1)) < size * 0.35:
                yield (n - 1) / fps, cell, mid


for film in map(Path, sys.argv[1:]):
    found = {}
    for t, (x, y), d in jerks(film):
        found.setdefault(round(t, 3), []).append((np.linalg.norm(d), x, y, d))
    print(f"{film.name}: {len(found)} pictures with a jerk")
    for t, all_ in sorted(found.items()):
        size, x, y, d = max(all_, key=lambda f: f[0])
        print(f"  {t:6.2f} s  {len(all_):2} patches, most {size:5.1f} px ({d[0]:+.1f}, {d[1]:+.1f}) near {x * CELL + CELL // 2}, {y * CELL + CELL // 2}")

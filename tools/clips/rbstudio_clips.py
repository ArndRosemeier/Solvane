"""RBStudio BVH clips -> an Actors clip library (index.json + one i16 .bin per clip).

    python tools/clips/rbstudio_clips.py <fab-rbstudio-survivors folder> <out folder>

then seal it into the game's encrypted pack:

    cargo run --release -p solvane_game --example pack_clips -- <out folder> assets/rbstudio/clips.pack

The BVH (see the PrivateAssets folder's README) is Unreal's mannequin: Unreal bone names, centimetres,
Z up, the character facing -Y with its left at +X, rotations as Blender's BVH export writes them
(each joint's change since rest in the armature's axes, channels X Y Z meaning Rx * Ry * Rz). So a
joint's global rotation is already Actors' "model-space rotation change since rest"; it only needs
Actors' axes (+Y up, +Z forward, left at +X). Root motion is the pelvis place in hip heights, as
Actors' importRigClip (tools/import-makehuman/src/rigclip.ts) writes it. Needs numpy.
"""
import gzip
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
FPS = 30.0
# Unreal space (x left, -y forward, z up) -> Actors (x left, y up, z forward).
AXES = np.array([[1.0, 0, 0], [0, 0, 1.0], [0, -1.0, 0]])
SKIP = ("ik_", "interaction", "center_of_mass", "twist", "root")


def tail(name):
    """The joint a bone points at, as Solvane's clipbake fits the MetaHuman (tail_child)."""
    fixed = {"pelvis": "spine_01", "spine_01": "spine_02", "spine_02": "spine_03", "spine_03": "spine_04",
             "spine_04": "spine_05", "spine_05": "neck_01", "neck_01": "neck_02", "neck_02": "head"}
    if name in fixed:
        return fixed[name]
    if "_" not in name:
        return None
    stem, side = name.rsplit("_", 1)
    limbs = {"clavicle": "upperarm", "upperarm": "lowerarm", "lowerarm": "hand", "hand": "middle_metacarpal",
             "thigh": "calf", "calf": "foot", "foot": "ball"}
    if stem in limbs:
        return f"{limbs[stem]}_{side}"
    finger, seg = stem.rsplit("_", 1) if "_" in stem else (stem, "")
    nxt = {"metacarpal": "01", "01": "02", "02": "03"}.get(seg)
    return f"{finger}_{nxt}_{side}" if nxt else None


def load_bvh(path):
    lines = gzip.open(path, "rt").read().split("\n")
    names, parents, offsets, stack, last, i = [], [], [], [], None, 0
    while not lines[i].strip().startswith("MOTION"):
        s = lines[i].split()
        if s and s[0] in ("ROOT", "JOINT"):
            names.append(s[1])
            parents.append(stack[-1] if stack else -1)
            last = len(names) - 1
        elif s and s[0] == "End":
            last = None
            stack.append(None)
            i += 1  # the End Site's "{"
        elif s and s[0] == "{" and last is not None:
            stack.append(last)
            last = None
        elif s and s[0] == "}":
            stack.pop()
        elif s and s[0] == "OFFSET" and stack and stack[-1] is not None and len(offsets) < len(names):
            offsets.append([float(x) for x in s[1:4]])
        elif s and s[0] == "CHANNELS" and s[2:] != ["Xposition", "Yposition", "Zposition", "Xrotation", "Yrotation", "Zrotation"]:
            raise ValueError(f"{path}: unexpected channels {s[2:]}")
        i += 1
    frames = int(lines[i + 1].split()[1])
    dt = float(lines[i + 2].split()[2])
    if abs(dt * FPS - 1) > 1e-3:
        raise ValueError(f"{path}: {1 / dt:.2f} fps, expected {FPS}")
    data = np.array([[float(x) for x in l.split()] for l in lines[i + 3:i + 3 + frames]])
    return names, parents, np.array(offsets), data


def quat_axis(axis, deg):
    a = np.radians(deg) / 2
    q = np.zeros(deg.shape + (4,))
    q[..., axis] = np.sin(a)
    q[..., 3] = np.cos(a)
    return q


def qmul(a, b):
    ax, ay, az, aw = np.moveaxis(a, -1, 0)
    bx, by, bz, bw = np.moveaxis(b, -1, 0)
    return np.stack([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)


def qrot(q, v):
    u, w = q[..., :3], q[..., 3:]
    t = 2 * np.cross(u, v)
    return v + w * t + np.cross(u, t)


def forward(names, parents, data):
    """Global rotations (frames, joints, 4) and positions (frames, joints, 3), Unreal axes."""
    n = len(data)
    loc = data.reshape(n, len(names), 6)
    rot = np.zeros((n, len(names), 4))
    pos = np.zeros((n, len(names), 3))
    for j, p in enumerate(parents):
        e = loc[:, j, 3:6]
        local = qmul(qmul(quat_axis(0, e[:, 0]), quat_axis(1, e[:, 1])), quat_axis(2, e[:, 2]))
        if p < 0:
            rot[:, j], pos[:, j] = local, loc[:, j, :3]
        else:
            rot[:, j] = qmul(rot[:, p], local)
            pos[:, j] = pos[:, p] + qrot(rot[:, p], loc[:, j, :3])
    return rot, pos


def to_actors_quat(q):
    """A rotation in Unreal's axes as the same rotation in Actors' axes: AXES * R * AXES^T."""
    v = q[..., :3] @ AXES.T  # a proper rotation maps the axis and keeps the angle
    return np.concatenate([v, q[..., 3:]], -1)


def slerp(a, b, t):
    d = np.sum(a * b, -1, keepdims=True)
    b = np.where(d < 0, -b, b)
    d = np.abs(d).clip(-1, 1)
    th = np.arccos(d)
    s = np.sin(th)
    small = s < 1e-6
    wa = np.where(small, 1 - t, np.sin((1 - t) * th) / np.where(small, 1, s))
    wb = np.where(small, t, np.sin(t * th) / np.where(small, 1, s))
    q = wa * a + wb * b
    return q / np.linalg.norm(q, axis=-1, keepdims=True)


def convert(spec, bvh, rig_names):
    names, parents, offsets, data = load_bvh(bvh)
    if [n for n in names if not n.startswith(SKIP)] != rig_names:
        raise ValueError(f"{bvh}: a different skeleton")
    rot, pos = forward(names, parents, data)
    idx = [names.index(b) for b in rig_names]
    q = to_actors_quat(rot[:, idx])
    hips = pos[:, names.index("pelvis")] @ AXES.T
    n = len(q)
    blend = int(round(spec.get("blend", 0) * FPS))
    if spec["loop"] and blend > 1:
        # Ease the last frames back to the first, so the loop closes without a pop.
        for k in range(blend):
            f = n - blend + k
            t = (k + 1) / blend
            t = t * t * (3 - 2 * t)
            q[f] = slerp(q[f], q[0], t)
            hips[f] = hips[f] * (1 - t) + hips[0] * t
    for f in range(1, n):  # sign-continuous
        flip = np.sum(q[f] * q[f - 1], -1) < 0
        q[f][flip] *= -1
    return q, hips


def main():
    src, out = sys.argv[1], sys.argv[2]
    spec = json.load(open(os.path.join(HERE, "rbstudio.json"), encoding="utf-8"))
    manifest = json.load(open(os.path.join(src, "manifest.json"), encoding="utf-8"))
    by_name = {c["name"]: c for c in manifest["clips"] if c.get("bvh")}
    first = os.path.join(src, by_name[spec["clips"][0]["from"]]["bvh"])
    names, parents, offsets, data = load_bvh(first)
    rig = [n for n in names if not n.startswith(SKIP)]
    # Rest: every rotation zero, the joints at their offsets.
    rest_data = np.zeros((1, len(names) * 6))
    rest_data.reshape(len(names), 6)[:, :3] = offsets
    _, rest_pos = forward(names, parents, rest_data)
    rest = {b: rest_pos[0, names.index(b)] @ AXES.T for b in names}
    ref = []
    for b in rig:
        t = tail(b)
        if t in rest:
            d = rest[t] - rest[b]
        else:
            p = parents[names.index(b)]
            d = rest[b] - rest[names[p]]
        ref += list(d / np.linalg.norm(d))
    foot_y = min(rest[b][1] for b in ("ball_l", "ball_r", "foot_l", "foot_r"))
    hip_y = rest["pelvis"][1]
    hip_h = hip_y - foot_y
    os.makedirs(os.path.join(out, "clips"), exist_ok=True)
    clips = []
    for c in spec["clips"]:
        m = by_name[c["from"]]
        q, hips = convert(c, os.path.join(src, m["bvh"]), rig)
        n = len(q)
        root = np.stack([(hips[:, 0] - hips[0, 0]) / hip_h, (hips[:, 1] - hip_y) / hip_h, (hips[:, 2] - hips[0, 2]) / hip_h], -1)
        file = "clips/" + "".join(ch if ch.isalnum() else "-" for ch in c["name"].lower()) + ".bin"
        qi = np.round(np.clip(q.reshape(n, -1), -1, 1) * 32767).astype("<i2")
        with open(os.path.join(out, file), "wb") as f:
            f.write(qi.tobytes())
            f.write(root.astype("<f4").tobytes())
        clips.append({"name": c["name"], "file": file, "fps": FPS, "frameCount": n, "loop": c["loop"],
                      "source": f"RBStudio BUNDLE Survivors Animations: {m['folder'].split('/')[-1]}/{c['from']}",
                      "category": "Townsfolk", "encoding": "i16", "rig": "ue5"})
        # How well the loop closes (largest bone turn from last to first frame, degrees).
        d = np.abs(np.sum(q[-1] * q[0], -1)).clip(0, 1)
        print(f"{c['name']:18} {n:4} frames  loop gap {np.degrees(2 * np.arccos(d)).max():5.1f} deg")
    index = {"name": "rbstudio-townsfolk", "rigs": {"ue5": {"bones": rig, "refDirs": [round(v, 6) for v in ref], "rootBone": "pelvis"}}, "clips": clips}
    json.dump(index, open(os.path.join(out, "index.json"), "w", encoding="utf-8"), indent=1)
    print(f"{len(clips)} clips, {len(rig)} bones, hip height {hip_h:.1f} cm -> {out}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""glTF 2.0 I/O, anatomical MetaHuman head-surface projection, multi-bone skinning,
and sparse 33-morph transfer for Solvane procedural beards.
"""

from __future__ import annotations

import json
import math
import struct
from dataclasses import dataclass
from pathlib import Path
import numpy as np


# Exact shared MetaHuman 12,227-vertex head landmark indices (verified identical across all 10 peoples).
LANDMARK_VERTS = {
    "nose_tip": 38654,
    "subnasale": 33985,
    "upper_lip_top": 34106,
    "upper_lip_front": 34126,
    "upper_lip_bot": 34362,
    "lower_lip_top": 35449,
    "lower_lip_bot": 34983,
    "soul_sulcus": 34792,
    "chin_front": 35014,
    "chin_bot": 35046,
    "mouth_corner_R": 33085,
    "jaw_angle_R": 37542,
}


def load_glb(path: Path | str) -> tuple[dict, bytes]:
    with open(path, "rb") as f:
        magic, _ver, _length = struct.unpack("<4sII", f.read(12))
        assert magic == b"glTF", f"{path} is not a GLB"
        clen, ctype = struct.unpack("<II", f.read(8))
        assert ctype == 0x4E4F534A
        j = json.loads(f.read(clen).decode("utf-8"))
        blen, btype = struct.unpack("<II", f.read(8))
        assert btype == 0x004E4942
        b = f.read(blen)
    return j, b


def read_accessor(j: dict, b: bytes, idx: int) -> np.ndarray:
    acc = j["accessors"][idx]
    cnt = acc["count"]
    dtype = {
        5120: np.int8,
        5121: np.uint8,
        5122: np.int16,
        5123: np.uint16,
        5125: np.uint32,
        5126: np.float32,
    }[acc["componentType"]]
    ncomp = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[acc["type"]]
    if "bufferView" in acc:
        bv = j["bufferViews"][acc["bufferView"]]
        off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
        stride = bv.get("byteStride", np.dtype(dtype).itemsize * ncomp)
        if stride == np.dtype(dtype).itemsize * ncomp:
            arr = np.frombuffer(b, dtype=dtype, count=cnt * ncomp, offset=off).copy()
            arr = arr.reshape((cnt, ncomp)) if ncomp > 1 else arr
        else:
            out = np.empty((cnt, ncomp), dtype=dtype)
            for i in range(cnt):
                out[i] = np.frombuffer(b, dtype=dtype, count=ncomp, offset=off + i * stride)
            arr = out if ncomp > 1 else out[:, 0]
    else:
        arr = np.zeros((cnt, ncomp) if ncomp > 1 else (cnt,), dtype=dtype)
    if "sparse" in acc:
        sp = acc["sparse"]
        sc = sp["count"]
        ibv = j["bufferViews"][sp["indices"]["bufferView"]]
        ioff = ibv.get("byteOffset", 0) + sp["indices"].get("byteOffset", 0)
        idtype = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32}[sp["indices"]["componentType"]]
        sidx = np.frombuffer(b, dtype=idtype, count=sc, offset=ioff)
        vbv = j["bufferViews"][sp["values"]["bufferView"]]
        voff = vbv.get("byteOffset", 0) + sp["values"].get("byteOffset", 0)
        sval = np.frombuffer(b, dtype=dtype, count=sc * ncomp, offset=voff)
        if ncomp > 1:
            sval = sval.reshape((sc, ncomp))
        arr[sidx] = sval
    return arr


def srgb_hex_to_linear(hex_str: str) -> list[float]:
    h = hex_str.lstrip("#")
    out = []
    for i in (0, 2, 4):
        x = int(h[i : i + 2], 16) / 255.0
        lin = x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4
        out.append(float(lin))
    return out


@dataclass
class BaseHead:
    people: str
    # Skeleton copied verbatim from character.glb for 0.000mm Engine attach_meshes match
    skel_nodes: list[dict]
    skel_root_children: list[int]
    skin_joints: list[int]
    joint_names: list[str]
    ibms: np.ndarray  # (J, 16) float32 column-major
    joint_pos: dict[str, np.ndarray]  # name -> (3,) world bind pos
    hair_bcf: list[float]  # [r, g, b, 1.0] linear baseColorFactor matching existing hair pieces

    # Head mesh data (subset of vertices belonging to 'head' primitive)
    head_pos: np.ndarray  # (H, 3) float32
    head_nrm: np.ndarray  # (H, 3) float32
    head_upper_mask: np.ndarray  # (H,) bool: vertices above mouth slit (upper lip/cheeks)
    head_lower_mask: np.ndarray  # (H,) bool: vertices below mouth slit (lower lip/chin/jaw)
    morph_names: list[str]
    morph_deltas: np.ndarray  # (M, H, 3) float32

    # Anatomical landmarks & coordinate frame
    lm: dict[str, np.ndarray]  # landmark name -> (3,)
    scale: float  # S = subnasale.y - chin_bot.y (metres)
    center_z: float  # vertical head axis Z
    chest_z_fn_pts: np.ndarray  # (C, 3) upper-chest front skin_body points

    # Precomputed cylindrical surface grid (n_ang, n_y) for microsecond skin lookup
    _grid_ang: np.ndarray
    _grid_y: np.ndarray
    _grid_pos: np.ndarray  # (n_ang, n_y, 3)
    _grid_nrm: np.ndarray  # (n_ang, n_y, 3)

    def surface(self, theta_deg: float, y: float) -> tuple[np.ndarray, np.ndarray]:
        """Exact interpolated skin surface position & outward normal at cylindrical angle theta_deg
        (0 = front midline +Z, +90 = right +X, -90 = left -X) and height y.
        """
        a_min, a_max = float(self._grid_ang[0]), float(self._grid_ang[-1])
        y_min, y_max = float(self._grid_y[0]), float(self._grid_y[-1])
        na, ny = len(self._grid_ang), len(self._grid_y)
        ta = np.clip((theta_deg - a_min) / (a_max - a_min), 0.0, 1.0) * (na - 1)
        ty = np.clip((y - y_min) / (y_max - y_min), 0.0, 1.0) * (ny - 1)
        ia = min(int(ta), na - 2)
        iy = min(int(ty), ny - 2)
        fa, fy = ta - ia, ty - iy
        p = (
            (1 - fa) * (1 - fy) * self._grid_pos[ia, iy]
            + fa * (1 - fy) * self._grid_pos[ia + 1, iy]
            + (1 - fa) * fy * self._grid_pos[ia, iy + 1]
            + fa * fy * self._grid_pos[ia + 1, iy + 1]
        )
        n = (
            (1 - fa) * (1 - fy) * self._grid_nrm[ia, iy]
            + fa * (1 - fy) * self._grid_nrm[ia + 1, iy]
            + (1 - fa) * fy * self._grid_nrm[ia, iy + 1]
            + fa * fy * self._grid_nrm[ia + 1, iy + 1]
        )
        nl = float(np.linalg.norm(n))
        if nl > 1e-6:
            n = n / nl
        return p.astype(np.float32), n.astype(np.float32)

    def chest_front_z(self, x: float, y: float) -> float:
        """Maximum forward Z of the torso/neck skin surface near (x, y) for guaranteed chest clearance."""
        pts = self.chest_z_fn_pts
        dx = np.abs(pts[:, 0] - x)
        dy = np.abs(pts[:, 1] - y)
        band = pts[(dx < 0.75 * self.scale) & (dy < 0.65 * self.scale)]
        if len(band) > 0:
            return float(band[:, 2].max())
        # Fallback: nearest band in Y
        band2 = pts[dy < 1.2 * self.scale]
        if len(band2) > 0:
            return float(band2[:, 2].max())
        return float(self.lm["chin_bot"][2] - 0.1 * self.scale)


def _build_surface_grid(
    head_pos: np.ndarray,
    head_nrm: np.ndarray,
    center_z: float,
    y_min: float,
    y_max: float,
    n_ang: int = 73,
    n_y: int = 56,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Build smooth dense cylindrical (theta_deg in [-108, +108], y in [y_min, y_max]) skin lookup."""
    angs = np.linspace(-108.0, 108.0, n_ang, dtype=np.float32)
    ys = np.linspace(y_min, y_max, n_y, dtype=np.float32)

    # Filter head vertices in the relevant height & front/side range (exclude deep inner mouth cavity!)
    # An outward-facing vertex has dot(normal, radial_out) > 0.05
    dx = head_pos[:, 0]
    dz = head_pos[:, 2] - center_z
    rad = np.hypot(dx, dz)
    # Exclude deep interior mouth/nostril/eye socket vertices using radial normal check
    rx = dx / np.maximum(rad, 1e-5)
    rz = dz / np.maximum(rad, 1e-5)
    outward = head_nrm[:, 0] * rx + head_nrm[:, 2] * rz
    keep = (
        (head_pos[:, 1] >= y_min - 0.02)
        & (head_pos[:, 1] <= y_max + 0.02)
        & (outward > 0.12)
        & (rad > 0.01)
    )
    pts = head_pos[keep]
    nrms = head_nrm[keep]
    p_ang = np.degrees(np.arctan2(pts[:, 0], pts[:, 2] - center_z))
    p_y = pts[:, 1]
    p_r = np.hypot(pts[:, 0], pts[:, 2] - center_z)

    grid_pos = np.zeros((n_ang, n_y, 3), dtype=np.float32)
    grid_nrm = np.zeros((n_ang, n_y, 3), dtype=np.float32)

    da_scale = 4.2  # degrees
    dy_scale = (y_max - y_min) / max(n_y - 1, 1) * 1.45

    for iy, yv in enumerate(ys):
        # Pre-filter Y band for speed
        ymask = np.abs(p_y - yv) < dy_scale * 2.5
        if not np.any(ymask):
            ymask = np.abs(p_y - yv) < dy_scale * 6.0
        by = p_y[ymask]
        ba = p_ang[ymask]
        br = p_r[ymask]
        bp = pts[ymask]
        bn = nrms[ymask]
        for ia, av in enumerate(angs):
            da = (ba - av) / da_scale
            dy = (by - yv) / dy_scale
            d2 = da * da + dy * dy
            k_near = np.argsort(d2)[:12]
            w = np.exp(-0.5 * d2[k_near])
            # Prefer outermost surface points on front face (avoiding lip/nostril dips),
            # but fade out this bias past 62 deg so the protruding ear pinna never pulls sideburns!
            r_local = br[k_near]
            r_top = r_local.max()
            ear_fade = max(0.0, min(1.0, (72.0 - abs(float(av))) / 12.0))
            if ear_fade > 0.0:
                bias = np.exp(-((r_top - r_local) / max(dy_scale * 0.8, 1e-4)) ** 2)
                w = w * ((1.0 - ear_fade) + ear_fade * bias)
            ws = float(w.sum())
            if ws > 1e-8:
                p_est = (bp[k_near] * w[:, None]).sum(axis=0) / ws
                n_est = (bn[k_near] * w[:, None]).sum(axis=0) / ws
            else:
                best = int(np.argmin(d2))
                p_est = bp[best]
                n_est = bn[best]
            # Project p_est cleanly onto exact (av, yv) ray while preserving radius
            r_est = float(np.hypot(p_est[0], p_est[2] - center_z))
            arad = math.radians(float(av))
            grid_pos[ia, iy] = [r_est * math.sin(arad), float(yv), center_z + r_est * math.cos(arad)]
            nl = float(np.linalg.norm(n_est))
            if nl > 1e-6:
                grid_nrm[ia, iy] = n_est / nl
            else:
                grid_nrm[ia, iy] = [math.sin(arad), 0.0, math.cos(arad)]

    # Gentle 1-pass separable Gaussian smoothing along angle & Y to eliminate micro-jaggies
    gp = grid_pos.copy()
    gn = grid_nrm.copy()
    gp[1:-1, :] = 0.25 * grid_pos[:-2, :] + 0.50 * grid_pos[1:-1, :] + 0.25 * grid_pos[2:, :]
    gn[1:-1, :] = 0.25 * grid_nrm[:-2, :] + 0.50 * grid_nrm[1:-1, :] + 0.25 * grid_nrm[2:, :]
    gp2 = gp.copy()
    gn2 = gn.copy()
    gp2[:, 1:-1] = 0.25 * gp[:, :-2] + 0.50 * gp[:, 1:-1] + 0.25 * gp[:, 2:]
    gn2[:, 1:-1] = 0.25 * gn[:, :-2] + 0.50 * gn[:, 1:-1] + 0.25 * gn[:, 2:]
    gn_len = np.linalg.norm(gn2, axis=-1, keepdims=True)
    gn2 = gn2 / np.maximum(gn_len, 1e-6)
    return angs, ys, gp2, gn2


def load_base_head(people_dir: Path, faces_json_path: Path | None = None) -> BaseHead:
    """Load exact skeleton, head mesh, morph targets, lip envelope, chest clearance, and hair BCF."""
    people = people_dir.name
    race = people.split("-")[0]
    j, b = load_glb(people_dir / "character.glb")
    look = json.loads((people_dir / "look.json").read_text())

    # 1. Exact hair baseColorFactor matching existing hair pieces on this base
    hair_hex = look.get("colours", {}).get("hair", "#5a3f26")
    hair_bcf = srgb_hex_to_linear(hair_hex) + [1.0]
    # Prefer exact baseColorFactor from an existing hair/beard GLB on this base if present
    for h in look.get("hair", []):
        hp = people_dir / h["file"]
        if hp.is_file() and h.get("kind") in ("beard", "hair"):
            hj, _ = load_glb(hp)
            for mat in hj.get("materials", []):
                if mat.get("name") in ("beard", "hair"):
                    bcf = mat.get("pbrMetallicRoughness", {}).get("baseColorFactor")
                    if bcf and len(bcf) == 4:
                        hair_bcf = [float(x) for x in bcf]
                        break
            break

    # 2. Extract exact skeleton nodes & inverseBindMatrices
    skin = j["skins"][0]
    skin_joints_orig = list(skin["joints"])
    ibms = read_accessor(j, b, skin["inverseBindMatrices"]).astype(np.float32)  # (J, 16)

    # Identify all nodes belonging to the skeleton subtree (starting from root scene's skeleton parent)
    # Copy the exact node hierarchy of the skeleton from character.glb so joint indices match cleanly.
    used_nodes = set(skin_joints_orig)
    # Walk parents to include skeleton container node(s)
    parent_of: dict[int, int] = {}
    for ni, n in enumerate(j["nodes"]):
        for ch in n.get("children", []):
            parent_of[ch] = ni
    roots = set()
    for ji in list(used_nodes):
        cur = ji
        while cur in parent_of:
            p = parent_of[cur]
            used_nodes.add(p)
            cur = p
        roots.add(cur)

    # Preserve exact relative node ordering
    ordered_nodes = sorted(used_nodes)
    old_to_new = {old: new for new, old in enumerate(ordered_nodes)}
    skel_nodes: list[dict] = []
    for old in ordered_nodes:
        src = j["nodes"][old]
        dst: dict = {}
        if "name" in src:
            dst["name"] = src["name"]
        for k in ("translation", "rotation", "scale", "matrix"):
            if k in src:
                dst[k] = src[k]
        ch = [old_to_new[c] for c in src.get("children", []) if c in old_to_new]
        if ch:
            dst["children"] = ch
        skel_nodes.append(dst)

    skin_joints = [old_to_new[ji] for ji in skin_joints_orig]
    joint_names = [skel_nodes[ji].get("name", "") for ji in skin_joints]
    skel_root_children = [old_to_new[r] for r in sorted(roots)]

    joint_pos: dict[str, np.ndarray] = {}
    for idx, jn in enumerate(joint_names):
        m = np.linalg.inv(ibms[idx].reshape(4, 4).T)
        joint_pos[jn] = m[:3, 3].astype(np.float32)

    # 3. Extract head & skin_body meshes + all head morph targets
    head_pos_full = None
    head_nrm_full = None
    head_u = None
    morph_names: list[str] = []
    morph_deltas_full: list[np.ndarray] = []
    chest_pts_list: list[np.ndarray] = []

    for m in j["meshes"]:
        tgs = m.get("extras", {}).get("targetNames", [])
        for pr in m["primitives"]:
            mat_name = j["materials"][pr["material"]].get("name")
            if mat_name == "head":
                head_pos_full = read_accessor(j, b, pr["attributes"]["POSITION"]).astype(np.float32)
                head_nrm_full = read_accessor(j, b, pr["attributes"]["NORMAL"]).astype(np.float32)
                head_u = np.unique(read_accessor(j, b, pr["indices"]))
                # Transfer all standard named morph targets (skip unnamed numeric extras like '0','1' on orc-m)
                for ti, tname in enumerate(tgs):
                    if tname.isdigit():
                        continue
                    dp = read_accessor(j, b, pr["targets"][ti]["POSITION"]).astype(np.float32)
                    morph_names.append(tname)
                    morph_deltas_full.append(dp[head_u])
            elif mat_name == "skin_body":
                bp = read_accessor(j, b, pr["attributes"]["POSITION"]).astype(np.float32)
                bu = np.unique(read_accessor(j, b, pr["indices"]))
                chest_pts_list.append(bp[bu])

    assert head_pos_full is not None and head_u is not None
    head_pos = head_pos_full[head_u].copy()
    head_nrm = head_nrm_full[head_u].copy()
    morph_deltas = (
        np.stack(morph_deltas_full, axis=0)
        if morph_deltas_full
        else np.zeros((0, len(head_u), 3), dtype=np.float32)
    )

    # Read faces.json default lips.fullness offset (if any) so we account for lip shift in neutral & default pose
    lips_offset = 0.0
    if faces_json_path is not None and faces_json_path.is_file():
        fdata = json.loads(faces_json_path.read_text())
        lips_offset = float(fdata.get("people", {}).get(race, {}).get("lips.fullness", 0.0))

    # Build lip-safe surface positions: take max forward Z between neutral head and default lips.fullness
    # (and also slight +1.0 fullness safety margin so thicker lip slider settings stay clear!)
    head_pos_safe = head_pos.copy()
    if "face:lips.fullness" in morph_names:
        li = morph_names.index("face:lips.fullness")
        ld = morph_deltas[li]
        # Default offset is negative (thinner lips), while positive slider makes lips protrude;
        # guard both neutral (0.0) and default (lips_offset) so neither ever clips!
        alt = head_pos + ld * lips_offset
        head_pos_safe[:, 2] = np.maximum(head_pos_safe[:, 2], alt[:, 2])

    # 4. Anatomical landmarks from shared MetaHuman vertex indices
    lm: dict[str, np.ndarray] = {}
    for k, vid in LANDMARK_VERTS.items():
        lm[k] = head_pos_full[vid].astype(np.float32).copy()
    # Symmetric left landmarks
    lm["mouth_corner_L"] = lm["mouth_corner_R"].copy()
    lm["mouth_corner_L"][0] *= -1.0
    lm["jaw_angle_L"] = lm["jaw_angle_R"].copy()
    lm["jaw_angle_L"][0] *= -1.0

    scale = float(lm["subnasale"][1] - lm["chin_bot"][1])
    center_z = float(joint_pos["head"][2])

    # Mouth slit height: exact midpoint between upper_lip_bot and lower_lip_top
    mouth_slit_y = 0.5 * (float(lm["upper_lip_bot"][1]) + float(lm["lower_lip_top"][1]))
    # Use mouthOpen morph to cleanly partition upper-lip/cheek vs lower-lip/jaw/chin vertices!
    if "mouthOpen" in morph_names:
        mo_dy = morph_deltas[morph_names.index("mouthOpen")][:, 1]
        # Lower jaw & lower lip move significantly downward under mouthOpen
        head_lower_mask = (mo_dy < -0.05 * scale) | (head_pos[:, 1] < mouth_slit_y - 0.04 * scale)
        head_upper_mask = ~head_lower_mask
    else:
        head_upper_mask = head_pos[:, 1] >= mouth_slit_y
        head_lower_mask = head_pos[:, 1] < mouth_slit_y

    # Chest front surface points (from neck down to mid-chest, front half)
    spine5_y = float(joint_pos["spine_05"][1])
    neck1_y = float(joint_pos["neck_01"][1])
    all_body = np.concatenate(chest_pts_list + [head_pos], axis=0)
    chest_pts = all_body[
        (all_body[:, 1] >= spine5_y - 2.2 * scale)
        & (all_body[:, 1] <= neck1_y + 0.8 * scale)
        & (all_body[:, 2] > center_z - 0.5 * scale)
        & (np.abs(all_body[:, 0]) < 4.5 * scale)
    ]

    # Build fast cylindrical skin surface lookup from below chin up past sideburns
    y_min = float(lm["chin_bot"][1]) - 0.35 * scale
    y_max = float(lm["nose_tip"][1]) + 1.05 * scale
    g_ang, g_y, g_pos, g_nrm = _build_surface_grid(head_pos_safe, head_nrm, center_z, y_min, y_max)

    return BaseHead(
        people=people,
        skel_nodes=skel_nodes,
        skel_root_children=skel_root_children,
        skin_joints=skin_joints,
        joint_names=joint_names,
        ibms=ibms,
        joint_pos=joint_pos,
        hair_bcf=hair_bcf,
        head_pos=head_pos,
        head_nrm=head_nrm,
        head_upper_mask=head_upper_mask,
        head_lower_mask=head_lower_mask,
        morph_names=morph_names,
        morph_deltas=morph_deltas,
        lm=lm,
        scale=scale,
        center_z=center_z,
        chest_z_fn_pts=chest_pts,
        _grid_ang=g_ang,
        _grid_y=g_y,
        _grid_pos=g_pos,
        _grid_nrm=g_nrm,
    )


def compute_skin_and_morphs(
    verts: np.ndarray,
    regions: list[str],
    clasp_centers: np.ndarray | None,
    head: BaseHead,
) -> tuple[np.ndarray, np.ndarray, list[np.ndarray]]:
    """Compute exact 4-bone skinning (joints uint16, weights float32) and transferred morph deltas.

    Regions per vertex:
      - 'upper': upper cheek, sideburn, mustache (100% head, binds morphs to upper head only)
      - 'jaw':   lower cheek, jaw, chin, goatee, soul-patch (smooth head + FACIAL_C_Jaw blend)
      - 'hang':  hanging chest braids, forks, long cascade below chin (head -> neck_02 -> neck_01 -> spine_05)
      - 'clasp': rigid bronze ring; uses clasp_centers[i] for uniform ring skinning & morph translation
    """
    n = len(verts)
    j_head = head.joint_names.index("head")
    j_jaw = head.joint_names.index("FACIAL_C_Jaw") if "FACIAL_C_Jaw" in head.joint_names else j_head
    j_neck2 = head.joint_names.index("neck_02") if "neck_02" in head.joint_names else j_head
    j_neck1 = head.joint_names.index("neck_01") if "neck_01" in head.joint_names else j_head
    j_spine5 = head.joint_names.index("spine_05") if "spine_05" in head.joint_names else j_neck1

    joints = np.zeros((n, 4), dtype=np.uint16)
    weights = np.zeros((n, 4), dtype=np.float32)

    S = head.scale
    y_mouth = 0.5 * (float(head.lm["upper_lip_bot"][1]) + float(head.lm["lower_lip_top"][1]))
    y_chin = float(head.lm["chin_bot"][1])
    y_neck1 = float(head.joint_pos["neck_01"][1])
    y_spine5 = float(head.joint_pos["spine_05"][1])

    def _hang_weights(py: float) -> tuple[list[int], list[float]]:
        if py >= y_chin:
            t_j = float(np.clip((y_mouth - py) / max(y_mouth - y_chin, 1e-4), 0.0, 1.0))
            wj = 0.25 * t_j
            return [j_head, j_jaw, 0, 0], [1.0 - wj, wj, 0.0, 0.0]
        # Smooth drop from chin -> neck_01 -> spine_05 -> chest tips (~0.50 head, 0.25 neck_01, 0.25 spine_05)
        span = max(y_chin - y_spine5, 2.0 * S)
        t = float(np.clip((y_chin - py) / span, 0.0, 1.0))
        t_s = t * t * (3.0 - 2.0 * t)
        # Near chin, smoothly shed jaw influence and blend into neck/chest
        w_jaw = 0.22 * max(0.0, 1.0 - t * 2.5)
        w_neck2 = 0.14 * math.sin(math.pi * min(t * 1.2, 1.0))
        w_neck1 = 0.24 * t_s
        w_spine5 = 0.26 * (t_s ** 1.35)
        w_head = max(0.45, 1.0 - (w_jaw + w_neck2 + w_neck1 + w_spine5))
        # Normalize top-4 slots
        pairs = [
            (j_head, w_head),
            (j_neck1, w_neck1),
            (j_spine5, w_spine5),
            (j_jaw if w_jaw >= w_neck2 else j_neck2, max(w_jaw, w_neck2)),
        ]
        tot = sum(w for _, w in pairs)
        return [p[0] for p in pairs], [p[1] / tot for p in pairs]

    for i in range(n):
        reg = regions[i]
        p = clasp_centers[i] if (reg == "clasp" and clasp_centers is not None) else verts[i]
        py = float(p[1])
        if reg == "upper":
            joints[i] = [j_head, 0, 0, 0]
            weights[i] = [1.0, 0.0, 0.0, 0.0]
        elif reg == "jaw":
            # Smooth transition: 0% jaw near cheek/ear, up to 25% jaw at lower lip & chin
            ty = float(np.clip((y_mouth - py) / max(0.8 * S, 1e-4), 0.0, 1.0))
            tx = float(np.clip(1.0 - abs(float(p[0])) / max(1.6 * S, 1e-4), 0.0, 1.0))
            wj = 0.25 * ty * (0.35 + 0.65 * tx)
            joints[i] = [j_head, j_jaw, 0, 0]
            weights[i] = [1.0 - wj, wj, 0.0, 0.0]
        else:
            js, ws = _hang_weights(py)
            joints[i] = js
            weights[i] = ws

    # Morph transfer: K-nearest inverse-distance weighted binding to head mesh
    n_morphs = len(head.morph_names)
    out_morphs = [np.zeros((n, 3), dtype=np.float32) for _ in range(n_morphs)]
    if n_morphs == 0 or n == 0:
        return joints, weights, out_morphs

    # Pre-split upper & lower head front/side subsets for fast vectorized nearest binding
    front_mask = head.head_pos[:, 2] > head.center_z - 1.2 * S
    idx_upper = np.where(head.head_upper_mask & front_mask)[0]
    idx_lower = np.where(head.head_lower_mask & front_mask)[0]
    pos_upper = head.head_pos[idx_upper]
    pos_lower = head.head_pos[idx_lower]

    K = 6
    eps = (0.08 * S) ** 2

    def _bind_subset(v_indices: np.ndarray, query_pts: np.ndarray, src_pos: np.ndarray, src_idx: np.ndarray, atten: np.ndarray) -> None:
        if len(v_indices) == 0:
            return
        # Process in chunks to keep memory tiny
        chunk = 256
        for s0 in range(0, len(v_indices), chunk):
            s1 = min(s0 + chunk, len(v_indices))
            vi = v_indices[s0:s1]
            qp = query_pts[s0:s1]  # (B, 3)
            at = atten[s0:s1]  # (B,)
            d2 = ((qp[:, None, :] - src_pos[None, :, :]) ** 2).sum(axis=-1)  # (B, Hsub)
            nn = np.argpartition(d2, K, axis=1)[:, :K]  # (B, K)
            nn_d2 = np.take_along_axis(d2, nn, axis=1)
            w = 1.0 / (nn_d2 + eps)
            w = w / w.sum(axis=1, keepdims=True)  # (B, K)
            h_ids = src_idx[nn]  # (B, K)
            # Apply across all morphs
            for mi in range(n_morphs):
                md = head.morph_deltas[mi][h_ids]  # (B, K, 3)
                out_morphs[mi][vi] = (md * w[:, :, None]).sum(axis=1) * at[:, None]

    reg_arr = np.array(regions)
    v_upper = np.where(reg_arr == "upper")[0]
    v_jaw = np.where(reg_arr == "jaw")[0]
    v_hang = np.where((reg_arr == "hang") | (reg_arr == "clasp"))[0]

    _bind_subset(v_upper, verts[v_upper], pos_upper, idx_upper, np.ones(len(v_upper), dtype=np.float32))
    _bind_subset(v_jaw, verts[v_jaw], pos_lower, idx_lower, np.ones(len(v_jaw), dtype=np.float32))

    if len(v_hang) > 0:
        hp = np.array(
            [
                clasp_centers[i] if (regions[i] == "clasp" and clasp_centers is not None) else verts[i]
                for i in v_hang
            ],
            dtype=np.float32,
        )
        # Clamp query Y up to chin_bot so hanging chest braids inherit smooth chin-root translation,
        # and attenuate smoothly to 0 along the drop so facial sliders never distort hanging braids or rings!
        q_hang = hp.copy()
        drop = np.maximum(0.0, y_chin - hp[:, 1])
        q_hang[:, 1] = np.maximum(q_hang[:, 1], y_chin)
        atten = np.exp(-drop / max(0.95 * S, 1e-4)).astype(np.float32)
        atten = np.where(atten < 0.08, 0.0, atten)
        _bind_subset(v_hang, q_hang, pos_lower, idx_lower, atten)

    return joints, weights, out_morphs


@dataclass
class PrimitiveData:
    material: str  # "beard", "beard_cards", or "beard_clasp"
    positions: np.ndarray  # (N, 3) float32
    normals: np.ndarray  # (N, 3) float32
    uvs: np.ndarray  # (N, 2) float32
    indices: np.ndarray  # (T*3,) uint16/uint32
    regions: list[str]  # length N
    clasp_centers: np.ndarray | None = None  # optional (N, 3) for rigid clasp rings


def write_beard_glb(
    out_path: Path | str,
    primitives: list[PrimitiveData],
    head: BaseHead,
    pngs: dict[str, bytes],
) -> dict:
    """Write a complete, skinned, 33-morph-transferred glTF 2.0 .glb matching character.glb's skeleton."""
    out_path = Path(out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)

    buf = bytearray()
    buffer_views: list[dict] = []
    accessors: list[dict] = []

    def add_bv(raw: bytes, target: int | None = None) -> int:
        while len(buf) % 4 != 0:
            buf.append(0)
        off = len(buf)
        buf.extend(raw)
        bv: dict = {"buffer": 0, "byteOffset": off, "byteLength": len(raw)}
        if target is not None:
            bv["target"] = target
        idx = len(buffer_views)
        buffer_views.append(bv)
        return idx

    def add_acc(arr: np.ndarray, acc_type: str, target: int | None = None, minmax: bool = False) -> int:
        comp_map = {
            np.dtype(np.uint8): 5121,
            np.dtype(np.uint16): 5123,
            np.dtype(np.uint32): 5125,
            np.dtype(np.float32): 5126,
        }
        arr = np.ascontiguousarray(arr)
        bv = add_bv(arr.tobytes(), target=target)
        acc: dict = {
            "bufferView": bv,
            "componentType": comp_map[arr.dtype],
            "count": int(arr.shape[0]),
            "type": acc_type,
        }
        if minmax and len(arr) > 0:
            if arr.ndim == 1:
                acc["min"] = [float(arr.min())]
                acc["max"] = [float(arr.max())]
            else:
                acc["min"] = [float(x) for x in arr.min(axis=0)]
                acc["max"] = [float(x) for x in arr.max(axis=0)]
        idx = len(accessors)
        accessors.append(acc)
        return idx

    def add_sparse_morph_acc(delta: np.ndarray) -> int:
        """Compact sparse VEC3 float32 morph accessor (only writes deltas > 0.30 mm)."""
        n = int(delta.shape[0])
        mag = np.linalg.norm(delta, axis=1)
        nz = np.where(mag > 3.0e-4)[0]
        if len(nz) == 0:
            # Zero sparse accessor (valid glTF 2.0: no bufferView, all zeros)
            idx = len(accessors)
            accessors.append(
                {
                    "componentType": 5126,
                    "count": n,
                    "type": "VEC3",
                    "min": [0.0, 0.0, 0.0],
                    "max": [0.0, 0.0, 0.0],
                }
            )
            return idx
        vals = np.ascontiguousarray(delta[nz].astype(np.float32))
        idtype = np.uint16 if n < 65536 else np.uint32
        sidx = np.ascontiguousarray(nz.astype(idtype))
        ibv = add_bv(sidx.tobytes())
        vbv = add_bv(vals.tobytes())
        mn = np.minimum(vals.min(axis=0), 0.0)
        mx = np.maximum(vals.max(axis=0), 0.0)
        idx = len(accessors)
        accessors.append(
            {
                "componentType": 5126,
                "count": n,
                "type": "VEC3",
                "min": [float(x) for x in mn],
                "max": [float(x) for x in mx],
                "sparse": {
                    "count": int(len(nz)),
                    "indices": {
                        "bufferView": ibv,
                        "componentType": 5123 if idtype == np.uint16 else 5125,
                    },
                    "values": {"bufferView": vbv},
                },
            }
        )
        return idx

    # 1. Embed textures (clasp textures only embedded if a primitive uses "beard_clasp")
    used_mats = {p.material for p in primitives if len(p.positions) > 0 and len(p.indices) > 0}
    images: list[dict] = []
    textures: list[dict] = []

    def add_img(key: str) -> int:
        bv = add_bv(pngs[key])
        ii = len(images)
        images.append({"mimeType": "image/png", "bufferView": bv})
        ti = len(textures)
        textures.append({"sampler": 0, "source": ii})
        return ti

    t_beard_alb = add_img("beard_albedo")
    t_beard_nrm = add_img("beard_normal")
    t_beard_orm = add_img("beard_orm")
    t_clasp_alb = t_clasp_nrm = t_clasp_orm = -1
    if "beard_clasp" in used_mats:
        t_clasp_alb = add_img("clasp_albedo")
        t_clasp_nrm = add_img("clasp_normal")
        t_clasp_orm = add_img("clasp_orm")

    # 2. Materials
    materials: list[dict] = []
    mat_index: dict[str, int] = {}
    if "beard" in used_mats:
        mat_index["beard"] = len(materials)
        materials.append(
            {
                "name": "beard",
                "alphaMode": "OPAQUE",
                "doubleSided": False,
                "pbrMetallicRoughness": {
                    "baseColorFactor": head.hair_bcf,
                    "baseColorTexture": {"index": t_beard_alb, "texCoord": 0},
                    "metallicRoughnessTexture": {"index": t_beard_orm, "texCoord": 0},
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0,
                },
                "normalTexture": {"index": t_beard_nrm, "texCoord": 0, "scale": 1.0},
                "occlusionTexture": {"index": t_beard_orm, "texCoord": 0, "strength": 0.85},
            }
        )
    if "beard_cards" in used_mats:
        mat_index["beard_cards"] = len(materials)
        materials.append(
            {
                "name": "beard_cards",
                "alphaMode": "BLEND",
                "doubleSided": True,
                "pbrMetallicRoughness": {
                    "baseColorFactor": head.hair_bcf,
                    "baseColorTexture": {"index": t_beard_alb, "texCoord": 0},
                    "metallicRoughnessTexture": {"index": t_beard_orm, "texCoord": 0},
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0,
                },
                "normalTexture": {"index": t_beard_nrm, "texCoord": 0, "scale": 0.85},
                "occlusionTexture": {"index": t_beard_orm, "texCoord": 0, "strength": 0.70},
            }
        )
    if "beard_clasp" in used_mats:
        mat_index["beard_clasp"] = len(materials)
        materials.append(
            {
                "name": "beard_clasp",
                "alphaMode": "OPAQUE",
                "doubleSided": False,
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": {"index": t_clasp_alb, "texCoord": 0},
                    "metallicRoughnessTexture": {"index": t_clasp_orm, "texCoord": 0},
                    "metallicFactor": 1.0,
                    "roughnessFactor": 1.0,
                },
                "normalTexture": {"index": t_clasp_nrm, "texCoord": 0, "scale": 1.0},
                "occlusionTexture": {"index": t_clasp_orm, "texCoord": 0, "strength": 0.90},
            }
        )

    # 3. Skin IBM accessor
    ibm_acc = add_acc(head.ibms.reshape(-1, 16).astype(np.float32), "MAT4")

    # 4. Build mesh primitives (each with POSITION, NORMAL, TEXCOORD_0, JOINTS_0, WEIGHTS_0 + all morph targets)
    gltf_prims: list[dict] = []
    total_verts = 0
    total_tris = 0
    for pr in primitives:
        if len(pr.positions) == 0 or len(pr.indices) == 0:
            continue
        pos = pr.positions.astype(np.float32)
        nrm = pr.normals.astype(np.float32)
        nlen = np.linalg.norm(nrm, axis=1, keepdims=True)
        nrm = np.where(nlen > 1e-6, nrm / np.maximum(nlen, 1e-6), np.array([0.0, 0.0, 1.0], dtype=np.float32))
        uv = pr.uvs.astype(np.float32)
        idx_arr = pr.indices.astype(np.uint16 if len(pos) < 65536 else np.uint32)

        joints, weights, morphs = compute_skin_and_morphs(pos, pr.regions, pr.clasp_centers, head)
        a_pos = add_acc(pos, "VEC3", target=34962, minmax=True)
        a_nrm = add_acc(nrm, "VEC3", target=34962)
        a_uv = add_acc(uv, "VEC2", target=34962)
        a_jnt = add_acc(joints.astype(np.uint16), "VEC4", target=34962)
        a_wgt = add_acc(weights.astype(np.float32), "VEC4", target=34962)
        a_idx = add_acc(idx_arr, "SCALAR", target=34963)

        targets = [{"POSITION": add_sparse_morph_acc(md)} for md in morphs]
        pdict: dict = {
            "attributes": {
                "POSITION": a_pos,
                "NORMAL": a_nrm,
                "TEXCOORD_0": a_uv,
                "JOINTS_0": a_jnt,
                "WEIGHTS_0": a_wgt,
            },
            "indices": a_idx,
            "material": mat_index[pr.material],
        }
        if targets:
            pdict["targets"] = targets
        gltf_prims.append(pdict)
        total_verts += len(pos)
        total_tris += len(idx_arr) // 3

    # 5. Nodes: exact skeleton nodes + mesh node as sibling under root node 0 (matching character.glb & legacy beards!)
    nodes = [dict(n) for n in head.skel_nodes]
    mesh_node_idx = len(nodes)
    nodes.append({"name": "beard", "mesh": 0, "skin": 0})
    if len(head.skel_root_children) == 1 and "children" in nodes[head.skel_root_children[0]]:
        root_idx = head.skel_root_children[0]
        nodes[root_idx] = dict(nodes[root_idx])
        nodes[root_idx]["children"] = list(nodes[root_idx]["children"]) + [mesh_node_idx]
        scene_nodes = list(head.skel_root_children)
    else:
        scene_nodes = list(head.skel_root_children) + [mesh_node_idx]

    gltf: dict = {
        "asset": {"version": "2.0", "generator": "solvane-beards"},
        "scene": 0,
        "scenes": [{"nodes": scene_nodes}],
        "nodes": nodes,
        "skins": [{"inverseBindMatrices": ibm_acc, "joints": head.skin_joints, "skeleton": head.skin_joints[0]}],
        "meshes": [
            {
                "name": "beard",
                "primitives": gltf_prims,
                "weights": [0.0] * len(head.morph_names),
                "extras": {"targetNames": head.morph_names},
            }
        ],
        "materials": materials,
        "textures": textures,
        "images": images,
        "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}],
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{"byteLength": len(buf)}],
    }

    jbytes = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
    while len(jbytes) % 4 != 0:
        jbytes += b" "
    while len(buf) % 4 != 0:
        buf.append(0)

    total_len = 12 + 8 + len(jbytes) + 8 + len(buf)
    header = struct.pack("<4sII", b"glTF", 2, total_len)
    jchunk = struct.pack("<II", len(jbytes), 0x4E4F534A) + jbytes
    bchunk = struct.pack("<II", len(buf), 0x004E4942) + bytes(buf)
    out_path.write_bytes(header + jchunk + bchunk)

    return {
        "path": str(out_path),
        "bytes": total_len,
        "verts": total_verts,
        "tris": total_tris,
        "materials": sorted(used_mats),
        "morphs": len(head.morph_names),
    }

#!/usr/bin/env python3
"""Deterministic generator for 10 sculpted Dwarven, Aristocratic, and Classic PBR beards.

Reads each target people's character.glb + look.json + data/looks/faces.json, projects
smooth contoured sculpted hair cushions, multi-layer 3D fluted hair locks, genuine
3-strand helical braids, bevelled bronze clasps, and seamless feathered alpha ribbons onto
the exact head mesh, skins to the exact skeleton, transfers all facial morph targets,
and writes compact GLBs (<= 512x512 PBR textures).

Usage:
  python3 tools/beards/generate_beards.py                  # generate all 42 GLBs into assets/
  python3 tools/beards/generate_beards.py --people dwarf-m # generate only for dwarf-m
  python3 tools/beards/generate_beards.py --out /tmp/test  # write to alternate staging dir
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path
import numpy as np

# Allow running both as module and directly as script
sys.path.insert(0, str(Path(__file__).resolve().parent))
from gltf_io import BaseHead, PrimitiveData, load_base_head, write_beard_glb
from textures import get_embedded_pngs


# Authoritative 10-style catalog & target people eligibility matrix (elves grow no beards: Arnd, 2026-12-23; all 5 legacy wild beards remain untouched!)
STYLE_CATALOG: list[dict] = [
    {
        "id": "Beard_Dwarf_TwinBraids",
        "label": "Twin braids",
        "peoples": ["dwarf-m", "dwarf-f", "giantkin-m", "human-m", "orc-m"],
    },
    {
        "id": "Beard_Dwarf_RoyalRinged",
        "label": "Ringed royal",
        "peoples": ["dwarf-m", "dwarf-f", "giantkin-m"],
    },
    {
        "id": "Beard_Dwarf_Forked",
        "label": "Forked",
        "peoples": ["dwarf-m", "giantkin-m", "human-m", "orc-m"],
    },
    {
        "id": "Beard_Dwarf_FullSculpted",
        "label": "Full dwarven",
        "peoples": ["dwarf-m", "dwarf-f", "giantkin-m", "human-m", "sylvan-m"],
    },
    {
        "id": "Beard_Noble_VanDyke",
        "label": "Van Dyke",
        "peoples": ["human-m", "umbral-m", "halfling-m", "sylvan-m"],
    },
    {
        "id": "Beard_Noble_RoyalPointed",
        "label": "Royal pointed",
        "peoples": ["human-m", "umbral-m", "dwarf-m", "sylvan-m"],
    },
    {
        "id": "Beard_Noble_Imperial",
        "label": "Imperial",
        "peoples": ["human-m", "dwarf-m", "halfling-m"],
    },
    {
        "id": "Beard_Noble_Tailored",
        "label": "Tailored short",
        "peoples": ["human-m", "dwarf-m", "halfling-m", "umbral-m", "sylvan-m"],
    },
    {
        "id": "Beard_Classic_MuttonChops",
        "label": "Mutton chops",
        "peoples": ["halfling-m", "human-m", "dwarf-m", "goblin-m"],
    },
    {
        "id": "Beard_Classic_Chinstrap",
        "label": "Chinstrap",
        "peoples": ["human-m", "orc-m", "goblin-m", "halfling-m", "umbral-m"],
    },
]

# Authoritative 5-style legacy wild/curly/rugged catalog (15 GLBs replaced in-place, preserving exact IDs & filenames)
LEGACY_STYLE_CATALOG: list[dict] = [
    {
        "id": "Beard_L_Full",
        "label": "Long full",
        "peoples": ["dwarf-m", "giantkin-m", "human-m", "sylvan-m"],
        "atlas": "default",
    },
    {
        "id": "Beard_M_Curly",
        "label": "Curly",
        "peoples": ["dwarf-m", "giantkin-m", "sylvan-m"],
        "atlas": "curly",
    },
    {
        "id": "Beard_S_Curly",
        "label": "Short curls",
        "peoples": ["human-m", "orc-m"],
        "atlas": "curly",
    },
    {
        "id": "Beard_S_Full",
        "label": "Short full",
        "peoples": ["dwarf-m", "giantkin-m", "human-m", "orc-m", "sylvan-m"],
        "atlas": "default",
    },
    {
        "id": "Beard_S_Uneven",
        "label": "Uneven",
        "peoples": ["orc-m"],
        "atlas": "default",
    },
]

# UV strips inside the 512x512 beard atlas
UV_CARDS = {
    "cheek": (0.006, 0.119),
    "lock": (0.131, 0.244),
    "tip": (0.256, 0.369),
    "tassel": (0.381, 0.494),
}
UV_SCULPT = (0.506, 0.744)
UV_BRAID = (0.756, 0.994)
UV_CURL_TIGHT = (0.756, 0.994)  # Quadrant 4 in variant='curly' atlas (tight coiled tufts)

# Clean sideburn outer angle right in front of the ear tragus (never overlaps ear cartilage -> zero V-notch!)
EAR_MAX_ANG = 74.0


def _norm(v: np.ndarray) -> np.ndarray:
    n = float(np.linalg.norm(v))
    return (v / n).astype(np.float32) if n > 1e-7 else np.array([0.0, 0.0, 1.0], dtype=np.float32)


def _smoothstep(a: float, b: float, x: float) -> float:
    t = max(0.0, min(1.0, (x - a) / max(b - a, 1e-6)))
    return t * t * (3.0 - 2.0 * t)


def _eval_cubic(p0: np.ndarray, p1: np.ndarray, p2: np.ndarray, p3: np.ndarray, t: float) -> np.ndarray:
    u = 1.0 - t
    return (u * u * u) * p0 + (3 * u * u * t) * p1 + (3 * u * t * t) * p2 + (t * t * t) * p3


class _MeshAcc:
    def __init__(self, material: str):
        self.material = material
        self.pos: list[np.ndarray] = []
        self.nrm: list[np.ndarray] = []
        self.uv: list[np.ndarray] = []
        self.idx: list[int] = []
        self.reg: list[str] = []
        self.clasp_c: list[np.ndarray] = []
        self.has_clasp = False

    def add_mesh(
        self,
        pos: np.ndarray,
        nrm: np.ndarray,
        uv: np.ndarray,
        idx: np.ndarray,
        regions: list[str],
        clasp_center: np.ndarray | None = None,
    ) -> None:
        base = len(self.pos)
        for i in range(len(pos)):
            self.pos.append(pos[i].astype(np.float32))
            self.nrm.append(nrm[i].astype(np.float32))
            self.uv.append(uv[i].astype(np.float32))
            self.reg.append(regions[i])
            if clasp_center is not None:
                self.has_clasp = True
                self.clasp_c.append(clasp_center.astype(np.float32))
            else:
                self.clasp_c.append(pos[i].astype(np.float32))
        # Guarantee 100% outward CCW winding against analytic vertex normals (never inside-out!)
        t = idx.reshape(-1, 3).copy()
        v0, v1, v2 = pos[t[:, 0]], pos[t[:, 1]], pos[t[:, 2]]
        fn = np.cross(v1 - v0, v2 - v0)
        vn = nrm[t[:, 0]] + nrm[t[:, 1]] + nrm[t[:, 2]]
        flip = (fn * vn).sum(axis=1) < 0.0
        if np.any(flip):
            t[flip, 1], t[flip, 2] = t[flip, 2].copy(), t[flip, 1].copy()
        self.idx.extend((t.reshape(-1) + base).tolist())

    def to_primitive(self) -> PrimitiveData:
        if not self.pos or not self.idx:
            return PrimitiveData(
                material=self.material,
                positions=np.zeros((0, 3), dtype=np.float32),
                normals=np.zeros((0, 3), dtype=np.float32),
                uvs=np.zeros((0, 2), dtype=np.float32),
                indices=np.zeros((0,), dtype=np.uint16),
                regions=[],
            )
        return PrimitiveData(
            material=self.material,
            positions=np.stack(self.pos, axis=0),
            normals=np.stack(self.nrm, axis=0),
            uvs=np.stack(self.uv, axis=0),
            indices=np.array(self.idx, dtype=np.uint32),
            regions=list(self.reg),
            clasp_centers=np.stack(self.clasp_c, axis=0) if self.has_clasp else None,
        )


class BeardBuilder:
    """High-craft 3D procedural beard sculptor anchored to an exact BaseHead."""

    def __init__(self, head: BaseHead, seed: int = 42):
        self.h = head
        self.S = head.scale
        self.is_orc = head.people.startswith("orc")
        self.rng = np.random.default_rng(seed)
        self.core = _MeshAcc("beard")
        self.cards = _MeshAcc("beard_cards")
        self.clasp = _MeshAcc("beard_clasp")

        # Key anatomical reference heights
        self.y_subnasale = float(head.lm["subnasale"][1])
        self.y_ulip_top = float(head.lm["upper_lip_top"][1])
        self.y_ulip_bot = float(head.lm["upper_lip_bot"][1])
        self.y_llip_top = float(head.lm["lower_lip_top"][1])
        self.y_llip_bot = float(head.lm["lower_lip_bot"][1])
        self.y_sulcus = float(head.lm["soul_sulcus"][1])
        self.y_chin_front = float(head.lm["chin_front"][1])
        self.y_chin_bot = float(head.lm["chin_bot"][1])
        self.y_mouth_mid = 0.5 * (self.y_ulip_bot + self.y_llip_top)
        self.mc_x = float(head.lm["mouth_corner_R"][0])
        self.mc_y = float(head.lm["mouth_corner_R"][1])
        self.mc_z = float(head.lm["mouth_corner_R"][2])
        self.jaw_x = float(head.lm["jaw_angle_R"][0])
        self.jaw_y = float(head.lm["jaw_angle_R"][1])
        self.jaw_z = float(head.lm["jaw_angle_R"][2])
        self.mc_ang = math.degrees(math.atan2(self.mc_x, max(self.mc_z - head.center_z, 1e-4)))
        # Exact front-of-ear sideburn angle for this specific people (right before ear pinna rises: ~86 deg on human/halfling/dwarf-m, ~74 deg on dwarf-f!)
        y_sb = self.y_subnasale + 0.30 * self.S
        best_a = 74.0
        best_r = 1e9
        for a in range(72, 89, 2):
            pt, _ = self.h.surface(float(a), y_sb)
            r = math.hypot(float(pt[0]), float(pt[2]) - head.center_z)
            if r <= best_r + 0.0004:
                best_r = r
                best_a = float(a)
            else:
                break
        self.ear_ang = max(74.0, min(82.0, best_a - 2.0))

    def primitives(self) -> list[PrimitiveData]:
        out = [self.core.to_primitive(), self.cards.to_primitive()]
        cp = self.clasp.to_primitive()
        if len(cp.positions) > 0:
            out.append(cp)
        return out

    def skin_pt(self, theta_deg: float, y: float, offset: float = 0.0) -> tuple[np.ndarray, np.ndarray]:
        p, n = self.h.surface(theta_deg, y)
        return p + n * offset, n

    def _chest_clear(self, p: np.ndarray, extra_clear: float = 0.22) -> np.ndarray:
        """Ensure any point below chin stays cleanly forward of the neck & upper chest."""
        if p[1] >= self.y_chin_bot - 0.05 * self.S:
            return p
        cz = self.h.chest_front_z(float(p[0]), float(p[1]))
        min_z = cz + extra_clear * self.S
        if p[2] < min_z:
            p = p.copy()
            p[2] = min_z
        return p

    def add_sculpted_lock(
        self,
        pts: np.ndarray,
        out_nrms: np.ndarray,
        widths: np.ndarray,
        thicks: np.ndarray,
        regions: list[str],
        u_sub: tuple[float, float] | None = None,
        v_repeat: float = 1.0,
        flip_uv_x: bool = False,
        tuck_edges: float = 0.20,
        back_close: bool = True,
        root_tuck: bool = True,
        tip_tuck: bool = False,
        normal_side_tilt: float = 0.42,
    ) -> None:
        """Build a 3D convex hair-lock volume along a centerline spline."""
        k = len(pts)
        assert k >= 2
        if u_sub is None:
            u0_all, u1_all = UV_SCULPT
            span = (u1_all - u0_all) * 0.56
            off = float(self.rng.uniform(0.0, (u1_all - u0_all) - span))
            u_sub = (u0_all + off, u0_all + off + span)
        u0, u1 = (u_sub[1], u_sub[0]) if flip_uv_x else u_sub

        if back_close:
            s_prof = np.array([-1.0, -0.55, 0.0, 0.55, 1.0, 0.0], dtype=np.float32)
            h_prof = np.array([-tuck_edges, 0.68, 1.00, 0.68, -tuck_edges, -tuck_edges * 1.2], dtype=np.float32)
            u_prof = np.array([0.0, 0.24, 0.50, 0.76, 1.0, 0.50], dtype=np.float32)
            closed = True
        else:
            s_prof = np.array([-1.0, -0.55, 0.0, 0.55, 1.0], dtype=np.float32)
            h_prof = np.array([-tuck_edges, 0.68, 1.00, 0.68, -tuck_edges], dtype=np.float32)
            u_prof = np.array([0.0, 0.24, 0.50, 0.76, 1.0], dtype=np.float32)
            closed = False

        m = len(s_prof)
        seg_lens = np.linalg.norm(pts[1:] - pts[:-1], axis=1)
        arc = np.concatenate([[0.0], np.cumsum(seg_lens)])
        total_len = max(float(arc[-1]), 1e-5)

        verts = np.zeros((k, m, 3), dtype=np.float32)
        nrms = np.zeros((k, m, 3), dtype=np.float32)
        uvs = np.zeros((k, m, 2), dtype=np.float32)
        v_regs: list[str] = []

        for i in range(k):
            t_frac = i / max(k - 1, 1)
            if i == 0:
                tang = _norm(pts[1] - pts[0])
            elif i == k - 1:
                tang = _norm(pts[-1] - pts[-2])
            else:
                tang = _norm(pts[i + 1] - pts[i - 1])
            n_out = _norm(out_nrms[i] - tang * float(np.dot(out_nrms[i], tang)))
            side = _norm(np.cross(tang, n_out))
            n_out = _norm(np.cross(side, tang))

            w = float(widths[i]) * 0.5
            th = float(thicks[i])
            env = 1.0
            if root_tuck:
                env *= 0.06 + 0.94 * _smoothstep(0.0, 0.28, t_frac)
            if tip_tuck:
                env *= 0.06 + 0.94 * (1.0 - _smoothstep(0.76, 1.0, t_frac))
            th_e = th * env
            recess = (-0.38 * th * (1.0 - env)) if root_tuck else 0.0
            v_coord = float(arc[i] / total_len) * v_repeat
            for j in range(m):
                verts[i, j] = pts[i] + side * (s_prof[j] * w) + n_out * (h_prof[j] * th_e + recess)
                if closed and j == m - 1:
                    nj = -n_out
                else:
                    nj = _norm(n_out * (0.82 + 0.18 * (1.0 - abs(s_prof[j]))) + side * (s_prof[j] * normal_side_tilt))
                nrms[i, j] = nj
                uvs[i, j] = [u0 + (u1 - u0) * float(u_prof[j]), v_coord]
                v_regs.append(regions[i])

        tris: list[int] = []
        n_quads = m if closed else (m - 1)
        for i in range(k - 1):
            r0 = i * m
            r1 = (i + 1) * m
            for j in range(n_quads):
                jn = (j + 1) % m
                a, b, c, d = r0 + j, r0 + jn, r1 + jn, r1 + j
                tris.extend([a, b, c, a, c, d])

        self.core.add_mesh(
            verts.reshape(-1, 3),
            nrms.reshape(-1, 3),
            uvs.reshape(-1, 2),
            np.array(tris, dtype=np.uint32),
            v_regs,
        )

    def add_curly_lock(
        self,
        guide_pts: np.ndarray,
        guide_nrms: np.ndarray,
        widths: np.ndarray,
        thicks: np.ndarray,
        regions: list[str],
        n_turns: float = 1.8,
        amp_lat: float = 0.08,
        amp_out: float = 0.05,
        phase: float = 0.0,
        hook_tip: float = 0.35,
        u_sub: tuple[float, float] | None = None,
        v_repeat: float = 1.0,
        flip_uv_x: bool = False,
        root_tuck: bool = True,
        tip_tuck: bool = False,
        back_close: bool = True,
        chest_clear: bool = True,
    ) -> None:
        """Build a genuine 3D helical corkscrew / S-wave curly hair lock around a guide spline."""
        k = len(guide_pts)
        assert k >= 4
        pts = np.zeros_like(guide_pts)
        nrms = np.zeros_like(guide_nrms)
        tau = 2.0 * math.pi
        for i in range(k):
            t = i / (k - 1)
            if i == 0:
                tang = _norm(guide_pts[1] - guide_pts[0])
            elif i == k - 1:
                tang = _norm(guide_pts[-1] - guide_pts[-2])
            else:
                tang = _norm(guide_pts[i + 1] - guide_pts[i - 1])
            n_out = _norm(guide_nrms[i] - tang * float(np.dot(guide_nrms[i], tang)))
            side = _norm(np.cross(tang, n_out))
            n_out = _norm(np.cross(side, tang))

            # Fade curl amplitude smoothly from skin root (zero seam) to full corkscrew coils + curled tip hook
            env = _smoothstep(0.0, 0.24, t) * (1.0 - 0.16 * (t ** 2.5))
            ang = tau * n_turns * t + phase
            # Elliptical helical curl: lateral S-wave + forward/backward coil depth + J-hook tip curl
            hook = hook_tip * (t ** 2.6) * math.cos(phase)
            off_s = (amp_lat * math.sin(ang) + amp_lat * hook) * env
            off_n = amp_out * (0.42 + 0.58 * math.cos(ang)) * env
            p = guide_pts[i] + side * off_s + n_out * off_n
            pts[i] = self._chest_clear(p, extra_clear=0.18) if chest_clear else p
            nrms[i] = _norm(n_out + side * (0.28 * math.sin(ang) * env))

        self.add_sculpted_lock(
            pts,
            nrms,
            widths,
            thicks,
            regions,
            u_sub=u_sub,
            v_repeat=v_repeat,
            flip_uv_x=flip_uv_x,
            tuck_edges=0.22,
            back_close=back_close,
            root_tuck=root_tuck,
            tip_tuck=tip_tuck,
            normal_side_tilt=0.52,
        )

    def add_fringe_card(
        self,
        pts: np.ndarray,
        out_nrms: np.ndarray,
        widths: np.ndarray,
        strip: str,
        regions: list[str],
        camber: float = 0.12,
        flip_u: bool = False,
        v_start: float = 0.0,
        v_end: float = 1.0,
    ) -> None:
        """Build a subtly cambered 3-wide curved alpha-blended hair card (material: beard_cards)."""
        k = len(pts)
        assert k >= 2
        u0, u1 = UV_CARDS[strip]
        if flip_u:
            u0, u1 = u1, u0

        s_prof = np.array([-1.0, 0.0, 1.0], dtype=np.float32)
        h_prof = np.array([0.0, camber, 0.0], dtype=np.float32)
        u_prof = np.array([0.0, 0.5, 1.0], dtype=np.float32)

        seg_lens = np.linalg.norm(pts[1:] - pts[:-1], axis=1)
        arc = np.concatenate([[0.0], np.cumsum(seg_lens)])
        total_len = max(float(arc[-1]), 1e-5)

        verts = np.zeros((k, 3, 3), dtype=np.float32)
        nrms = np.zeros((k, 3, 3), dtype=np.float32)
        uvs = np.zeros((k, 3, 2), dtype=np.float32)
        v_regs: list[str] = []

        for i in range(k):
            if i == 0:
                tang = _norm(pts[1] - pts[0])
            elif i == k - 1:
                tang = _norm(pts[-1] - pts[-2])
            else:
                tang = _norm(pts[i + 1] - pts[i - 1])
            n_out = _norm(out_nrms[i] - tang * float(np.dot(out_nrms[i], tang)))
            side = _norm(np.cross(tang, n_out))
            n_out = _norm(np.cross(side, tang))

            w = float(widths[i]) * 0.5
            vc = v_start + (v_end - v_start) * float(arc[i] / total_len)
            for j in range(3):
                verts[i, j] = pts[i] + side * (s_prof[j] * w) + n_out * (h_prof[j] * w)
                nrms[i, j] = _norm(n_out + side * (s_prof[j] * 0.22))
                uvs[i, j] = [u0 + (u1 - u0) * float(u_prof[j]), vc]
                v_regs.append(regions[i])

        tris: list[int] = []
        for i in range(k - 1):
            r0 = i * 3
            r1 = (i + 1) * 3
            for j in range(2):
                a, b, c, d = r0 + j, r0 + j + 1, r1 + j + 1, r1 + j
                tris.extend([a, b, c, a, c, d])

        self.cards.add_mesh(
            verts.reshape(-1, 3),
            nrms.reshape(-1, 3),
            uvs.reshape(-1, 2),
            np.array(tris, dtype=np.uint32),
            v_regs,
        )

    def add_contoured_cushion(
        self,
        thetas: np.ndarray,
        y_top_fn,
        y_bot_fn,
        thick_fn,
        ny: int = 9,
        mouth_cutout: bool = True,
        mouth_lip_margin_s: float = 0.025,
        flute_freq: float = 22.0,
        flute_amp: float = 0.06,
        tuck_top: float = 0.24,
        tuck_bot: float = 0.0,
        tuck_sides: float = 0.16,
        u_tiles: float = 3.4,
        v_tiles: float = 1.05,
        pos_mod_fn=None,
        under_jaw_tuck: bool = False,
        u_range: tuple[float, float] | None = None,
        chest_clear: bool = True,
    ) -> None:
        """Build a smooth, skin-hugging sculpted hair cushion with feathered zero-step edges,
        subtle organic hair relief, smooth analytic normals, and optional C2 silhouette shaping!
        """
        na = len(thetas)
        verts = np.zeros((na, ny, 3), dtype=np.float32)
        skin_nrms = np.zeros((na, ny, 3), dtype=np.float32)
        uvs = np.zeros((na, ny, 2), dtype=np.float32)
        valid = np.ones((na, ny), dtype=bool)
        regs: list[str] = []

        u0, u1 = u_range if u_range is not None else UV_SCULPT
        th_min, th_max = float(thetas.min()), float(thetas.max())
        th_span = max(th_max - th_min, 1.0)
        mc_cut_ang = self.mc_ang * (1.28 if self.is_orc else 1.06)

        for ia, th in enumerate(thetas):
            th_f = float(th)
            yt = float(y_top_fn(th_f))
            yb = float(y_bot_fn(th_f))
            if tuck_sides > 0.0:
                edge_a = min(ia, na - 1 - ia) / max(1.2, tuck_sides * na)
                edge_a = _smoothstep(0.0, 1.0, min(1.0, edge_a))
            else:
                edge_a = 1.0

            for iy in range(ny):
                ty = iy / max(ny - 1, 1)
                y = yt + (yb - yt) * ty
                y_clamped = max(y, self.y_chin_bot - 0.12 * self.S)
                p_skin, n_skin = self.h.surface(th_f, y_clamped)

                top_env = _smoothstep(0.0, max(tuck_top, 1e-4), ty) if tuck_top > 0.0 else 1.0
                if tuck_bot > 0.0:
                    bot_env = 1.0 - _smoothstep(1.0 - tuck_bot, 1.0, ty)
                else:
                    bot_env = 1.0 - 0.42 * _smoothstep(0.84, 1.0, ty)
                env = top_env * bot_env * edge_a
                base_th = float(thick_fn(th_f, ty))
                ang_r = math.radians(th_f)
                flute = 1.0 + flute_amp * (
                    0.60 * math.sin(ang_r * flute_freq + 0.5 * math.sin(ty * 4.0))
                    + 0.40 * math.sin(ang_r * (flute_freq * 1.63) + 1.3)
                )
                off = (-0.0025 * self.S) * (1.0 - env) + base_th * env * flute

                if mouth_cutout and abs(th_f) < mc_cut_ang:
                    extra_orc = 0.018 if self.is_orc else 0.0
                    lip_clear = (
                        self.y_llip_bot
                        - (mouth_lip_margin_s + extra_orc) * self.S
                        - 0.018 * self.S * (1.0 - abs(th_f) / max(mc_cut_ang, 1.0))
                    )
                    if y > lip_clear:
                        valid[ia, iy] = False
                        off = -0.004 * self.S

                p = p_skin + n_skin * off
                if y < y_clamped:
                    p[1] = y
                if under_jaw_tuck and ty > 0.72:
                    ut = _smoothstep(0.72, 1.0, ty)
                    p = p - n_skin * (0.018 * self.S * ut) + np.array([0.0, -0.008 * self.S * ut, -0.026 * self.S * ut], dtype=np.float32)
                if pos_mod_fn is not None:
                    p = pos_mod_fn(th_f, ty, y, p, p_skin, n_skin)
                if chest_clear:
                    p = self._chest_clear(p, extra_clear=0.14)
                verts[ia, iy] = p
                skin_nrms[ia, iy] = n_skin
                u_norm = (th_f - th_min) / th_span
                uvs[ia, iy] = [u0 + (u1 - u0) * ((u_norm * u_tiles) % 1.0), ty * v_tiles]
                if y >= self.y_mouth_mid:
                    regs.append("upper")
                elif y >= self.y_chin_bot - 0.10 * self.S:
                    regs.append("jaw")
                else:
                    regs.append("hang")

        nrms = np.zeros_like(verts)
        for ia in range(na):
            ia0, ia1 = max(0, ia - 1), min(na - 1, ia + 1)
            for iy in range(ny):
                iy0, iy1 = max(0, iy - 1), min(ny - 1, iy + 1)
                da = verts[ia1, iy] - verts[ia0, iy]
                dy = verts[ia, iy1] - verts[ia, iy0]
                gn = np.cross(dy, da)
                if float(np.dot(gn, skin_nrms[ia, iy])) < 0.0:
                    gn = -gn
                gn = _norm(gn)
                nrms[ia, iy] = _norm(gn * 0.62 + skin_nrms[ia, iy] * 0.38)

        tris: list[int] = []
        for ia in range(na - 1):
            for iy in range(ny - 1):
                if not (valid[ia, iy] and valid[ia + 1, iy] and valid[ia, iy + 1] and valid[ia + 1, iy + 1]):
                    continue
                a = ia * ny + iy
                b = (ia + 1) * ny + iy
                c = (ia + 1) * ny + (iy + 1)
                d = ia * ny + (iy + 1)
                tris.extend([a, c, b, a, d, c])

        if tris:
            self.core.add_mesh(
                verts.reshape(-1, 3),
                nrms.reshape(-1, 3),
                uvs.reshape(-1, 2),
                np.array(tris, dtype=np.uint32),
                regs,
            )

    def add_3strand_braid(
        self,
        center_pts: np.ndarray,
        rx_arr: np.ndarray,
        rz_arr: np.ndarray,
        n_cycles: float,
        clasp_ts: list[float],
        clasp_heights: list[float] | None = None,
        n_seg: int = 20,
        n_sides: int = 6,
        add_inner_core: bool = True,
    ) -> list[dict]:
        """Build a GENUINE 3D intertwined 3-strand figure-8 helical braid + bevelled bronze clasps!"""
        k_in = len(center_pts)
        ts_in = np.linspace(0.0, 1.0, k_in)
        ts = np.linspace(0.0, 1.0, n_seg)
        cpts = np.stack([np.interp(ts, ts_in, center_pts[:, d]) for d in range(3)], axis=-1).astype(np.float32)
        rx = np.interp(ts, ts_in, rx_arr).astype(np.float32)
        rz = np.interp(ts, ts_in, rz_arr).astype(np.float32)

        tangs = np.zeros_like(cpts)
        rights = np.zeros_like(cpts)
        fwds = np.zeros_like(cpts)
        for i in range(n_seg):
            if i == 0:
                t_v = _norm(cpts[1] - cpts[0])
            elif i == n_seg - 1:
                t_v = _norm(cpts[-1] - cpts[-2])
            else:
                t_v = _norm(cpts[i + 1] - cpts[i - 1])
            fwd_ref = np.array([0.0, 0.0, 1.0], dtype=np.float32)
            r_v = _norm(np.cross(t_v, fwd_ref))
            f_v = _norm(np.cross(r_v, t_v))
            tangs[i], rights[i], fwds[i] = t_v, r_v, f_v

        cinch = np.ones(n_seg, dtype=np.float32)
        for tc in clasp_ts:
            cinch *= 1.0 - 0.42 * np.exp(-(((ts - tc) / 0.082) ** 2))

        u0, u1 = UV_SCULPT
        omega = 2.0 * math.pi * n_cycles
        for s_idx in range(3):
            phase0 = 2.0 * math.pi * s_idx / 3.0
            s_centers = np.zeros((n_seg, 3), dtype=np.float32)
            s_r_lat = np.zeros(n_seg, dtype=np.float32)
            s_r_dep = np.zeros(n_seg, dtype=np.float32)
            for i in range(n_seg):
                ph = omega * float(ts[i]) + phase0
                entry = 0.45 + 0.55 * _smoothstep(0.0, 0.16, float(ts[i]))
                ax = float(rx[i] * cinch[i]) * 0.58 * entry
                az = float(rz[i] * cinch[i]) * 0.52 * entry
                s_centers[i] = cpts[i] + rights[i] * (ax * math.sin(ph)) + fwds[i] * (az * math.sin(2.0 * ph))
                s_r_lat[i] = float(rx[i] * cinch[i]) * 0.50
                s_r_dep[i] = float(rz[i] * cinch[i]) * 0.44

            verts = np.zeros((n_seg, n_sides + 1, 3), dtype=np.float32)
            nrms = np.zeros((n_seg, n_sides + 1, 3), dtype=np.float32)
            uvs = np.zeros((n_seg, n_sides + 1, 2), dtype=np.float32)
            v_regs: list[str] = []

            us0 = u0 + (u1 - u0) * (0.08 * s_idx)
            us1 = us0 + (u1 - u0) * 0.55
            for i in range(n_seg):
                if i == 0:
                    st = _norm(s_centers[1] - s_centers[0])
                elif i == n_seg - 1:
                    st = _norm(s_centers[-1] - s_centers[-2])
                else:
                    st = _norm(s_centers[i + 1] - s_centers[i - 1])
                sr = _norm(np.cross(st, fwds[i]))
                sf = _norm(np.cross(sr, st))
                reg = "jaw" if cpts[i, 1] > self.y_chin_bot - 0.12 * self.S else "hang"
                top_tap = 0.72 + 0.28 * _smoothstep(0.0, 0.15, float(ts[i]))
                rl = float(s_r_lat[i]) * top_tap
                rd = float(s_r_dep[i]) * top_tap
                for j in range(n_sides + 1):
                    ang = 2.0 * math.pi * j / n_sides
                    ca, sa = math.cos(ang), math.sin(ang)
                    ridge = 1.0 + 0.05 * math.cos(3.0 * ang)
                    verts[i, j] = s_centers[i] + sr * (ca * rl * ridge) + sf * (sa * rd * ridge)
                    nrms[i, j] = _norm(sr * (ca / max(rl, 1e-5)) + sf * (sa / max(rd, 1e-5)))
                    uvs[i, j] = [us0 + (us1 - us0) * (j / n_sides), float(ts[i]) * (n_cycles * 0.55)]
                    v_regs.append(reg)

            tris: list[int] = []
            m = n_sides + 1
            for i in range(n_seg - 1):
                r0 = i * m
                r1 = (i + 1) * m
                for j in range(n_sides):
                    a, b, c, d = r0 + j, r0 + j + 1, r1 + j + 1, r1 + j
                    tris.extend([a, c, b, a, d, c])
            self.core.add_mesh(
                verts.reshape(-1, 3),
                nrms.reshape(-1, 3),
                uvs.reshape(-1, 2),
                np.array(tris, dtype=np.uint32),
                v_regs,
            )

        if add_inner_core:
            n_core = 6
            bu0, bu1 = UV_BRAID
            verts = np.zeros((n_seg, n_core + 1, 3), dtype=np.float32)
            nrms = np.zeros((n_seg, n_core + 1, 3), dtype=np.float32)
            uvs = np.zeros((n_seg, n_core + 1, 2), dtype=np.float32)
            v_regs = []
            for i in range(n_seg):
                rl = float(rx[i] * cinch[i]) * 0.64
                rd = float(rz[i] * cinch[i]) * 0.60
                reg = "jaw" if cpts[i, 1] > self.y_chin_bot - 0.12 * self.S else "hang"
                for j in range(n_core + 1):
                    ang = 2.0 * math.pi * j / n_core
                    ca, sa = math.cos(ang), math.sin(ang)
                    verts[i, j] = cpts[i] + rights[i] * (ca * rl) + fwds[i] * (sa * rd)
                    nrms[i, j] = _norm(rights[i] * ca + fwds[i] * sa)
                    u_wrap = abs((2.0 * j / n_core) - 1.0)
                    uvs[i, j] = [bu0 + (bu1 - bu0) * u_wrap, float(ts[i]) * (n_cycles * 0.42)]
                    v_regs.append(reg)
            tris = []
            m = n_core + 1
            for i in range(n_seg - 1):
                r0, r1 = i * m, (i + 1) * m
                for j in range(n_core):
                    a, b, c, d = r0 + j, r0 + j + 1, r1 + j + 1, r1 + j
                    tris.extend([a, c, b, a, d, c])
            self.core.add_mesh(
                verts.reshape(-1, 3),
                nrms.reshape(-1, 3),
                uvs.reshape(-1, 2),
                np.array(tris, dtype=np.uint32),
                v_regs,
            )

        clasp_infos: list[dict] = []
        for idx_c, tc in enumerate(clasp_ts):
            i = int(round(tc * (n_seg - 1)))
            i = max(1, min(n_seg - 2, i))
            ch = clasp_heights[idx_c] if clasp_heights else float(rx[i] * 1.15)
            c_rx = float(rx[i] * cinch[i]) * 1.24
            c_rz = float(rz[i] * cinch[i]) * 1.20
            self.add_bronze_clasp(cpts[i], tangs[i], rights[i], fwds[i], c_rx, c_rz, ch)
            clasp_infos.append({"center": cpts[i], "tang": tangs[i], "right": rights[i], "fwd": fwds[i], "rx": c_rx, "rz": c_rz})
        return clasp_infos

    def add_bronze_clasp(
        self,
        center: np.ndarray,
        tang: np.ndarray,
        right: np.ndarray,
        fwd: np.ndarray,
        rx: float,
        rz: float,
        height: float,
        n_sides: int = 14,
    ) -> None:
        """Build a crisp 3D bevelled metallic dwarven bronze cuff ring (material: beard_clasp)."""
        prof = [
            (-0.50, 0.78, 0.00),
            (-0.50, 1.06, 0.04),
            (-0.36, 1.16, 0.14),
            (-0.24, 1.04, 0.22),
            (0.00, 1.06, 0.50),
            (0.24, 1.04, 0.78),
            (0.36, 1.16, 0.86),
            (0.50, 1.06, 0.96),
            (0.50, 0.78, 1.00),
        ]
        kp = len(prof)
        verts = np.zeros((kp, n_sides + 1, 3), dtype=np.float32)
        nrms = np.zeros((kp, n_sides + 1, 3), dtype=np.float32)
        uvs = np.zeros((kp, n_sides + 1, 2), dtype=np.float32)
        regs = ["clasp"] * (kp * (n_sides + 1))

        for ip, (zh, r_sc, v_c) in enumerate(prof):
            dz_prev = prof[ip][0] - prof[max(0, ip - 1)][0]
            dr_prev = prof[ip][1] - prof[max(0, ip - 1)][1]
            dz_next = prof[min(kp - 1, ip + 1)][0] - prof[ip][0]
            dr_next = prof[min(kp - 1, ip + 1)][1] - prof[ip][1]
            dz = (dz_prev + dz_next) * height
            dr = (dr_prev + dr_next) * 0.5 * (rx + rz)
            nr_w, nt_w = dz, -dr
            if ip == 0:
                nr_w, nt_w = 0.2, -1.0
            elif ip == kp - 1:
                nr_w, nt_w = 0.2, 1.0
            p_c = center + tang * (zh * height)
            for j in range(n_sides + 1):
                ang = 2.0 * math.pi * j / n_sides
                ca, sa = math.cos(ang), math.sin(ang)
                rad_vec = right * (ca * rx) + fwd * (sa * rz)
                rad_dir = _norm(right * (ca / max(rx, 1e-5)) + fwd * (sa / max(rz, 1e-5)))
                verts[ip, j] = p_c + rad_vec * r_sc
                nrms[ip, j] = _norm(rad_dir * nr_w + tang * nt_w)
                uvs[ip, j] = [j / n_sides, v_c]

        tris: list[int] = []
        m = n_sides + 1
        for ip in range(kp - 1):
            r0, r1 = ip * m, (ip + 1) * m
            for j in range(n_sides):
                a, b, c, d = r0 + j, r0 + j + 1, r1 + j + 1, r1 + j
                tris.extend([a, c, b, a, d, c])

        self.clasp.add_mesh(
            verts.reshape(-1, 3),
            nrms.reshape(-1, 3),
            uvs.reshape(-1, 2),
            np.array(tris, dtype=np.uint32),
            regs,
            clasp_center=center,
        )

    def add_braid_tassel(
        self,
        top_center: np.ndarray,
        tang: np.ndarray,
        right: np.ndarray,
        fwd: np.ndarray,
        base_rx: float,
        base_rz: float,
        length: float,
        n_locks: int = 5,
    ) -> None:
        """Burst outward below a bronze clasp into sculpted 3D tassel locks + deeply shaded flared tassel cards!"""
        for i in range(n_locks):
            ang = 2.0 * math.pi * i / n_locks + 0.25
            ca, sa = math.cos(ang), math.sin(ang)
            rad_dir = _norm(right * ca + fwd * sa)
            L = length * float(self.rng.uniform(0.76, 1.05))
            k = 5
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            for s in range(k):
                t = s / (k - 1)
                flare = 0.42 + 1.02 * (t ** 0.72) * (1.0 - 0.16 * t * t)
                p = (
                    top_center
                    + tang * (t * L)
                    + right * (ca * base_rx * flare)
                    + fwd * (sa * base_rz * flare + 0.08 * base_rz * math.sin(math.pi * t))
                )
                pts[s] = self._chest_clear(p, extra_clear=0.14)
                nrms[s] = _norm(rad_dir * 0.8 + fwd * 0.35)
                ws[s] = base_rx * (0.94 * (1.0 - 0.84 * (t ** 1.25)))
                ths[s] = base_rz * (0.46 * (1.0 - 0.85 * (t ** 1.15)))
            self.add_sculpted_lock(pts, nrms, ws, ths, ["hang"] * k, v_repeat=0.55, back_close=True, root_tuck=False)

        n_cards = 5
        for i in range(n_cards):
            ang = 2.0 * math.pi * i / n_cards + 0.12
            ca, sa = math.cos(ang), math.sin(ang)
            rad_dir = _norm(right * ca + fwd * sa)
            L = length * float(self.rng.uniform(0.95, 1.22))
            k = 4
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            for s in range(k):
                t = s / (k - 1)
                flare = 0.58 + 1.18 * (t ** 0.68)
                p = top_center + tang * (t * L) + right * (ca * base_rx * flare) + fwd * (sa * base_rz * flare)
                pts[s] = self._chest_clear(p, extra_clear=0.15)
                nrms[s] = _norm(rad_dir * 0.85 + fwd * 0.25)
                ws[s] = base_rx * (1.18 + 1.05 * t)
            self.add_fringe_card(pts, nrms, ws, "tassel", ["hang"] * k, camber=0.18, flip_u=(i % 2 == 1))

    def sculpt_mustache(
        self,
        style: str = "dwarven",
        width_mult: float = 1.0,
        thick_mult: float = 1.0,
        droop: float = 0.35,
        curl_lift: float = 0.0,
        curl_reach: float = 0.0,
        connect_to_beard: bool = True,
    ) -> None:
        """Sculpt an anatomical, flush lip-hugging mustache strictly above the upper lip vermilion border!
        On Orcs (whose lower tusks rise to subnasale across |ang|<=26 deg), skips the upper-lip
        tusk zone so both tusks stand cleanly unobstructed.
        """
        if self.is_orc:
            # Orc lower tusks protrude vertically across the entire upper-lip zone (|ang|<=26 deg):
            # leave tusks proudly bare & clear with zero interpenetration!
            return

        S = self.S
        y_root = self.y_ulip_top + 0.36 * (self.y_subnasale - self.y_ulip_top)
        y_lip_guard = self.y_ulip_top - 0.015 * S

        if style == "trimmed":
            # Naturally arched, full-bodied groomed mustache parting gently from the center philtrum,
            # hugging the curved upper lip and sweeping smoothly DOWNWARD around the mouth corners
            # so it merges seamlessly into RoyalPointed, Tailored, and MuttonChops (ZERO bare corner gap,
            # ZERO horizontal plank T-junction, ZERO rectangular side-profile overhang!).
            end_ang_base = self.mc_ang * (1.46 if connect_to_beard else 1.14) * width_mult
            y_phil_top = self.y_subnasale - 0.022 * S
            y_lip_edge = self.y_ulip_top - 0.022 * S
            t_mult = min(thick_mult, 1.24)
            # Connect cleanly down past the mouth corner into the lower-cheek beard mass
            y_join_bot = self.y_llip_bot - (0.14 + 0.14 * droop) * S if connect_to_beard else self.mc_y - 0.04 * S

            for side in (-1.0, 1.0):
                n_locks = 6
                for li in range(n_locks):
                    f = li / (n_locks - 1)  # 0 = upper nostril arch -> 1 = lower lip-border sweep
                    a0 = side * (0.4 + 4.5 * f)
                    a_end = side * (end_ang_base * (0.84 + 0.18 * (1.0 - f)))
                    k = 11
                    pts = np.zeros((k, 3), dtype=np.float32)
                    nrms = np.zeros((k, 3), dtype=np.float32)
                    ws = np.zeros(k, dtype=np.float32)
                    ths = np.zeros(k, dtype=np.float32)
                    regs: list[str] = []
                    for s in range(k):
                        t = s / (k - 1)
                        # Progress outward along lip, then curve smoothly downward around the oral commissure!
                        t_ang = 1.0 - ((1.0 - t) ** 1.18)
                        ang = a0 + (a_end - a0) * t_ang
                        u_mc = abs(ang) / max(self.mc_ang, 1.0)
                        y_start = y_phil_top - (0.042 + 0.055 * f) * S
                        # Smooth horseshoe arch descending organically around the mouth corner into the beard
                        down_t = _smoothstep(0.22, 1.0, t) ** 1.22
                        y_target = y_join_bot + (0.08 * (1.0 - f)) * S
                        y_c = y_start + (y_target - y_start) * down_t
                        # Smoothly clear the upper vermilion lip arch across the mouth center
                        lip_mask = 1.0 - _smoothstep(0.66, 1.04, u_mc)
                        y_min_lip = y_lip_edge + (0.018 * (1.0 - f) - 0.022 * (u_mc ** 1.5)) * S
                        y_c = y_c * (1.0 - lip_mask) + max(y_c, y_min_lip) * lip_mask

                        p_sk, n_sk = self.h.surface(ang, y_c)
                        # Natural lip-hugging curvature tapering softly at root & where it merges into the beard!
                        env = math.sin(math.pi * min(t * 0.90 + 0.05, 1.0))
                        d_out = (0.010 + 0.022 * env * (0.88 + 0.22 * (1.0 - abs(f - 0.45)))) * S * t_mult
                        pts[s] = p_sk + n_sk * d_out
                        nrms[s] = _norm(n_sk * 0.94 + np.array([0.0, 0.03 * (0.5 - f), 0.14], dtype=np.float32))
                        w_base = (0.112 + 0.018 * (1.0 - abs(f - 0.5))) * S * t_mult
                        ws[s] = max(w_base * (0.68 + 0.36 * env) * (1.0 - 0.36 * (t ** 2.0)), 0.038 * S)
                        ths[s] = max((0.024 * S * t_mult) * (0.48 + 0.58 * env) * (1.0 - 0.48 * (t ** 2.0)), 0.010 * S)
                        regs.append("upper" if y_c >= self.y_mouth_mid else "jaw")
                    self.add_sculpted_lock(
                        pts, nrms, ws, ths, regs, v_repeat=0.66, flip_uv_x=(side < 0),
                        root_tuck=True, tip_tuck=True, back_close=False, normal_side_tilt=0.30,
                    )

            # Soft upper philtrum skin-feather border so the top edge melts naturally into skin
            self.add_cheek_feather_border(
                2.0,
                end_ang_base * 0.82,
                lambda ath: y_phil_top - (y_phil_top - (self.mc_y + 0.01 * S)) * ((min(ath / max(end_ang_base * 0.85, 1.0), 1.0)) ** 1.3),
                card_len_s=0.14,
                n_per_side=14,
                offset_base_s=0.002,
                offset_end_s=0.011,
            )
            return

        if style == "waxed":
            # Full-bodied aristocratic waxed / Imperial handlebar mustache matching aristocratic_beards_ref.jpg!
            # Built from 5 lush combed locks per side filling the full philtrum height and sweeping into
            # substantial, gracefully upturned waxed curls that hug closer to the cheek contour (ZERO 2mm wire,
            # ZERO floating needle antennas, ZERO corner X-crossing!).
            is_grand = thick_mult > 1.08
            y_phil_top = self.y_subnasale - (0.015 if is_grand else 0.028) * S
            y_lip_edge = self.y_ulip_top - (0.042 if is_grand else 0.028) * S

            for side in (-1.0, 1.0):
                # Shared C2 cheek-hugging handlebar spine per side
                a_mid = side * (self.mc_ang * (1.04 if is_grand else 0.98))
                p_mc_sk, n_mc_sk = self.h.surface(a_mid, self.mc_y + (0.00 if is_grand else 0.02) * S)
                # Follow the natural backward curve of the cheek so curls never stick straight out into mid-air!
                cheek_tang = _norm(np.array([side * 0.82, 0.0, -0.56], dtype=np.float32))
                # Control points for the outer sweeping curl
                reach = curl_reach * S
                lift = curl_lift * S
                p_wing = p_mc_sk + n_mc_sk * ((0.068 if is_grand else 0.046) * S * thick_mult) + cheek_tang * (0.04 * S)
                p_dip = p_mc_sk + n_mc_sk * ((0.062 if is_grand else 0.042) * S * thick_mult) + cheek_tang * (reach * 0.62) + np.array([0.0, (-0.075 if is_grand else -0.040) * S, 0.0], dtype=np.float32)
                p_tip = p_mc_sk + n_mc_sk * ((0.036 if is_grand else 0.026) * S * thick_mult) + cheek_tang * (reach * 0.96) + np.array([0.0, lift, 0.0], dtype=np.float32)

                n_locks = 5
                for li in range(n_locks):
                    f = li / (n_locks - 1)  # 0 = upper philtrum -> 1 = lower full lip-edge locks
                    a0 = side * (0.4 + 3.2 * f)
                    y0 = y_phil_top - (0.035 + 0.115 * f) * S
                    p0_sk, n0_sk = self.h.surface(a0, max(y0, y_lip_edge + 0.015 * S))
                    p0 = p0_sk + n0_sk * ((0.018 + 0.012 * (1.0 - abs(f - 0.5))) * S * thick_mult)

                    # Mid-lip anchor hugs the curved upper lip generously before sweeping into the curl
                    a_lip = side * (self.mc_ang * (0.56 + 0.10 * f))
                    y_lip_m = max(y0 - (0.045 + 0.035 * f) * S, y_lip_edge + (0.065 * (1.0 - f)) * S)
                    p_lip_sk, n_lip_sk = self.h.surface(a_lip, y_lip_m)
                    p_lip = p_lip_sk + n_lip_sk * ((0.056 if is_grand else 0.040) * S * thick_mult * (0.88 + 0.20 * math.sin(math.pi * f)))

                    # Outer locks converge seamlessly into the single cohesive waxed tip (zero splitting!)
                    spread_mid = (0.5 - f) * (0.105 if is_grand else 0.075) * S
                    q1 = p_lip + np.array([0.0, spread_mid * 0.45, 0.0], dtype=np.float32)
                    q2 = p_dip + np.array([0.0, spread_mid * 0.22, 0.0], dtype=np.float32)
                    q3 = p_tip + np.array([0.0, spread_mid * 0.04, 0.0], dtype=np.float32)

                    k = 13
                    pts = np.zeros((k, 3), dtype=np.float32)
                    nrms = np.zeros((k, 3), dtype=np.float32)
                    ws = np.zeros(k, dtype=np.float32)
                    ths = np.zeros(k, dtype=np.float32)
                    for s in range(k):
                        t = s / (k - 1)
                        # Two-stage C1 spline: p0 -> p_lip -> p_wing (t in 0..0.52), p_wing -> p_dip -> p_tip (t in 0.52..1.0)
                        if t <= 0.52:
                            u = t / 0.52
                            w_pt = p_wing + np.array([0.0, spread_mid * 0.35, 0.0], dtype=np.float32)
                            p = ((1 - u) ** 2) * p0 + 2 * (1 - u) * u * q1 + (u ** 2) * w_pt
                            n_here = _norm(n0_sk * (1.0 - u) + n_mc_sk * u)
                        else:
                            u = (t - 0.52) / 0.48
                            w_pt = p_wing + np.array([0.0, spread_mid * 0.35, 0.0], dtype=np.float32)
                            p = ((1 - u) ** 2) * w_pt + 2 * (1 - u) * u * q2 + (u ** 2) * q3
                            n_curl = _norm(n_mc_sk * 0.72 + np.array([side * 0.16, 0.22, 0.62], dtype=np.float32))
                            n_here = _norm(n_mc_sk * (1.0 - u) + n_curl * u)
                        pts[s] = p
                        nrms[s] = n_here
                        # Substantial lush handlebar fullness across upper lip & curl base, clean taper to waxed point!
                        body = 0.68 + 0.42 * math.sin(math.pi * min(t * 1.12, 1.0))
                        tip_taper = 1.0 - 0.84 * (max(0.0, (t - 0.42) / 0.58) ** 1.65)
                        w_base = ((0.118 if is_grand else 0.092) * S * thick_mult) * (0.86 + 0.22 * math.sin(math.pi * f))
                        th_base = ((0.056 if is_grand else 0.042) * S * thick_mult) * (0.84 + 0.22 * math.sin(math.pi * f))
                        ws[s] = max(w_base * body * tip_taper, 0.018 * S)
                        ths[s] = max(th_base * body * tip_taper, 0.013 * S)
                    self.add_sculpted_lock(
                        pts, nrms, ws, ths, ["upper"] * k, v_repeat=0.68, flip_uv_x=(side < 0),
                        root_tuck=True, tip_tuck=False, back_close=True, normal_side_tilt=0.40,
                    )

            # Soft philtrum skin-feather along top edge of waxed mustache
            self.add_cheek_feather_border(
                2.0,
                self.mc_ang * 0.92,
                lambda ath: y_phil_top - (y_phil_top - (self.mc_y + 0.04 * S)) * ((min(ath / max(self.mc_ang, 1.0), 1.0)) ** 1.3),
                card_len_s=0.14,
                n_per_side=12,
                offset_base_s=0.002,
                offset_end_s=0.012,
            )
            return

        # "dwarven" mustache: organic arched contour peaking gently under nostrils with clear philtrum cleft
        # (ZERO boxy flat horizontal top shelf!)
        for side in (-1.0, 1.0):
            n_locks = 5
            for li in range(n_locks):
                f = li / (n_locks - 1)
                a0 = side * (0.4 + 10.5 * f)
                a_end = side * (self.mc_ang * (1.12 + 0.46 * f) * width_mult)
                k = 8
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                for s in range(k):
                    t = s / (k - 1)
                    ang = a0 + (a_end - a0) * (t ** 0.90)
                    # Pronounced natural philtrum dip + smooth drooping arch over cheeks
                    philtrum_dip = -0.075 * S * math.exp(-((abs(ang) / 9.5) ** 2))
                    y_curve = (
                        y_root
                        + 0.03 * S
                        + philtrum_dip
                        - (0.02 + 0.07 * f) * S * (1.0 - t)
                        - (droop * (0.95 + 0.48 * f)) * S * (t ** 1.25)
                    )
                    if abs(ang) < self.mc_ang * 0.85:
                        y_curve = max(y_curve, y_lip_guard - 0.035 * S * t)
                    p_sk, n_sk = self.h.surface(ang, y_curve)
                    root_in = _smoothstep(0.0, 0.34, t)
                    # Thinner & closely tucked under nostrils, swelling generously over cheeks!
                    d_out = (-0.010 * (1.0 - root_in) + 0.088 * math.sin(math.pi * min(t * 0.92 + 0.04, 1.0)) * (1.0 - 0.14 * f)) * S * thick_mult
                    pts[s] = p_sk + n_sk * d_out
                    nrms[s] = _norm(n_sk * 0.92 + np.array([0.0, 0.05, 0.18], dtype=np.float32))
                    w_t = (0.19 + 0.05 * (1.0 - f)) * S * (0.52 + 0.56 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.58 * (t ** 2.0))
                    ws[s] = max(w_t, 0.040 * S)
                    ths[s] = (0.068 * S * thick_mult) * (0.30 + 0.78 * math.sin(math.pi * t * 0.9)) * (1.0 - 0.62 * (t ** 2.0))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, ["upper"] * k, v_repeat=0.68, flip_uv_x=(side < 0), root_tuck=True
                )

            for ci in range(3):
                f = ci / 2.0
                a0 = side * (2.0 + 13.0 * f)
                a_end = side * (self.mc_ang * (1.08 + 0.40 * f) * width_mult)
                k = 5
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                for s in range(k):
                    t = s / (k - 1)
                    ang = a0 + (a_end - a0) * t
                    y_c = y_root - (0.04 + 0.05 * f) * S - droop * (0.98 + 0.42 * f) * S * (t ** 1.32)
                    p_sk, n_sk = self.h.surface(ang, y_c)
                    pts[s] = p_sk + n_sk * ((0.062 + 0.050 * math.sin(math.pi * t)) * S * thick_mult)
                    nrms[s] = n_sk
                    ws[s] = (0.19 * S) * (1.0 - 0.35 * t)
                self.add_fringe_card(pts, nrms, ws, "lock", ["upper"] * k, camber=0.12, flip_u=(side < 0))

    def sculpt_soul_patch(self, width_s: float = 0.24, length_s: float = 0.34, thick_s: float = 0.042) -> None:
        """Sleek skin-tucked triangular soul-patch nestled cleanly below the lower lip."""
        S = self.S
        y_top = self.y_llip_bot - 0.022 * S
        ang_w = min(15.0, width_s * 40.0)
        thetas = np.linspace(-ang_w, ang_w, 11)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_top - 0.04 * S * (abs(th) / max(ang_w, 1.0)) ** 1.35,
            y_bot_fn=lambda th: y_top - length_s * S * (1.0 - 0.52 * (abs(th) / max(ang_w, 1.0)) ** 1.25),
            thick_fn=lambda th, ty: thick_s * S * (0.50 + 0.55 * math.sin(math.pi * ty)),
            ny=5,
            mouth_cutout=False,
            flute_freq=32.0,
            flute_amp=0.07,
            tuck_top=0.36,
            tuck_bot=0.28,
            tuck_sides=0.32,
            u_tiles=1.3,
            v_tiles=0.45,
        )

    def add_cheek_feather_border(
        self,
        theta_start: float,
        theta_end: float,
        y_line_fn,
        card_len_s: float = 0.26,
        n_per_side: int = 20,
        offset_base_s: float = 0.004,
        offset_end_s: float = 0.018,
        region_fn=None,
    ) -> None:
        """Continuous seamless skin-hugging alpha-feathered ribbon melting the cheekline into skin
        with zero sawtooth gaps, zero ear-notch clips, and soft sideburn endpoint taper!
        """
        S = self.S
        u0, u1 = UV_CARDS["cheek"]
        ny = 4
        th_end_safe = min(theta_end, self.ear_ang)
        if th_end_safe <= theta_start + 2.0:
            return
        for side in (-1.0, 1.0):
            thetas = np.linspace(theta_start, th_end_safe, max(n_per_side, 16))
            na = len(thetas)
            verts = np.zeros((na, ny, 3), dtype=np.float32)
            nrms = np.zeros((na, ny, 3), dtype=np.float32)
            uvs = np.zeros((na, ny, 2), dtype=np.float32)
            regs: list[str] = []
            for ia, ath in enumerate(thetas):
                th_f = side * float(ath)
                # Taper top height slightly down at the ear endpoint so no stray spike ever sticks up!
                end_taper = 1.0 - 0.35 * _smoothstep(th_end_safe - 8.0, th_end_safe, float(ath))
                y_top = float(y_line_fn(float(ath))) + (0.048 * end_taper) * S
                u_norm = ia / max(na - 1, 1)
                u_rep = (u_norm * 4.0) % 2.0
                u_tri = u_rep if u_rep <= 1.0 else (2.0 - u_rep)
                # Fade UV horizontally into strip's transparent border at the very last sideburn column
                side_fade = _smoothstep(0.0, 0.10, u_norm) * _smoothstep(0.0, 0.10, 1.0 - u_norm)
                u_coord = u0 + (u1 - u0) * (0.02 + (0.10 + 0.76 * u_tri) * side_fade)
                for iy in range(ny):
                    t = iy / (ny - 1)
                    y_s = y_top - card_len_s * S * t
                    p_sk, n_sk = self.h.surface(th_f, y_s)
                    d = (offset_base_s + (offset_end_s - offset_base_s) * (t ** 1.4)) * S
                    verts[ia, iy] = p_sk + n_sk * d
                    nrms[ia, iy] = n_sk
                    uvs[ia, iy] = [u_coord, 0.02 + 0.84 * t]
                    if region_fn is not None:
                        regs.append(region_fn(th_f, y_s))
                    else:
                        regs.append("upper" if y_s >= self.y_mouth_mid else "jaw")
            tris: list[int] = []
            for ia in range(na - 1):
                for iy in range(ny - 1):
                    a = ia * ny + iy
                    b = (ia + 1) * ny + iy
                    c = (ia + 1) * ny + (iy + 1)
                    d = ia * ny + (iy + 1)
                    tris.extend([a, c, b, a, d, c])
            self.cards.add_mesh(
                verts.reshape(-1, 3),
                nrms.reshape(-1, 3),
                uvs.reshape(-1, 2),
                np.array(tris, dtype=np.uint32),
                regs,
            )

    # =========================================================================
    # THE 10 BESPOKE SCULPTED BEARD STYLES
    # =========================================================================

    def build_dwarf_twin_braids(self) -> None:
        """1. Dwarven Twin Braids: full sculpted cheek/jaw beard + arched noble mustache +
        two chunky 3D intertwined 3-strand braids cinched with 2 broad engraved bronze rings
        per braid & bursting into richly shaded multi-lock tassels!
        """
        S = self.S

        def y_cheek_top(ath: float) -> float:
            t = _smoothstep(18.0, EAR_MAX_ANG, ath)
            return self.y_llip_bot - 0.03 * S + (self.y_subnasale + 0.48 * S - (self.y_llip_bot - 0.03 * S)) * (t ** 1.15)

        thetas = np.linspace(-EAR_MAX_ANG, EAR_MAX_ANG, 29)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - (0.58 - 0.16 * _smoothstep(25.0, EAR_MAX_ANG, abs(th))) * S,
            thick_fn=lambda th, ty: (0.09 + 0.22 * ty) * S * (1.0 - 0.28 * _smoothstep(48.0, EAR_MAX_ANG, abs(th))),
            ny=7,
            mouth_cutout=True,
            flute_amp=0.10,
            tuck_sides=0.20,
        )

        for side in (-1.0, 1.0):
            for li in range(7):
                f = li / 6.0
                ath0 = (26.0 if self.is_orc else 10.0) + (68.0 - (26.0 if self.is_orc else 10.0)) * f
                yt = y_cheek_top(ath0)
                braid_root_x = side * 0.54 * S
                braid_root_y = self.y_chin_bot - (0.48 + 0.12 * (1.0 - f)) * S
                p_chin_side, _ = self.h.surface(side * 24.0, self.y_chin_bot)
                braid_root_z = float(p_chin_side[2]) + 0.22 * S

                k = 8
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                for s in range(k):
                    t = s / (k - 1)
                    th_s = side * (ath0 * (1.0 - 0.55 * (t ** 1.3)) + 24.0 * 0.55 * (t ** 1.3))
                    y_s = yt + (braid_root_y - yt) * (t ** 1.08)
                    p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.20 * S))
                    d_out = (0.02 + (0.21 + 0.10 * (1.0 - f)) * _smoothstep(0.0, 0.72, t)) * S
                    p_surf = p_sk + n_sk * d_out
                    pull = _smoothstep(0.45, 1.0, t) * (0.76 if f < 0.75 else 0.45)
                    target = np.array(
                        [braid_root_x + side * (f - 0.35) * 0.24 * S, braid_root_y - 0.18 * S * (1.0 - f), braid_root_z],
                        dtype=np.float32,
                    )
                    p = p_surf * (1.0 - pull) + target * pull
                    pts[s] = self._chest_clear(p, extra_clear=0.22)
                    nrms[s] = _norm(n_sk * (1.0 - 0.45 * pull) + np.array([side * 0.25, -0.1, 0.92], dtype=np.float32) * (0.45 * pull))
                    ws[s] = (0.34 + 0.08 * (1.0 - f)) * S * (0.72 + 0.36 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.32 * (t ** 2))
                    ths[s] = (0.13 + 0.05 * (1.0 - f)) * S * (0.55 + 0.55 * math.sin(math.pi * t * 0.9))
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.1 * S else "hang"))
                self.add_sculpted_lock(pts, nrms, ws, ths, regs, v_repeat=0.85, flip_uv_x=(side < 0), root_tuck=True)

            for ci in range(3):
                f = ci / 2.0
                ath = 34.0 + 34.0 * f
                k = 5
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                regs = []
                for s in range(k):
                    t = s / (k - 1)
                    y_s = y_cheek_top(ath) - (0.34 + 0.92 * t) * S
                    p_sk, n_sk = self.h.surface(side * (ath - 8.0 * t), max(y_s, self.y_chin_bot - 0.2 * S))
                    p = p_sk + n_sk * ((0.14 + 0.16 * t) * S)
                    if y_s < self.y_chin_bot - 0.2 * S:
                        p[1] = y_s
                    pts[s] = self._chest_clear(p, extra_clear=0.20)
                    nrms[s] = n_sk
                    ws[s] = 0.34 * S
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.1 * S else "hang"))
                self.add_fringe_card(pts, nrms, ws, "lock", regs, camber=0.14, flip_u=(ci % 2 == 1))

        self.sculpt_mustache(style="dwarven", width_mult=1.06, thick_mult=1.05, droop=0.44)
        self.sculpt_soul_patch(width_s=0.34, length_s=0.40, thick_s=0.095)
        self.add_cheek_feather_border(20.0, EAR_MAX_ANG, y_cheek_top, card_len_s=0.36, n_per_side=18)

        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)
        for side in (-1.0, 1.0):
            k_b = 9
            b_pts = np.zeros((k_b, 3), dtype=np.float32)
            b_rx = np.zeros(k_b, dtype=np.float32)
            b_rz = np.zeros(k_b, dtype=np.float32)
            drop = 2.40 * S
            y_start = self.y_chin_bot - 0.14 * S
            for i in range(k_b):
                t = i / (k_b - 1)
                x = side * (0.50 + 0.28 * _smoothstep(0.0, 0.85, t) + 0.04 * math.sin(math.pi * t)) * S
                y = y_start - drop * t
                z_base = float(p_chin[2]) + (0.04 + 0.36 * _smoothstep(0.0, 0.45, t) - 0.06 * t) * S
                p = self._chest_clear(np.array([x, y, z_base], dtype=np.float32), extra_clear=0.36)
                b_pts[i] = p
                b_rx[i] = (0.44 * (1.0 - 0.20 * t)) * S
                b_rz[i] = (0.36 * (1.0 - 0.20 * t)) * S

            clasps = self.add_3strand_braid(
                b_pts, b_rx, b_rz, n_cycles=3.2, clasp_ts=[0.34, 0.84], clasp_heights=[0.42 * S, 0.46 * S], n_seg=20, n_sides=6
            )
            bot = clasps[-1]
            self.add_braid_tassel(
                top_center=bot["center"] + bot["tang"] * (0.18 * S),
                tang=bot["tang"], right=bot["right"], fwd=bot["fwd"],
                base_rx=bot["rx"] * 0.86, base_rz=bot["rz"] * 0.84, length=0.88 * S, n_locks=5,
            )

    def build_dwarf_royal_ringed(self) -> None:
        """2. Ringed Royal: wide stately dwarven chest-cascade — thick sculpted cheek-plates
        blending seamlessly into 3 intertwined 3-strand braids (heavy central royal plait +
        twin flanking braids) bound by broad rune-banded bronze cuffs + lush layered tassels!
        """
        S = self.S

        def y_cheek_top(ath: float) -> float:
            t = _smoothstep(16.0, EAR_MAX_ANG, ath)
            return self.y_llip_bot - 0.03 * S + (self.y_subnasale + 0.48 * S - (self.y_llip_bot - 0.03 * S)) * (t ** 1.15)

        thetas = np.linspace(-EAR_MAX_ANG, EAR_MAX_ANG, 29)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - (0.64 - 0.14 * _smoothstep(35.0, EAR_MAX_ANG, abs(th))) * S,
            thick_fn=lambda th, ty: (0.11 + 0.26 * ty) * S * (1.0 - 0.26 * _smoothstep(50.0, EAR_MAX_ANG, abs(th))),
            ny=7,
            mouth_cutout=True,
            flute_amp=0.10,
            tuck_sides=0.20,
        )

        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)
        for side in (-1.0, 1.0):
            # Cheek locks + explicit bridge locks feeding seamlessly into the outer flanking braid root!
            for li in range(7):
                f = li / 6.0
                ath0 = 10.0 + 58.0 * f
                yt = y_cheek_top(ath0)
                k = 7
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                outer_target = np.array([side * 0.94 * S, self.y_chin_bot - 0.34 * S, float(p_chin[2]) + 0.04 * S], dtype=np.float32)
                for s in range(k):
                    t = s / (k - 1)
                    th_s = side * (ath0 * (1.0 - 0.22 * t))
                    y_s = yt - (yt - (self.y_chin_bot - (0.62 - 0.14 * f) * S)) * (t ** 1.06)
                    p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.22 * S))
                    d_out = (0.025 + (0.26 - 0.06 * f) * _smoothstep(0.0, 0.72, t)) * S
                    p = p_sk + n_sk * d_out
                    if y_s < self.y_chin_bot - 0.22 * S:
                        p[1] = y_s
                    # Pull outer cheek locks (f >= 0.45) smoothly into the flanking braid top root (closes dark gap!)
                    if f >= 0.45:
                        pull = _smoothstep(0.45, 1.0, t) * 0.65
                        p = p * (1.0 - pull) + outer_target * pull
                    pts[s] = self._chest_clear(p, extra_clear=0.26)
                    nrms[s] = n_sk
                    ws[s] = (0.36 + 0.06 * (1.0 - f)) * S * (0.75 + 0.30 * math.sin(math.pi * t * 0.85))
                    ths[s] = (0.14 * S) * (0.6 + 0.5 * math.sin(math.pi * t * 0.9))
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.1 * S else "hang"))
                self.add_sculpted_lock(pts, nrms, ws, ths, regs, v_repeat=0.85, flip_uv_x=(side < 0), root_tuck=True)

        self.sculpt_mustache(style="dwarven", width_mult=1.08, thick_mult=1.08, droop=0.45)
        self.sculpt_soul_patch(width_s=0.38, length_s=0.42, thick_s=0.105)
        self.add_cheek_feather_border(18.0, EAR_MAX_ANG, y_cheek_top, card_len_s=0.36, n_per_side=18)

        k_b = 9
        c_pts = np.zeros((k_b, 3), dtype=np.float32)
        c_rx = np.zeros(k_b, dtype=np.float32)
        c_rz = np.zeros(k_b, dtype=np.float32)
        for i in range(k_b):
            t = i / (k_b - 1)
            y = (self.y_chin_bot - 0.12 * S) - 2.60 * S * t
            z = float(p_chin[2]) + (0.08 + 0.40 * _smoothstep(0.0, 0.45, t) - 0.06 * t) * S
            c_pts[i] = self._chest_clear(np.array([0.0, y, z], dtype=np.float32), extra_clear=0.42)
            c_rx[i] = (0.54 * (1.0 - 0.16 * t)) * S
            c_rz[i] = (0.41 * (1.0 - 0.16 * t)) * S
        c_clasps = self.add_3strand_braid(
            c_pts, c_rx, c_rz, n_cycles=3.4, clasp_ts=[0.36, 0.84], clasp_heights=[0.46 * S, 0.50 * S], n_seg=20, n_sides=6
        )
        cbot = c_clasps[-1]
        self.add_braid_tassel(
            cbot["center"] + cbot["tang"] * (0.20 * S), cbot["tang"], cbot["right"], cbot["fwd"],
            cbot["rx"] * 0.88, cbot["rz"] * 0.85, 0.96 * S, n_locks=6
        )

        for side in (-1.0, 1.0):
            s_pts = np.zeros((k_b, 3), dtype=np.float32)
            s_rx = np.zeros(k_b, dtype=np.float32)
            s_rz = np.zeros(k_b, dtype=np.float32)
            for i in range(k_b):
                t = i / (k_b - 1)
                x = side * (0.94 + 0.34 * _smoothstep(0.0, 0.85, t)) * S
                y = (self.y_chin_bot - 0.06 * S) - 2.22 * S * t
                z = float(p_chin[2]) + (-0.02 + 0.32 * _smoothstep(0.0, 0.50, t) - 0.05 * t) * S
                s_pts[i] = self._chest_clear(np.array([x, y, z], dtype=np.float32), extra_clear=0.32)
                s_rx[i] = (0.34 * (1.0 - 0.18 * t)) * S
                s_rz[i] = (0.28 * (1.0 - 0.18 * t)) * S
            s_clasps = self.add_3strand_braid(
                s_pts, s_rx, s_rz, n_cycles=2.8, clasp_ts=[0.80], clasp_heights=[0.38 * S], n_seg=18, n_sides=6
            )
            sbot = s_clasps[-1]
            self.add_braid_tassel(
                sbot["center"] + sbot["tang"] * (0.15 * S), sbot["tang"], sbot["right"], sbot["fwd"],
                sbot["rx"] * 0.86, sbot["rz"] * 0.84, 0.74 * S, n_locks=4
            )

    def build_dwarf_forked(self) -> None:
        """3. Dwarven Forked: full sculpted jaw & chin mass parting gracefully into two plump,
        3D rounded sculpted cascades tapering smoothly to organic pointed tips over the chest
        (matching dwarven_beards_ref.jpg FORKED — ZERO flat curtain slabs, ZERO sawtooth ends,
        ZERO Orc cheek folding or chin clipping!).
        """
        S = self.S
        ear = self.ear_ang
        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)

        def y_cheek_top(ath: float) -> float:
            # Smooth curve climbing cleanly up into the temple sideburn hairline right in front of the ear
            t = _smoothstep(18.0, ear, ath)
            y_temple = self.y_subnasale + (0.76 if self.is_orc else 0.72) * S
            return self.y_llip_bot - 0.025 * S + (y_temple - (self.y_llip_bot - 0.025 * S)) * (t ** 1.18)

        # 1. Single smooth, plump cheek/jaw/chin cushion (zero intersecting cushions, zero Orc chin dip!)
        thetas = np.linspace(-ear, ear, 37)
        chin_th_scale = 0.80 if self.is_orc else 1.0

        def fork_thick(th: float, ty: float) -> float:
            ath = abs(th)
            # Keep solid positive thickness across the Orc chin bridge between tusks (zero green skin clipping!)
            center_dip = (0.78 + 0.22 * _smoothstep(10.0, 28.0, ath)) if self.is_orc else (0.82 + 0.18 * _smoothstep(6.0, 28.0, ath))
            side_taper = 1.0 - 0.42 * _smoothstep(ear - 22.0, ear, ath)
            return (0.065 + 0.165 * math.sin(math.pi * min(ty * 0.88 + 0.06, 1.0))) * S * chin_th_scale * center_dip * side_taper

        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - (0.38 + 0.34 * _smoothstep(6.0, 26.0, abs(th)) * (1.0 - 0.60 * _smoothstep(50.0, ear, abs(th)))) * S + 0.22 * S * (_smoothstep(ear - 16.0, ear, abs(th)) ** 1.3),
            thick_fn=fork_thick,
            ny=10,
            mouth_cutout=True,
            mouth_lip_margin_s=0.012,
            flute_freq=24.0,
            flute_amp=0.035,
            tuck_top=0.24,
            tuck_bot=0.18,
            tuck_sides=0.14,
            u_tiles=4.0,
            v_tiles=0.95,
        )

        # 2. Twin genuinely 3D rounded sculpted fork cascades (plump oval core + curved overlapping outer locks
        #    tapering smoothly to fine organic pointed tips — ZERO flat hanging ribbons or sawtooth ends!)
        u0, u1 = UV_SCULPT
        for side in (-1.0, 1.0):
            # Smooth C2 centerline for this fork emerging directly out of the chin/jaw mass (zero hollow apron gap!)
            p_jaw_root, n_jaw_root = self.h.surface(side * 24.0, self.y_chin_bot + (0.14 if self.is_orc else 0.06) * S)
            q0 = p_jaw_root + n_jaw_root * ((0.06 if self.is_orc else 0.16) * S)
            q1 = self._chest_clear(
                np.array([
                    side * (0.48 if self.is_orc else 0.46) * S,
                    self.y_chin_bot - 0.56 * S,
                    float(p_chin[2]) + (0.05 if self.is_orc else 0.22) * S,
                ], dtype=np.float32),
                extra_clear=0.22 if self.is_orc else 0.26,
            )
            q2 = self._chest_clear(
                np.array([
                    side * (0.78 if self.is_orc else 0.72) * S,
                    self.y_chin_bot - 1.40 * S,
                    float(p_chin[2]) + (0.10 if self.is_orc else 0.26) * S,
                ], dtype=np.float32),
                extra_clear=0.24 if self.is_orc else 0.28,
            )
            q3 = self._chest_clear(
                np.array([
                    side * (0.96 if self.is_orc else 0.90) * S,
                    self.y_chin_bot - 2.15 * S,
                    float(p_chin[2]) + (0.00 if self.is_orc else 0.12) * S,
                ], dtype=np.float32),
                extra_clear=0.22 if self.is_orc else 0.24,
            )

            # 2a. Plump 3D rounded inner sculpted core plume (8-sided smooth organic taper to a fine pointed tip!)
            n_seg = 14
            n_sides = 8
            cpts = np.zeros((n_seg, 3), dtype=np.float32)
            tangs = np.zeros((n_seg, 3), dtype=np.float32)
            rights = np.zeros((n_seg, 3), dtype=np.float32)
            fwds = np.zeros((n_seg, 3), dtype=np.float32)
            rx_a = np.zeros(n_seg, dtype=np.float32)
            rz_a = np.zeros(n_seg, dtype=np.float32)
            for i in range(n_seg):
                t = i / (n_seg - 1)
                cpts[i] = self._chest_clear(_eval_cubic(q0, q1, q2, q3, t), extra_clear=0.24)
                # Full oval volume through top & mid-fork, tapering gracefully to a cohesive organic point!
                taper = (1.0 - (t ** 1.48)) ** 0.78
                swell = 0.86 + 0.22 * math.sin(math.pi * min(t * 1.15, 1.0))
                rx_a[i] = max(0.50 * S * swell * taper, 0.030 * S)
                rz_a[i] = max(0.36 * S * swell * taper, 0.024 * S)
            for i in range(n_seg):
                tv = cpts[min(i + 1, n_seg - 1)] - cpts[max(i - 1, 0)]
                tangs[i] = _norm(tv)
                rights[i] = _norm(np.cross(tangs[i], np.array([0.0, 0.0, 1.0], dtype=np.float32)))
                fwds[i] = _norm(np.cross(rights[i], tangs[i]))

            verts = np.zeros((n_seg, n_sides + 1, 3), dtype=np.float32)
            nrms = np.zeros((n_seg, n_sides + 1, 3), dtype=np.float32)
            uvs = np.zeros((n_seg, n_sides + 1, 2), dtype=np.float32)
            v_regs: list[str] = []
            for i in range(n_seg):
                t = i / (n_seg - 1)
                reg = "jaw" if cpts[i, 1] > self.y_chin_bot - 0.12 * S else "hang"
                for j in range(n_sides + 1):
                    ang = 2.0 * math.pi * j / n_sides
                    ca, sa = math.cos(ang), math.sin(ang)
                    # Subtle organic lock fluting around the circumference
                    fl = 1.0 + 0.06 * math.cos(3.0 * ang + 1.8 * t)
                    verts[i, j] = cpts[i] + rights[i] * (ca * rx_a[i] * fl) + fwds[i] * (sa * rz_a[i] * fl)
                    nrms[i, j] = _norm(rights[i] * (ca / max(rx_a[i], 1e-5)) + fwds[i] * (sa / max(rz_a[i], 1e-5)))
                    uvs[i, j] = [u0 + (u1 - u0) * (j / n_sides), t * 1.15]
                    v_regs.append(reg)
            tris: list[int] = []
            m = n_sides + 1
            for i in range(n_seg - 1):
                r0, r1 = i * m, (i + 1) * m
                for j in range(n_sides):
                    a, b, c, d = r0 + j, r0 + j + 1, r1 + j + 1, r1 + j
                    tris.extend([a, c, b, a, d, c])
            self.core.add_mesh(
                verts.reshape(-1, 3), nrms.reshape(-1, 3), uvs.reshape(-1, 2), np.array(tris, dtype=np.uint32), v_regs
            )

            # 2b. 6 curved, deeply dimensional outer sculpted locks sweeping smoothly from the jaw/cheek
            #     surface around the front & sides of the rounded fork core down to fine pointed tips!
            #     (Strictly outside the cheek cushion so zero criss-cross folding on orc-m!)
            for li in range(6):
                f = li / 5.0  # 0 = inner front -> 1 = outer side sweeping into fork
                phi = (-0.42 + 0.96 * f) * math.pi * 0.58 * side  # wraps naturally across front & outer flank
                cp, sp = math.sin(phi), math.cos(phi)
                # Anchor smoothly along the cheek/jaw contour outside the cushion
                ath0 = 14.0 + 44.0 * f
                yt0 = y_cheek_top(ath0) - (0.30 if self.is_orc else 0.18) * S
                if self.is_orc and ath0 < 28.0:
                    yt0 = min(yt0, self.y_llip_bot - 0.14 * S)
                p_start_sk, n_start_sk = self.h.surface(side * ath0, yt0)
                p_start = p_start_sk + n_start_sk * (0.04 * S)

                len_frac = 0.82 + 0.22 * math.sin(math.pi * (0.12 + 0.76 * f))
                k = 10
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                for s in range(k):
                    t = s / (k - 1)
                    # Map onto the 3D fork core surface smoothly from t=0.22..len_frac
                    tc = min(t * len_frac, 1.0)
                    idx_f = tc * (n_seg - 1)
                    i0 = min(int(idx_f), n_seg - 2)
                    fr = idx_f - i0
                    cc = cpts[i0] * (1 - fr) + cpts[i0 + 1] * fr
                    rr = _norm(rights[i0] * (1 - fr) + rights[i0 + 1] * fr)
                    ff = _norm(fwds[i0] * (1 - fr) + fwds[i0 + 1] * fr)
                    rx_c = float(rx_a[i0] * (1 - fr) + rx_a[i0 + 1] * fr)
                    rz_c = float(rz_a[i0] * (1 - fr) + rz_a[i0 + 1] * fr)
                    # Gentle helical flow wrapping organically along the plump fork
                    ang_s = phi * (1.0 - 0.30 * t)
                    rad_n = _norm(rr * math.sin(ang_s) + ff * math.cos(ang_s))
                    p_core = cc + rr * (math.sin(ang_s) * rx_c * 0.92) + ff * (math.cos(ang_s) * rz_c * 0.92)
                    blend = _smoothstep(0.0, 0.32, t)
                    p_surf = p_start * (1.0 - blend) + p_core * blend
                    if t < 0.32:
                        # Keep cheek bridge cleanly outside the cheek cushion (eliminates Orc cheek creases!)
                        p_surf = p_surf + n_start_sk * (0.10 * S * math.sin(math.pi * blend))
                    pts[s] = self._chest_clear(p_surf, extra_clear=0.25)
                    nrms[s] = _norm(n_start_sk * (1.0 - blend) + rad_n * blend)
                    # Smooth organic taper all the way to a delicate point at t=1 (ZERO blocky stair-step ends!)
                    tip_t = max(0.0, 1.0 - (t ** 1.75))
                    ws[s] = max(0.30 * S * (0.72 + 0.34 * math.sin(math.pi * min(t * 0.9, 1.0))) * (0.12 + 0.88 * tip_t), 0.028 * S)
                    ths[s] = max(0.11 * S * (0.54 + 0.50 * math.sin(math.pi * min(t * 0.9, 1.0))) * (0.12 + 0.88 * tip_t), 0.012 * S)
                    regs.append("upper" if pts[s, 1] >= self.y_mouth_mid else ("jaw" if pts[s, 1] >= self.y_chin_bot - 0.10 * S else "hang"))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, regs, v_repeat=1.05, flip_uv_x=(side < 0),
                    root_tuck=True, tip_tuck=False, back_close=True, normal_side_tilt=0.58,
                )

            # 2c. Soft layered tip fringe cards finishing each tapered fork point gracefully
            for ci in range(3):
                cf = (ci - 1.0) * 0.38
                k = 4
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                regs = []
                for s in range(k):
                    u = s / (k - 1)
                    tc = 0.52 + 0.48 * u
                    idx_f = min(tc, 1.0) * (n_seg - 1)
                    i0 = min(int(idx_f), n_seg - 2)
                    fr = idx_f - i0
                    cc = cpts[i0] * (1 - fr) + cpts[i0 + 1] * fr
                    rr = _norm(rights[i0] * (1 - fr) + rights[i0 + 1] * fr)
                    ff = _norm(fwds[i0] * (1 - fr) + fwds[i0 + 1] * fr)
                    tt = _norm(tangs[i0] * (1 - fr) + tangs[i0 + 1] * fr)
                    extra_tip = tt * (0.22 * S * (u ** 1.4))
                    p = cc + rr * (cf * 0.32 * S * (1.0 - 0.5 * u)) + ff * (0.18 * S * (1.0 - 0.5 * u)) + extra_tip
                    pts[s] = self._chest_clear(p, extra_clear=0.25)
                    nrms[s] = _norm(ff * 0.85 + rr * (cf * 0.6))
                    ws[s] = 0.34 * S * (1.0 - 0.42 * u)
                    regs.append("hang")
                self.add_fringe_card(pts, nrms, ws, "lock", regs, camber=0.16, flip_u=(ci % 2 == 1))

        self.sculpt_mustache(style="dwarven", width_mult=1.08, thick_mult=1.05, droop=0.45)
        if not self.is_orc:
            self.sculpt_soul_patch(width_s=0.32, length_s=0.38, thick_s=0.085)
        self.add_cheek_feather_border(20.0, ear - 2.0, y_cheek_top, card_len_s=0.30, n_per_side=18)

    def build_dwarf_full_sculpted(self) -> None:
        """4. Full Dwarven: BROAD, grand, full-jawed rounded dwarven beard (NO narrow pointy
        wizard cone, NO uniform vertical celery trenches!) with organic wavy overlapping locks,
        broad softly rounded bottom silhouette, and arched dwarven mustache!
        """
        S = self.S
        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)

        def y_cheek_top(ath: float) -> float:
            t = _smoothstep(16.0, EAR_MAX_ANG, ath)
            return self.y_llip_bot - 0.03 * S + (self.y_subnasale + 0.48 * S - (self.y_llip_bot - 0.03 * S)) * (t ** 1.12)

        def drop_at(ath: float) -> float:
            # BROAD majestic rounded dwarven silhouette (stays full & deep across |ath|<=52 deg instead of pinching!)
            u = min(ath / EAR_MAX_ANG, 1.0)
            return (2.05 * (1.0 - 0.58 * (u ** 2.6))) * S

        def barrel_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            """Broad full-jawed dwarven barrel curve (expands subtly at mid-jaw, rounds gently at base)."""
            ath = abs(th_f)
            lat = 1.0 - 0.32 * _smoothstep(48.0, EAR_MAX_ANG, ath)
            swell = math.sin(math.pi * _smoothstep(0.08, 1.0, ty)) ** 0.78
            p2 = p.copy()
            # Keep proud dwarven jaw breadth (slight 1.12x fullness at mid-drop, soft U-rounding at very bottom!)
            breadth = 1.0 + 0.14 * math.sin(math.pi * ty * 0.85) - 0.14 * (_smoothstep(0.70, 1.0, ty) ** 1.8)
            p2[0] = float(p2[0]) * breadth
            z_target = float(p_chin[2]) + (0.34 * swell * lat) * S
            blend_z = _smoothstep(0.28, 0.82, ty) * (1.0 - 0.45 * _smoothstep(52.0, EAR_MAX_ANG, ath))
            p2[2] = float(p2[2]) * (1.0 - blend_z) + max(float(p2[2]), z_target) * blend_z
            return p2

        # 1. Broad, lush, C2-continuous rounded dwarven barrel cushion!
        thetas = np.linspace(-EAR_MAX_ANG, EAR_MAX_ANG, 35)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - drop_at(abs(th)) * 0.90,
            thick_fn=lambda th, ty: (0.11 + 0.36 * math.sin(math.pi * min(ty * 0.86 + 0.08, 1.0))) * S * (1.0 - 0.28 * _smoothstep(52.0, EAR_MAX_ANG, abs(th))),
            ny=11,
            mouth_cutout=True,
            flute_freq=14.0,
            flute_amp=0.07,
            tuck_sides=0.18,
            pos_mod_fn=barrel_mod,
        )

        # 2. Organic staggered wavy overlapping locks (varied widths, gentle natural S-waves, soft normals -> NO celery trenches!)
        for tier, (n_locks, d_boost, len_mult, w_mult) in enumerate([(11, 0.26, 0.95, 1.28), (9, 0.38, 1.02, 1.08)]):
            angles = np.linspace(-66.0, 66.0, n_locks)
            for li, th in enumerate(angles):
                th_f = float(th) + float(self.rng.uniform(-2.2, 2.2))
                ath = abs(th_f)
                yt = y_cheek_top(ath) - (0.22 * S if tier == 1 else 0.0)
                if ath < self.mc_ang * 1.10:
                    yt = min(yt, self.y_llip_bot - 0.04 * S)
                drop = drop_at(ath) * len_mult * float(self.rng.uniform(0.95, 1.04))
                yb = self.y_chin_bot - drop
                lat_fade = 1.0 - 0.34 * _smoothstep(48.0, EAR_MAX_ANG, ath)
                # Natural organic S-wave sway so locks flow organically instead of straight vertical rails!
                wave1 = float(self.rng.uniform(-0.14, 0.14)) * S
                wave2 = -wave1 * 0.7 + float(self.rng.uniform(-0.08, 0.08)) * S

                p0_sk, n0_sk = self.h.surface(th_f, yt)
                p0 = p0_sk + n0_sk * (0.012 * S)

                p1_sk, n1_sk = self.h.surface(th_f * 0.98, self.y_chin_bot + 0.08 * S)
                p1 = p1_sk + n1_sk * ((0.20 + d_boost * 0.62) * S * lat_fade)
                p1[0] = float(p1[0]) * 1.08 + wave1 * 0.5

                p2_sk, _ = self.h.surface(th_f * 0.96, self.y_chin_bot - 0.06 * S)
                p2 = p2_sk + n1_sk * ((0.22 + d_boost * 0.80) * S * lat_fade)
                p2[0] = float(p2_sk[0]) * 1.12 + wave1
                p2[1] = self.y_chin_bot - drop * 0.54
                p2[2] = max(float(p2[2]), float(p_chin[2]) + (0.24 + d_boost * 0.58) * S * lat_fade)
                p2 = self._chest_clear(p2, extra_clear=0.28)

                p3 = p2_sk.copy()
                p3[0] = float(p2_sk[0]) * 0.96 + wave2
                p3[1] = yb
                p3[2] = max(float(p2_sk[2]) + 0.16 * S * lat_fade, float(p_chin[2]) + (0.14 + d_boost * 0.34) * S * lat_fade)
                p3 = self._chest_clear(p3, extra_clear=0.26)

                k = 9
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                w_var = float(self.rng.uniform(0.90, 1.18))
                for s in range(k):
                    t = s / (k - 1)
                    p = self._chest_clear(_eval_cubic(p0, p1, p2, p3, t), extra_clear=0.25)
                    pts[s] = p
                    n_low = _norm(n1_sk * 0.78 + np.array([0.0, -0.18, 0.52 * lat_fade], dtype=np.float32))
                    nt = _smoothstep(0.20, 0.75, t)
                    nrms[s] = _norm(n0_sk * (1.0 - nt) + n_low * nt)
                    ws[s] = max((0.44 * w_mult * w_var) * S * (0.78 + 0.30 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.56 * (t ** 2.4)), 0.08 * S)
                    ths[s] = max((0.11 * S) * (0.55 + 0.48 * math.sin(math.pi * t * 0.88)) * (1.0 - 0.64 * (t ** 2.0)), 0.022 * S)
                    regs.append("upper" if p[1] >= self.y_mouth_mid else ("jaw" if p[1] >= self.y_chin_bot - 0.1 * S else "hang"))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, regs, v_repeat=1.05, flip_uv_x=(li % 2 == 1),
                    root_tuck=True, normal_side_tilt=0.30,
                )

        # 3. Broad, soft overlapping fringe cards rounding the bottom gently (NO spiky comb tips!)
        for ci, th in enumerate(np.linspace(-58.0, 58.0, 9)):
            ath = abs(float(th))
            k = 5
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            regs = []
            y_end = self.y_chin_bot - drop_at(ath) * 1.04
            y_beg = y_end + 0.90 * S
            p_base, n_base = self.h.surface(float(th) * 0.92, self.y_chin_bot)
            lat_fade = 1.0 - 0.34 * _smoothstep(45.0, 70.0, ath)
            for s in range(k):
                u = s / (k - 1)
                y_s = y_beg + (y_end - y_beg) * u
                p = np.array(
                    [
                        float(p_base[0]) * (1.06 - 0.10 * u),
                        y_s,
                        float(p_base[2]) + (0.38 * lat_fade * (1.0 - 0.22 * u)) * S,
                    ],
                    dtype=np.float32,
                )
                pts[s] = self._chest_clear(p, extra_clear=0.28)
                nrms[s] = _norm(n_base * 0.82 + np.array([0.0, -0.18, 0.38], dtype=np.float32))
                ws[s] = 0.50 * S
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.1 * S else "hang")
            self.add_fringe_card(pts, nrms, ws, "lock", regs, camber=0.14, flip_u=(ci % 2 == 1))

        self.sculpt_mustache(style="dwarven", width_mult=1.08, thick_mult=1.06, droop=0.44)
        self.sculpt_soul_patch(width_s=0.36, length_s=0.42, thick_s=0.105)
        self.add_cheek_feather_border(18.0, EAR_MAX_ANG, y_cheek_top, card_len_s=0.36, n_per_side=18)

    def build_noble_van_dyke(self) -> None:
        """5. Aristocratic Van Dyke: completely bare cheeks, lush full-bodied waxed mustache with
        curled tips, refined soul-patch below lower lip, and broad 3D sculpted chin goatee
        hugging the chin underside smoothly into an aristocratic point (ZERO wire mustache,
        ZERO protruding sharp beak!).
        """
        S = self.S
        self.sculpt_mustache(style="waxed", thick_mult=1.02, curl_lift=0.22, curl_reach=0.36)
        self.sculpt_soul_patch(width_s=0.24, length_s=0.34, thick_s=0.036)

        y_go_top = self.y_sulcus - 0.005 * S
        y_go_tip = self.y_chin_bot - 0.32 * S
        p_chin_tip, _ = self.h.surface(0.0, self.y_chin_bot)
        # Keep chin tip naturally aligned with chin contour in side profile (zero protruding beak!)
        tip_z = float(p_chin_tip[2]) + 0.015 * S

        def vandyke_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            cw = max(0.0, 1.0 - (abs(th_f) / 27.0) ** 1.2)
            p2 = p.copy()
            if ty > 0.52:
                u = _smoothstep(0.52, 1.0, ty)
                p2[0] = float(p2[0]) * (1.0 - 0.72 * (u ** 1.35))
                z_wrap = tip_z - 0.11 * S * (1.0 - cw) * u - 0.055 * S * (u ** 1.6)
                p2[2] = float(p2[2]) * (1.0 - 0.68 * u) + z_wrap * (0.68 * u)
            return p2

        thetas = np.linspace(-26.0, 26.0, 25)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_go_top - 0.22 * S * ((abs(th) / 26.5) ** 1.35),
            y_bot_fn=lambda th: y_go_tip + 0.28 * S * ((abs(th) / 26.5) ** 1.15),
            thick_fn=lambda th, ty: (0.022 + 0.024 * (1.0 - abs(th) / 28.0)) * S * math.sin(math.pi * min(ty * 0.90 + 0.06, 1.0)),
            ny=10,
            mouth_cutout=False,
            flute_freq=28.0,
            flute_amp=0.016,
            tuck_top=0.34,
            tuck_bot=0.18,
            tuck_sides=0.30,
            u_tiles=2.4,
            v_tiles=0.72,
            pos_mod_fn=vandyke_mod,
        )

        # Layered sculpted directional goatee locks so hair strands & taper read crisply at close-up
        for li in range(5):
            f = (li - 2.0) / 2.0  # -1..+1
            ath0 = f * 17.0
            k = 7
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs: list[str] = []
            yt = y_go_top - 0.06 * S - 0.14 * S * (abs(f) ** 1.3)
            yb = y_go_tip + 0.16 * S * (abs(f) ** 1.1)
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                th_s = ath0 * (1.0 - 0.72 * (t ** 1.45))
                p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.02 * S))
                d = (0.012 + 0.032 * (1.0 - 0.35 * abs(f)) * math.sin(math.pi * min(t * 0.92 + 0.04, 1.0))) * S
                p = p_sk + n_sk * d
                if y_s < self.y_chin_bot - 0.02 * S:
                    u_low = (self.y_chin_bot - y_s) / max(self.y_chin_bot - y_go_tip, 1e-4)
                    p[1] = y_s
                    p[2] = float(p[2]) - 0.06 * S * u_low
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.86 + np.array([0.0, -0.14, 0.25], dtype=np.float32))
                ws[s] = max(0.115 * S * (0.72 + 0.32 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.68 * (t ** 1.7)), 0.016 * S)
                ths[s] = max(0.024 * S * (0.45 + 0.58 * math.sin(math.pi * t * 0.9)) * (1.0 - 0.65 * (t ** 1.6)), 0.008 * S)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
            self.add_sculpted_lock(
                pts, nrms, ws, ths, regs, v_repeat=0.65, flip_uv_x=(li % 2 == 1),
                root_tuck=True, tip_tuck=True, back_close=False, normal_side_tilt=0.34,
            )

        self.add_cheek_feather_border(
            2.0, 24.0, lambda ath: y_go_top - 0.22 * S * ((ath / 26.5) ** 1.35),
            card_len_s=0.18, n_per_side=14, offset_base_s=0.002, offset_end_s=0.011,
        )

    def build_noble_royal_pointed(self) -> None:
        """6. Royal Pointed: sleek close-cropped aristocratic jawline beard ascending cleanly
        all the way into the pre-ear temple hairline (ZERO mid-cheek cutoff!), tapering smoothly
        to a regal sculpted chin point, with feathered skin edges and outward-swept trimmed mustache!
        """
        S = self.S
        ear = self.ear_ang
        p_chin_tip, _ = self.h.surface(0.0, self.y_chin_bot)

        def y_cheek_top(ath: float) -> float:
            # True aristocratic full-lower-cheek curve framing the mouth corners tightly and rising smoothly
            # into a clean pre-ear temple sideburn (ZERO chinstrap gap beside the mouth corners!)
            corner_lift = _smoothstep(self.mc_ang * 0.78, self.mc_ang * 1.45, ath)
            cheek_climb = _smoothstep(self.mc_ang * 1.30, ear - 10.0, ath)
            temple_boost = _smoothstep(ear - 24.0, ear - 10.0, ath)
            y_lip = self.y_llip_bot - 0.012 * S
            y_corner = self.mc_y + 0.02 * S
            y_mid_cheek = self.y_subnasale + 0.36 * S
            y_temple = self.y_subnasale + 0.88 * S
            return (
                y_lip
                + (y_corner - y_lip) * corner_lift
                + (y_mid_cheek - y_corner) * (cheek_climb ** 1.15)
                + (y_temple - y_mid_cheek) * (temple_boost ** 1.08)
            )

        def drop_at(ath: float) -> float:
            u = min(ath / ear, 1.0)
            v_peak = max(0.0, 1.0 - (u / 0.44) ** 1.20)
            return (0.34 * v_peak + 0.03 * (1.0 - u)) * S

        def royal_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            ath = abs(th_f)
            if ty > 0.50:
                u = _smoothstep(0.50, 1.0, ty)
                cw = _smoothstep(34.0, 0.0, ath)
                p2 = p.copy()
                p2[0] = float(p2[0]) * (1.0 - 0.54 * cw * (u ** 1.35))
                z_apex = float(p_chin_tip[2]) + (0.022 * cw - 0.045 * u) * S
                p2[2] = float(p2[2]) * (1.0 - 0.55 * cw * u) + z_apex * (0.55 * cw * u)
                return p2
            return p

        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - drop_at(abs(th)) + 0.20 * S * (_smoothstep(ear - 12.0, ear, abs(th)) ** 1.5),
            # Sleek, cohesive tailored cheek fullness with clean positive temple thickness (zero sideburn skin clip!)
            thick_fn=lambda th, ty: (
                (0.017 + 0.015 * math.sin(math.pi * min(ty * 0.90 + 0.05, 1.0))) * (1.0 - 0.16 * _smoothstep(ear - 16.0, ear, abs(th)))
                + 0.026 * _smoothstep(34.0, 0.0, abs(th)) * math.sin(math.pi * min(ty * 0.92 + 0.04, 1.0))
            ) * S,
            ny=11,
            mouth_cutout=True,
            mouth_lip_margin_s=0.012,
            flute_freq=28.0,
            flute_amp=0.014,
            tuck_top=0.32,
            tuck_bot=0.22,
            tuck_sides=0.04,
            u_tiles=4.6,
            v_tiles=0.92,
            pos_mod_fn=royal_mod,
            under_jaw_tuck=True,
        )

        # Fine sculpted locks accenting the regal pointed chin & lower jaw silhouette
        for li in range(5):
            f = (li - 2.0) / 2.0
            ath0 = f * 22.0
            k = 6
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs: list[str] = []
            yt = self.y_sulcus - 0.04 * S - 0.08 * S * abs(f)
            yb = self.y_chin_bot - (0.34 - 0.22 * abs(f)) * S
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                th_s = ath0 * (1.0 - 0.58 * (t ** 1.4))
                p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.02 * S))
                d = (0.016 + 0.028 * (1.0 - 0.32 * abs(f)) * math.sin(math.pi * min(t * 0.92 + 0.04, 1.0))) * S
                p = p_sk + n_sk * d
                if y_s < self.y_chin_bot - 0.02 * S:
                    p[1] = y_s
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.88 + np.array([0.0, -0.12, 0.22], dtype=np.float32))
                ws[s] = max(0.11 * S * (0.72 + 0.30 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.64 * (t ** 1.7)), 0.016 * S)
                ths[s] = max(0.022 * S * (0.45 + 0.55 * math.sin(math.pi * t * 0.9)) * (1.0 - 0.62 * (t ** 1.6)), 0.008 * S)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
            self.add_sculpted_lock(
                pts, nrms, ws, ths, regs, v_repeat=0.65, flip_uv_x=(li % 2 == 1),
                root_tuck=True, tip_tuck=True, back_close=False, normal_side_tilt=0.30,
            )

        self.sculpt_mustache(style="trimmed", width_mult=1.02, thick_mult=1.08, droop=0.22, connect_to_beard=True)
        self.sculpt_soul_patch(width_s=0.28, length_s=0.38, thick_s=0.032)
        self.add_cheek_feather_border(self.mc_ang * 1.15, ear - 3.0, y_cheek_top, card_len_s=0.28, n_per_side=28, offset_base_s=0.002, offset_end_s=0.012)

    def build_noble_imperial(self) -> None:
        """7. Imperial: grand, lush, full-bodied waxed Imperial handlebar mustache curving
        gracefully along the cheek contour into proud upturned curls (ZERO 2mm wire, ZERO
        floating needle antennas!) + handsome sculpted chin tuft hugging the chin smoothly!
        """
        S = self.S
        self.sculpt_mustache(style="waxed", thick_mult=1.30, curl_lift=0.28, curl_reach=0.48)

        # Cohesive, handsome, well-proportioned Imperial chin tuft hugging the chin contour cleanly
        y_top = self.y_llip_bot - 0.015 * S
        y_bot = self.y_chin_bot - 0.24 * S
        p_chin_tip, _ = self.h.surface(0.0, self.y_chin_bot)
        tip_z = float(p_chin_tip[2]) + 0.012 * S

        def imp_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            cw = max(0.0, 1.0 - (abs(th_f) / 22.0) ** 1.25)
            p2 = p.copy()
            taper_x = 0.24 * (1.0 - _smoothstep(0.0, 0.34, ty)) + 0.72 * (_smoothstep(0.42, 1.0, ty) ** 1.32)
            p2[0] = float(p2[0]) * (1.0 - taper_x)
            if ty > 0.52:
                u = _smoothstep(0.52, 1.0, ty)
                z_wrap = tip_z - 0.08 * S * (1.0 - cw) * u - 0.045 * S * (u ** 1.65)
                p2[2] = float(p2[2]) * (1.0 - 0.66 * u) + z_wrap * (0.66 * u)
            return p2

        thetas = np.linspace(-21.0, 21.0, 21)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_top - 0.22 * S * ((abs(th) / 21.5) ** 1.40),
            y_bot_fn=lambda th: y_bot + 0.22 * S * ((abs(th) / 21.5) ** 1.15),
            thick_fn=lambda th, ty: (0.022 + 0.022 * (1.0 - abs(th) / 22.0)) * S * math.sin(math.pi * min(ty * 0.90 + 0.06, 1.0)),
            ny=10,
            mouth_cutout=False,
            flute_freq=28.0,
            flute_amp=0.016,
            tuck_top=0.30,
            tuck_bot=0.16,
            tuck_sides=0.28,
            u_tiles=2.0,
            v_tiles=0.66,
            pos_mod_fn=imp_mod,
        )

        # 5 fine sculpted locks adding unmistakable hair-strand detail across the Imperial chin tuft
        for li in range(5):
            f = (li - 2.0) / 2.0
            ath0 = f * 13.0
            k = 6
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs: list[str] = []
            yt = y_top - 0.04 * S - 0.14 * S * (abs(f) ** 1.3)
            yb = y_bot + 0.14 * S * (abs(f) ** 1.1)
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                th_s = ath0 * (1.0 - 0.72 * (t ** 1.45))
                p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.02 * S))
                d = (0.012 + 0.028 * (1.0 - 0.30 * abs(f)) * math.sin(math.pi * min(t * 0.92 + 0.04, 1.0))) * S
                p = p_sk + n_sk * d
                if y_s < self.y_chin_bot - 0.02 * S:
                    u_low = (self.y_chin_bot - y_s) / max(self.y_chin_bot - y_bot, 1e-4)
                    p[1] = y_s
                    p[2] = float(p[2]) - 0.05 * S * u_low
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.88 + np.array([0.0, -0.10, 0.22], dtype=np.float32))
                ws[s] = max(0.095 * S * (0.72 + 0.30 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.68 * (t ** 1.7)), 0.014 * S)
                ths[s] = max(0.022 * S * (0.45 + 0.55 * math.sin(math.pi * t * 0.9)) * (1.0 - 0.64 * (t ** 1.6)), 0.008 * S)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
            self.add_sculpted_lock(
                pts, nrms, ws, ths, regs, v_repeat=0.60, flip_uv_x=(li % 2 == 1),
                root_tuck=True, tip_tuck=True, back_close=False, normal_side_tilt=0.34,
            )

        self.add_cheek_feather_border(
            2.0, 19.0, lambda ath: y_top - 0.22 * S * ((ath / 21.5) ** 1.40),
            card_len_s=0.15, n_per_side=12, offset_base_s=0.002, offset_end_s=0.010,
        )

    def build_noble_tailored(self) -> None:
        """8. Tailored Short: ultra-sleek, truly close-cropped precision-barbered aristocratic
        boxed beard ascending cleanly into the pre-ear temple hairline (ZERO mid-cheek cutoff!),
        skin-hugging profile with feathered edges (ZERO foam jaw-guard!) & outward-swept mustache!
        """
        S = self.S
        ear = self.ear_ang

        def y_cheek_top(ath: float) -> float:
            # Continuous tailored full-beard cheek line framing mouth corners cleanly up to the temple sideburn!
            corner_lift = _smoothstep(self.mc_ang * 0.78, self.mc_ang * 1.42, ath)
            cheek_climb = _smoothstep(self.mc_ang * 1.28, ear - 10.0, ath)
            temple_boost = _smoothstep(ear - 24.0, ear - 10.0, ath)
            y_lip = self.y_llip_bot - 0.012 * S
            y_corner = self.mc_y + 0.03 * S
            y_mid_cheek = self.y_subnasale + 0.42 * S
            y_temple = self.y_subnasale + 0.86 * S
            return (
                y_lip
                + (y_corner - y_lip) * corner_lift
                + (y_mid_cheek - y_corner) * (cheek_climb ** 1.12)
                + (y_temple - y_mid_cheek) * (temple_boost ** 1.06)
            )

        def y_tail_bot(ath: float) -> float:
            jaw_lift = 0.20 * S * (_smoothstep(ear - 12.0, ear, ath) ** 1.5)
            return self.y_chin_bot - (0.065 * (1.0 - 0.48 * _smoothstep(34.0, ear, ath))) * S + jaw_lift

        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: y_tail_bot(abs(th)),
            # Sleek precision-barbered profile with clean positive temple thickness (ZERO sideburn skin-clip notch!)
            thick_fn=lambda th, ty: (0.017 + 0.014 * math.sin(math.pi * ty * 0.90)) * S * (1.0 - 0.14 * _smoothstep(ear - 16.0, ear, abs(th))),
            ny=11,
            mouth_cutout=True,
            mouth_lip_margin_s=0.010,
            flute_freq=34.0,
            flute_amp=0.012,
            tuck_top=0.32,
            tuck_bot=0.26,
            tuck_sides=0.04,
            u_tiles=5.0,
            v_tiles=0.78,
            under_jaw_tuck=True,
        )

        self.sculpt_mustache(style="trimmed", width_mult=1.00, thick_mult=1.04, droop=0.20, connect_to_beard=True)
        self.sculpt_soul_patch(width_s=0.28, length_s=0.36, thick_s=0.028)
        self.add_cheek_feather_border(self.mc_ang * 1.15, ear - 3.0, y_cheek_top, card_len_s=0.28, n_per_side=28, offset_base_s=0.002, offset_end_s=0.012)

    def build_classic_mutton_chops(self) -> None:
        """9. Mutton Chops: lush, full, bushy outward-flaring 3D sculpted sideburns connecting
        seamlessly from the pre-ear temple hairline forward along the jawbones into an arched
        downward-sweeping mustache (ZERO flat cheek plates, ZERO 90-degree T-junction!), with
        a 100% clean-shaven bare chin!
        """
        S = self.S
        ear = self.ear_ang

        def y_chop_top(ath: float) -> float:
            # Wide temple-height sideburn flowing smoothly forward into the mouth-corner arch!
            cheek_t = _smoothstep(24.0, ear - 12.0, ath)
            temple_boost = _smoothstep(ear - 24.0, ear - 10.0, ath)
            y_base = self.mc_y + 0.03 * S
            y_mid = self.y_subnasale + 0.46 * S
            y_temple = self.y_subnasale + 0.90 * S
            return y_base + (y_mid - y_base) * (cheek_t ** 1.05) + (y_temple - y_mid) * (temple_boost ** 1.05)

        def y_chop_bot(ath: float) -> float:
            # Lush rounded bushy jowl lobe dipping organically below the jawbone (zero straight boxy bottom!)
            front_cut = _smoothstep(24.0, 44.0, ath)
            lobe_dip = math.sin(math.pi * _smoothstep(28.0, ear - 4.0, ath))
            back_lift = 0.22 * (_smoothstep(ear - 14.0, ear, ath) ** 1.4)
            return self.y_chin_bot + (0.24 * (1.0 - front_cut) - 0.16 * lobe_dip + back_lift) * S

        for side in (-1.0, 1.0):
            thetas = np.linspace(26.0, ear, 31) * side
            if side < 0:
                thetas = thetas[::-1]

            def chop_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
                ath = abs(th_f)
                # Generous outward bushy flare along the lower cheek & jawbone!
                lobe = math.sin(math.pi * _smoothstep(26.0, ear, ath)) ** 0.85
                flare = (0.095 * lobe * (_smoothstep(0.18, 0.82, ty) ** 1.05) * (1.0 - 0.30 * _smoothstep(0.82, 1.0, ty))) * S
                return p + n_skin * flare

            # 1. Plump, bushy 3D sculpted mutton-chop base cushion
            self.add_contoured_cushion(
                thetas,
                y_top_fn=lambda th: y_chop_top(abs(th)),
                y_bot_fn=lambda th: y_chop_bot(abs(th)),
                thick_fn=lambda th, ty: (0.032 + 0.088 * math.sin(math.pi * min(ty * 0.88 + 0.06, 1.0))) * S * _smoothstep(24.0, 40.0, abs(th)),
                ny=11,
                mouth_cutout=False,
                flute_freq=22.0,
                flute_amp=0.020,
                tuck_top=0.30,
                tuck_bot=0.22,
                tuck_sides=0.05,
                u_tiles=3.4,
                v_tiles=0.90,
                pos_mod_fn=chop_mod,
                under_jaw_tuck=False,
            )

            # 2. 10 lush, varied bushy forward-sweeping sculpted locks flaring outward for genuine 3D volume
            #    and organically breaking up both the front & lower edges (ZERO boxy cheek plate!)
            for li in range(10):
                f = li / 9.0
                ath0 = 32.0 + (ear - 36.0) * f
                yt = y_chop_top(ath0) - float(self.rng.uniform(0.08, 0.22)) * S
                yb = y_chop_bot(ath0) - float(self.rng.uniform(0.06, 0.18)) * math.sin(math.pi * (0.12 + 0.76 * f)) * S
                k = 8
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                w_var = float(self.rng.uniform(0.88, 1.22))
                d_var = float(self.rng.uniform(0.86, 1.18))
                sweep_a = float(self.rng.uniform(7.0, 13.0))
                for s in range(k):
                    t = s / (k - 1)
                    th_s = side * max(25.0, ath0 - sweep_a * (t ** 1.18))
                    y_s = yt + (yb - yt) * t
                    p_sk, n_sk = self.h.surface(th_s, max(y_s, self.y_chin_bot - 0.04 * S))
                    # Swells boldly outward along the lower cheek & jaw like classic bushy Victorian chops!
                    puff = math.sin(math.pi * min(t * 0.86 + 0.08, 1.0)) * (0.55 + 0.55 * math.sin(math.pi * f))
                    d = (0.036 + 0.145 * d_var * puff) * S
                    p = p_sk + n_sk * d
                    if y_s < self.y_chin_bot - 0.04 * S:
                        p[1] = y_s
                    pts[s] = p
                    nrms[s] = _norm(n_sk * 0.88 + np.array([side * 0.20, -0.18, 0.16], dtype=np.float32))
                    ws[s] = max(0.28 * w_var * S * (0.72 + 0.34 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.62 * (t ** 2.0)), 0.036 * S)
                    ths[s] = max(0.075 * d_var * S * (0.48 + 0.60 * math.sin(math.pi * t * 0.9)) * (1.0 - 0.64 * (t ** 1.9)), 0.016 * S)
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang"))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, regs, v_repeat=0.80, flip_uv_x=(li % 2 == 1),
                    root_tuck=True, tip_tuck=False, back_close=True, normal_side_tilt=0.46,
                )

            # 3. Soft layered bushy fringe cards rounding the lower outer flare of each chop organically
            for ci in range(5):
                cf = ci / 4.0
                ath = 34.0 + (ear - 42.0) * cf
                k = 5
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                regs = []
                yt = y_chop_top(ath) - 0.24 * S
                yb = y_chop_bot(ath) - 0.16 * S
                for s in range(k):
                    u = s / (k - 1)
                    y_s = yt + (yb - yt) * u
                    p_sk, n_sk = self.h.surface(side * max(26.0, ath - 8.0 * u), max(y_s, self.y_chin_bot - 0.05 * S))
                    p = p_sk + n_sk * ((0.095 + 0.085 * math.sin(math.pi * min(u * 0.9, 1.0))) * S)
                    if y_s < self.y_chin_bot - 0.05 * S:
                        p[1] = y_s
                    pts[s] = p
                    nrms[s] = n_sk
                    ws[s] = 0.30 * S * (1.0 - 0.25 * u)
                    regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
                self.add_fringe_card(pts, nrms, ws, "lock", regs, camber=0.18, flip_u=(ci % 2 == 1))

        # Naturally arched mustache sweeping smoothly downward into the front of the bushy chops!
        self.sculpt_mustache(style="trimmed", width_mult=1.18, thick_mult=1.16, droop=0.38, connect_to_beard=True)
        self.add_cheek_feather_border(26.0, ear - 3.0, y_chop_top, card_len_s=0.26, n_per_side=24, offset_base_s=0.002, offset_end_s=0.014)

    def build_classic_chinstrap(self) -> None:
        """10. Chinstrap: masculine, sleek groomed jawline band ascending cleanly from the
        chin all the way into a full-width pre-ear temple sideburn (ZERO 4mm electrical-tape look,
        ZERO mid-cheek cutoff!), feathered cheek edges, clean cheeks, & integrated chin soul-patch!
        """
        S = self.S
        ear = self.ear_ang

        def y_strap_bot(ath: float) -> float:
            # Follows the mandible smoothly all the way back to the jaw angle, then turns up in front of the ear
            jaw_t = _smoothstep(14.0, ear - 6.0, ath)
            ear_turn = _smoothstep(ear - 12.0, ear, ath)
            y_chin_edge = self.y_chin_bot - 0.06 * S
            y_jaw_back = self.y_subnasale + 0.06 * S
            y_ear_back = self.y_subnasale + 0.34 * S
            return y_chin_edge + (y_jaw_back - y_chin_edge) * (jaw_t ** 1.45) + (y_ear_back - y_jaw_back) * (ear_turn ** 1.5)

        def y_strap_top(ath: float) -> float:
            # Masculine groomed band (~0.34*S along chin/jaw) rising into a proper ~1.3 cm wide vertical
            # temple sideburn (ath in [ear-22, ear]) meeting the head hairline cleanly!
            soul_rise = 0.22 * S * math.exp(-((ath / 11.5) ** 2))
            sideburn_rise = 0.56 * S * (_smoothstep(ear - 24.0, ear - 10.0, ath) ** 1.15)
            band_h = 0.34 * S + soul_rise + sideburn_rise
            return min(y_strap_bot(ath) + band_h, self.y_subnasale + 0.90 * S)

        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_strap_top(abs(th)),
            y_bot_fn=lambda th: y_strap_bot(abs(th)),
            # Sleek close-cropped groomed hair profile with clean strand texture (not thick rubber cord!)
            thick_fn=lambda th, ty: (0.013 + 0.015 * math.sin(math.pi * ty)) * S * (1.0 - 0.20 * _smoothstep(ear - 14.0, ear, abs(th))),
            ny=10,
            mouth_cutout=True,
            mouth_lip_margin_s=0.014,
            flute_freq=32.0,
            flute_amp=0.012,
            tuck_top=0.28,
            tuck_bot=0.26,
            tuck_sides=0.04,
            u_tiles=5.2,
            v_tiles=0.68,
            under_jaw_tuck=True,
        )

        self.add_cheek_feather_border(4.0, ear - 3.0, y_strap_top, card_len_s=0.18, n_per_side=24, offset_base_s=0.002, offset_end_s=0.009)

    # =========================================================================
    # THE 5 OVERHAULED LEGACY WILD / CURLY / RUGGED BEARD STYLES
    # =========================================================================

    def _sculpt_continuous_mustache(
        self,
        width_mult: float = 1.10,
        thick_mult: float = 1.15,
        droop: float = 0.34,
        wavy: bool = False,
        curl_tip: float = 0.0,
        u_range: tuple[float, float] | None = None,
    ) -> None:
        """Plush, 100% continuous natural mustache (zero center philtrum gap!) hugging the upper lip
        and cascading seamlessly around the mouth corners into the full cheek beard. Skips orc-m tusks!
        """
        if self.is_orc:
            return
        S = self.S
        end_ang = self.mc_ang * 1.48 * width_mult
        y_top_center = self.y_subnasale - 0.014 * S
        y_lip_bot = self.y_ulip_top - (0.048 if droop > 0.42 else 0.024) * S

        # 1. Plush continuous upper-lip base cushion spanning [-end_ang, +end_ang] (eliminates center split!)
        thetas = np.linspace(-end_ang, end_ang, 31)

        def y_m_top(th: float) -> float:
            u = min(abs(th) / max(end_ang, 1.0), 1.0)
            # Gentle organic nostril/philtrum dip at center, softly arching down toward corners
            return y_top_center - (0.020 * math.exp(-((abs(th) / 7.0) ** 2)) + (0.14 + 0.10 * droop) * (u ** 1.35)) * S

        def y_m_bot(th: float) -> float:
            u = min(abs(th) / max(self.mc_ang, 1.0), 1.6)
            # Clears vermilion upper lip at center, cascades gracefully down around mouth corners into cheek beard!
            corner_drop = (0.18 + 0.44 * droop) * _smoothstep(0.62, 1.38, u)
            return y_lip_bot - (0.025 * (u ** 1.4) + corner_drop) * S

        self.add_contoured_cushion(
            thetas,
            y_top_fn=y_m_top,
            y_bot_fn=y_m_bot,
            thick_fn=lambda th, ty: (
                (0.018 + 0.028 * math.sin(math.pi * min(ty * 0.90 + 0.05, 1.0)))
                * thick_mult
                * (0.86 + 0.20 * math.exp(-(((abs(th) - self.mc_ang * 0.55) / max(self.mc_ang * 0.65, 1.0)) ** 2)))
            ) * S,
            ny=7,
            mouth_cutout=False,
            flute_freq=26.0,
            flute_amp=0.025,
            tuck_top=0.38,
            tuck_bot=0.22,
            tuck_sides=0.14,
            u_tiles=3.0,
            v_tiles=0.45,
            u_range=u_range,
            chest_clear=False,
        )

        # 2. Overlapping directional mustache locks crossing past the midline (0 deg) so hair sweeps naturally outward!
        for side in (-1.0, 1.0):
            n_locks = 6
            for li in range(n_locks):
                f = li / (n_locks - 1)
                a0 = -side * (2.6 * (1.0 - f)) + side * (5.5 * f)
                a_end = side * (end_ang * (0.82 + 0.20 * (1.0 - f)))
                k = 10
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                for s in range(k):
                    t = s / (k - 1)
                    ang = a0 + (a_end - a0) * (1.0 - (1.0 - t) ** 1.12)
                    u_mc = abs(ang) / max(self.mc_ang, 1.0)
                    y_s0 = y_top_center - (0.038 + 0.075 * f) * S
                    y_end = self.y_llip_bot - (0.06 + 0.42 * droop) * S + 0.08 * (1.0 - f) * S
                    tip_flick = curl_tip * S * (_smoothstep(0.72, 1.0, t) ** 1.45) * (1.0 - 0.35 * f)
                    y_c = y_s0 + (y_end - y_s0) * (_smoothstep(0.18, 1.0, t) ** 1.18) + tip_flick
                    lip_mask = 1.0 - _smoothstep(0.64, 1.04, u_mc)
                    y_min_lip = y_lip_bot + (0.032 * (1.0 - f) - 0.020 * (u_mc ** 1.4)) * S
                    y_c = y_c * (1.0 - lip_mask) + max(y_c, y_min_lip) * lip_mask
                    p_sk, n_sk = self.h.surface(ang, y_c)
                    env = math.sin(math.pi * min(t * 0.90 + 0.06, 1.0))
                    d_out = (0.012 + (0.034 + 0.022 * droop) * env) * S * thick_mult
                    pts[s] = p_sk + n_sk * d_out
                    nrms[s] = _norm(n_sk * 0.92 + np.array([0.0, 0.04, 0.16], dtype=np.float32))
                    ws[s] = max((0.135 + 0.035 * droop) * S * thick_mult * (0.72 + 0.34 * env) * (1.0 - 0.42 * (t ** 2.0)), 0.036 * S)
                    ths[s] = max((0.030 + 0.018 * droop) * S * thick_mult * (0.50 + 0.56 * env) * (1.0 - 0.48 * (t ** 1.9)), 0.012 * S)
                if wavy:
                    self.add_curly_lock(
                        pts, nrms, ws, ths, ["upper"] * k,
                        n_turns=1.1, amp_lat=0.016 * S, amp_out=0.010 * S, phase=li * 0.9, hook_tip=0.18,
                        v_repeat=0.72, flip_uv_x=(side < 0), root_tuck=(li > 1), tip_tuck=True,
                        back_close=False, chest_clear=False,
                    )
                else:
                    self.add_sculpted_lock(
                        pts, nrms, ws, ths, ["upper"] * k, v_repeat=0.72, flip_uv_x=(side < 0),
                        root_tuck=(li > 1), tip_tuck=True, back_close=False, normal_side_tilt=0.34,
                    )

        # 3. Soft feathered philtrum top border (strictly outside skin chord so alpha fade shows cleanly!)
        self.add_cheek_feather_border(
            0.5,
            self.mc_ang * 1.05,
            lambda ath: y_m_top(ath) + 0.025 * S,
            card_len_s=0.16,
            n_per_side=14,
            offset_base_s=0.008,
            offset_end_s=0.018,
        )

    def build_legacy_long_full(self) -> None:
        """Legacy 1 — Beard_L_Full (Wild Long Full Beard):
        Thick, broad, lush, organically layered wild full beard flowing generously down onto
        the upper chest with heavy drooping wild mustache, full natural cheek coverage,
        multi-tiered shaggy wavy locks, and wispy feathered fringe cards. NO clasps or braids!
        """
        S = self.S
        ear = self.ear_ang
        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)

        def y_cheek_top(ath: float) -> float:
            # High, lush natural wild cheek line sweeping smoothly from mouth corners up across cheekbones to sideburns!
            y_lip = self.y_llip_bot - 0.012 * S
            y_mid = self.y_subnasale + 0.24 * S
            y_ear = self.y_subnasale + 0.68 * S
            t1 = _smoothstep(18.0, ear * 0.62, ath)
            t2 = _smoothstep(ear * 0.45, ear, ath)
            return y_lip + (y_mid - y_lip) * (t1 ** 0.95) + (y_ear - y_mid) * (t2 ** 1.05)

        def drop_at(ath: float) -> float:
            # BROAD lush flowing wild beard (deep across chin AND jaw flanks, NOT a narrow V-bib!)
            u = min(ath / ear, 1.0)
            return (2.38 * (1.0 - 0.44 * (u ** 2.15))) * S

        def wild_core_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            ath = abs(th_f)
            lat = 1.0 - 0.28 * _smoothstep(48.0, ear, ath)
            swell = math.sin(math.pi * _smoothstep(0.06, 1.0, ty)) ** 0.80
            p2 = p.copy()
            breadth = 1.0 + 0.16 * math.sin(math.pi * ty * 0.82) - 0.14 * (_smoothstep(0.68, 1.0, ty) ** 1.65)
            p2[0] = float(p2[0]) * breadth
            z_target = float(p_chin[2]) + (0.32 * swell * lat) * S
            blend_z = _smoothstep(0.22, 0.80, ty) * (1.0 - 0.42 * _smoothstep(52.0, ear, ath))
            p2[2] = float(p2[2]) * (1.0 - blend_z) + max(float(p2[2]), z_target) * blend_z
            return p2

        # 1. Broad, lush, opaque inner wild beard core (mouth_cutout=False since y_cheek_top smoothly hugs below lower lip!)
        thetas = np.linspace(-ear, ear, 41)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - drop_at(abs(th)) * (0.86 + 0.04 * math.sin(math.radians(th * 4.7))),
            thick_fn=lambda th, ty: (0.06 + 0.31 * math.sin(math.pi * min(ty * 0.88 + 0.04, 1.0))) * S * (1.0 - 0.24 * _smoothstep(52.0, ear, abs(th))),
            ny=11,
            mouth_cutout=False,
            flute_freq=15.0,
            flute_amp=0.065,
            tuck_top=0.40,
            tuck_bot=0.14,
            tuck_sides=0.10,
            u_tiles=4.4,
            v_tiles=1.20,
            pos_mod_fn=wild_core_mod,
        )

        # 2. Three staggered organic tiers of broad, lush, wavy shaggy wild locks
        tier_specs = [
            # (n_locks, ang_max, d_boost, len_lo, len_hi, w_base, th_base, y_drop_start, wave_amp_s)
            (15, 70.0, 0.18, 0.88, 1.05, 0.50, 0.125, 0.04, 0.065),
            (13, 62.0, 0.32, 0.90, 1.12, 0.42, 0.105, 0.22, 0.085),
            (10, 64.0, 0.42, 0.64, 1.14, 0.30, 0.080, 0.34, 0.100),
        ]
        for tier, (n_locks, ang_max, d_boost, len_lo, len_hi, w_base, th_base, y_drop_start, w_amp) in enumerate(tier_specs):
            angles = np.linspace(-ang_max, ang_max, n_locks)
            for li, th in enumerate(angles):
                th_f = float(th) + float(self.rng.uniform(-3.0, 3.0))
                ath = abs(th_f)
                yt = y_cheek_top(ath) - y_drop_start * S
                if ath < self.mc_ang * 1.06:
                    yt = min(yt, self.y_llip_bot - 0.02 * S)
                drop = drop_at(ath) * float(self.rng.uniform(len_lo, len_hi))
                yb = self.y_chin_bot - drop
                lat_fade = 1.0 - 0.30 * _smoothstep(48.0, ear, ath)

                wave1 = float(self.rng.uniform(-0.22, 0.22)) * S
                wave2 = -wave1 * 0.65 + float(self.rng.uniform(-0.18, 0.18)) * S
                tip_splay = (1.0 if th_f >= 0.0 else -1.0) * float(self.rng.uniform(-0.04, 0.16)) * S

                p0_sk, n0_sk = self.h.surface(th_f, yt)
                p0 = p0_sk + n0_sk * (0.015 * S)

                p1_sk, n1_sk = self.h.surface(th_f * 0.98, self.y_chin_bot + 0.06 * S)
                p1 = p1_sk + n1_sk * ((0.18 + d_boost * 0.56) * S * lat_fade)
                p1[0] = float(p1[0]) * 1.12 + wave1 * 0.50

                p2_sk, _ = self.h.surface(th_f * 0.96, self.y_chin_bot - 0.06 * S)
                p2 = p2_sk + n1_sk * ((0.22 + d_boost * 0.72) * S * lat_fade)
                p2[0] = float(p2_sk[0]) * 1.15 + wave1
                p2[1] = self.y_chin_bot - drop * 0.52
                p2[2] = max(float(p2[2]), float(p_chin[2]) + (0.22 + d_boost * 0.54) * S * lat_fade)
                p2 = self._chest_clear(p2, extra_clear=0.26)

                p3 = p2_sk.copy()
                p3[0] = float(p2_sk[0]) * 0.98 + wave2 + tip_splay
                p3[1] = yb
                p3[2] = max(float(p2_sk[2]) + 0.14 * S * lat_fade, float(p_chin[2]) + (0.12 + d_boost * 0.34) * S * lat_fade)
                p3 = self._chest_clear(p3, extra_clear=0.24)

                k = 11
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                w_var = float(self.rng.uniform(0.86, 1.22))
                wave_ph = float(self.rng.uniform(0.0, 2.0 * math.pi))
                for s in range(k):
                    t = s / (k - 1)
                    p = _eval_cubic(p0, p1, p2, p3, t)
                    p[0] += float(w_amp * S * math.sin(2.0 * math.pi * 1.45 * t + wave_ph) * _smoothstep(0.14, 0.88, t))
                    p = self._chest_clear(p, extra_clear=0.24)
                    pts[s] = p
                    n_low = _norm(n1_sk * 0.76 + np.array([0.0, -0.16, 0.54 * lat_fade], dtype=np.float32))
                    nt = _smoothstep(0.18, 0.72, t)
                    nrms[s] = _norm(n0_sk * (1.0 - nt) + n_low * nt)
                    tip_tap = max(0.0, 1.0 - (t ** 1.75))
                    ws[s] = max((w_base * w_var) * S * (0.76 + 0.30 * math.sin(math.pi * t * 0.82)) * (0.12 + 0.88 * tip_tap), 0.028 * S)
                    ths[s] = max((th_base * S) * (0.50 + 0.52 * math.sin(math.pi * t * 0.86)) * (0.14 + 0.86 * tip_tap), 0.014 * S)
                    regs.append("upper" if p[1] >= self.y_mouth_mid else ("jaw" if p[1] >= self.y_chin_bot - 0.10 * S else "hang"))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, regs, v_repeat=1.15, flip_uv_x=(li % 2 == 1),
                    root_tuck=True, tip_tuck=False, back_close=True, normal_side_tilt=0.34,
                )

        # 3. Wispy multi-tiered feathered fringe cards along the broad jagged hem & jaw flanks
        for ci, th in enumerate(np.linspace(-64.0, 64.0, 15)):
            ath = abs(float(th))
            k = 5
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            regs = []
            j_mult = float(self.rng.uniform(0.92, 1.15))
            y_end = self.y_chin_bot - drop_at(ath) * j_mult
            y_beg = y_end + float(self.rng.uniform(0.85, 1.15)) * S
            p_base, n_base = self.h.surface(float(th) * 0.94, self.y_chin_bot)
            lat_fade = 1.0 - 0.30 * _smoothstep(48.0, ear, ath)
            sway = float(self.rng.uniform(-0.14, 0.14)) * S
            for s in range(k):
                u = s / (k - 1)
                y_s = y_beg + (y_end - y_beg) * u
                p = np.array(
                    [
                        float(p_base[0]) * (1.12 - 0.12 * u) + sway * (u ** 1.3),
                        y_s,
                        float(p_base[2]) + (0.36 * lat_fade * (1.0 - 0.24 * u)) * S,
                    ],
                    dtype=np.float32,
                )
                pts[s] = self._chest_clear(p, extra_clear=0.26)
                nrms[s] = _norm(n_base * 0.80 + np.array([0.0, -0.18, 0.42], dtype=np.float32))
                ws[s] = float(self.rng.uniform(0.40, 0.54)) * S * (1.0 - 0.20 * u)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.10 * S else "hang")
            strip = "tip" if (ci % 3 == 0) else "lock"
            self.add_fringe_card(pts, nrms, ws, strip, regs, camber=0.16, flip_u=(ci % 2 == 1))

        # 4. Lush, continuous, heavy drooping wild mustache + wide soul patch + soft high cheek fade!
        self._sculpt_continuous_mustache(width_mult=1.18, thick_mult=1.22, droop=0.62, wavy=False)
        self.sculpt_soul_patch(width_s=0.44, length_s=0.46, thick_s=0.095)
        self.add_cheek_feather_border(
            18.0, ear - 2.0, lambda ath: y_cheek_top(ath) + 0.08 * S,
            card_len_s=0.42, n_per_side=28, offset_base_s=0.009, offset_end_s=0.024,
        )

    def build_legacy_medium_curly(self) -> None:
        """Legacy 2 — Beard_M_Curly (Medium Curly Beard):
        Voluminous, plush, rounded medium-length curly beard sculpted from broad overlapping
        helical S-wave ringlet clusters + full wavy mustache + feathered wisps. Uses curly PBR atlas!
        """
        S = self.S
        ear = self.ear_ang
        p_chin, _ = self.h.surface(0.0, self.y_chin_bot)

        def y_cheek_top(ath: float) -> float:
            y_lip = self.y_llip_bot - 0.012 * S
            y_mid = self.y_subnasale + 0.26 * S
            y_ear = self.y_subnasale + 0.68 * S
            t1 = _smoothstep(18.0, ear * 0.62, ath)
            t2 = _smoothstep(ear * 0.45, ear, ath)
            return y_lip + (y_mid - y_lip) * (t1 ** 0.95) + (y_ear - y_mid) * (t2 ** 1.05)

        def drop_at(ath: float) -> float:
            u = min(ath / ear, 1.0)
            return (1.24 * (1.0 - 0.48 * (u ** 2.2))) * S

        def curly_cushion_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            ath = abs(th_f)
            ar = math.radians(th_f)
            bump = (
                0.032 * math.sin(ar * 8.0 + ty * 6.5)
                + 0.022 * math.cos(ar * 13.0 - ty * 9.5)
            ) * S * math.sin(math.pi * min(ty * 0.92 + 0.04, 1.0))
            lat = 1.0 - 0.28 * _smoothstep(50.0, ear, ath)
            p2 = p + n_skin * bump
            breadth = 1.0 + 0.16 * math.sin(math.pi * ty * 0.86) - 0.10 * (_smoothstep(0.76, 1.0, ty) ** 1.5)
            p2[0] = float(p2[0]) * breadth
            if ty > 0.30:
                swell = math.sin(math.pi * _smoothstep(0.08, 1.0, ty)) ** 0.80
                z_target = float(p_chin[2]) + (0.24 * swell * lat) * S
                bz = _smoothstep(0.30, 0.82, ty) * (1.0 - 0.42 * _smoothstep(52.0, ear, ath))
                p2[2] = float(p2[2]) * (1.0 - bz) + max(float(p2[2]), z_target) * bz
            return p2

        # 1. Plush opaque curly base cushion (mouth_cutout=False closes the two under-lip notches cleanly!)
        thetas = np.linspace(-ear, ear, 41)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: self.y_chin_bot - drop_at(abs(th)) * 0.96,
            thick_fn=lambda th, ty: (0.06 + 0.23 * math.sin(math.pi * min(ty * 0.88 + 0.04, 1.0))) * S * (1.0 - 0.24 * _smoothstep(52.0, ear, abs(th))),
            ny=11,
            mouth_cutout=False,
            flute_freq=16.0,
            flute_amp=0.04,
            tuck_top=0.40,
            tuck_bot=0.14,
            tuck_sides=0.10,
            u_tiles=3.8,
            v_tiles=0.95,
            pos_mod_fn=curly_cushion_mod,
            u_range=UV_CURL_TIGHT,
        )

        # 2. Layer 1: 16 BROAD, chunky overlapping S-wave curly clusters wrapping cheeks, jaw, and lower beard!
        for li, th in enumerate(np.linspace(-68.0, 68.0, 16)):
            th_f = float(th) + float(self.rng.uniform(-2.0, 2.0))
            ath = abs(th_f)
            yt = y_cheek_top(ath) - float(self.rng.uniform(0.06, 0.22)) * S
            if ath < self.mc_ang * 1.05:
                yt = min(yt, self.y_llip_bot - 0.025 * S)
            drop = drop_at(ath) * float(self.rng.uniform(0.88, 1.06))
            yb = self.y_chin_bot - drop
            lat_fade = 1.0 - 0.28 * _smoothstep(50.0, ear, ath)

            k = 13
            g_pts = np.zeros((k, 3), dtype=np.float32)
            g_nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs: list[str] = []
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                p_sk, n_sk = self.h.surface(th_f * (1.0 - 0.05 * t), max(y_s, self.y_chin_bot - 0.08 * S))
                puff = math.sin(math.pi * min(t * 0.86 + 0.08, 1.0))
                d = (0.045 + (0.20 * lat_fade) * puff) * S
                p = p_sk + n_sk * d
                if y_s < self.y_chin_bot - 0.08 * S:
                    p[1] = y_s
                    u_low = (self.y_chin_bot - y_s) / max(drop, 1e-4)
                    p[0] = float(p[0]) * (1.08 - 0.14 * u_low)
                    p[2] = max(float(p[2]), float(p_chin[2]) + (0.24 * lat_fade * (1.0 - 0.22 * u_low)) * S)
                g_pts[s] = self._chest_clear(p, extra_clear=0.22)
                g_nrms[s] = _norm(n_sk * 0.82 + np.array([0.0, -0.14, 0.42 * lat_fade], dtype=np.float32))
                tip_t = max(0.0, 1.0 - (t ** 2.1))
                ws[s] = max(0.32 * S * (0.78 + 0.28 * math.sin(math.pi * t * 0.85)) * (0.24 + 0.76 * tip_t), 0.060 * S)
                ths[s] = max(0.125 * S * (0.55 + 0.48 * math.sin(math.pi * t * 0.88)) * (0.22 + 0.78 * tip_t), 0.028 * S)
                regs.append("upper" if g_pts[s, 1] >= self.y_mouth_mid else ("jaw" if g_pts[s, 1] >= self.y_chin_bot - 0.10 * S else "hang"))

            self.add_curly_lock(
                g_pts, g_nrms, ws, ths, regs,
                n_turns=float(self.rng.uniform(1.25, 1.80)),
                amp_lat=float(self.rng.uniform(0.062, 0.092)) * S,
                amp_out=float(self.rng.uniform(0.036, 0.056)) * S,
                phase=float(self.rng.uniform(0.0, 2.0 * math.pi)),
                hook_tip=0.40,
                v_repeat=1.15,
                flip_uv_x=(li % 2 == 1),
            )

        # 3. Layer 2: 14 plush lower-hem curly ringlet clusters sculpting a bouncy scalloped curly bottom edge!
        for li, th in enumerate(np.linspace(-58.0, 58.0, 14)):
            th_f = float(th) + float(self.rng.uniform(-2.5, 2.5))
            ath = abs(th_f)
            yt = self.y_chin_front + float(self.rng.uniform(0.02, 0.22)) * S
            if ath > 34.0:
                yt += 0.16 * S * _smoothstep(34.0, 62.0, ath)
            drop = drop_at(ath) * float(self.rng.uniform(0.95, 1.12))
            yb = self.y_chin_bot - drop
            lat_fade = 1.0 - 0.30 * _smoothstep(46.0, ear, ath)

            k = 12
            g_pts = np.zeros((k, 3), dtype=np.float32)
            g_nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs = []
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                p_sk, n_sk = self.h.surface(th_f * (1.0 - 0.06 * t), max(y_s, self.y_chin_bot - 0.06 * S))
                d = (0.14 + 0.14 * math.sin(math.pi * min(t * 0.85 + 0.10, 1.0))) * S * lat_fade
                p = p_sk + n_sk * d
                if y_s < self.y_chin_bot - 0.06 * S:
                    p[1] = y_s
                    p[0] = float(p[0]) * 1.05
                    p[2] = max(float(p[2]), float(p_chin[2]) + (0.28 * lat_fade * (1.0 - 0.20 * t)) * S)
                g_pts[s] = self._chest_clear(p, extra_clear=0.22)
                g_nrms[s] = _norm(n_sk * 0.80 + np.array([0.0, -0.16, 0.46 * lat_fade], dtype=np.float32))
                tip_t = max(0.0, 1.0 - (t ** 2.0))
                ws[s] = max(0.28 * S * (0.80 + 0.24 * math.sin(math.pi * t * 0.85)) * (0.22 + 0.78 * tip_t), 0.052 * S)
                ths[s] = max(0.115 * S * (0.60 + 0.42 * math.sin(math.pi * t * 0.85)) * (0.20 + 0.80 * tip_t), 0.024 * S)
                regs.append("jaw" if g_pts[s, 1] >= self.y_chin_bot - 0.10 * S else "hang")

            self.add_curly_lock(
                g_pts, g_nrms, ws, ths, regs,
                n_turns=float(self.rng.uniform(1.45, 2.05)),
                amp_lat=float(self.rng.uniform(0.072, 0.105)) * S,
                amp_out=float(self.rng.uniform(0.042, 0.064)) * S,
                phase=float(self.rng.uniform(0.0, 2.0 * math.pi)),
                hook_tip=0.48,
                v_repeat=1.20,
                flip_uv_x=(li % 2 == 0),
            )

        # 4. Full, plush, continuous wavy mustache (matching Ref #2!) + wide seamless soul patch
        self._sculpt_continuous_mustache(width_mult=1.14, thick_mult=1.16, droop=0.42, wavy=True, curl_tip=0.075, u_range=UV_SCULPT)
        if not self.is_orc:
            self.sculpt_soul_patch(width_s=0.46, length_s=0.44, thick_s=0.095)

        # 5. Soft curly feathered cheek fade + wavy fringe wisps softening the curly bottom silhouette
        self.add_cheek_feather_border(
            18.0, ear - 2.0, lambda ath: y_cheek_top(ath) + 0.08 * S,
            card_len_s=0.40, n_per_side=28, offset_base_s=0.009, offset_end_s=0.024,
        )
        for ci, th in enumerate(np.linspace(-60.0, 60.0, 11)):
            ath = abs(float(th))
            k = 5
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            regs = []
            y_end = self.y_chin_bot - drop_at(ath) * float(self.rng.uniform(1.00, 1.14))
            y_beg = y_end + 0.72 * S
            p_base, n_base = self.h.surface(float(th) * 0.94, self.y_chin_bot)
            lat_fade = 1.0 - 0.30 * _smoothstep(48.0, ear, ath)
            for s in range(k):
                u = s / (k - 1)
                y_s = y_beg + (y_end - y_beg) * u
                p = np.array(
                    [
                        float(p_base[0]) * (1.06 - 0.08 * u),
                        y_s,
                        float(p_base[2]) + (0.34 * lat_fade * (1.0 - 0.18 * u)) * S,
                    ],
                    dtype=np.float32,
                )
                pts[s] = self._chest_clear(p, extra_clear=0.24)
                nrms[s] = _norm(n_base * 0.80 + np.array([0.0, -0.16, 0.42], dtype=np.float32))
                ws[s] = 0.40 * S * (1.0 - 0.18 * u)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.10 * S else "hang")
            self.add_fringe_card(pts, nrms, ws, "lock" if ci % 2 == 0 else "tip", regs, camber=0.18, flip_u=(ci % 2 == 1))

    def build_legacy_short_curly(self) -> None:
        """Legacy 3 — Beard_S_Curly (Short Curly Beard):
        Close-cropped dense tight curly/tufted beard covering cheeks naturally with a soft
        feathered cheek fade, hugging jaw and chin cleanly (ZERO orc under-chin shelf!),
        proportional continuous curled mustache on human-m, crystal-clear lower tusks on orc-m!
        """
        S = self.S
        ear = self.ear_ang

        def y_cheek_top(ath: float) -> float:
            if self.is_orc:
                t_out = _smoothstep(24.0, ear - 4.0, ath)
                y_low = self.y_llip_bot - 0.068 * S
                y_high = self.y_subnasale + 0.62 * S
                return y_low + (y_high - y_low) * (t_out ** 1.05)
            # Natural smooth cheek diagonal (no concave scoop, no pointy ear-front triangle spike!)
            y_lip = self.y_llip_bot - 0.014 * S
            y_corner = self.mc_y + 0.06 * S
            y_cheek = self.y_subnasale + 0.28 * S
            y_temple = self.y_subnasale + 0.66 * S
            t_mc = _smoothstep(self.mc_ang * 0.72, self.mc_ang * 1.25, ath)
            t_ck = _smoothstep(self.mc_ang * 1.00, ear * 0.74, ath)
            t_tp = _smoothstep(ear * 0.58, ear, ath)
            return y_lip + (y_corner - y_lip) * t_mc + (y_cheek - y_corner) * (t_ck ** 0.90) + (y_temple - y_cheek) * (t_tp ** 1.15)

        def y_bot(ath: float) -> float:
            jaw_lift = 0.24 * S * (_smoothstep(ear - 16.0, ear, ath) ** 1.40)
            drop = (0.24 * (1.0 - 0.60 * _smoothstep(24.0, ear, ath))) * S
            return self.y_chin_bot - drop + jaw_lift

        def tight_curl_mod(th_f: float, ty: float, y: float, p: np.ndarray, p_skin: np.ndarray, n_skin: np.ndarray) -> np.ndarray:
            ar = math.radians(th_f)
            env = math.sin(math.pi * min(ty * 0.90 + 0.05, 1.0))
            bump = (
                0.015 * math.sin(ar * 18.0 + ty * 11.0)
                + 0.011 * math.cos(ar * 27.0 - ty * 16.0)
            ) * S * env
            return p + n_skin * bump

        # 1. Close-cropped dense tight-curl cushion (mouth_cutout=False -> smooth continuous lip contour!)
        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: y_bot(abs(th)),
            thick_fn=lambda th, ty: (
                (0.018 + 0.044 * math.sin(math.pi * min(ty * 0.88 + 0.04, 1.0)))
                * (1.0 + 0.24 * _smoothstep(38.0, 0.0, abs(th)))
                * (1.0 - 0.24 * _smoothstep(ear - 16.0, ear, abs(th)))
            ) * S,
            ny=11,
            mouth_cutout=False,
            flute_freq=24.0,
            flute_amp=0.03,
            tuck_top=0.44,
            tuck_bot=0.22,
            tuck_sides=0.06,
            u_tiles=4.6,
            v_tiles=0.78,
            pos_mod_fn=tight_curl_mod,
            under_jaw_tuck=True,
            u_range=UV_CURL_TIGHT,
            chest_clear=False,
        )

        # 2. Dense 2-row shingle of 36 tight, compact 3D curly tuft coils hugging the beard contour
        rows = [
            (19, ear - 6.0, 0.16, 0.26, 0.40, 0.034, 0.145, True),
            (17, ear - 10.0, 0.50, 0.24, 0.36, 0.040, 0.150, False),
        ]
        for r_idx, (n_tufts, ang_max, y_f0, l_lo, l_hi, th_s, w_s, t_tuck) in enumerate(rows):
            for li, th in enumerate(np.linspace(-ang_max, ang_max, n_tufts)):
                th_f = float(th) + float(self.rng.uniform(-1.8, 1.8))
                ath = abs(th_f)
                yt_all = y_cheek_top(ath)
                yb_all = y_bot(ath)
                y0 = yt_all + (yb_all - yt_all) * y_f0
                if self.is_orc and ath < 27.0:
                    y0 = min(y0, self.y_llip_bot - 0.08 * S)
                elif ath < self.mc_ang * 1.05:
                    y0 = min(y0, self.y_llip_bot - 0.025 * S)
                L = float(self.rng.uniform(l_lo, l_hi)) * S
                y1 = max(y0 - L, yb_all - 0.03 * S)
                if y0 - y1 < 0.12 * S:
                    y1 = y0 - 0.14 * S

                k = 8
                g_pts = np.zeros((k, 3), dtype=np.float32)
                g_nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                for s in range(k):
                    t = s / (k - 1)
                    y_s = y0 + (y1 - y0) * t
                    p_sk, n_sk = self.h.surface(th_f, max(y_s, self.y_chin_bot - 0.04 * S))
                    d = (0.020 + (0.036 + 0.012 * r_idx) * math.sin(math.pi * min(t * 0.90 + 0.05, 1.0))) * S
                    p = p_sk + n_sk * d
                    if y_s < self.y_chin_bot - 0.04 * S:
                        p[1] = y_s
                        p[2] = float(p[2]) - 0.028 * S * _smoothstep(0.60, 1.0, t)
                    g_pts[s] = p
                    g_nrms[s] = _norm(n_sk * 0.90 + np.array([0.0, -0.10, 0.20], dtype=np.float32))
                    ws[s] = max(w_s * S * (0.78 + 0.28 * math.sin(math.pi * t * 0.85)) * (1.0 - 0.44 * (t ** 2.0)), 0.042 * S)
                    ths[s] = max(th_s * S * (0.52 + 0.52 * math.sin(math.pi * t * 0.88)) * (1.0 - 0.48 * (t ** 1.9)), 0.015 * S)
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang"))

                self.add_curly_lock(
                    g_pts, g_nrms, ws, ths, regs,
                    n_turns=float(self.rng.uniform(1.05, 1.50)),
                    amp_lat=float(self.rng.uniform(0.032, 0.046)) * S,
                    amp_out=float(self.rng.uniform(0.016, 0.026)) * S,
                    phase=float(self.rng.uniform(0.0, 2.0 * math.pi)),
                    hook_tip=0.20,
                    u_sub=UV_SCULPT,
                    v_repeat=0.68,
                    flip_uv_x=((li + r_idx) % 2 == 1),
                    tip_tuck=t_tuck,
                    chest_clear=False,
                )

        # 3. Proportional, continuous short curled mustache & soul patch (non-orc only!)
        self._sculpt_continuous_mustache(width_mult=1.06, thick_mult=0.82, droop=0.22, wavy=True, curl_tip=0.040, u_range=UV_CURL_TIGHT)
        if not self.is_orc:
            self.sculpt_soul_patch(width_s=0.36, length_s=0.36, thick_s=0.046)

        # 4. Wide soft curly feathered cheek transition strictly outside cheek skin chord!
        start_a = 26.0 if self.is_orc else self.mc_ang * 1.05
        self.add_cheek_feather_border(
            start_a, ear - 2.0, lambda ath: y_cheek_top(ath) + 0.095 * S,
            card_len_s=0.38, n_per_side=30, offset_base_s=0.009, offset_end_s=0.022,
        )

    def build_legacy_short_full(self) -> None:
        """Legacy 4 — Beard_S_Full (Short Full Rugged Beard):
        Classic hearty seasoned-ranger short full beard covering cheeks organically with a soft
        feathered cheek/neck fade, hugging jaw and chin with rich layered directional locks and
        proportional continuous mustache. Clears orc-m lower tusks cleanly with zero under-chin shelf!
        """
        S = self.S
        ear = self.ear_ang

        def y_cheek_top(ath: float) -> float:
            if self.is_orc:
                t_out = _smoothstep(24.0, ear - 4.0, ath)
                y_low = self.y_llip_bot - 0.068 * S
                y_high = self.y_subnasale + 0.64 * S
                return y_low + (y_high - y_low) * (t_out ** 1.05)
            # Natural smooth ranger cheek diagonal (matching Ref #4!)
            y_lip = self.y_llip_bot - 0.014 * S
            y_corner = self.mc_y + 0.06 * S
            y_cheek = self.y_subnasale + 0.28 * S
            y_temple = self.y_subnasale + 0.68 * S
            t_mc = _smoothstep(self.mc_ang * 0.72, self.mc_ang * 1.25, ath)
            t_ck = _smoothstep(self.mc_ang * 1.00, ear * 0.74, ath)
            t_tp = _smoothstep(ear * 0.58, ear, ath)
            return y_lip + (y_corner - y_lip) * t_mc + (y_cheek - y_corner) * (t_ck ** 0.90) + (y_temple - y_cheek) * (t_tp ** 1.15)

        def y_bot(ath: float) -> float:
            jaw_lift = 0.24 * S * (_smoothstep(ear - 16.0, ear, ath) ** 1.40)
            drop = (0.26 * (1.0 - 0.62 * _smoothstep(24.0, ear, ath))) * S
            return self.y_chin_bot - drop + jaw_lift

        # 1. Hearty full sculpted base cushion (mouth_cutout=False & chest_clear=False!)
        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=lambda th: y_cheek_top(abs(th)),
            y_bot_fn=lambda th: y_bot(abs(th)),
            thick_fn=lambda th, ty: (
                (0.018 + 0.042 * math.sin(math.pi * min(ty * 0.88 + 0.04, 1.0)))
                * (1.0 + 0.34 * _smoothstep(36.0, 0.0, abs(th)))
                * (1.0 - 0.22 * _smoothstep(ear - 16.0, ear, abs(th)))
            ) * S,
            ny=11,
            mouth_cutout=False,
            flute_freq=26.0,
            flute_amp=0.028,
            tuck_top=0.44,
            tuck_bot=0.24,
            tuck_sides=0.05,
            u_tiles=4.8,
            v_tiles=0.84,
            under_jaw_tuck=True,
            chest_clear=False,
        )

        # 2. 28 layered rugged directional locks breaking up cheeks, jaw, and chin into crisp real 3D hair!
        lock_rows = [
            (17, ear - 6.0, 0.14, 0.02, 0.185, 0.030, 0.034),
            (11, 46.0, 0.44, 0.06, 0.195, 0.038, 0.046),
        ]
        for r_idx, (n_locks, ang_max, y_f0, drop_ex, w_s, th_s, d_off) in enumerate(lock_rows):
            for li, th in enumerate(np.linspace(-ang_max, ang_max, n_locks)):
                th_f = float(th) + float(self.rng.uniform(-1.8, 1.8))
                ath = abs(th_f)
                yt_all = y_cheek_top(ath)
                yb_all = y_bot(ath)
                y0 = yt_all + (yb_all - yt_all) * y_f0
                if self.is_orc and ath < 27.0:
                    y0 = min(y0, self.y_llip_bot - 0.08 * S)
                elif ath < self.mc_ang * 1.05:
                    y0 = min(y0, self.y_llip_bot - 0.025 * S)
                y1 = yb_all - float(self.rng.uniform(0.0, drop_ex)) * S
                if y0 - y1 < 0.14 * S:
                    y1 = y0 - 0.16 * S

                k = 7
                pts = np.zeros((k, 3), dtype=np.float32)
                nrms = np.zeros((k, 3), dtype=np.float32)
                ws = np.zeros(k, dtype=np.float32)
                ths = np.zeros(k, dtype=np.float32)
                regs: list[str] = []
                sweep_a = (-1.0 if th_f >= 0.0 else 1.0) * float(self.rng.uniform(2.0, 5.5)) * _smoothstep(12.0, 55.0, ath)
                w_var = float(self.rng.uniform(0.86, 1.18))
                for s in range(k):
                    t = s / (k - 1)
                    y_s = y0 + (y1 - y0) * t
                    th_s_cur = th_f + sweep_a * (t ** 1.15)
                    p_sk, n_sk = self.h.surface(th_s_cur, max(y_s, self.y_chin_bot - 0.04 * S))
                    chin_boost = 1.0 + 0.34 * _smoothstep(34.0, 0.0, ath)
                    d = (0.015 + d_off * chin_boost * math.sin(math.pi * min(t * 0.90 + 0.05, 1.0))) * S
                    p = p_sk + n_sk * d
                    if y_s < self.y_chin_bot - 0.04 * S:
                        p[1] = y_s
                        p[2] = float(p[2]) - 0.032 * S * _smoothstep(0.60, 1.0, t)
                    pts[s] = p
                    nrms[s] = _norm(n_sk * 0.88 + np.array([0.0, -0.14, 0.22], dtype=np.float32))
                    tip_t = max(0.0, 1.0 - (t ** 1.85))
                    ws[s] = max(w_s * w_var * S * (0.72 + 0.32 * math.sin(math.pi * t * 0.85)) * (0.18 + 0.82 * tip_t), 0.026 * S)
                    ths[s] = max(th_s * S * (0.48 + 0.54 * math.sin(math.pi * t * 0.88)) * (0.18 + 0.82 * tip_t), 0.010 * S)
                    regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang"))
                self.add_sculpted_lock(
                    pts, nrms, ws, ths, regs, v_repeat=0.72, flip_uv_x=((li + r_idx) % 2 == 1),
                    root_tuck=True, tip_tuck=True, back_close=False, normal_side_tilt=0.34,
                )

        # 3. Proportional, continuous ranger mustache & soul patch (non-orc only; orc tusks stay 100% clear!)
        self._sculpt_continuous_mustache(width_mult=1.06, thick_mult=0.84, droop=0.24, wavy=False)
        if not self.is_orc:
            self.sculpt_soul_patch(width_s=0.36, length_s=0.38, thick_s=0.044)

        # 4. Wide soft feathered cheek fade strictly outside cheek skin + subtle chin/jaw underside wisps
        start_a = 26.0 if self.is_orc else self.mc_ang * 1.05
        self.add_cheek_feather_border(
            start_a, ear - 2.0, lambda ath: y_cheek_top(ath) + 0.095 * S,
            card_len_s=0.38, n_per_side=30, offset_base_s=0.009, offset_end_s=0.022,
        )
        for ci, th in enumerate(np.linspace(-52.0, 52.0, 9)):
            ath = abs(float(th))
            k = 4
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            regs = []
            y_end = y_bot(ath) - 0.06 * S
            y_beg = y_end + 0.30 * S
            for s in range(k):
                u = s / (k - 1)
                y_s = y_beg + (y_end - y_beg) * u
                p_sk, n_sk = self.h.surface(float(th), max(y_s, self.y_chin_bot - 0.04 * S))
                p = p_sk + n_sk * ((0.036 * (1.0 - 0.45 * u)) * S)
                if y_s < self.y_chin_bot - 0.04 * S:
                    p[1] = y_s
                    p[2] = float(p[2]) - 0.025 * S * u
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.86 + np.array([0.0, -0.22, 0.22], dtype=np.float32))
                ws[s] = 0.24 * S * (1.0 - 0.22 * u)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
            self.add_fringe_card(pts, nrms, ws, "lock", regs, camber=0.12, flip_u=(ci % 2 == 1))

    def build_legacy_short_uneven(self) -> None:
        """Legacy 5 — Beard_S_Uneven (Short Uneven Scruffy Orc Beard):
        Feral, asymmetric, jagged chin/jaw tufts growing organically from a ragged, uneven
        lower-jaw & shaggy sideburn hairline (ZERO floating cheek stripes, ZERO under-chin shelf!),
        framing orc-m's lower tusks cleanly just like reference #5!
        """
        S = self.S
        ear = self.ear_ang

        # Organic ragged asymmetric upper jawline contour: stays cleanly below tusks, climbs raggedly to sideburns!
        def y_uneven_top(th: float) -> float:
            ath = abs(th)
            asym = (
                0.080 * math.sin(math.radians(th * 3.4 + 32.0))
                + 0.050 * math.cos(math.radians(th * 7.1 - 20.0))
            ) * _smoothstep(24.0, 42.0, ath)
            if ath < 25.0:
                return self.y_chin_front + 0.06 * S
            jaw_rise = _smoothstep(25.0, ear - 6.0, ath)
            sb_rise = _smoothstep(ear - 24.0, ear - 4.0, ath)
            y_base = self.y_chin_front + 0.06 * S
            y_mid = self.y_subnasale + 0.02 * S   # low rugged jaw scruff exposing scarred upper cheeks!
            y_sb = self.y_subnasale + 0.44 * S    # natural shaggy sideburn (no thin ear-front spike!)
            return y_base + (y_mid - y_base) * (jaw_rise ** 1.05) + (y_sb - y_mid) * (sb_rise ** 1.25) + asym * S

        def y_uneven_bot(th: float) -> float:
            ath = abs(th)
            jag = 0.06 * math.sin(math.radians(th * 4.8 + 40.0))
            chin_drop = (0.18 + 0.14 * _smoothstep(34.0, 0.0, ath)) * S
            jaw_lift = 0.28 * S * (_smoothstep(ear - 18.0, ear, ath) ** 1.3)
            return self.y_chin_bot - chin_drop + jaw_lift + jag * S

        # 1. Continuous ragged jaw/chin/sideburn under-cushion (mouth_cutout=False & chest_clear=False!)
        thetas = np.linspace(-ear, ear, 57)
        self.add_contoured_cushion(
            thetas,
            y_top_fn=y_uneven_top,
            y_bot_fn=y_uneven_bot,
            thick_fn=lambda th, ty: (
                (0.014 + 0.028 * math.sin(math.pi * min(ty * 0.90 + 0.05, 1.0)))
                * (0.76 + 0.36 * (0.5 + 0.5 * math.sin(math.radians(th * 4.5 + 19.0))))
                * (1.0 - 0.24 * _smoothstep(ear - 14.0, ear, abs(th)))
            ) * S,
            ny=10,
            mouth_cutout=False,
            flute_freq=22.0,
            flute_amp=0.045,
            tuck_top=0.44,
            tuck_bot=0.22,
            tuck_sides=0.06,
            u_tiles=4.6,
            v_tiles=0.72,
            under_jaw_tuck=True,
            chest_clear=False,
        )

        # 2. 24 asymmetric jagged spiky/shaggy tufts rooted directly along the jaw, chin, & shaggy sideburns!
        jagged_specs = [
            (-68.0, 0.04, 0.15, 0.032, -0.03, 0.025),
            (-60.0, 0.16, 0.16, 0.038, -0.05, 0.035),
            (-52.0, 0.24, 0.16, 0.044, -0.06, 0.042),
            (-44.0, 0.15, 0.14, 0.036, -0.02, 0.038),
            (-36.0, 0.30, 0.17, 0.048, -0.05, 0.050),
            (-28.0, 0.20, 0.14, 0.040, -0.02, 0.048),
            (-20.0, 0.38, 0.18, 0.054, -0.04, 0.064),
            (-12.0, 0.28, 0.15, 0.046, -0.02, 0.060),
            (-5.0, 0.48, 0.20, 0.062, -0.02, 0.074),
            (3.0, 0.34, 0.17, 0.052, 0.01, 0.068),
            (10.5, 0.52, 0.21, 0.064, 0.03, 0.074),
            (19.0, 0.26, 0.15, 0.044, 0.02, 0.058),
            (27.0, 0.40, 0.18, 0.054, 0.05, 0.060),
            (35.5, 0.18, 0.14, 0.038, 0.03, 0.045),
            (44.0, 0.32, 0.17, 0.048, 0.06, 0.050),
            (53.0, 0.20, 0.15, 0.040, 0.05, 0.038),
            (62.0, 0.22, 0.16, 0.040, 0.06, 0.034),
            (69.0, 0.06, 0.14, 0.030, 0.03, 0.024),
            (-32.0, 0.28, 0.15, 0.044, -0.04, 0.052),
            (-15.5, 0.36, 0.16, 0.050, -0.03, 0.070),
            (-0.5, 0.44, 0.18, 0.056, 0.01, 0.078),
            (14.5, 0.38, 0.16, 0.050, 0.04, 0.070),
            (39.0, 0.28, 0.15, 0.044, 0.05, 0.048),
            (-48.0, 0.26, 0.15, 0.042, -0.05, 0.044),
        ]
        for li, (th_f, drop_s, w_s, th_s, sp_x, fwd_s) in enumerate(jagged_specs):
            ath = abs(th_f)
            yt = y_uneven_top(th_f) - float(self.rng.uniform(0.01, 0.08)) * S
            if ath < 26.0:
                yt = min(yt, self.y_chin_front + 0.05 * S)
            yb = self.y_chin_bot - drop_s * S + 0.26 * S * (_smoothstep(48.0, ear, ath) ** 1.35)

            k = 8
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            ths = np.zeros(k, dtype=np.float32)
            regs: list[str] = []
            for s in range(k):
                t = s / (k - 1)
                y_s = yt + (yb - yt) * t
                p_sk, n_sk = self.h.surface(th_f, max(y_s, self.y_chin_bot - 0.04 * S))
                d = (0.012 + fwd_s * math.sin(math.pi * min(t * 0.86 + 0.08, 1.0))) * S
                p = p_sk + n_sk * d + np.array([sp_x * S * (t ** 1.45), 0.0, 0.0], dtype=np.float32)
                if y_s < self.y_chin_bot - 0.04 * S:
                    p[1] = y_s
                    p[2] = float(p[2]) - 0.022 * S * _smoothstep(0.55, 1.0, t)
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.88 + np.array([sp_x * 1.4, -0.20, 0.24], dtype=np.float32))
                tip_t = max(0.0, 1.0 - (t ** 1.45))
                ws[s] = max(w_s * S * (0.72 + 0.34 * math.sin(math.pi * t * 0.78)) * (0.08 + 0.92 * tip_t), 0.016 * S)
                ths[s] = max(th_s * S * (0.48 + 0.54 * math.sin(math.pi * t * 0.82)) * (0.10 + 0.90 * tip_t), 0.008 * S)
                regs.append("upper" if y_s >= self.y_mouth_mid else ("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang"))
            self.add_sculpted_lock(
                pts, nrms, ws, ths, regs, v_repeat=0.72, flip_uv_x=(li % 2 == 1),
                root_tuck=True, tip_tuck=False, back_close=True, normal_side_tilt=0.44,
            )

        # 3. Asymmetric scraggly wispy fringe cards along the jagged chin/jaw tips
        card_specs = [
            (-54.0, 0.28), (-39.0, 0.36), (-23.0, 0.44), (-8.0, 0.54),
            (6.0, 0.58), (21.0, 0.44), (37.0, 0.38), (52.0, 0.28),
            (-15.0, 0.42), (13.0, 0.50),
        ]
        for ci, (th_f, drop_s) in enumerate(card_specs):
            ath = abs(th_f)
            k = 4
            pts = np.zeros((k, 3), dtype=np.float32)
            nrms = np.zeros((k, 3), dtype=np.float32)
            ws = np.zeros(k, dtype=np.float32)
            regs = []
            y_end = self.y_chin_bot - drop_s * S + 0.22 * S * (_smoothstep(46.0, ear, ath) ** 1.4)
            y_beg = y_end + float(self.rng.uniform(0.36, 0.52)) * S
            splay = (0.045 if th_f >= 0 else -0.045) * S * (0.5 + 0.5 * (ci % 2))
            for s in range(k):
                u = s / (k - 1)
                y_s = y_beg + (y_end - y_beg) * u
                p_sk, n_sk = self.h.surface(th_f, max(y_s, self.y_chin_bot - 0.04 * S))
                p = p_sk + n_sk * ((0.046 * (1.0 - 0.25 * u)) * S) + np.array([splay * (u ** 1.4), 0.0, 0.0], dtype=np.float32)
                if y_s < self.y_chin_bot - 0.04 * S:
                    p[1] = y_s
                    p[2] = float(p[2]) - 0.020 * S * u
                pts[s] = p
                nrms[s] = _norm(n_sk * 0.86 + np.array([0.0, -0.22, 0.26], dtype=np.float32))
                ws[s] = float(self.rng.uniform(0.18, 0.26)) * S * (1.0 - 0.30 * u)
                regs.append("jaw" if y_s >= self.y_chin_bot - 0.08 * S else "hang")
            self.add_fringe_card(pts, nrms, ws, "tip" if (ci % 2 == 0) else "lock", regs, camber=0.14, flip_u=(ci % 2 == 1))

        # 4. Wide ragged feathered cheek border melting the uneven jaw/sideburn hairline organically into green skin!
        self.add_cheek_feather_border(
            26.0, ear - 2.0, lambda ath: y_uneven_top(ath) + 0.090 * S,
            card_len_s=0.34, n_per_side=28, offset_base_s=0.009, offset_end_s=0.022,
        )


STYLE_BUILDERS = {
    "Beard_Dwarf_TwinBraids": BeardBuilder.build_dwarf_twin_braids,
    "Beard_Dwarf_RoyalRinged": BeardBuilder.build_dwarf_royal_ringed,
    "Beard_Dwarf_Forked": BeardBuilder.build_dwarf_forked,
    "Beard_Dwarf_FullSculpted": BeardBuilder.build_dwarf_full_sculpted,
    "Beard_Noble_VanDyke": BeardBuilder.build_noble_van_dyke,
    "Beard_Noble_RoyalPointed": BeardBuilder.build_noble_royal_pointed,
    "Beard_Noble_Imperial": BeardBuilder.build_noble_imperial,
    "Beard_Noble_Tailored": BeardBuilder.build_noble_tailored,
    "Beard_Classic_MuttonChops": BeardBuilder.build_classic_mutton_chops,
    "Beard_Classic_Chinstrap": BeardBuilder.build_classic_chinstrap,
    # 5 overhauled legacy wild / curly / rugged styles
    "Beard_L_Full": BeardBuilder.build_legacy_long_full,
    "Beard_M_Curly": BeardBuilder.build_legacy_medium_curly,
    "Beard_S_Curly": BeardBuilder.build_legacy_short_curly,
    "Beard_S_Full": BeardBuilder.build_legacy_short_full,
    "Beard_S_Uneven": BeardBuilder.build_legacy_short_uneven,
}

STYLE_ATLAS_VARIANT = {
    s["id"]: s.get("atlas", "default")
    for s in (STYLE_CATALOG + LEGACY_STYLE_CATALOG)
}


def generate_one(style_id: str, head: BaseHead, out_path: Path, pngs: dict[str, bytes]) -> dict:
    seed = sum((i + 1) * ord(ch) for i, ch in enumerate(f"{style_id}:{head.people}")) % (2**31)
    builder = BeardBuilder(head, seed=seed)
    STYLE_BUILDERS[style_id](builder)
    return write_beard_glb(out_path, builder.primitives(), head, pngs)


def update_look_jsons(peoples_root: Path) -> None:
    """Add the 10 new beard entries with labels to each eligible base's look.json,
    strictly preserving all existing legacy Beard_* entries and order.
    """
    by_people: dict[str, list[dict]] = {}
    for s in STYLE_CATALOG:
        for p in s["peoples"]:
            by_people.setdefault(p, []).append(s)

    for people, styles in sorted(by_people.items()):
        lp = peoples_root / people / "look.json"
        data = json.loads(lp.read_text())
        hair_list: list[dict] = data.get("hair", [])
        existing_ids = {h["id"]: i for i, h in enumerate(hair_list)}
        for s in styles:
            entry = {
                "id": s["id"],
                "kind": "beard",
                "file": f"hair/{s['id']}.glb",
                "label": s["label"],
            }
            if s["id"] in existing_ids:
                hair_list[existing_ids[s["id"]]] = entry
            else:
                hair_list.append(entry)
        data["hair"] = hair_list
        mats = data.setdefault("materials", {})
        hmats = mats.setdefault("hair", ["hair", "eyebrows"])
        if "beard" not in hmats:
            hmats.append("beard")
        lp.write_text(json.dumps(data, indent=1) + "\n")


def main() -> None:
    ap = argparse.ArgumentParser(description="Generate Solvane's sculpted Dwarven/Aristocratic/Classic & legacy PBR beard GLBs.")
    ap.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[2])
    ap.add_argument("--out", type=Path, default=None, help="Optional alternate root dir instead of assets/metahuman/peoples")
    ap.add_argument("--set", choices=["new", "legacy", "all"], default="new", help="Which catalog set to generate (default: new)")
    ap.add_argument("--people", nargs="*", default=None, help="Filter to specific people(s), e.g. dwarf-m human-m")
    ap.add_argument("--style", nargs="*", default=None, help="Filter to specific style ID(s)")
    ap.add_argument("--update-look", action="store_true", help="Also update each eligible base's look.json (new styles only)")
    args = ap.parse_args()

    peoples_root = args.repo / "assets" / "metahuman" / "peoples"
    faces_json = args.repo / "data" / "looks" / "faces.json"
    out_root = args.out if args.out is not None else peoples_root

    wanted_people = set(args.people) if args.people else None
    wanted_styles = set(args.style) if args.style else None

    if wanted_styles:
        catalog = STYLE_CATALOG + LEGACY_STYLE_CATALOG
    elif args.set == "legacy":
        catalog = LEGACY_STYLE_CATALOG
    elif args.set == "all":
        catalog = STYLE_CATALOG + LEGACY_STYLE_CATALOG
    else:
        catalog = STYLE_CATALOG

    jobs_by_people: dict[str, list[str]] = {}
    needed_variants: set[str] = set()
    for s in catalog:
        if wanted_styles and s["id"] not in wanted_styles:
            continue
        for p in s["peoples"]:
            if wanted_people and p not in wanted_people:
                continue
            jobs_by_people.setdefault(p, []).append(s["id"])
            needed_variants.add(STYLE_ATLAS_VARIANT.get(s["id"], "default"))

    png_by_variant: dict[str, dict[str, bytes]] = {}
    for var in sorted(needed_variants):
        png_by_variant[var] = get_embedded_pngs(variant=var)
        print(
            f"Built deterministic <=512x512 PBR PNG payloads [{var}]: "
            + ", ".join(f"{k}={len(v)//1024}KB" for k, v in png_by_variant[var].items())
        )

    total_files = 0
    total_bytes = 0
    for people, style_ids in sorted(jobs_by_people.items()):
        head = load_base_head(peoples_root / people, faces_json)
        print(f"=== {people} (scale S={head.scale*1000:.1f} mm, morphs={len(head.morph_names)}) ===")
        for sid in style_ids:
            out_path = out_root / people / "hair" / f"{sid}.glb"
            var = STYLE_ATLAS_VARIANT.get(sid, "default")
            info = generate_one(sid, head, out_path, png_by_variant[var])
            total_files += 1
            total_bytes += info["bytes"]
            print(
                f"  {sid:26s} -> {info['bytes']/1024:6.1f} KB | {info['tris']:5d} tris | "
                f"{info['verts']:5d} verts | mats={info['materials']} | atlas={var}"
            )

    print(f"\nGenerated {total_files} beard GLBs ({total_bytes / (1024 * 1024):.2f} MB total).")
    if args.update_look and args.out is None:
        update_look_jsons(peoples_root)
        print("Updated look.json files for all eligible peoples (legacy beards preserved).")


if __name__ == "__main__":
    main()

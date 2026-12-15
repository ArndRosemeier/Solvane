#!/usr/bin/env python3
"""Deterministic native 512x512 PBR beard atlas & 256x256 dwarven clasp atlas generator.

Pure numpy + stdlib (no Pillow required). Generates:
  - beard_albedo.png (512x512 RGBA, sRGB): neutral light hair strands (mean ~0.78)
    so Solvane's per-people baseColorFactor + hair-dye tint works identically to head hair.
      * u in [0.000, 0.125]: Feathered cheek / sideburn skin-transition fringe card (BLEND)
      * u in [0.125, 0.250]: Multi-tip sculpted lock fringe card (BLEND)
      * u in [0.250, 0.375]: Sweeping pointed mustache & goatee tip lock card (BLEND)
      * u in [0.375, 0.500]: Flared braid tassel card (BLEND)
      * u in [0.500, 0.750]: Sculpted multi-strand hair locks (OPAQUE, tileable in U & V)
      * u in [0.750, 1.000]: Woven 3-strand herringbone braid (OPAQUE, tileable in V)
  - beard_normal.png (512x512 RGB, linear tangent-space normal map)
  - beard_orm.png    (512x512 RGB, linear: R=AO, G=Roughness, B=Metallic=0)
  - clasp_albedo.png (256x256 RGB, sRGB: aged hammered dwarven bronze with recessed runes)
  - clasp_normal.png (256x256 RGB, linear tangent-space normal map)
  - clasp_orm.png    (256x256 RGB, linear: R=AO, G=Roughness, B=Metallic)
"""

from __future__ import annotations

import os
import struct
import zlib
from pathlib import Path
import numpy as np


def _encode_png_filtered(arr: np.ndarray) -> bytes:
    """Encode HxWx{3,4} uint8 array (RGB or RGBA only) to compact PNG using adaptive row filters.

    Engine's glTF loader only accepts 3-channel RGB (PNG color_type=2 -> R8G8B8)
    and 4-channel RGBA (PNG color_type=6 -> R8G8B8A8); never emit L (0), P (3),
    or LA/GA (4 / R8G8).
    """
    assert arr.dtype == np.uint8 and arr.ndim == 3 and arr.shape[2] in (3, 4), (
        f"PNG input must be HxWx3 (RGB) or HxWx4 (RGBA) uint8, got {arr.shape} {arr.dtype}"
    )
    h, w, c = arr.shape
    color_type = {3: 2, 4: 6}[c]  # 2=RGB (R8G8B8), 6=RGBA (R8G8B8A8)
    rows = arr.reshape(h, w * c)
    up = np.empty_like(rows)
    up[0] = rows[0]
    up[1:] = (rows[1:].astype(np.int16) - rows[:-1].astype(np.int16)) & 0xFF
    raw_up = np.concatenate([np.full((h, 1), 2, dtype=np.uint8), up], axis=1).tobytes()
    comp_up = zlib.compress(raw_up, level=9)

    sub = np.empty_like(rows)
    sub[:, :c] = rows[:, :c]
    sub[:, c:] = (rows[:, c:].astype(np.int16) - rows[:, :-c].astype(np.int16)) & 0xFF
    raw_sub = np.concatenate([np.full((h, 1), 1, dtype=np.uint8), sub], axis=1).tobytes()
    comp_sub = zlib.compress(raw_sub, level=9)

    compressed = comp_up if len(comp_up) <= len(comp_sub) else comp_sub

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, color_type, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", compressed)
        + chunk(b"IEND", b"")
    )
    assert png[25] in (2, 6), f"unexpected PNG IHDR color_type={png[25]}"
    return png


def write_png(path: Path | str, arr: np.ndarray) -> None:
    """Write an HxWx{3,4} uint8 array to compact RGB/RGBA PNG (stdlib zlib)."""
    Path(path).write_bytes(_encode_png_filtered(arr))


def png_bytes(arr: np.ndarray) -> bytes:
    """Encode an HxWx{3,4} uint8 array to compact RGB/RGBA PNG bytes in memory."""
    return _encode_png_filtered(arr)


def get_embedded_pngs(variant: str = "default") -> dict[str, bytes]:
    """Build deterministic compact PBR PNG byte payloads (<= 512x512, RGB/RGBA only) for GLB embedding.

    variant='default': standard sculpted hair lock + herringbone braid atlas (all 10 new styles & non-curly legacy styles).
    variant='curly':   wavy/ringlet S-curl + tight coiled-tuft atlas for Beard_M_Curly and Beard_S_Curly.
    """
    if variant == "curly":
        b_alb, b_nrm, b_orm = build_curly_beard_atlas(512)
    elif variant == "default":
        b_alb, b_nrm, b_orm = build_beard_atlas(512)
    else:
        raise ValueError(f"Unknown beard atlas variant: {variant}")
    c_alb, c_nrm, c_orm = build_clasp_atlas(256)
    # 512x512 RGBA PNG (color_type=6 -> glTF R8G8B8A8); preserve alpha exactly, tidy 1-LSB on RGB.
    b_alb_rgba = b_alb.copy()
    b_alb_rgba[:, :, :3] &= 0xFE
    # Smooth ORM downsampled cleanly to 256x256 RGB; 512x512 normal with 1-LSB tidy rounding.
    b_orm_256 = b_orm.reshape(256, 2, 256, 2, 3).mean(axis=(1, 3)).astype(np.uint8)
    c_orm_128 = c_orm.reshape(128, 2, 128, 2, 3).mean(axis=(1, 3)).astype(np.uint8)
    payloads = {
        "beard_albedo": png_bytes(b_alb_rgba),
        "beard_normal": png_bytes(b_nrm & 0xFE),
        "beard_orm": png_bytes(b_orm_256),
        "clasp_albedo": png_bytes(c_alb & 0xFE),
        "clasp_normal": png_bytes(c_nrm & 0xFE),
        "clasp_orm": png_bytes(c_orm_128),
    }
    for name, data in payloads.items():
        assert data[:8] == b"\x89PNG\r\n\x1a\n" and data[12:16] == b"IHDR", f"{name}: bad PNG"
        w, h = struct.unpack(">II", data[16:24])
        color_type = data[25]
        assert w <= 512 and h <= 512, f"{name}: {w}x{h} exceeds 512x512"
        assert color_type in (2, 6), f"{name}: unsupported PNG color_type={color_type}"
    assert payloads["beard_albedo"][25] == 6, "beard_albedo must be RGBA (color_type=6)"
    return payloads


def smoothstep(a: float | np.ndarray, b: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - a) / np.maximum(b - a, 1e-6), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def value_noise_2d(
    x: np.ndarray, y: np.ndarray, period_x: int, period_y: int, seed: int
) -> np.ndarray:
    """Periodic 2D smooth value noise in [0, 1]."""
    rng = np.random.default_rng(seed)
    grid = rng.random((period_y, period_x), dtype=np.float32)
    gx = x * period_x
    gy = y * period_y
    x0 = np.floor(gx).astype(np.int32)
    y0 = np.floor(gy).astype(np.int32)
    fx = gx - x0
    fy = gy - y0
    fx = fx * fx * (3.0 - 2.0 * fx)
    fy = fy * fy * (3.0 - 2.0 * fy)
    ix0 = x0 % period_x
    ix1 = (ix0 + 1) % period_x
    iy0 = y0 % period_y
    iy1 = (iy0 + 1) % period_y
    v00 = grid[iy0, ix0]
    v10 = grid[iy0, ix1]
    v01 = grid[iy1, ix0]
    v11 = grid[iy1, ix1]
    return (v00 * (1 - fx) + v10 * fx) * (1 - fy) + (v01 * (1 - fx) + v11 * fx) * fy


def height_to_normal(height: np.ndarray, strength: float = 2.6, wrap_x: bool = False, wrap_y: bool = True) -> np.ndarray:
    """Compute OpenGL/glTF tangent-space normal map (+X right, +Y down in image -> +Y up in tangent)."""
    if wrap_x:
        dx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * 0.5
    else:
        dx = np.empty_like(height)
        dx[:, 1:-1] = (height[:, 2:] - height[:, :-2]) * 0.5
        dx[:, 0] = height[:, 1] - height[:, 0]
        dx[:, -1] = height[:, -1] - height[:, -2]
    if wrap_y:
        dy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * 0.5
    else:
        dy = np.empty_like(height)
        dy[1:-1, :] = (height[2:, :] - height[:-2, :]) * 0.5
        dy[0, :] = height[1, :] - height[0, :]
        dy[-1, :] = height[-1, :] - height[-2, :]

    nx = -dx * strength
    ny = dy * strength
    nz = np.ones_like(height)
    inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz)
    n = np.stack([nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, nz * inv * 0.5 + 0.5], axis=-1)
    return np.clip(n * 255.0 + 0.5, 0, 255).astype(np.uint8)


def _draw_strand_field(
    u: np.ndarray,
    v: np.ndarray,
    n_bundles: int,
    n_fine: int,
    wave_amp: float,
    seed: int,
    periodic_u: bool = True,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Generate rich vertical multi-bundle hair strand height, luminance, and AO.

    Returns (height [0..1], lum [0.34..0.97], ao [0.28..1.0]).
    """
    tau = 2.0 * np.pi
    w1 = np.sin(tau * (v * 2.0 + 0.37 * u * (n_bundles if periodic_u else 1))) * wave_amp
    w2 = np.sin(tau * (v * 4.0 - 0.51 * u * (n_bundles if periodic_u else 1) + 0.23)) * (wave_amp * 0.42)
    u_w = u + w1 + w2

    # Macro curved lock bundles (convex cylindrical flutes)
    b_phase = (u_w * n_bundles) % 1.0
    b_arch = np.sin(np.pi * b_phase) ** 0.72
    b2_phase = ((u_w + 0.41 / n_bundles) * (n_bundles * 2)) % 1.0
    b2_arch = np.sin(np.pi * b2_phase) ** 0.85

    b_id = np.floor(u_w * n_bundles).astype(np.int32) % max(n_bundles, 1)
    rng = np.random.default_rng(seed)
    b_tone = rng.uniform(0.84, 1.08, size=max(n_bundles, 1)).astype(np.float32)[b_id]

    # Fine individual hair fibers with crisp tonal contrast (two octaves + harmonic ridges)
    f_coarse = value_noise_2d(u_w % 1.0, v % 1.0, n_fine, 4, seed + 11)
    f_fine = value_noise_2d((u_w + 0.0025 * np.sin(tau * v * 3.0)) % 1.0, v % 1.0, int(n_fine * 1.9), 6, seed + 29)
    fiber_ridge = 0.5 + 0.5 * np.cos(tau * (u_w * n_fine + 0.42 * f_coarse))
    fiber = 0.40 * f_coarse + 0.35 * f_fine + 0.25 * fiber_ridge
    # Enhance crisp strand separation
    fiber_crisp = np.clip((fiber - 0.5) * 1.35 + 0.5, 0.0, 1.0)

    height = np.clip(0.50 * b_arch + 0.14 * b2_arch + 0.36 * fiber_crisp, 0.0, 1.0)
    ao = np.clip(0.28 + 0.47 * b_arch + 0.25 * fiber_crisp, 0.26, 1.0)
    # Calibrated to MetaHuman head-hair texture luminance (mean ~0.56 sRGB) so hair-dye tinting matches head hair 1:1
    lum = (0.24 + 0.27 * b_arch + 0.30 * fiber_crisp) * b_tone
    lum = np.clip(lum, 0.20, 0.84)
    return height.astype(np.float32), lum.astype(np.float32), ao.astype(np.float32)


def _generate_braid_quadrant(h: int, w: int, seed: int = 701) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Generate seamless woven 3-strand herringbone braid panel (w=128, h=512)."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / w
    v = (yy + 0.5) / h

    n_cycles = 5.0
    slope = 0.62

    phase_L = (v * n_cycles - u * slope) % 1.0
    phase_R = (v * n_cycles - (1.0 - u) * slope + 0.5) % 1.0

    lobe_L = np.sin(np.pi * phase_L) ** 0.78
    lobe_R = np.sin(np.pi * phase_R) ** 0.78

    env_L = smoothstep(0.0, 0.14, u) * (1.0 - smoothstep(0.46, 0.74, u))
    env_R = smoothstep(0.0, 0.14, 1.0 - u) * (1.0 - smoothstep(0.46, 0.74, 1.0 - u))

    h_L = lobe_L * (0.28 + 0.72 * env_L)
    h_R = lobe_R * (0.28 + 0.72 * env_R)

    on_left = smoothstep(-0.08, 0.08, h_L - h_R)
    base_h = np.maximum(h_L, h_R)
    seam_dist = np.abs(h_L - h_R)
    zipper_groove = 1.0 - 0.54 * np.exp(-((seam_dist / 0.10) ** 2))
    trough_L = 1.0 - 0.48 * np.exp(-((np.minimum(phase_L, 1.0 - phase_L) / 0.09) ** 2))
    trough_R = 1.0 - 0.48 * np.exp(-((np.minimum(phase_R, 1.0 - phase_R) / 0.09) ** 2))
    trough = on_left * trough_L + (1.0 - on_left) * trough_R

    # Organic hair fibers curving along each diagonal plait (varied strand tones, not uniform stripes)
    s_L = (v * n_cycles + u / slope) * 0.25
    s_R = (v * n_cycles + (1.0 - u) / slope) * 0.25
    n_L1 = value_noise_2d(phase_L, s_L % 1.0, 22, 4, seed + 1)
    n_L2 = value_noise_2d((phase_L + 0.03 * np.sin(2.0 * np.pi * s_L)) % 1.0, s_L % 1.0, 44, 6, seed + 3)
    n_R1 = value_noise_2d(phase_R, s_R % 1.0, 22, 4, seed + 7)
    n_R2 = value_noise_2d((phase_R + 0.03 * np.sin(2.0 * np.pi * s_R)) % 1.0, s_R % 1.0, 44, 6, seed + 9)
    fib_L = np.clip(0.55 * n_L1 + 0.45 * n_L2, 0.0, 1.0)
    fib_R = np.clip(0.55 * n_R1 + 0.45 * n_R2, 0.0, 1.0)
    fib = np.clip(((on_left * fib_L + (1.0 - on_left) * fib_R) - 0.5) * 1.4 + 0.5, 0.0, 1.0)

    side_cyl = 0.72 + 0.28 * np.sin(np.pi * u) ** 0.5
    height = np.clip((base_h * 0.72 + 0.28 * fib) * zipper_groove * trough * side_cyl, 0.0, 1.0)
    ao = np.clip(0.22 + 0.78 * (base_h * zipper_groove * trough), 0.22, 1.0)
    lum = np.clip(0.20 + 0.40 * (base_h * zipper_groove * trough) + 0.24 * fib, 0.18, 0.84)
    return height.astype(np.float32), lum.astype(np.float32), ao.astype(np.float32)


def _generate_card_strip(
    h: int, w: int, mode: str, seed: int
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Generate one 64x512 alpha-blended fringe card strip."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / w
    v = (yy + 0.5) / h

    if mode == "cheek":
        # Rich feathered skin-transition strip spanning full width with gentle root emergence
        height, lum, ao = _draw_strand_field(u, v, n_bundles=5, n_fine=34, wave_amp=0.015, seed=seed, periodic_u=False)
        side_env = smoothstep(0.02, 0.14, u) * smoothstep(0.02, 0.14, 1.0 - u)
        root_var = value_noise_2d(u, np.zeros_like(v), 26, 1, seed + 3)
        root_start = 0.05 + 0.24 * root_var
        root_fade = smoothstep(root_start, root_start + 0.24, v)
        tip_var = value_noise_2d(u, np.ones_like(v) * 0.5, 22, 1, seed + 5)
        tip_end = 0.78 + 0.20 * tip_var
        tip_fade = 1.0 - smoothstep(tip_end - 0.14, tip_end, v)
        strand_density = smoothstep(0.18, 0.58, 0.55 * height + 0.45 * root_fade)
        alpha = np.clip(side_env * root_fade * tip_fade * (0.48 + 0.52 * strand_density) * 1.15, 0.0, 0.96)
        lum = lum * (0.76 + 0.16 * smoothstep(0.05, 0.45, v))
        return height, lum, ao, alpha.astype(np.float32)

    elif mode == "lock":
        height, lum, ao = _draw_strand_field(u, v, n_bundles=5, n_fine=32, wave_amp=0.020, seed=seed, periodic_u=False)
        centers = np.array([0.14, 0.28, 0.43, 0.57, 0.72, 0.86], dtype=np.float32)
        lengths = np.array([0.75, 0.89, 0.97, 0.94, 0.85, 0.71], dtype=np.float32)
        widths = np.array([0.12, 0.13, 0.14, 0.14, 0.13, 0.12], dtype=np.float32)
        curls = np.array([-0.035, -0.015, 0.008, -0.010, 0.018, 0.038], dtype=np.float32)

        mask = np.zeros_like(u)
        lock_h = np.zeros_like(u)
        for c, L, hw, curl in zip(centers, lengths, widths, curls):
            uc = c + curl * (v ** 1.8)
            t = np.clip(v / L, 0.0, 1.2)
            w_t = hw * np.where(t < 0.42, 1.08 - 0.18 * t, np.maximum(1.0 - (t - 0.42) / 0.58, 0.0) ** 0.82)
            d = np.abs(u - uc) / np.maximum(w_t, 1e-4)
            m = (1.0 - smoothstep(0.72, 1.02, d)) * (1.0 - smoothstep(L - 0.03, L + 0.01, v))
            lh = np.clip(1.0 - d * d, 0.0, 1.0) * m
            mask = np.maximum(mask, m)
            lock_h = np.maximum(lock_h, lh)

        root_in = smoothstep(0.01, 0.09, v)
        alpha = np.clip(mask * root_in * (0.84 + 0.16 * height), 0.0, 0.98)
        height = np.clip(0.55 * lock_h + 0.45 * height, 0.0, 1.0)
        # Compensate lack of deep 3D self-shadowing on single-sheet alpha cards so fringe matches core tone!
        lum = np.clip(lum * 0.82, 0.18, 0.78)
        return height, lum, ao, alpha.astype(np.float32)

    elif mode == "tip":
        height, lum, ao = _draw_strand_field(u, v, n_bundles=3, n_fine=26, wave_amp=0.014, seed=seed, periodic_u=False)
        specs = [
            (0.50, 0.97, 0.32, 0.00),
            (0.30, 0.72, 0.15, -0.04),
            (0.70, 0.70, 0.15, 0.04),
        ]
        mask = np.zeros_like(u)
        lock_h = np.zeros_like(u)
        for c, L, hw, curl in specs:
            uc = c + curl * (v ** 1.6)
            t = np.clip(v / L, 0.0, 1.2)
            w_t = hw * (np.maximum(1.0 - t, 0.0) ** 0.78) * (0.75 + 0.25 * smoothstep(0.0, 0.18, v))
            d = np.abs(u - uc) / np.maximum(w_t, 1e-4)
            m = (1.0 - smoothstep(0.68, 1.02, d)) * (1.0 - smoothstep(L - 0.03, L + 0.01, v))
            lh = np.clip(1.0 - d * d, 0.0, 1.0) * m
            mask = np.maximum(mask, m)
            lock_h = np.maximum(lock_h, lh)
        root_in = smoothstep(0.0, 0.08, v)
        alpha = np.clip(mask * root_in, 0.0, 0.98)
        height = np.clip(0.60 * lock_h + 0.40 * height, 0.0, 1.0)
        lum = np.clip(lum * 0.84, 0.18, 0.78)
        return height, lum, ao, alpha.astype(np.float32)

    elif mode == "tassel":
        # Pinched tightly under bronze cuff at top (v=0), flaring boldly outward into 7 lush locks
        spread = 0.36 + 0.64 * (v ** 0.65)
        u_fan = 0.5 + (u - 0.5) / spread
        height, lum, ao = _draw_strand_field(
            np.clip(u_fan, 0.0, 1.0), v, n_bundles=5, n_fine=32, wave_amp=0.015, seed=seed, periodic_u=False
        )
        fan_centers = np.array([0.10, 0.23, 0.36, 0.50, 0.64, 0.77, 0.90], dtype=np.float32)
        fan_lengths = np.array([0.72, 0.86, 0.95, 0.98, 0.94, 0.85, 0.71], dtype=np.float32)
        fan_widths = np.array([0.12, 0.13, 0.13, 0.14, 0.13, 0.13, 0.12], dtype=np.float32)

        mask = np.zeros_like(u)
        lock_h = np.zeros_like(u)
        for c, L, hw in zip(fan_centers, fan_lengths, fan_widths):
            uc = 0.5 + (c - 0.5) * spread
            t = np.clip(v / L, 0.0, 1.2)
            w_t = hw * spread * np.where(t < 0.35, 1.15, np.maximum(1.0 - (t - 0.35) / 0.65, 0.0) ** 0.76)
            d = np.abs(u - uc) / np.maximum(w_t, 1e-4)
            m = (1.0 - smoothstep(0.70, 1.02, d)) * (1.0 - smoothstep(L - 0.03, L + 0.01, v))
            lh = np.clip(1.0 - d * d, 0.0, 1.0) * m
            mask = np.maximum(mask, m)
            lock_h = np.maximum(lock_h, lh)
        clasp_ao = 0.52 + 0.48 * smoothstep(0.0, 0.28, v)
        ao = np.clip(ao * clasp_ao, 0.24, 1.0)
        # Keep rich saturated tone matching the 3D copper braids (no pale/grey washout!)
        lum = np.clip(lum * (0.72 + 0.22 * smoothstep(0.0, 0.28, v)), 0.18, 0.78)
        alpha = np.clip(mask * smoothstep(0.0, 0.04, v), 0.0, 0.98)
        height = np.clip(0.58 * lock_h + 0.42 * height, 0.0, 1.0)
        return height, lum, ao, alpha.astype(np.float32)

    raise ValueError(f"Unknown card mode: {mode}")


def build_beard_atlas(size: int = 512) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Build 512x512 beard PBR textures: (albedo_rgba, normal_rgb, orm_rgb)."""
    assert size == 512
    h = w = size

    albedo = np.zeros((h, w, 4), dtype=np.uint8)
    normal = np.zeros((h, w, 3), dtype=np.uint8)
    orm = np.zeros((h, w, 3), dtype=np.uint8)

    sw = w // 8  # 64
    for idx, (mode, seed) in enumerate([("cheek", 101), ("lock", 202), ("tip", 303), ("tassel", 404)]):
        x0, x1 = idx * sw, (idx + 1) * sw
        ch, cl, cao, ca = _generate_card_strip(h, sw, mode, seed)
        r = np.clip(cl * 1.015, 0.0, 1.0)
        g = np.clip(cl * 1.000, 0.0, 1.0)
        b = np.clip(cl * 0.982, 0.0, 1.0)
        albedo[:, x0:x1, 0] = np.clip(r * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 1] = np.clip(g * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 2] = np.clip(b * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 3] = np.clip(ca * 255.0 + 0.5, 0, 255).astype(np.uint8)

        normal[:, x0:x1] = height_to_normal(ch, strength=3.8, wrap_x=False, wrap_y=False)
        # Groomed hair roughness prevents white dielectric glare from washing out saturated copper/chestnut dye
        rough = np.clip(0.68 + 0.24 * (1.0 - ch), 0.66, 0.92)
        orm[:, x0:x1, 0] = np.clip(cao * 255.0 + 0.5, 0, 255).astype(np.uint8)
        orm[:, x0:x1, 1] = np.clip(rough * 255.0 + 0.5, 0, 255).astype(np.uint8)
        orm[:, x0:x1, 2] = 0

    qw = w // 4  # 128
    x0, x1 = w // 2, w // 2 + qw
    yy, xx = np.mgrid[0:h, 0:qw].astype(np.float32)
    u = (xx + 0.5) / qw
    v = (yy + 0.5) / h
    sh, sl, sao = _draw_strand_field(u, v, n_bundles=6, n_fine=64, wave_amp=0.013, seed=505, periodic_u=True)
    # Keep rich, even saturation from root to tip (no pale washed-out lower lock ramp!)
    sl = np.clip(sl * (0.94 - 0.08 * smoothstep(0.35, 1.0, v)), 0.16, 0.78)
    albedo[:, x0:x1, 0] = np.clip(sl * 1.015 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 1] = np.clip(sl * 1.000 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 2] = np.clip(sl * 0.982 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 3] = 255
    normal[:, x0:x1] = height_to_normal(sh, strength=5.6, wrap_x=True, wrap_y=True)
    # Natural groomed hair roughness (0.66 on crests, 0.92 in grooves) keeps deep saturated dye without chalky glare
    srough = np.clip(0.66 + 0.26 * (1.0 - sh), 0.66, 0.92)
    orm[:, x0:x1, 0] = np.clip(sao * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 1] = np.clip(srough * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 2] = 0

    x0, x1 = w // 2 + qw, w
    bh, bl, bao = _generate_braid_quadrant(h, qw, seed=707)
    albedo[:, x0:x1, 0] = np.clip(bl * 1.015 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 1] = np.clip(bl * 1.000 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 2] = np.clip(bl * 0.982 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 3] = 255
    normal[:, x0:x1] = height_to_normal(bh, strength=5.8, wrap_x=False, wrap_y=True)
    brough = np.clip(0.64 + 0.26 * (1.0 - bh), 0.64, 0.92)
    orm[:, x0:x1, 0] = np.clip(bao * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 1] = np.clip(brough * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 2] = 0

    return albedo, normal, orm


def _draw_curly_strand_field(
    u: np.ndarray,
    v: np.ndarray,
    n_bundles: int,
    n_fine: int,
    wave_amp: float,
    v_cycles: float,
    seed: int,
    periodic_u: bool = True,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Generate strongly wavy / S-curl coiled hair strand height, luminance, and AO.

    Strictly monotonic in U (never folds into marble ovals), with crisp flowing S-wave locks!
    """
    tau = 2.0 * np.pi
    # Keep horizontal phase drift small enough that du_w/du stays strictly positive everywhere!
    u_drift = u * (1.0 if periodic_u else 0.6)
    w1 = np.sin(tau * (v * v_cycles + u_drift)) * wave_amp
    w2 = np.sin(tau * (v * (v_cycles * 2.0) - u_drift + 0.31)) * (wave_amp * 0.36)
    u_w = u + w1 + w2

    b_phase = (u_w * n_bundles) % 1.0
    b_arch = np.sin(np.pi * b_phase) ** 0.70
    # Secondary overlapping curly sub-wave layer slightly out of phase for rich depth
    u_w2 = u + np.sin(tau * (v * v_cycles - u_drift + 0.42)) * (wave_amp * 0.85)
    b2_phase = ((u_w2 + 0.37 / n_bundles) * n_bundles) % 1.0
    b2_arch = np.sin(np.pi * b2_phase) ** 0.85

    # Helical ringlet crest shading along V so every S-bend catches light like a 3D curl!
    curl_crest = 0.5 + 0.5 * np.sin(tau * (v * v_cycles + u_drift + 0.18))
    b_comb = np.clip(0.74 * b_arch + 0.26 * b2_arch, 0.0, 1.0)
    b_comb = np.clip(b_comb * (0.78 + 0.28 * curl_crest), 0.0, 1.0)

    b_id = np.floor(u_w * n_bundles).astype(np.int32) % max(n_bundles, 1)
    rng = np.random.default_rng(seed)
    b_tone = rng.uniform(0.82, 1.09, size=max(n_bundles, 1)).astype(np.float32)[b_id]

    f_coarse = value_noise_2d(u_w % 1.0, v % 1.0, n_fine, 6, seed + 13)
    f_fine = value_noise_2d((u_w + 0.003 * np.sin(tau * v * (v_cycles * 1.5))) % 1.0, v % 1.0, int(n_fine * 1.8), 8, seed + 37)
    fiber_ridge = 0.5 + 0.5 * np.cos(tau * (u_w * n_fine + 0.38 * f_coarse))
    fiber = 0.40 * f_coarse + 0.34 * f_fine + 0.26 * fiber_ridge
    fiber_crisp = np.clip((fiber - 0.5) * 1.38 + 0.5, 0.0, 1.0)

    height = np.clip(0.54 * b_comb + 0.12 * curl_crest + 0.34 * fiber_crisp, 0.0, 1.0)
    ao = np.clip(0.24 + 0.50 * b_comb + 0.26 * fiber_crisp, 0.22, 1.0)
    lum = (0.22 + 0.28 * b_comb + 0.31 * fiber_crisp) * b_tone
    lum = np.clip(lum, 0.18, 0.84)
    return height.astype(np.float32), lum.astype(np.float32), ao.astype(np.float32)


def _generate_tight_curl_quadrant(h: int, w: int, seed: int = 809) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Generate seamless tileable dense tight curly beard-tuft texture (128x512).

    Organic multi-directional tangled S-tufts & soft curled clusters with fine hair fibers
    and deep pocket AO (reads as real dense tight curly facial hair, zero geometric rings!).
    """
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / w
    v = (yy + 0.5) / h
    tau = 2.0 * np.pi

    # Base tight S-wave curly hair bed
    bed_h, bed_l, bed_ao = _draw_curly_strand_field(u, v, n_bundles=6, n_fine=54, wave_amp=0.052, v_cycles=5.0, seed=seed, periodic_u=True)

    # Organic domain-warped overlapping curly S-lock tufts (5 cols x 18 rows, irregular & fibrous)
    nx, ny = 5, 18
    rng = np.random.default_rng(seed + 101)
    jx = rng.uniform(-0.30, 0.30, size=(ny, nx)).astype(np.float32)
    jy = rng.uniform(-0.30, 0.30, size=(ny, nx)).astype(np.float32)
    tilt = rng.uniform(-0.55, 0.55, size=(ny, nx)).astype(np.float32)
    curve = rng.uniform(-0.48, 0.48, size=(ny, nx)).astype(np.float32)
    sx = rng.uniform(0.55, 0.85, size=(ny, nx)).astype(np.float32)
    sy = rng.uniform(0.95, 1.45, size=(ny, nx)).astype(np.float32)
    tone = rng.uniform(0.80, 1.14, size=(ny, nx)).astype(np.float32)

    # Organic pixel-space warp so no tuft ever looks mathematically smooth
    wx = (value_noise_2d(u, v, 10, 32, seed + 201) - 0.5) * 0.42
    wy = (value_noise_2d(u, v, 10, 32, seed + 209) - 0.5) * 0.42
    gx = u * nx + wx
    gy = v * ny + wy
    cx0 = np.floor(u * nx).astype(np.int32)
    cy0 = np.floor(v * ny).astype(np.int32)

    tuft_h = np.zeros((h, w), dtype=np.float32)
    tuft_l = np.zeros((h, w), dtype=np.float32)
    tuft_ao = np.ones((h, w), dtype=np.float32)
    tuft_cov = np.zeros((h, w), dtype=np.float32)

    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            ix = (cx0 + dx) % nx
            iy = (cy0 + dy) % ny
            stagger = 0.5 * (iy & 1)
            px = (cx0 + dx).astype(np.float32) + 0.5 + jx[iy, ix] + (stagger - 0.25)
            py = (cy0 + dy).astype(np.float32) + 0.5 + jy[iy, ix]
            ddx = gx - px
            ddx = ddx - nx * np.round(ddx / nx)
            ddy = gy - py
            ddy = ddy - ny * np.round(ddy / ny)

            # Local tilted & S-curved lock coordinates
            ct = np.cos(tilt[iy, ix])
            st = np.sin(tilt[iy, ix])
            lx = (ddx * ct - ddy * st) / sx[iy, ix]
            ly = (ddx * st + ddy * ct) / sy[iy, ix]
            # S-bend along the curly tuft axis
            lx_c = lx - curve[iy, ix] * np.sin(np.pi * np.clip(ly, -1.2, 1.2))
            # Almond/curved-lock envelope tapering at both ends
            r2 = (lx_c / 0.52) ** 2 + (ly / 0.85) ** 2
            env = np.clip(1.0 - r2, 0.0, 1.0) ** 0.72
            # Fine hair strands running along the curved tuft
            fib = 0.5 + 0.5 * np.cos(tau * (lx_c * 5.5 + 0.25 * np.sin(ly * 4.0)))
            h_here = env * (0.58 + 0.42 * fib)
            # Soft shadow pocket tucked underneath the bottom curve of each tuft
            under_sh = np.exp(-(((lx_c) / 0.65) ** 2 + ((ly - 0.55) / 0.45) ** 2)) * 0.36
            l_here = (0.20 + 0.36 * env + 0.28 * fib * env) * tone[iy, ix]

            higher = h_here > tuft_h
            tuft_h = np.where(higher, h_here, tuft_h)
            tuft_l = np.where(higher, l_here, tuft_l)
            tuft_cov = np.maximum(tuft_cov, env)
            tuft_ao = np.minimum(tuft_ao, np.clip(1.0 - under_sh, 0.26, 1.0))

    blend = smoothstep(0.08, 0.52, tuft_cov)
    height = np.clip(bed_h * (1.0 - 0.76 * blend) + (0.22 + 0.78 * tuft_h) * (0.76 * blend), 0.0, 1.0)
    ao = np.clip((bed_ao * (1.0 - 0.58 * blend) + (0.22 + 0.78 * tuft_h) * (0.58 * blend)) * tuft_ao, 0.20, 1.0)
    lum = np.clip((bed_l * (1.0 - 0.74 * blend) + tuft_l * (0.74 * blend)) * (0.76 + 0.24 * tuft_ao), 0.16, 0.80)
    return height.astype(np.float32), lum.astype(np.float32), ao.astype(np.float32)


def _generate_curly_card_strip(
    h: int, w: int, mode: str, seed: int
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Generate one 64x512 curly/wavy alpha-blended fringe card strip."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / w
    v = (yy + 0.5) / h
    tau = 2.0 * np.pi

    if mode == "cheek":
        height, lum, ao = _draw_curly_strand_field(u, v, n_bundles=5, n_fine=34, wave_amp=0.055, v_cycles=3.5, seed=seed, periodic_u=False)
        side_env = smoothstep(0.02, 0.14, u) * smoothstep(0.02, 0.14, 1.0 - u)
        root_var = value_noise_2d(u, np.zeros_like(v), 28, 1, seed + 3)
        root_start = 0.05 + 0.26 * root_var
        root_fade = smoothstep(root_start, root_start + 0.22, v)
        tip_var = value_noise_2d(u, np.ones_like(v) * 0.5, 24, 1, seed + 5)
        tip_end = 0.76 + 0.22 * tip_var
        tip_fade = 1.0 - smoothstep(tip_end - 0.14, tip_end, v)
        strand_density = smoothstep(0.16, 0.56, 0.55 * height + 0.45 * root_fade)
        alpha = np.clip(side_env * root_fade * tip_fade * (0.48 + 0.52 * strand_density) * 1.15, 0.0, 0.96)
        lum = lum * (0.76 + 0.16 * smoothstep(0.05, 0.45, v))
        return height, lum, ao, alpha.astype(np.float32)

    elif mode == "lock":
        height, lum, ao = _draw_curly_strand_field(u, v, n_bundles=5, n_fine=32, wave_amp=0.062, v_cycles=3.0, seed=seed, periodic_u=False)
        centers = np.array([0.17, 0.31, 0.45, 0.58, 0.72, 0.84], dtype=np.float32)
        lengths = np.array([0.74, 0.89, 0.96, 0.92, 0.84, 0.72], dtype=np.float32)
        widths = np.array([0.11, 0.12, 0.13, 0.13, 0.12, 0.11], dtype=np.float32)
        amps = np.array([0.075, -0.085, 0.080, -0.082, 0.078, -0.070], dtype=np.float32)
        freqs = np.array([2.2, 2.5, 2.0, 2.4, 2.1, 2.6], dtype=np.float32)

        mask = np.zeros_like(u)
        lock_h = np.zeros_like(u)
        for c, L, hw, amp, fr in zip(centers, lengths, widths, amps, freqs):
            t = np.clip(v / L, 0.0, 1.2)
            # Clear S-wave corkscrew oscillation + J-hook curl at the tip!
            uc = c + amp * np.sin(tau * fr * t) * smoothstep(0.05, 0.35, t) + (amp * 0.65) * (t ** 2.4)
            w_t = hw * np.where(t < 0.45, 1.06 - 0.14 * t, np.maximum(1.0 - (t - 0.45) / 0.55, 0.0) ** 0.78)
            d = np.abs(u - uc) / np.maximum(w_t, 1e-4)
            m = (1.0 - smoothstep(0.70, 1.02, d)) * (1.0 - smoothstep(L - 0.03, L + 0.01, v))
            lh = np.clip(1.0 - d * d, 0.0, 1.0) * m
            mask = np.maximum(mask, m)
            lock_h = np.maximum(lock_h, lh)

        root_in = smoothstep(0.01, 0.09, v)
        alpha = np.clip(mask * root_in * (0.84 + 0.16 * height), 0.0, 0.98)
        height = np.clip(0.55 * lock_h + 0.45 * height, 0.0, 1.0)
        lum = np.clip(lum * 0.82, 0.18, 0.78)
        return height, lum, ao, alpha.astype(np.float32)

    elif mode in ("tip", "tassel"):
        height, lum, ao = _draw_curly_strand_field(u, v, n_bundles=4, n_fine=28, wave_amp=0.068, v_cycles=3.5, seed=seed, periodic_u=False)
        specs = [
            (0.50, 0.95, 0.24, 0.11, 2.3),
            (0.28, 0.76, 0.16, -0.10, 2.6),
            (0.72, 0.74, 0.16, 0.10, 2.5),
            (0.40, 0.62, 0.14, -0.09, 2.8),
        ]
        mask = np.zeros_like(u)
        lock_h = np.zeros_like(u)
        for c, L, hw, amp, fr in specs:
            t = np.clip(v / L, 0.0, 1.2)
            uc = c + amp * np.sin(tau * fr * t) * smoothstep(0.06, 0.30, t)
            w_t = hw * (np.maximum(1.0 - t, 0.0) ** 0.74) * (0.76 + 0.24 * smoothstep(0.0, 0.18, v))
            d = np.abs(u - uc) / np.maximum(w_t, 1e-4)
            m = (1.0 - smoothstep(0.68, 1.02, d)) * (1.0 - smoothstep(L - 0.03, L + 0.01, v))
            lh = np.clip(1.0 - d * d, 0.0, 1.0) * m
            mask = np.maximum(mask, m)
            lock_h = np.maximum(lock_h, lh)
        root_in = smoothstep(0.0, 0.08, v)
        alpha = np.clip(mask * root_in, 0.0, 0.98)
        height = np.clip(0.58 * lock_h + 0.42 * height, 0.0, 1.0)
        lum = np.clip(lum * 0.82, 0.18, 0.78)
        return height, lum, ao, alpha.astype(np.float32)

    raise ValueError(f"Unknown curly card mode: {mode}")


def build_curly_beard_atlas(size: int = 512) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Build 512x512 curly/wavy beard PBR textures: (albedo_rgba, normal_rgb, orm_rgb).

    Uses the exact same UV layout and mean sRGB luminance calibration (~0.56) as build_beard_atlas:
      - u in [0.000, 0.500]: 4 curly feathered BLEND fringe strips (cheek, lock, tip, tuft)
      - u in [0.500, 0.750]: S-wave curly hair locks (OPAQUE, tileable)
      - u in [0.750, 1.000]: Tight coiled ringlet tuft field (OPAQUE, tileable)
    """
    assert size == 512
    h = w = size

    albedo = np.zeros((h, w, 4), dtype=np.uint8)
    normal = np.zeros((h, w, 3), dtype=np.uint8)
    orm = np.zeros((h, w, 3), dtype=np.uint8)

    sw = w // 8  # 64
    for idx, (mode, seed) in enumerate([("cheek", 111), ("lock", 212), ("tip", 313), ("tassel", 414)]):
        x0, x1 = idx * sw, (idx + 1) * sw
        ch, cl, cao, ca = _generate_curly_card_strip(h, sw, mode, seed)
        albedo[:, x0:x1, 0] = np.clip(cl * 1.015 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 1] = np.clip(cl * 1.000 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 2] = np.clip(cl * 0.982 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        albedo[:, x0:x1, 3] = np.clip(ca * 255.0 + 0.5, 0, 255).astype(np.uint8)

        normal[:, x0:x1] = height_to_normal(ch, strength=4.2, wrap_x=False, wrap_y=False)
        rough = np.clip(0.68 + 0.24 * (1.0 - ch), 0.66, 0.92)
        orm[:, x0:x1, 0] = np.clip(cao * 255.0 + 0.5, 0, 255).astype(np.uint8)
        orm[:, x0:x1, 1] = np.clip(rough * 255.0 + 0.5, 0, 255).astype(np.uint8)
        orm[:, x0:x1, 2] = 0

    qw = w // 4  # 128
    # Quadrant 3: S-wave curly hair locks (u in [0.5, 0.75])
    x0, x1 = w // 2, w // 2 + qw
    yy, xx = np.mgrid[0:h, 0:qw].astype(np.float32)
    u = (xx + 0.5) / qw
    v = (yy + 0.5) / h
    sh, sl, sao = _draw_curly_strand_field(u, v, n_bundles=6, n_fine=60, wave_amp=0.068, v_cycles=3.0, seed=515, periodic_u=True)
    sl = np.clip(sl * (0.94 - 0.08 * smoothstep(0.35, 1.0, v)), 0.16, 0.78)
    albedo[:, x0:x1, 0] = np.clip(sl * 1.015 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 1] = np.clip(sl * 1.000 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 2] = np.clip(sl * 0.982 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 3] = 255
    normal[:, x0:x1] = height_to_normal(sh, strength=6.2, wrap_x=True, wrap_y=True)
    srough = np.clip(0.66 + 0.26 * (1.0 - sh), 0.66, 0.92)
    orm[:, x0:x1, 0] = np.clip(sao * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 1] = np.clip(srough * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 2] = 0

    # Quadrant 4: Tight coiled ringlet tuft field (u in [0.75, 1.0])
    x0, x1 = w // 2 + qw, w
    ch, cl, cao = _generate_tight_curl_quadrant(h, qw, seed=819)
    albedo[:, x0:x1, 0] = np.clip(cl * 1.015 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 1] = np.clip(cl * 1.000 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 2] = np.clip(cl * 0.982 * 255.0 + 0.5, 0, 255).astype(np.uint8)
    albedo[:, x0:x1, 3] = 255
    normal[:, x0:x1] = height_to_normal(ch, strength=6.4, wrap_x=True, wrap_y=True)
    crough = np.clip(0.66 + 0.26 * (1.0 - ch), 0.66, 0.92)
    orm[:, x0:x1, 0] = np.clip(cao * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 1] = np.clip(crough * 255.0 + 0.5, 0, 255).astype(np.uint8)
    orm[:, x0:x1, 2] = 0

    return albedo, normal, orm


def build_clasp_atlas(size: int = 256) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Build 256x256 hammered aged dwarven bronze clasp PBR textures: (albedo_rgb, normal_rgb, orm_rgb)."""
    assert size == 256
    h = w = size
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    u = (xx + 0.5) / w
    v = (yy + 0.5) / h

    hammer = (
        0.55 * value_noise_2d(u, v, 18, 12, 901)
        + 0.30 * value_noise_2d(u, v, 36, 24, 902)
        + 0.15 * value_noise_2d(u, v, 64, 48, 903)
    )
    height = 0.52 + 0.08 * (hammer - 0.5)

    rim_top = smoothstep(0.03, 0.07, v) * (1.0 - smoothstep(0.14, 0.19, v))
    rim_bot = smoothstep(0.81, 0.86, v) * (1.0 - smoothstep(0.93, 0.97, v))
    rims = np.maximum(rim_top, rim_bot)
    height = height + 0.34 * rims

    u_riv = (u * 18.0) % 1.0 - 0.5
    v_riv_top = (v - 0.105) * 9.0
    v_riv_bot = (v - 0.895) * 9.0
    d_riv_t = np.sqrt(u_riv * u_riv * 8.0 + v_riv_top * v_riv_top * 3.5)
    d_riv_b = np.sqrt(u_riv * u_riv * 8.0 + v_riv_bot * v_riv_bot * 3.5)
    riv = np.maximum(np.clip(1.0 - d_riv_t * d_riv_t, 0.0, 1.0), np.clip(1.0 - d_riv_b * d_riv_b, 0.0, 1.0))
    riv_halo = np.maximum(
        np.exp(-(((d_riv_t - 0.98) / 0.16) ** 2)),
        np.exp(-(((d_riv_b - 0.98) / 0.16) ** 2)),
    )
    height = height + 0.16 * riv - 0.05 * riv_halo

    in_band = smoothstep(0.20, 0.24, v) * (1.0 - smoothstep(0.76, 0.80, v))
    frame_groove = (
        np.exp(-(((v - 0.21) / 0.018) ** 2)) + np.exp(-(((v - 0.79) / 0.018) ** 2))
    )
    height = height - 0.26 * frame_groove

    uf = (u * 6.0) % 1.0
    vf = (v - 0.24) / 0.52
    d_manh = np.abs(uf - 0.5) * 1.15 + np.abs(vf - 0.5) * 1.15
    outer_groove = np.exp(-(((d_manh - 0.42) / 0.055) ** 2))
    inner_groove = np.exp(-(((d_manh - 0.18) / 0.045) ** 2))
    bar_v = np.exp(-(((np.minimum(uf, 1.0 - uf)) / 0.045) ** 2)) * smoothstep(0.12, 0.20, vf) * (1.0 - smoothstep(0.80, 0.88, vf))
    bar_h = np.exp(-(((np.abs(vf - 0.5)) / 0.055) ** 2)) * (1.0 - smoothstep(0.22, 0.30, np.abs(uf - 0.5)))
    recess = np.clip((outer_groove + 0.85 * inner_groove + 0.75 * bar_v + 0.65 * bar_h) * in_band, 0.0, 1.0)
    height = np.clip(height - 0.32 * recess, 0.02, 1.0)

    patina = np.clip(recess * 0.85 + frame_groove * 0.85 + 0.38 * riv_halo + 0.18 * (1.0 - hammer), 0.0, 1.0)
    bright_bronze = np.array([0.85, 0.67, 0.38], dtype=np.float32)
    mid_bronze = np.array([0.68, 0.50, 0.27], dtype=np.float32)
    dark_patina = np.array([0.23, 0.17, 0.10], dtype=np.float32)

    base_col = mid_bronze[None, None, :] * (1.0 - rims[:, :, None]) + bright_bronze[None, None, :] * rims[:, :, None]
    base_col = base_col * (0.90 + 0.18 * hammer[:, :, None] + 0.12 * riv[:, :, None])
    col = base_col * (1.0 - patina[:, :, None]) + dark_patina[None, None, :] * patina[:, :, None]
    albedo = np.clip(col * 255.0 + 0.5, 0, 255).astype(np.uint8)

    normal = height_to_normal(height, strength=5.0, wrap_x=True, wrap_y=False)

    ao = np.clip(1.0 - 0.64 * np.maximum(recess, frame_groove) - 0.28 * riv_halo - 0.08 * (1.0 - hammer), 0.30, 1.0)
    rough = np.clip(0.29 + 0.27 * patina - 0.07 * np.maximum(rims, riv) + 0.08 * (1.0 - hammer), 0.22, 0.62)
    metal = np.clip(0.91 - 0.26 * patina, 0.60, 0.94)
    orm = np.stack(
        [
            np.clip(ao * 255.0 + 0.5, 0, 255).astype(np.uint8),
            np.clip(rough * 255.0 + 0.5, 0, 255).astype(np.uint8),
            np.clip(metal * 255.0 + 0.5, 0, 255).astype(np.uint8),
        ],
        axis=-1,
    )
    return albedo, normal, orm


def generate_all(out_dir: Path | str) -> dict[str, Path]:
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    b_alb, b_nrm, b_orm = build_beard_atlas(512)
    c_alb, c_nrm, c_orm = build_clasp_atlas(256)
    files = {
        "beard_albedo": out / "beard_albedo.png",
        "beard_normal": out / "beard_normal.png",
        "beard_orm": out / "beard_orm.png",
        "clasp_albedo": out / "clasp_albedo.png",
        "clasp_normal": out / "clasp_normal.png",
        "clasp_orm": out / "clasp_orm.png",
    }
    write_png(files["beard_albedo"], b_alb)
    write_png(files["beard_normal"], b_nrm)
    write_png(files["beard_orm"], b_orm)
    write_png(files["clasp_albedo"], c_alb)
    write_png(files["clasp_normal"], c_nrm)
    write_png(files["clasp_orm"], c_orm)
    return files


if __name__ == "__main__":
    import sys

    dest = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/tmp/beard_gallery/textures")
    files = generate_all(dest)
    b_alb, _, _ = build_beard_atlas(512)
    opq = b_alb[:, 256:, :3].astype(np.float32) / 255.0
    print(f"Wrote 6 PBR maps to {dest}:")
    for k, p in files.items():
        print(f"  {k:14s}: {p.stat().st_size:7d} bytes")
    print(
        f"  opaque hair sRGB mean={opq.mean():.3f} p10={np.percentile(opq,10):.3f} "
        f"p50={np.percentile(opq,50):.3f} p90={np.percentile(opq,90):.3f}"
    )
    bg = np.array([28, 34, 44], dtype=np.float32)
    a = b_alb[:, :, 3:4].astype(np.float32) / 255.0
    comp = (b_alb[:, :, :3].astype(np.float32) * a + bg[None, None, :] * (1.0 - a)).astype(np.uint8)
    write_png(dest / "beard_albedo_on_slate.png", comp)

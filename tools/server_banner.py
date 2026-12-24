#!/usr/bin/env python3
"""The picture at the top of the server's window (server_launcher/banner_*.png): the website's
cover and logo, faded into the window's colour, once for each size the window can have.
Run from the Solvane root after changing either picture. Needs Pillow and numpy."""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
BACK = np.array((8, 18, 30), np.float32)  # BG in server_launcher/launcher.pyw
WIDTH, HEIGHT = 880, 200

cover = Image.open(ROOT / "website/media/crown.webp").convert("RGB")
logo = Image.open(ROOT / "website/media/logo.webp").convert("RGBA")
for percent in (100, 125, 150, 175, 200):
    s = percent / 100
    w, h = round(WIDTH * s), round(HEIGHT * s)
    sky = cover.resize((w, round(w * cover.height / cover.width)), Image.LANCZOS)
    top = int(sky.height * 0.02)
    sky = np.asarray(sky.crop((0, top, w, top + h))).astype(np.float32)
    down = np.clip((1 - np.linspace(0, 1, h)[:, None, None]) / 0.35, 0, 1)
    across = np.linspace(0, 1, w)[None, :, None]
    keep = down * down * (3 - 2 * down) * np.clip(np.minimum(across, 1 - across) / 0.04, 0, 1)
    out = Image.fromarray((sky * keep + BACK * (1 - keep)).astype(np.uint8)).convert("RGBA")
    name = logo.resize((round(330 * s), round(330 * s * logo.height / logo.width)), Image.LANCZOS)
    at = (round(28 * s), round(34 * s))
    shade = Image.new("RGBA", out.size)
    shade.paste((0, 0, 0, 170), at, name.getchannel("A"))
    out.alpha_composite(shade.filter(ImageFilter.GaussianBlur(8 * s)))
    out.alpha_composite(name, at)
    out.convert("RGB").quantize(256, dither=Image.FLOYDSTEINBERG).save(ROOT / f"server_launcher/banner_{percent}.png")

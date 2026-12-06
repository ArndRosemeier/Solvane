#!/usr/bin/env python3
"""Ability icons for the moon-glass UI, painted by the image model (Meta Muse via OpenRouter).

    python tools/icons/make_icons.py [--only class/id ...] [--force] [--jobs 6]

Reads tools/icons/abilities.json (motif + light colour per ability), writes the raw picture to
$ICON_RAW/abilities/<class>/<id>.<ext> (default project files items/icons/raw; too big for git) and the game icon (256 px WebP) to
game/ui/icons/abilities/<class>/<id>.webp. Needs OPEN_ROUTER_KEY and or.py (the project's
OpenRouter CLI, OR_PY or /mnt/project-files/tools/openrouter/or.py).
"""
import argparse, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OR_PY = os.environ.get("OR_PY", "/mnt/project-files/tools/openrouter/or.py")
STYLE = (
    "Square fantasy RPG ability icon, 1:1. Painterly digital illustration with crisp, clean edges, "
    "in the style of a premium fantasy game spell icon: one bold central emblem that fills the frame: {motif}. "
    "Luminous {light} light with a soft rim glow and fine sparks; class colour mood: {palette}. "
    "Deep midnight-blue background with faint stars and a subtle nebula haze, darker toward the corners. "
    "High contrast, strong silhouette, readable at 48 pixels. No text, no letters, no numbers, no border, no frame, no watermark."
)


def jobs(spec, only):
    for cls, c in spec["classes"].items():
        for aid, (motif, light) in c["abilities"].items():
            key = f"{cls}/{aid}"
            if only and key not in only:
                continue
            yield key, STYLE.format(motif=motif, light=light, palette=c["palette"])


def make(key, prompt, model, force):
    out_icon = ROOT / "game/ui/icons/abilities" / f"{key}.webp"
    raw_dir = Path(os.environ.get("ICON_RAW", "/mnt/project-files/items/icons/raw")) / "abilities"
    if out_icon.exists() and not force:
        return key, "kept"
    raw = raw_dir / f"{key}.png"
    raw.parent.mkdir(parents=True, exist_ok=True)
    r = subprocess.run([sys.executable, OR_PY, "image", prompt, "--model", model, "--out", str(raw), "--aspect", "1:1"],
                       capture_output=True, text=True)
    if r.returncode != 0:
        return key, "FAILED " + (r.stderr or r.stdout)[-300:]
    written = Path(r.stdout.strip().splitlines()[-1])
    from PIL import Image
    im = Image.open(written).convert("RGB")
    w, h = im.size
    s = min(w, h)
    im = im.crop(((w - s) // 2, (h - s) // 2, (w + s) // 2, (h + s) // 2)).resize((256, 256), Image.LANCZOS)
    out_icon.parent.mkdir(parents=True, exist_ok=True)
    im.save(out_icon, "WEBP", quality=88, method=6)
    return key, "made"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--jobs", type=int, default=6)
    ap.add_argument("--model")
    a = ap.parse_args()
    spec = json.loads((ROOT / "tools/icons/abilities.json").read_text())
    model = a.model or subprocess.run([sys.executable, OR_PY, "resolve", "images"], capture_output=True, text=True).stdout.strip()
    todo = list(jobs(spec, set(a.only or [])))
    with ThreadPoolExecutor(a.jobs) as ex:
        for key, status in ex.map(lambda kp: make(kp[0], kp[1], model, a.force), todo):
            print(status, key, flush=True)


if __name__ == "__main__":
    main()

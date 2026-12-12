#!/usr/bin/env python3
"""Augment emblems for the augment screen, painted by the image model (Meta Muse via OpenRouter).

    python tools/icons/make_augment_emblems.py [--only id ...] [--force] [--jobs 6]

Reads tools/icons/augments.json (a motif per augment) and data/augments.json (free or priced),
writes the raw picture to $ICON_RAW/augments/<id>.<ext> (default project files items/icons/raw)
and the game emblem (256 px WebP, cut to a hexagon with a soft edge) to
game/ui/icons/augments/<id>.webp. Free augments are moonstone, priced ones amber, so the free
ones stand out. Needs OPEN_ROUTER_KEY and or.py (OR_PY or /mnt/project-files/tools/openrouter/or.py).
"""
import argparse, json, math, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OR_PY = os.environ.get("OR_PY", "/mnt/project-files/tools/openrouter/or.py")
STYLE = (
    "Square fantasy RPG game emblem, 1:1: a faceted hexagonal {stone} gem seen straight on, pointy top, "
    "filling the frame, set in a thin dark brass rim. Inside the gem, engraved and glowing: {motif}. "
    "{light} Painterly premium game art, crisp edges, readable at 48 pixels. "
    "Pure black background around the hexagon. No text, no letters, no numbers, no watermark."
)
FREE = ("pale silver-white moonstone", "Cool silver-blue moonlight glow, pearly and calm.")
PAID = ("warm amber", "Warm golden-orange inner fire, rich and saturated.")


def jobs(only):
    spec = json.loads((ROOT / "tools/icons/augments.json").read_text())["augments"]
    data = {a["id"]: a for a in json.loads((ROOT / "data/augments.json").read_text())["augments"]}
    for aid, motif in spec.items():
        if only and aid not in only:
            continue
        price = data[aid].get("price", {})
        free = not (price.get("cast_s", 0) or price.get("cost_pct", 0) or price.get("regen_pct", 0))
        stone, light = FREE if free else PAID
        yield aid, STYLE.format(stone=stone, motif=motif, light=light)
    missing = set(data) - set(spec)
    if missing:
        sys.exit(f"augments.json has no motif for {sorted(missing)}")


def hexagon(im):
    """Cuts a pointy-top hexagon out of the square picture, with a soft 2 px edge."""
    from PIL import Image, ImageDraw, ImageFilter
    n = im.size[0]
    big = Image.new("L", (n * 4, n * 4), 0)
    c, r = n * 2, n * 2 * 0.97
    pts = [(c + r * math.sin(math.radians(a)), c - r * math.cos(math.radians(a))) for a in range(0, 360, 60)]
    ImageDraw.Draw(big).polygon(pts, fill=255)
    mask = big.resize((n, n), Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.8))
    out = im.convert("RGBA")
    out.putalpha(mask)
    return out


def make(aid, prompt, model, force):
    out = ROOT / "game/ui/icons/augments" / f"{aid}.webp"
    raw_dir = Path(os.environ.get("ICON_RAW", "/mnt/project-files/items/icons/raw")) / "augments"
    if out.exists() and not force:
        return aid, "kept"
    raw = raw_dir / f"{aid}.png"
    raw.parent.mkdir(parents=True, exist_ok=True)
    r = subprocess.run([sys.executable, OR_PY, "image", prompt, "--model", model, "--out", str(raw), "--aspect", "1:1"],
                       capture_output=True, text=True)
    if r.returncode != 0:
        return aid, "FAILED " + (r.stderr or r.stdout)[-300:]
    written = Path(r.stdout.strip().splitlines()[-1])
    from PIL import Image
    im = Image.open(written).convert("RGB")
    w, h = im.size
    s = min(w, h)
    im = im.crop(((w - s) // 2, (h - s) // 2, (w + s) // 2, (h + s) // 2)).resize((256, 256), Image.LANCZOS)
    out.parent.mkdir(parents=True, exist_ok=True)
    hexagon(im).save(out, "WEBP", quality=88, method=6)
    return aid, "made"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--jobs", type=int, default=6)
    a = ap.parse_args()
    model = subprocess.run([sys.executable, OR_PY, "resolve", "images"], capture_output=True, text=True).stdout.strip()
    todo = list(jobs(set(a.only or [])))
    with ThreadPoolExecutor(a.jobs) as ex:
        for aid, what in ex.map(lambda j: make(j[0], j[1], model, a.force), todo):
            print(f"{aid}: {what}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Window buttons for the top bar (game/src/top_bar.rs), painted by Meta Muse via OpenRouter.

    python tools/icons/make_menu_icons.py [--only id ...] [--force] [--jobs 4]

Reads tools/icons/menu.json (a motif per window), writes the raw picture to
$ICON_RAW/menu/<id>.<ext> (default project files items/icons/raw) and the button picture
(128 px WebP, round, the glass button draws it in a disc) to game/ui/icons/menu/<id>.webp.
Needs OPEN_ROUTER_KEY and or.py (OR_PY or /mnt/project-files/tools/openrouter/or.py).
"""
import argparse, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OR_PY = os.environ.get("OR_PY", "/mnt/project-files/tools/openrouter/or.py")
STYLE = (
    "Square fantasy RPG interface icon, 1:1: {motif}, engraved in warm polished gold and brass, "
    "seen straight on, centred, filling about two thirds of the frame, on a deep midnight-blue "
    "moon-glass background with faint frosted cracks and a soft cool glow behind the symbol. "
    "One simple bold silhouette, readable at 32 pixels. Painterly premium game art, crisp edges. "
    "No border, no ring, no text, no letters, no numbers, no watermark."
)


def make(wid, prompt, model, force):
    out = ROOT / "game/ui/icons/menu" / f"{wid}.webp"
    if out.exists() and not force:
        return wid, "kept"
    raw = Path(os.environ.get("ICON_RAW", "/mnt/project-files/items/icons/raw")) / "menu" / f"{wid}.png"
    raw.parent.mkdir(parents=True, exist_ok=True)
    r = subprocess.run([sys.executable, OR_PY, "image", prompt, "--model", model, "--out", str(raw), "--aspect", "1:1"],
                       capture_output=True, text=True)
    if r.returncode != 0:
        return wid, "FAILED " + (r.stderr or r.stdout)[-300:]
    from PIL import Image
    im = Image.open(Path(r.stdout.strip().splitlines()[-1])).convert("RGB")
    w, h = im.size
    s = min(w, h)
    im = im.crop(((w - s) // 2, (h - s) // 2, (w + s) // 2, (h + s) // 2)).resize((128, 128), Image.LANCZOS)
    out.parent.mkdir(parents=True, exist_ok=True)
    im.save(out, "WEBP", quality=88, method=6)
    return wid, "made"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--jobs", type=int, default=4)
    a = ap.parse_args()
    icons = json.loads((ROOT / "tools/icons/menu.json").read_text())["icons"]
    model = subprocess.run([sys.executable, OR_PY, "resolve", "images"], capture_output=True, text=True).stdout.strip()
    if not model:
        sys.exit("no image model (OPEN_ROUTER_KEY set?)")
    todo = [(w, STYLE.format(motif=m)) for w, m in icons.items() if not a.only or w in a.only]
    with ThreadPoolExecutor(a.jobs) as ex:
        for wid, what in ex.map(lambda j: make(j[0], j[1], model, a.force), todo):
            print(f"{wid}: {what}")


if __name__ == "__main__":
    main()

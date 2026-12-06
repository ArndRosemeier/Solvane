#!/usr/bin/env python3
"""Item icons for the moon-glass inventory, painted by the image model (Meta Muse via OpenRouter).

    python tools/icons/make_item_icons.py [--only base ...] [--force] [--jobs 6] [--renders DIR]

Reads tools/icons/items.json. Items with a `ref` (held weapons and shields) are painted over a
studio render of their AssetGenerator model, `<renders>/weapon_<ref>_t1.png` (made by
AssetGenerator's tools/weapons/render.py), so the icon keeps the model's shape; skipped when the
render is missing. Writes the raw picture to $ICON_RAW/items/<base>.<ext> and the game icon
(256 px WebP) to game/ui/icons/items/<base>.webp.
"""
import argparse, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OR_PY = os.environ.get("OR_PY", "/mnt/project-files/tools/openrouter/or.py")


def make(base, item, spec, model, renders, force):
    out_icon = ROOT / "game/ui/icons/items" / f"{base}.webp"
    if out_icon.exists() and not force:
        return base, "kept"
    raw = Path(os.environ.get("ICON_RAW", "/mnt/project-files/items/icons/raw")) / "items" / f"{base}.png"
    raw.parent.mkdir(parents=True, exist_ok=True)
    cmd = [sys.executable, OR_PY, "image", "--model", model, "--out", str(raw), "--aspect", "1:1"]
    if "ref" in item:
        render = Path(renders) / f"weapon_{item['ref']}_t1.png"
        if not render.exists():
            return base, f"skipped (no render {render.name})"
        prompt = spec["ref_style"].format(subject=item["subject"])
        cmd += ["--ref", str(render)]
    else:
        prompt = spec["style"].format(subject=item["subject"])
    cmd.insert(3, prompt)
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        return base, "FAILED " + (r.stderr or r.stdout)[-300:]
    written = Path(r.stdout.strip().splitlines()[-1])
    from PIL import Image
    im = Image.open(written).convert("RGB")
    w, h = im.size
    s = min(w, h)
    im = im.crop(((w - s) // 2, (h - s) // 2, (w + s) // 2, (h + s) // 2)).resize((256, 256), Image.LANCZOS)
    out_icon.parent.mkdir(parents=True, exist_ok=True)
    im.save(out_icon, "WEBP", quality=88, method=6)
    return base, "made"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--jobs", type=int, default=6)
    ap.add_argument("--renders", default="/mnt/project-files/items/renders")
    ap.add_argument("--model")
    a = ap.parse_args()
    spec = json.loads((ROOT / "tools/icons/items.json").read_text())
    model = a.model or subprocess.run([sys.executable, OR_PY, "resolve", "images"], capture_output=True, text=True).stdout.strip()
    todo = [(b, it) for b, it in spec["items"].items() if not a.only or b in a.only]
    with ThreadPoolExecutor(a.jobs) as ex:
        for base, status in ex.map(lambda t: make(t[0], t[1], spec, model, a.renders, a.force), todo):
            print(status, base, flush=True)


if __name__ == "__main__":
    main()

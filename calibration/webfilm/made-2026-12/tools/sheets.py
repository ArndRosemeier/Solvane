"""PNGs of a still run -> full-size JPEGs (quality 92) and 4x4 contact sheets.
usage: python sheets.py <png folder> <out folder> [<script.json> for the order]"""
import json, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

W, H, BAR = 640, 360, 26


def one(job):
    src, dst = job
    try:
        im = Image.open(src).convert("RGB")
        im.save(dst, quality=92, subsampling=0, optimize=True)
        return src, im.size, im.resize((W, H), Image.LANCZOS), None
    except Exception as e:  # a half-written picture is reported, not hidden
        return src, None, None, repr(e)


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    pngs = sorted(src.glob("*.png"))
    if len(sys.argv) > 3:
        scenes = json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))["scenes"]
        want = [f"{s['name']}-{k}.png" for s in scenes for k in range(len(s["keys"]))]
        have = {p.name for p in pngs}
        print("missing:", [n for n in want if n not in have] or "none")
        rank = {n: i for i, n in enumerate(want)}
        pngs.sort(key=lambda p: rank.get(p.name, 9999))
    font = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 18)
    with ProcessPoolExecutor(6) as pool:
        done = list(pool.map(one, [(p, out / (p.stem + ".jpg")) for p in pngs]))
    for p, _, _, err in done:
        if err:
            print("BROKEN", p.name, err)
    print("sizes:", {size for _, size, _, _ in done})
    for n in range(0, len(done), 16):
        sheet = Image.new("RGB", (4 * W, 4 * (H + BAR)), (18, 18, 18))
        d = ImageDraw.Draw(sheet)
        for i, (p, _, im, _) in enumerate(done[n:n + 16]):
            x, y = i % 4 * W, i // 4 * (H + BAR)
            if im:
                sheet.paste(im, (x, y))
            d.text((x + 8, y + H + 1), p.stem, fill=(255, 255, 255), font=font)
        sheet.save(out / f"_sheet-{n // 16 + 1:02}.jpg", quality=92)
    print(len(done), "pictures,", -(-len(done) // 16), "sheets in", out)


if __name__ == "__main__":
    main()

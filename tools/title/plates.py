"""Bake the title screen's menu plates: game/assets/title/plate_<item>.png.

Each picture is a mask the plate's moon-glass material reads (game/src/title.rs,
PLATE_WGSL), not a picture to show as it is:
  red   the engraved letters (1 inside, a soft bevel at the edge),
  green a soft halo round the letters (the glow on hover),
  blue  the silver filigree border (a double line with small stars at the corners).
Letters are Cinzel Bold (game/ui/fonts, OFL). Run: python3 tools/title/plates.py
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageChops

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "game/assets/title"
FONT = ROOT / "game/ui/fonts/Cinzel-Bold.ttf"
W, H = 1024, 256
ITEMS = {"continue": "Continue", "characters": "Characters", "new": "New Character",
         "join": "Join a Friend", "quit": "Quit"}


def letters(word):
    size = 132
    while True:
        font = ImageFont.truetype(str(FONT), size)
        l, t, r, b = font.getbbox(word)
        if r - l <= W * 0.78 and b - t <= H * 0.52:
            break
        size -= 4
    m = Image.new("L", (W, H), 0)
    d = ImageDraw.Draw(m)
    l, t, r, b = font.getbbox(word)
    d.text(((W - (r - l)) / 2 - l, (H - (b - t)) / 2 - t + 4), word, fill=255, font=font)
    return m


def border():
    m = Image.new("L", (W, H), 0)
    d = ImageDraw.Draw(m)
    for inset, width in ((14, 5), (26, 2)):
        d.rounded_rectangle([inset, inset, W - 1 - inset, H - 1 - inset], radius=28 - inset // 2,
                            outline=255, width=width)
    # Little four-pointed stars at the corners and the middle of the long sides.
    def star(cx, cy, r):
        d.polygon([(cx, cy - r), (cx + r * 0.22, cy - r * 0.22), (cx + r, cy), (cx + r * 0.22, cy + r * 0.22),
                   (cx, cy + r), (cx - r * 0.22, cy + r * 0.22), (cx - r, cy), (cx - r * 0.22, cy - r * 0.22)],
                  fill=255)
    for cx, cy in ((44, 44), (W - 45, 44), (44, H - 45), (W - 45, H - 45)):
        star(cx, cy, 13)
    for cx in (W // 2,):
        star(cx, 20, 10)
        star(cx, H - 21, 10)
    return m.filter(ImageFilter.GaussianBlur(0.8))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    b = border()
    for key, word in ITEMS.items():
        m = letters(word)
        bevel = m.filter(ImageFilter.GaussianBlur(2.2))
        engraved = ImageChops.lighter(bevel, m.filter(ImageFilter.MinFilter(3)))
        halo = m.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(18))
        halo = halo.point(lambda v: min(255, int(v * 1.6)))
        Image.merge("RGB", (engraved, halo, b)).save(OUT / f"plate_{key}.png", optimize=True)
        print(OUT / f"plate_{key}.png")


if __name__ == "__main__":
    main()

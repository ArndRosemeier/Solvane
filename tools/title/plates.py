"""Bake the title screen's menu plates: game/assets/title/plate_<item>.png.

Each picture is a mask the plate's moon-glass material reads (game/src/title.rs,
PLATE_WGSL), not a picture to show as it is:
  red   the engraved letters (1 inside, a soft bevel at the edge),
  green a soft halo round the letters (the glow on hover),
  blue  the silver filigree border (a double line with small stars at the corners).
The letters come from `lettering.png` beside this script: one sheet with the five words, one per
line, painted by openai/gpt-image-2.6-sunburst (quality high, 2:3; prompt in LETTERING_PROMPT
below), so the lettering is artistic but one style for all. Run: python3 tools/title/plates.py
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageChops, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "game/assets/title"
SHEET = Path(__file__).with_name("lettering.png")
LETTERING_PROMPT = (
    "Typography sheet for a fantasy game's main menu. Pure flat black background, nothing else. "
    "Exactly five lines of text, one word group per line, centered, generous even spacing between lines, "
    "every line the same letter height and the same style: line 1 'CONTINUE', line 2 'CHARACTERS', "
    "line 3 'NEW CHARACTER', line 4 'JOIN A FRIEND', line 5 'QUIT'. Spell every word exactly. "
    "Artistic fantasy lettering in the style of an old star atlas title: refined copperplate-engraved serif "
    "capitals, slightly curved crescent-moon terminals on some strokes, small stars and dots as accents inside "
    "the letters. Solid white letters on black only, no glow, no texture, no frame, no other decoration.")
W, H = 1024, 256
ITEMS = {"continue": "Continue", "characters": "Characters", "new": "New Character",
         "quit": "Quit"}
# Plates added later, each from a sheet of its own with one line, painted by the same model with
# `lettering.png` as the reference picture (seed 2, aspect 3:2) and SINGLE_PROMPT.
SINGLES = {"settings": Path(__file__).with_name("lettering_settings.png")}
SINGLE_PROMPT = (
    "Typography sheet for a fantasy game's main menu, matching the reference sheet's lettering exactly: same "
    "copperplate-engraved serif capitals, same stroke weight, same crescent-moon terminals and small stars and "
    "dots inside the letters. Pure flat black background, nothing else. Exactly one line of text, centered: "
    "'SETTINGS'. Spell it exactly: S E T T I N G S. Same letter height as one line of the reference. Solid white "
    "letters on black only, no glow, no texture, no frame, no other decoration.")


def sheet_lines():
    """The sheet's lines of lettering, top to bottom, as greyscale crops."""
    im = Image.open(SHEET).convert("L")
    w, h = im.size
    px = im.load()
    rows = [sum(1 for x in range(0, w, 2) if px[x, y] > 60) for y in range(h)]
    lines, start = [], None
    for y, n in enumerate(rows + [0]):
        if n > 1 and start is None:
            start = y
        elif n <= 1 and start is not None:
            if y - start > 8:
                lines.append(im.crop((0, start, w, y)))
            start = None
    if len(lines) != len(ITEMS):
        raise SystemExit(f"{SHEET.name}: {len(lines)} lines of lettering, expected {len(ITEMS)}")
    return [l.crop(l.getbbox()) for l in lines]


def single_line(path):
    """A one-line sheet's lettering as a greyscale crop."""
    im = Image.open(path).convert("L").point(lambda v: v if v > 60 else 0)
    return im.crop(im.getbbox())


def letters(crop):
    """One word, fitted into the middle of the plate."""
    k = min(W * 0.8 / crop.width, H * 0.56 / crop.height)
    word = crop.resize((max(1, round(crop.width * k)), max(1, round(crop.height * k))), Image.LANCZOS)
    m = Image.new("L", (W, H), 0)
    m.paste(word, ((W - word.width) // 2, (H - word.height) // 2 + 2))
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


def write_plate(key, m, b, size=None):
    bevel = m.filter(ImageFilter.GaussianBlur(2.2))
    engraved = ImageChops.lighter(bevel, m.filter(ImageFilter.MinFilter(3)))
    halo = m.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(18))
    halo = halo.point(lambda v: min(255, int(v * 1.6)))
    mask = Image.merge("RGB", (engraved, halo, b))
    if size:
        mask = mask.resize(size, Image.LANCZOS)
    mask.save(OUT / f"plate_{key}.png", optimize=True)
    print(OUT / f"plate_{key}.png")


# The monster-density lever's tabs: a word over one, two or three beast heads. The head is
# `beast_head.png` beside this script, a silhouette by meta/muse-image-2 (seed 1, 1:1) from
# HEAD_PROMPT, thresholded.
HEAD = Path(__file__).with_name("beast_head.png")
HEAD_PROMPT = (
    "A single game icon: the head of a horned fantasy beast (a snarling gnoll or demon), seen from the "
    "front, symmetric, bold simple silhouette with two curved horns, two pointed ears and an open fanged "
    "mouth shown by small negative-space cuts, eyes as two small holes. Solid flat white shape on a pure "
    "flat black background. No shading, no gradient, no outline, no text, no frame, nothing else. "
    "Centered, filling most of the square.")
DENSITY_HEADS = {"low": 1, "normal": 2, "high": 3}


def density_plates():
    """The lever's title plate and its three tabs, in the game's engraved capitals."""
    font = ImageFont.truetype(str(ROOT / "game/ui/fonts/Cinzel-Bold.ttf"), 157)
    m = Image.new("L", (W * 2, H), 0)
    ImageDraw.Draw(m).text((W, H // 2), "MONSTER DENSITY", font=font, anchor="mm", fill=255,
                           stroke_width=2)
    write_plate("monster_density", m, border().resize(m.size, Image.LANCZOS), (512, 64))
    head = Image.open(HEAD).convert("L")
    tab_w, tab_h = W, W // 2
    for key, n in DENSITY_HEADS.items():
        m = Image.new("L", (tab_w, tab_h), 0)
        ImageDraw.Draw(m).text((tab_w // 2, int(tab_h * 0.31)), key.upper(), font=font, anchor="mm",
                               fill=255, stroke_width=2)
        size = int(tab_h * 0.36)
        face = head.resize((round(head.width * size / head.height), size), Image.LANCZOS)
        gap = int(face.width * 0.18)
        row = n * face.width + (n - 1) * gap
        x = (tab_w - row) // 2
        for _ in range(n):
            m.paste(face, (x, int(tab_h * 0.49)), face)
            x += face.width + gap
        write_plate(key, m, border().resize(m.size, Image.LANCZOS), (512, 256))


# The XP drum's faces: `XpRate::times` in rules/src/progress.rs, slowest first, and its name plate.
# Small on screen, so big figures and no filigree.
XP_RATES = ["0.2", "0.6", "1", "1.5", "2"]


def xp_plates():
    """The five faces of the XP drum and the plate under its window."""
    def plate(key, text, size, px, stroke):
        w, h = size
        font = ImageFont.truetype(str(ROOT / "game/ui/fonts/Cinzel-Bold.ttf"), px)
        m = Image.new("L", size, 0)
        ImageDraw.Draw(m).text((w // 2, h // 2), text, font=font, anchor="mm", fill=255, stroke_width=stroke)
        b = Image.new("L", size, 0)
        ImageDraw.Draw(b).rounded_rectangle([12, 12, w - 13, h - 13], radius=22, outline=255, width=6)
        write_plate(key, m, b.filter(ImageFilter.GaussianBlur(0.8)), (w // 2, h // 2))
    for i, rate in enumerate(XP_RATES):
        plate(f"xp_{i}", f"\u00d7{rate}", (768, 256), 205, 5)
    plate("xp", "XP", (512, 192), 132, 4)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    b = border()
    crops = list(zip(ITEMS, sheet_lines())) + [(k, single_line(p)) for k, p in SINGLES.items()]
    for key, crop in crops:
        write_plate(key, letters(crop), b)
    density_plates()
    xp_plates()


if __name__ == "__main__":
    main()

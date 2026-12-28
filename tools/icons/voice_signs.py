"""Draws the two microphones of the voice signs (game/src/voice_ui.rs).

They are shown about 20 pixels high, where a painted icon turns to mush, so
they are plain shapes like the skin's own glyphs: a gold microphone on its
stand, and the same one greyed and crossed out.

    python3 tools/icons/voice_signs.py
"""
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[2] / "game/ui/icons/menu"
SIZE = 128
FINE = 4  # drawn larger, then scaled down for smooth edges


def microphone(colour, crossed):
    n = SIZE * FINE
    picture = Image.new("RGBA", (n, n), (*colour, 0))
    draw = ImageDraw.Draw(picture)

    def at(*v):
        return [round(x * n) for x in v]

    pen = round(0.075 * n)
    # The head, the cup round it, the stem and the foot.
    draw.rounded_rectangle(at(0.365, 0.05, 0.635, 0.58), round(0.135 * n), fill=colour)
    draw.arc(at(0.23, 0.2, 0.77, 0.74), 0, 180, fill=colour, width=pen)
    draw.rectangle(at(0.4625, 0.72, 0.5375, 0.9), fill=colour)
    draw.rounded_rectangle(at(0.31, 0.865, 0.69, 0.94), pen // 2, fill=colour)
    if crossed:
        # Cleared to both sides first, so that the bar stands apart.
        for width, fill in [(0.2, (*colour, 0)), (0.1, (232, 74, 58, 255))]:
            draw.line(at(0.17, 0.83, 0.83, 0.17), fill=fill, width=round(width * n))
    return picture.resize((SIZE, SIZE), Image.LANCZOS)


if __name__ == "__main__":
    microphone((255, 226, 160), False).save(OUT / "voice.webp", lossless=True)
    microphone((150, 146, 140), True).save(OUT / "voice_off.webp", lossless=True)

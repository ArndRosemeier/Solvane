"""Cut the trailer from the master films: python3 trailer.py <folder of masters> <out.mp4> [height]

trailer.json names the shots in order. Their lengths are in beats of the title theme (120 a
minute), so every cut falls on the music. The last shot runs dark under the logo until the end.
"""
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

here = Path(__file__).resolve().parent
repo = here.parents[1]
FONT = repo / "website" / "fonts" / "Cinzel-Medium.ttf"
LOGO = repo / "website" / "media" / "logo.webp"
BEAT, FPS, JOIN = 0.5, 30, 0.25
X264 = "-c:v libx264 -preset medium -crf 18 -pix_fmt yuv420p".split()


def ffmpeg(*args):
    subprocess.run(["ffmpeg", "-v", "error", "-y", *map(str, args)], check=True)


def card(text, size, path, logo=False):
    """Words (and the logo over them) with a soft shadow on a clear picture."""
    w, h = size
    words = Image.new("RGBA", size)
    draw = ImageDraw.Draw(words)
    font = ImageFont.truetype(str(FONT), h // (24 if logo else 13))
    at = (w // 2, int(h * (0.72 if logo else 0.8)))
    draw.multiline_text(at, text, (255, 238, 200, 255), font, "mm", spacing=h // 40, align="center")
    if logo:
        mark = Image.open(LOGO).convert("RGBA")
        mark = mark.resize((w // 2, mark.height * (w // 2) // mark.width), Image.LANCZOS)
        words.alpha_composite(mark, ((w - mark.width) // 2, int(h * 0.36) - mark.height // 2))
    shade = Image.new("RGBA", size, (3, 8, 14, 0))
    shade.putalpha(words.getchannel("A").filter(ImageFilter.GaussianBlur(h / 36)).point(lambda a: min(225, a * 3)))
    shade.alpha_composite(words)
    shade.save(path)


def cut(job):
    """One shot, its words faded in and out over it."""
    source, start, seconds, words, dark, size, out = job
    w, h = size
    look = f"[0:v]fps={FPS},scale={w}:{h}:force_original_aspect_ratio=increase:flags=lanczos,crop={w}:{h},setsar=1"
    look += ",tpad=stop_mode=clone:stop_duration=9"
    if dark:
        look += ",eq=brightness=-0.1:saturation=0.8,gblur=sigma=6"
    inputs = ["-ss", start, "-i", source]
    if words:
        inputs += ["-loop", 1, "-framerate", FPS, "-i", words]
        leave = seconds - (1.2 if dark else 0.8)
        look += f"[v];[1:v]format=rgba,fade=in:st=0.3:d=0.6:alpha=1,fade=out:st={leave}:d=0.6:alpha=1[t];[v][t]overlay=shortest=0"
    if dark:
        look += f",fade=out:st={seconds - 1}:d=1"
    ffmpeg(*inputs, "-filter_complex", look + "[o]", "-map", "[o]", "-frames:v", round(seconds * FPS), *X264, out)


def main(folder, out, height=1080):
    plan = json.loads((here / "trailer.json").read_text())
    size = (int(height) * 16 // 9, int(height))
    (a, a0, a1), (b, b0, b1) = plan["music"]
    total = (a1 - a0) + (b1 - b0) - JOIN
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        jobs, at = [], 0.0
        for k, shot in enumerate([*plan["shots"], plan["end"]]):
            last = shot is plan["end"]
            seconds = total - at if last else shot["beats"] * BEAT
            words = tmp / f"{k}.png" if shot.get("card") else None
            if words:
                card(shot["card"], size, words, last)
            jobs.append((Path(folder) / f"{shot['clip']}.mp4", shot["from"], seconds, words, last, size, tmp / f"{k:02}.mp4"))
            print(f"{at:6.1f}  {shot['clip']}")
            at += seconds
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(cut, jobs))
        (tmp / "list.txt").write_text("".join(f"file '{j[-1].as_posix()}'\n" for j in jobs))
        sound = (f"[1:a]atrim={a0}:{a1},asetpts=PTS-STARTPTS[a];[2:a]atrim={b0}:{b1},asetpts=PTS-STARTPTS[b];"
                 f"[a][b]acrossfade=d={JOIN},afade=out:st={total - 1.5}:d=1.5,volume=5.5dB[s]")
        ffmpeg("-f", "concat", "-safe", 0, "-i", tmp / "list.txt", "-i", repo / a, "-i", repo / b, "-filter_complex", sound,
               "-map", "0:v", "-map", "[s]", "-c:v", "libx264", "-preset", "slow", "-crf", 23, "-maxrate", "8M", "-bufsize", "16M",
               "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-t", total, "-movflags", "+faststart", out)


if __name__ == "__main__":
    main(*sys.argv[1:])

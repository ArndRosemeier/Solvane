"""Cut the master films for the page: python3 web.py <folder of masters> [clip ...]

web.json names the part of each film to show and the moment of its still.
Writes website/video/<clip>.mp4, <clip>-small.mp4 and media/scenes/<clip>.webp, <clip>-small.webp.
"""
import json
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
site = here.parents[1] / "website"
H264 = "-an -c:v libx264 -preset slow -pix_fmt yuv420p -movflags +faststart".split()


def ffmpeg(*args):
    subprocess.run(["ffmpeg", "-v", "error", "-y", *map(str, args)], check=True)


def cut(master, clip, part):
    video, scenes = site / "video", site / "media" / "scenes"
    span = ["-ss", part["from"], "-t", part["to"] - part["from"], "-i", master]
    for name, width, crf, rate in ((clip, 1920, 25, "6M"), (f"{clip}-small", 960, 27, "2M")):
        ffmpeg(*span, "-vf", f"scale={width}:-2:flags=lanczos", *H264, "-crf", crf, "-maxrate", rate, "-bufsize", "12M", video / f"{name}.mp4")
    for name, width, quality in ((clip, 2560, 82), (f"{clip}-small", 480, 80)):
        ffmpeg("-ss", part["still"], "-i", master, "-frames:v", 1, "-vf", f"scale={width}:-2:flags=lanczos",
               "-quality", quality, scenes / f"{name}.webp")


def main(folder, *names):
    cuts = json.loads((here / "web.json").read_text())
    for name in ("video", "media/scenes"):
        (site / name).mkdir(parents=True, exist_ok=True)
    for clip in names or cuts:
        cut(Path(folder) / f"{cuts[clip].get('master', clip)}.mp4", clip, cuts[clip])
        print(clip, (site / "video" / f"{clip}.mp4").stat().st_size // 1024, "KB")


if __name__ == "__main__":
    main(*sys.argv[1:])

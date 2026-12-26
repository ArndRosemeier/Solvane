"""Film frames -> mp4 and a 4x3 contact sheet for every scene.
usage: python clips.py <film out folder> <clips folder> [--delete-frames] [--watch] [--six]
--six: 6 frames (3x2) on a sheet instead of 12.
--watch: beside a running film, one scene at a time and at low priority, each as soon as
the game has begun the next one (or has ended), until the run's lock file is gone.
A scene is a folder of 00000.png, 00001.png ... Frames go only with --delete-frames,
and only when the mp4 decodes without an error to exactly as many frames as there are PNGs."""
import re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import imageio_ffmpeg
from PIL import Image, ImageDraw, ImageFont

FF = imageio_ffmpeg.get_ffmpeg_exe()
LOCK = Path("C:/Projekte/_runs/webfilm-test.lock")
SHOTS = 6 if "--six" in sys.argv else 12
COLS = SHOTS // 3 if SHOTS == 12 else 3
LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS if "--watch" in sys.argv else 0
THREADS = ["-threads", "8"] if "--watch" in sys.argv else []


def decoded(mp4):
    r = subprocess.run([FF, "-hide_banner", "-v", "error", "-stats", "-i", str(mp4), "-f", "null", "-"],
                       capture_output=True, text=True, creationflags=LOW)
    n = re.findall(r"frame=\s*(\d+)", r.stderr)
    errors = [l for l in re.split(r"[\r\n]+", r.stderr) if l.strip() and not l.startswith("frame=")]
    return (int(n[-1]) if n else 0), errors, r.returncode


def sheet(frames, dst):
    w, h, bar = 640, 360, 24
    font = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 16)
    out = Image.new("RGB", (COLS * w, SHOTS // COLS * (h + bar)), (18, 18, 18))
    d = ImageDraw.Draw(out)
    for i in range(SHOTS):
        p = frames[round(i * (len(frames) - 1) / (SHOTS - 1))]
        x, y = i % COLS * w, i // COLS * (h + bar)
        with Image.open(p) as im:
            out.paste(im.convert("RGB").resize((w, h), Image.LANCZOS), (x, y))
        d.text((x + 8, y + h + 1), f"{p.stem}  {int(p.stem) / 30:.1f} s", fill=(255, 255, 255), font=font)
    out.save(dst, quality=92)


def scene(folder, clips):
    frames = sorted(folder.glob("*.png"))
    if [p.stem for p in frames] != [f"{i:05}" for i in range(len(frames))]:
        return folder, False, "frames are not numbered without gaps"
    mp4 = clips / (folder.name + ".mp4")
    if not mp4.exists():
        r = subprocess.run([FF, "-hide_banner", "-v", "error", "-y", "-framerate", "30", "-i", str(folder / "%05d.png"),
                            "-vf", "scale=1920:1080:flags=lanczos", "-c:v", "libx264", *THREADS, "-crf", "18", "-preset", "slow",
                            "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", str(mp4)],
                           capture_output=True, text=True, creationflags=LOW)
        if r.returncode or r.stderr.strip():
            return folder, False, f"ffmpeg {r.returncode}: {r.stderr.strip()[-400:]}"
    sheet(frames, clips / (folder.name + ".jpg"))
    n, errors, code = decoded(mp4)
    ok = code == 0 and not errors and n == len(frames)
    return folder, ok, f"{len(frames)} PNGs, {n} frames in the mp4, {mp4.stat().st_size / 1e6:.1f} MB {errors[:2] or ''}"


def keep(folder):
    """Every sixth picture as a 2560 wide jpg in out/stills/<scene>, to choose the page's big stills from."""
    to = folder.parent.parent / "stills" / folder.name
    to.mkdir(parents=True, exist_ok=True)
    for old in to.glob("*.jpg"):
        old.unlink()

    def one(p):
        with Image.open(p) as im:
            im.convert("RGB").resize((2560, 1440), Image.LANCZOS).save(to / (p.stem + ".jpg"), quality=92, subsampling=0)
    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, sorted(folder.glob("*.png"))[::6]))


def report(folder, ok, why):
    print("OK    " if ok else "FAILED", folder.name, "-", why, flush=True)
    if ok and "--delete-frames" in sys.argv:
        keep(folder)
        for p in folder.glob("[0-9][0-9][0-9][0-9][0-9].png"):
            p.unlink()
        print("       frames deleted", flush=True)


def with_frames(src):
    return [f for f in sorted(src.iterdir()) if f.is_dir() and any(f.glob("*.png"))]


def watch(src, clips):
    tried = set()
    while True:
        running = LOCK.exists()
        log = src / "stdout.txt"
        said = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        began = re.findall(r"^film: (\S+) at \[", said, re.M)
        # The scene the game is on, and one whose last pictures may still be on their way.
        ready = began[:-1] if running else began
        for name in [n for n in ready if n not in tried]:
            folder = src / name
            if not folder.exists():  # stills, or a scene the game skipped
                tried.add(name)
                continue
            newest = max((p.stat().st_mtime for p in folder.glob("*.png")), default=0)
            if time.time() - newest < 5:
                continue
            tried.add(name)
            report(*(scene(folder, clips) if newest else (folder, False, "no frames")))
        if not running and all(n in tried for n in began):
            return
        time.sleep(3)


def main():
    src, clips = Path(sys.argv[1]), Path(sys.argv[2])
    clips.mkdir(parents=True, exist_ok=True)
    if "--watch" in sys.argv:
        return watch(src, clips)
    with ThreadPoolExecutor(3) as pool:
        for result in pool.map(lambda f: scene(f, clips), with_frames(src)):
            report(*result)


if __name__ == "__main__":
    main()

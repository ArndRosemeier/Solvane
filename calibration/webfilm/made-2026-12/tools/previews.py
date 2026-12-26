"""previews.py <out folder> <clip>[:from[:to]]...: small web previews (1280 wide, H.264, under 6 MB) of finished clips."""
import re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import imageio_ffmpeg
FF = imageio_ffmpeg.get_ffmpeg_exe(); CLIPS = Path("C:/Projekte/_runs/webfilm/out/clips"); LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS
def run(*a): return subprocess.run([FF, "-hide_banner", *a], capture_output=True, text=True, creationflags=LOW)
def one(spec):
    name, start, end = (spec.split(":") + ["", ""])[:3]
    out = Path(sys.argv[1]) / (name + ".mp4"); cut = (["-ss", start] if start else []) + (["-to", end] if end else [])
    for crf in (24, 26, 28, 30, 32):
        r = run("-v", "error", "-y", *cut, "-i", str(CLIPS / (name + ".mp4")), "-vf", "scale=1280:-2:flags=lanczos", "-r", "30",
                "-c:v", "libx264", "-threads", "4", "-crf", str(crf), "-preset", "slow", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", str(out))
        if r.returncode or r.stderr.strip(): return f"FAILED {name}: {r.stderr.strip()[-300:]}"
        if out.stat().st_size <= 6_000_000: break
    d = run("-v", "error", "-stats", "-i", str(out), "-f", "null", "-"); n = re.findall(r"frame=\s*(\d+)", d.stderr)
    return f"{name}: crf {crf}, {int(n[-1]) / 30:.1f} s, {out.stat().st_size / 1e6:.1f} MB"
if __name__ == "__main__":
    Path(sys.argv[1]).mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(2) as p: print(*p.map(one, sys.argv[2:]), sep="\n")

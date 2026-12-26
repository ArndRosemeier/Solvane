"""page_masters.py: out/page-masters = the folder of masters for web.py and trailer.py: the wars trimmed like their previews, links to all other masters."""
import json, os, re, subprocess, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import imageio_ffmpeg
FF = imageio_ffmpeg.get_ffmpeg_exe(); LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS
C = Path("out/clips"); O = Path("out/page-masters"); O.mkdir(exist_ok=True); F = Path("page")  # web.json and trailer.json of the page branch
CUTS = {"war-downs": (0, 26.5), "war-korrath": (12, 42), "war-coast": (0, 17.8), "war-flats": (0, 12.5), "war-marches": (6.5, 22.6), "fight-elemental": (2.6, 9.2)}
def ff(*a): return subprocess.run([FF, "-hide_banner", *map(str, a)], capture_output=True, text=True, creationflags=LOW)
def frames(p): return int(re.findall(r"frame=\s*(\d+)", ff("-v", "error", "-stats", "-i", p, "-f", "null", "-").stderr)[-1])
def cut(n):
    a, b = CUTS[n]; o = O / (n + ".mp4")
    if not (o.exists() and o.stat().st_mtime > (C / (n + ".mp4")).stat().st_mtime):
        r = ff("-v", "error", "-y", "-ss", a, "-to", b, "-i", C / (n + ".mp4"), "-r", 30, "-c:v", "libx264", "-threads", 4, "-crf", 12, "-preset", "medium", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", o)
        if r.returncode: return f"FAILED {n}: {r.stderr[-300:]}"
    p = Path("C:/Projekte/Solvane-webpics/calibration/webfilm/incoming/preview") / (n + ".mp4")
    return f"{n}: {frames(o)} pictures, preview {frames(p)}, {o.stat().st_size / 1e6:.0f} MB"
names = {v.get("master", k) for k, v in json.load(open(F / "web.json")).items()}
def walk(x):
    if isinstance(x, dict):
        for k, v in x.items():
            if k in ("clip", "master", "film", "file") and isinstance(v, str): yield v
            yield from walk(v)
    elif isinstance(x, list):
        for v in x: yield from walk(v)
names |= set(walk(json.load(open(F / "trailer.json"))))
for n in sorted(names - set(CUTS)):
    s, d = C / (n + ".mp4"), O / (n + ".mp4")
    if not s.exists(): print("MISSING master", n); continue
    if d.exists(): d.unlink()
    os.link(s, d)
with ThreadPoolExecutor(2) as p: print(*p.map(cut, CUTS), sep="\n")
print(len(list(O.glob("*.mp4"))), "masters in", O)

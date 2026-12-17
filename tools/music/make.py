#!/usr/bin/env python3
"""Makes the background music of data/soundtrack.json with Google Lyria through OpenRouter.

    python tools/music/make.py generate --raw <dir> [--only id,id] [--jobs 4]   missing raw tracks (MP3 as Lyria sends them)
    python tools/music/make.py encode --raw <dir>                             raw -> assets/music/<id>.ogg, levelled; writes `seconds`
    python tools/music/make.py lengths                                        only writes each piece's `seconds` into the data
    python tools/music/make.py check                                          every track of the data has its file

The prompt of a track is its `prompt` between the two halves of `made_with.frames[kind]`; the
model is `made_with.model`. A track that exists is never made again: delete its raw file to
have a new take. The key comes from OPEN_ROUTER_KEY and is never printed. Needs ffmpeg.
"""
import argparse, base64, json, os, re, subprocess, sys, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data" / "soundtrack.json"
OUT = ROOT / "assets" / "music"


def data():
    return json.loads(DATA.read_text(encoding="utf-8"))


def prompt_of(d, track):
    before, after = d["made_with"]["frames"][track["kind"]]
    return f"{before} {track['prompt']} {after}"


def lyria(prompt, model, timeout=900):
    """One piece as bytes. Lyria only sends audio streamed; the base64 parts are joined, then decoded once."""
    key = os.environ.get("OPEN_ROUTER_KEY") or os.environ.get("OPENROUTER_API_KEY")
    if not key:
        sys.exit("Set OPEN_ROUTER_KEY")
    body = {"model": model, "messages": [{"role": "user", "content": prompt}], "stream": True,
            "modalities": ["text", "audio"]}
    req = urllib.request.Request("https://openrouter.ai/api/v1/chat/completions", data=json.dumps(body).encode(),
                                 headers={"Authorization": "Bearer " + key, "Content-Type": "application/json"})
    parts = []
    with urllib.request.urlopen(req, timeout=timeout) as r:
        for line in r:
            line = line.strip()
            if not line.startswith(b"data:") or line[5:].strip() == b"[DONE]":
                continue
            try:
                j = json.loads(line[5:])
            except ValueError:
                continue
            if "error" in j:
                raise RuntimeError(json.dumps(j["error"])[:400])
            for c in j.get("choices", []):
                a = (c.get("delta") or {}).get("audio") or {}
                if a.get("data"):
                    parts.append(a["data"])
    return base64.b64decode("".join(parts))


def seconds(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
                         capture_output=True, text=True)
    return float(out.stdout.strip() or 0)


def generate(args):
    d = data()
    raw = Path(args.raw)
    raw.mkdir(parents=True, exist_ok=True)
    only = set(args.only.split(",")) if args.only else None
    todo = [t for t in d["tracks"] if t["kind"] != "score" and not (raw / f"{t['id']}.mp3").exists() and (not only or t["id"] in only)]
    print(len(todo), "to make")

    def one(t):
        path = raw / f"{t['id']}.mp3"
        for attempt in range(4):
            try:
                b = lyria(prompt_of(d, t), d["made_with"]["model"])
                if len(b) < 200_000:
                    raise RuntimeError(f"only {len(b)} bytes")
                tmp = path.with_suffix(".part")
                tmp.write_bytes(b)
                s = seconds(tmp)
                if s < 60:
                    raise RuntimeError(f"only {s:.0f} s")
                tmp.rename(path)
                return f"{t['id']}: {s:.0f} s"
            except Exception as e:  # a refused or cut-off take: try again
                err = e
                time.sleep(5 * (attempt + 1))
        return f"{t['id']}: FAILED {err}"

    with ThreadPoolExecutor(args.jobs) as pool:
        for line in pool.map(one, todo):
            print(line, flush=True)


def loudness(path):
    """Integrated loudness (LUFS) and true peak (dBTP)."""
    err = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", str(path), "-af", "ebur128=peak=true",
                          "-f", "null", "-"], capture_output=True, text=True).stderr
    tail = err[err.rfind("Summary:"):]
    i = float(re.search(r"I:\s+(-?[\d.]+) LUFS", tail).group(1))
    peak = float(re.search(r"Peak:\s+(-?[\d.]+) dBFS", tail).group(1))
    return i, peak


def encode(args):
    d = data()
    raw = Path(args.raw)
    OUT.mkdir(parents=True, exist_ok=True)
    target = d["made_with"]["loudness_lufs"]

    def one(t):
        if t["kind"] == "score":
            return None
        src, dst = raw / f"{t['id']}.mp3", OUT / f"{t['id']}.ogg"
        if not src.exists():
            return f"{t['id']}: no raw file"
        if dst.exists() and not args.force:
            return None
        i, peak = loudness(src)
        gain = min(target - i, -1.0 - peak)  # one gain for the whole piece: its own dynamics stay
        trim = "silenceremove=start_periods=1:start_threshold=-55dB:start_silence=0.3," \
               "areverse,silenceremove=start_periods=1:start_threshold=-55dB:start_silence=1.0,areverse"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(src), "-af", f"{trim},volume={gain:.2f}dB",
                        "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", str(d["made_with"]["vorbis_quality"]),
                        "-ar", "44100", "-ac", "2", str(dst)], check=True)
        return f"{t['id']}: {i:.1f} LUFS, peak {peak:.1f}, gain {gain:+.1f} dB, {seconds(dst):.0f} s, {dst.stat().st_size // 1024} KB"

    with ThreadPoolExecutor(args.jobs) as pool:
        for line in pool.map(one, d["tracks"]):
            if line:
                print(line, flush=True)
    lengths(args)


def lengths(_):
    """Write each piece's length into the data (the game reads `seconds`), leaving the file's layout alone."""
    text = DATA.read_text(encoding="utf-8")
    for t in data()["tracks"]:
        path = OUT / f"{t['id']}.ogg"
        if path.exists():
            text, n = re.subn(r'("id": "%s",.*?"seconds": )[\d.]+' % re.escape(t["id"]),
                              lambda m: m.group(1) + f"{seconds(path):.1f}", text, count=1)
            if n != 1:
                sys.exit(f"{t['id']}: no `seconds` after its id in {DATA}")
    DATA.write_text(text, encoding="utf-8")


def check(_):
    d = data()
    missing = [t["id"] for t in d["tracks"] if not (OUT / f"{t['id']}.ogg").exists()]
    extra = sorted(p.name for p in OUT.glob("*.ogg") if p.stem not in {t["id"] for t in d["tracks"]})
    total = sum((OUT / f"{t['id']}.ogg").stat().st_size for t in d["tracks"] if t["id"] not in missing)
    wrong = [t["id"] for t in d["tracks"] if t["id"] not in missing
             and abs(seconds(OUT / f"{t['id']}.ogg") - t["seconds"]) > 0.5]
    print(len(d["tracks"]), "tracks,", total // (1 << 20), "MB; missing:", missing, "not in the data:", extra,
          "wrong `seconds`:", wrong)
    sys.exit(1 if missing or extra or wrong else 0)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name, fn in (("generate", generate), ("encode", encode), ("lengths", lengths), ("check", check)):
        p = sub.add_parser(name)
        p.set_defaults(fn=fn)
        if name in ("generate", "encode"):
            p.add_argument("--raw", required=True)
            p.add_argument("--jobs", type=int, default=4)
        if name == "generate":
            p.add_argument("--only")
        if name == "encode":
            p.add_argument("--force", action="store_true")
    args = ap.parse_args()
    args.fn(args)


if __name__ == "__main__":
    main()

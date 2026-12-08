"""Has an audio-understanding model listen to the takes of the beds.

A bed must be plain, even air: no voice, bark, bell or other single event
may stand out in it (Arnd, 2026-12-08: a bark baked into a loop comes back
every round). Claude cannot hear, and measuring levels misses a quiet bark,
so a model that can listen says what it hears in each take, cut as the loop
would be. The answers go to `heard.json` beside this file; make.py keeps
only takes heard as PLAIN for a calm set (`BED` in catalogue.py).

    python tools/sounds/listen.py --raw <raw dir> [--only ambience/bed_] [--again]

Needs OPEN_ROUTER_KEY. About a tenth of a cent a take.
"""

import argparse
import base64
import concurrent.futures as cf
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import catalogue  # noqa: E402
import make  # noqa: E402

HEARD = os.path.join(os.path.dirname(os.path.abspath(__file__)), "heard.json")
# A model that takes audio in; the alias follows the family's newest.
MODEL = "~google/gemini-flash-latest"
QUESTION = (
    "This clip is meant to be a quiet, plain background ambience bed for a game: even air "
    "with nothing that stands out, looped. List every sound you hear, with times in seconds "
    "for anything distinct. Then on the last line write exactly one of: VERDICT: PLAIN "
    "(nothing stands out: no voices, speech, murmur, laughter, applause, snoring, dogs, single "
    "bird calls, bells, tools, footsteps, knocks, vehicles or other single events) or "
    "VERDICT: EVENTS (name them). Be brief."
)


def mp3_of(x):
    """The cut loop as MP3 bytes (never decoded as text)."""
    x = x if x.ndim == 1 else x.mean(axis=1)
    return subprocess.run(
        ["ffmpeg", "-v", "error", "-f", "f32le", "-ac", "1", "-ar", str(make.RATE), "-i", "-",
         "-f", "mp3", "-b:a", "96k", "-"],
        check=True,
        capture_output=True,
        input=x.astype(np.float32).tobytes(),
    ).stdout


def ask(mp3):
    key = os.environ.get("OPEN_ROUTER_KEY") or os.environ["OPENROUTER_API_KEY"]
    body = json.dumps({
        "model": MODEL,
        "max_tokens": 4000,
        "messages": [{"role": "user", "content": [
            {"type": "text", "text": QUESTION},
            {"type": "input_audio", "input_audio": {"data": base64.b64encode(mp3).decode(), "format": "mp3"}},
        ]}],
    }).encode()
    for attempt in range(6):
        req = urllib.request.Request(
            "https://openrouter.ai/api/v1/chat/completions",
            data=body,
            headers={"Authorization": "Bearer " + key, "Content-Type": "application/json"},
        )
        try:
            d = json.load(urllib.request.urlopen(req, timeout=180))
            text = (d["choices"][0]["message"].get("content") or "").strip()
            if text:
                return d.get("model", MODEL), text
        except urllib.error.HTTPError as e:
            if e.code not in (408, 429, 500, 502, 503, 504):
                raise RuntimeError("HTTP %d: %s" % (e.code, e.read()[:200].decode("utf8", "replace")))
        except (urllib.error.URLError, TimeoutError):
            pass
        time.sleep(2 + 3 * attempt)
    raise RuntimeError("no answer")


def verdict(text):
    m = re.search(r"VERDICT:\s*(PLAIN|EVENTS)", text)
    return m.group(1) if m else "UNCLEAR"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--raw", required=True)
    ap.add_argument("--only", default="ambience/bed_")
    ap.add_argument("--again", action="store_true", help="listen again to takes already heard")
    ap.add_argument("--jobs", type=int, default=6)
    args = ap.parse_args()
    heard = json.load(open(HEARD)) if os.path.exists(HEARD) else {}
    todo = []
    for s in catalogue.sets():
        if not s.get("calm") or not s["id"].startswith(args.only):
            continue
        for t in s["takes"]:
            raw = os.path.join(args.raw, t["id"] + ".mp3")
            if os.path.exists(raw) and (args.again or t["id"] not in heard):
                todo.append((t["id"], raw))

    def one(job):
        tid, raw = job
        cut = make.cut_loop(make.decode(raw))
        if cut is None:
            return tid, None
        model, text = ask(mp3_of(cut))
        return tid, dict(verdict=verdict(text), model=model, heard=text)

    failed = 0
    with cf.ThreadPoolExecutor(args.jobs) as pool:
        futures = [pool.submit(one, j) for j in todo]
        for f in cf.as_completed(futures):
            try:
                tid, h = f.result()
            except Exception as e:  # one take failing is reported, the rest go on
                failed += 1
                print("FAILED", e, flush=True)
                continue
            if h:
                heard[tid] = h
                print("%-34s %s" % (tid, h["verdict"]), flush=True)
    with open(HEARD, "w") as f:
        json.dump(dict(sorted(heard.items())), f, indent=1, ensure_ascii=False)
        f.write("\n")
    print("%d listened to, %d failed" % (len(todo) - failed, failed))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Make the game's sound effects from the catalogue (tools/sounds/catalogue.py).

Two steps, both safe to run again (the first skips the takes it has, the
second writes the same files from the same takes):

  python3 tools/sounds/make.py generate --raw <dir> [--only <prefix>] [--jobs 4]
      asks ByteDance Seed Audio (through OpenRouter, key in OPEN_ROUTER_KEY)
      for every take of the catalogue and keeps the answers as <dir>/<id>.mp3.
  python3 tools/sounds/make.py process --raw <dir> [--only <prefix>]
      cuts, cleans and levels the takes into assets/sounds/<set>_<n>.ogg and
      writes assets/sounds/manifest.json (prompt, model, length and level of
      each file). Only the sets data/sounds.json names are written: a sound
      the game does not play is not shipped.

A take is one answer of the model. How it becomes game sounds is its `mode`:
  one    one sound: silence cut from both ends, capped at `cap` seconds
  split  several events in one take (footsteps, hammer blows): each event
         becomes a sound of its own, the `n` most typical ones are kept
  loop   a steady bed: the tail is crossfaded into the head, so it loops
         without a seam (stereo)
Needs ffmpeg and numpy. Nothing here is used by the game at run time.
"""
import argparse
import concurrent.futures as cf
import json
import os
import random
import subprocess
import sys
import time
import urllib.error
import urllib.request

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
OUT = os.path.join(ROOT, "assets", "sounds")
MODEL = "bytedance-seed/seed-audio-1-5"
RATE = 44100

sys.path.insert(0, HERE)
import catalogue  # noqa: E402


# ---------------------------------------------------------------- generate

def ask(prompt, out, tries=14):
    body = json.dumps({"model": MODEL, "input": prompt, "response_format": "mp3"}).encode()
    last = ""
    for i in range(tries):
        req = urllib.request.Request(
            "https://openrouter.ai/api/v1/audio/speech",
            data=body,
            headers={
                "Authorization": "Bearer " + os.environ["OPEN_ROUTER_KEY"],
                "Content-Type": "application/json",
            },
        )
        try:
            with urllib.request.urlopen(req, timeout=240) as r:
                data = r.read()  # bytes, never text
            if len(data) < 2000:
                raise RuntimeError("answer of %d bytes" % len(data))
            os.makedirs(os.path.dirname(out), exist_ok=True)
            with open(out + ".part", "wb") as f:
                f.write(data)
            os.replace(out + ".part", out)
            return
        except urllib.error.HTTPError as e:
            last = "HTTP %d %s" % (e.code, e.read()[:200].decode("utf-8", "replace"))
            if e.code not in (408, 429, 500, 502, 503, 504, 520, 524):
                raise RuntimeError(last)
        except Exception as e:  # network trouble: try again
            last = repr(e)
        if os.environ.get("SOUNDS_VERBOSE"):
            print("  retry %d: %s" % (i + 1, last[:120]), flush=True)
        time.sleep(min(20, 2 + 2 * i) * (0.7 + 0.6 * random.random()))
    raise RuntimeError("gave up: " + last)


def generate(args):
    takes = [t for t in catalogue.takes() if t["id"].startswith(args.only or "")]
    todo = [t for t in takes if not os.path.exists(os.path.join(args.raw, t["id"] + ".mp3"))]
    print("%d takes, %d to make" % (len(takes), len(todo)), flush=True)

    def run(t):
        try:
            ask(t["prompt"], os.path.join(args.raw, t["id"] + ".mp3"))
            return t["id"], None
        except Exception as e:
            return t["id"], str(e)

    failed = 0
    with cf.ThreadPoolExecutor(args.jobs) as ex:
        for n, (tid, err) in enumerate(ex.map(run, todo), 1):
            if err:
                failed += 1
                print("FAILED %s: %s" % (tid, err), flush=True)
            elif n % 20 == 0:
                print("%d/%d" % (n, len(todo)), flush=True)
    print("done, %d failed" % failed, flush=True)
    return 1 if failed else 0


# ----------------------------------------------------------------- process

def decode(path):
    """The take as float frames (n, 2) at RATE."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
        check=True,
        capture_output=True,
    ).stdout
    return np.frombuffer(raw, dtype=np.float32).reshape(-1, 2).astype(np.float64)


def encode(x, path, quality):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    ch = 1 if x.ndim == 1 else 2
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", str(ch), "-ar", str(RATE), "-i", "-",
         "-c:a", "libvorbis", "-q:a", str(quality), "-map_metadata", "-1", "-bitexact", path],
        check=True,
        input=x.astype(np.float32).tobytes(),
    )


WIN = int(RATE * 0.005)


def envelope_db(mono):
    """Level per 5 ms window, in dB."""
    n = len(mono) // WIN
    if n == 0:
        return np.array([-120.0])
    rms = np.sqrt(np.mean(mono[: n * WIN].reshape(n, WIN) ** 2, axis=1))
    return 20 * np.log10(np.maximum(rms, 1e-6))


def fade(x, a, b):
    """Fade in over a seconds and out over b seconds."""
    x = x.copy()
    na, nb = min(int(a * RATE), len(x) // 2), min(int(b * RATE), len(x) // 2)
    if na:
        ramp = np.linspace(0, 1, na)
        x[:na] = (x[:na].T * ramp).T
    if nb:
        ramp = np.linspace(1, 0, nb) ** 2
        x[-nb:] = (x[-nb:].T * ramp).T
    return x


def level(x, target_db, loop):
    """Bring the loud part to target_db (RMS), with peaks kept below -1 dB."""
    mono = x if x.ndim == 1 else x.mean(axis=1)
    env = envelope_db(mono)
    if loop:
        rms_db = 10 * np.log10(np.mean(10 ** (env / 10)))
    else:
        # The loudest 300 ms: a short blow and a long growl then sound equally loud.
        k = max(1, min(len(env), 60))
        top = np.sort(env)[-k:]
        rms_db = 10 * np.log10(np.mean(10 ** (top / 10)))
    gain = 10 ** ((target_db - rms_db) / 20)
    peak = np.max(np.abs(x)) * gain
    # Crackles and clicks may stand up to 9 dB over full scale before the
    # gain gives way; the limiter then rounds them off.
    if peak > 2.8:
        gain *= 2.8 / peak
    return limit(x * gain)


def limit(x, knee=0.6, top=0.89):
    """Soft limit: below the knee untouched, above it bent to stay under top."""
    a = np.abs(x)
    over = a > knee
    if not over.any():
        return x
    y = x.copy()
    y[over] = np.sign(x[over]) * (knee + (top - knee) * np.tanh((a[over] - knee) / (top - knee)))
    return y


def cut_one(mono, cap, tail_db=-42.0, gap_s=0.35, whole=False):
    """One sound out of a take: everything it holds (`whole`), else its
    strongest event (a take that repeats itself gives one sound, not three)."""
    env = envelope_db(mono)
    peak = env.max()
    if whole:
        loud = np.nonzero(env > max(peak - 38.0, -62.0))[0]
        if len(loud) == 0:
            return None
        start = max(0, loud[0] * WIN - int(0.004 * RATE))
        quiet = np.nonzero(env > max(peak + tail_db, -66.0))[0]
        end = min(len(mono), (quiet[-1] + 1) * WIN + int(0.03 * RATE))
    else:
        evs = events(mono, min_gap_s=gap_s, max_s=cap, ring_db=-tail_db)
        if not evs:
            return None
        start, end, _ = max(evs, key=lambda e: float(np.sum(mono[e[0] : e[1]] ** 2)))
    end = min(end, start + int(cap * RATE))
    cut = mono[start:end]
    if len(cut) < int(0.03 * RATE):
        return None
    return fade(cut, 0.002, min(0.12, 0.3 * len(cut) / RATE))


def events(mono, min_gap_s=0.09, max_s=1.2, ring_db=40.0):
    """The separate events of a take: (start, end) in samples."""
    env = envelope_db(mono)
    peak = env.max()
    on = env > max(peak - 26.0, -55.0)
    gap = int(min_gap_s / 0.005)
    out, i, n = [], 0, len(env)
    while i < n:
        if not on[i]:
            i += 1
            continue
        j, last = i, i
        while j < n and j - last <= gap:
            if on[j]:
                last = j
            j += 1
        # The ring-out after the last loud window, down to 40 dB under this event's peak.
        ev_peak = env[i : last + 1].max()
        k = last
        while k + 1 < n and env[k + 1] > ev_peak - ring_db and not (k + 1 > last + gap and on[k + 1]):
            k += 1
            if (k - i) * 0.005 > max_s:
                break
        out.append((max(0, i * WIN - int(0.004 * RATE)), min(len(mono), (k + 1) * WIN), ev_peak))
        i = max(j, k + 1)
    return out


def cut_split(mono, cap):
    """The separate events of a take, the most typical first. A take that
    runs on without gaps (a rustle, not steps) gives none."""
    evs = [e for e in events(mono, max_s=cap * 3) if 0.04 * RATE < (e[1] - e[0]) <= cap * RATE]
    if not evs:
        return []
    top = max(e[2] for e in evs)
    evs = [e for e in evs if e[2] > top - 14.0]
    peaks = np.array([e[2] for e in evs])
    lens = np.array([(e[1] - e[0]) / RATE for e in evs])
    score = np.abs(peaks - np.median(peaks)) / 6.0 + np.abs(lens - np.median(lens)) / max(np.median(lens), 0.05)
    out = []
    for k in np.argsort(score):
        s, e, _ = evs[k]
        out.append(fade(mono[s:e], 0.002, min(0.06, 0.3 * (e - s) / RATE)))
    return out


def centroid(x):
    """Where a sound's energy sits in pitch, Hz (bright clicks high, thuds low)."""
    X = np.abs(np.fft.rfft(x))
    f = np.fft.rfftfreq(len(x), 1.0 / RATE)
    return float((X * f).sum() / max(X.sum(), 1e-9))


def cut_short(x):
    """A cut that ends while it is still loud: the event was chopped (just
    before cut_split's closing fade, 70 ms from the end, still within 15 dB
    of its peak)."""
    env = envelope_db(x)
    return len(env) < 20 or env[-15:-12].mean() > env.max() - 15.0


def soften(x):
    """Quiet foley (footsteps): rumble under 110 Hz and hiss over 9 kHz
    gone, the boomy stomp around 200 Hz and the bright click above 3.5 kHz
    each tamed, the click of the attack eased, and the tail faded out where
    it has died away (45 dB under its peak). No compression: squeezing the
    attack made steps denser and read louder, not softer. Done on
    the spectrum: these cuts are a few hundred milliseconds long."""
    n = len(x)
    pad = 1 << int(np.ceil(np.log2(n + 2048)))
    X = np.fft.rfft(x, pad)
    f = np.maximum(np.fft.rfftfreq(pad, 1.0 / RATE), 1.0)
    hp = 1.0 / np.sqrt(1.0 + (110.0 / f) ** 4)
    lp = 1.0 / np.sqrt(1.0 + (f / 9000.0) ** 4)
    octave = np.log2(f)
    boom = 10 ** (-4.0 / 20 * np.exp(-((octave - np.log2(200.0)) / 0.8) ** 2))
    shelf = 10 ** (-7.0 / 20 * np.clip((np.log2(f / 3500.0) + 1.0) / 2.0, 0.0, 1.0))
    y = np.fft.irfft(X * hp * lp * boom * shelf, pad)[:n]
    env = envelope_db(y)
    alive = np.nonzero(env > env.max() - 45.0)[0]
    y = y[: min(n, (alive[-1] + 4) * WIN)]
    return fade(y, 0.006, min(0.12, 0.45 * len(y) / RATE))


def on_hit(x, lead_s=0.04, after_s=0.28, double_db=9.0):
    """A cut that starts at its one hit (a hoof landing), for sounds the
    game plays on the frame the hit happens: the onset of the loudest window
    first, its ring-out after, at most `after_s`. None when a second hit
    within `double_db` of it follows (two hooves in one cut) or the cut
    ends while still loud."""
    env = envelope_db(x)
    if len(env) < 8:
        return None
    top = int(np.argmax(env))
    peak = env[top]
    on = top
    while on > 0 and top - on < lead_s / 0.005 and env[on - 1] > peak - 24.0:
        on -= 1
    end = top
    while end + 1 < len(env) and end - top < after_s / 0.005 and env[end + 1] > peak - 42.0:
        end += 1
    if end - top < 6 or env[end] > peak - 30.0:
        return None
    # A dip, then a rise back to near the peak: another hit.
    low = peak
    for e in env[top + 1 : end + 1]:
        low = min(low, e)
        if e > peak - double_db and e - low > 8.0:
            return None
    y = x[on * WIN : (end + 1) * WIN]
    return fade(y, 0.002, min(0.08, 0.4 * len(y) / RATE))


def pick_alike(cuts, want):
    """The `want` cuts closest to the set's middle in brightness and length,
    so a walk does not jump between a thud and a click."""
    if len(cuts) <= want:
        return cuts
    c = np.array([np.log2(centroid(x[0])) for x in cuts])
    l = np.array([np.log2(len(x[0])) for x in cuts])
    score = np.abs(c - np.median(c)) / max(np.std(c), 1e-3) + 0.5 * np.abs(l - np.median(l)) / max(np.std(l), 1e-3)
    keep = sorted(np.argsort(score)[:want])
    return [cuts[k] for k in keep]


def trim_quiet(x, below_db=12.0):
    """Cuts off the head and tail where a take has gone quiet (the model
    often stops a few seconds before the file ends): a loop with that in
    it would go silent once a round."""
    mono = x if x.ndim == 1 else x.mean(axis=1)
    w = int(RATE * 0.1)
    n = len(mono) // w
    if n < 3:
        return x
    db = 20 * np.log10(np.maximum(np.sqrt(np.mean(mono[: n * w].reshape(n, w) ** 2, axis=1)), 1e-6))
    loud = np.nonzero(db >= np.median(db) - below_db)[0]
    return x[loud[0] * w : (loud[-1] + 1) * w]


def cut_loop(x, cross_s=1.2):
    """A seamless loop: the quiet ends cut off, the tail crossfaded into the
    head (equal power)."""
    x = trim_quiet(x)
    skip = int(0.35 * RATE)
    x = x[skip : len(x) - skip]
    c = min(int(cross_s * RATE), len(x) // 4)
    if c < RATE // 10:
        return None
    body, tail = x[: len(x) - c].copy(), x[len(x) - c :]
    t = np.linspace(0, np.pi / 2, c)
    body[:c] = (body[:c].T * np.sin(t)).T + (tail.T * np.cos(t)).T
    return body


def tuned(x, hz):
    """A struck note at `hz`: its own pitch found by the peaks its spectrum
    shares with its octave and twelfth, the take then played faster or slower."""
    body = x[int(0.06 * RATE) : int(0.06 * RATE) + 32768]
    pad = 1 << 18
    X = np.abs(np.fft.rfft(body * np.hanning(len(body)), pad))
    f = np.arange(int(90 * pad / RATE), int(900 * pad / RATE))
    own = f[np.argmax(X[f] * X[2 * f] * X[3 * f])] * RATE / pad
    step = hz / own
    if not 0.4 < step < 2.5:
        raise RuntimeError("a take at %.0f Hz is too far from %.0f Hz" % (own, hz))
    return np.interp(np.arange(0, len(x) - 1, step), np.arange(len(x)), x)


def measure(x):
    mono = x if x.ndim == 1 else x.mean(axis=1)
    return {
        "seconds": round(len(mono) / RATE, 3),
        "peak_db": round(float(20 * np.log10(max(np.max(np.abs(x)), 1e-6))), 1),
        "rms_db": round(float(10 * np.log10(max(np.mean(mono**2), 1e-12))), 1),
    }


# A bed is calm when its loudest moments stand at most this far above its
# middle level, dB: [95th percentile, the loudest] of 100 ms windows; and
# its quietest at most CALM_DIP_DB below it (no hole in the loop).
CALM_DB = (4.0, 8.0)
CALM_DIP_DB = 8.0


def calm_db(x):
    """How far a loop's loud moments stand out: [p95, max] of its 100 ms
    levels above their median, and how far its quietest falls below, dB."""
    mono = x if x.ndim == 1 else x.mean(axis=1)
    w = int(RATE * 0.1)
    n = len(mono) // w
    rms = np.sqrt(np.mean(mono[: n * w].reshape(n, w) ** 2, axis=1))
    db = 20 * np.log10(np.maximum(rms, 1e-6))
    med = np.median(db)
    return [round(float(np.percentile(db, 95) - med), 1), round(float(db.max() - med), 1),
            round(float(med - db.min()), 1)]


def process_set(job):
    """Cuts, levels and writes the sounds of one set. Returns (files, problems)."""
    s, raw_dir, heard = job
    made, per_take, files, problems, unused = [], [], {}, [], []
    for t in s["takes"]:
        raw = os.path.join(raw_dir, t["id"] + ".mp3")
        if not os.path.exists(raw):
            problems.append("%s: no take %s" % (s["id"], t["id"]))
            continue
        x = decode(raw)
        if s["mode"] == "loop":
            cut = cut_loop(x if s.get("stereo", True) else x.mean(axis=1))
            cuts = [cut] if cut is not None else []
            if s.get("calm") and cuts:
                c = calm_db(cut)
                h = heard.get(t["id"], {}).get("verdict", "not listened to (listen.py)")
                if c[0] > CALM_DB[0] or c[1] > CALM_DB[1] or c[2] > CALM_DIP_DB:
                    cuts = []  # something stands out: not a bed
                    t = dict(t, id="%s (not calm: %s dB)" % (t["id"], c))
                elif h != "PLAIN":
                    cuts = []  # the listener heard something in it
                    t = dict(t, id="%s (heard: %s)" % (t["id"], h))
        elif s["mode"] == "split":
            cuts = cut_split(x.mean(axis=1), s["cap"])
            if s.get("soft"):
                cuts = [c for c in (soften(c) for c in cuts if not cut_short(c)) if len(c) >= 0.1 * RATE]
            if s.get("hit"):
                cuts = [c for c in (on_hit(c) for c in cuts) if c is not None]
        else:
            cut = cut_one(x.mean(axis=1), s["cap"], s["tail_db"], s["gap_s"], s["whole"])
            cuts = [cut] if cut is not None else []
            if s.get("hz"):
                cuts = [tuned(c, s["hz"]) for c in cuts]
        if not cuts:
            unused.append(t["id"])
        per_take.append([(c, t) for c in cuts])
    # Take turns between the takes, so the variants differ as much as they can.
    if s.get("calm"):
        # The calmest takes first.
        per_take.sort(key=lambda cuts: sum(calm_db(cuts[0][0])) if cuts else 99.0)
    while any(per_take):
        for cuts in per_take:
            if cuts:
                made.append(cuts.pop(0))
    if s.get("soft"):
        made = pick_alike(made, s["want"])
    if s.get("dark"):
        # A soft ground: the dullest thuds, never a click.
        made = sorted(made, key=lambda m: centroid(m[0]))[: s["want"]]
    # A take with nothing to use only matters when the set comes up short.
    if len(made) < s["want"]:
        problems.append("%s: %d sounds, wanted %d (nothing to use in %s)" % (s["id"], len(made), s["want"], ", ".join(unused) or "no take"))
    for i, (c, t) in enumerate(made[: s["want"]], 1):
        c = level(c, s["level_db"], s["mode"] == "loop")
        name = "%s_%d.ogg" % (s["id"], i)
        encode(c, os.path.join(OUT, name), 4 if s["mode"] != "loop" else 3)
        files[name] = dict(measure(c), prompt=t["prompt"], take=t["id"], mode=s["mode"])
        if s.get("calm"):
            files[name]["calm_db"] = calm_db(c)
    return files, problems


def process(args):
    """Writes the sounds the game's book (data/sounds.json) names; a set of
    the catalogue the book leaves out stays a raw take."""
    book = json.load(open(os.path.join(ROOT, "data", "sounds.json")))["sets"]
    manifest_path = os.path.join(OUT, "manifest.json")
    manifest = {}
    if os.path.exists(manifest_path) and args.only:
        manifest = json.load(open(manifest_path))["files"]
    problems, jobs, known = [], [], set()
    # What the listener heard in each take of a bed (listen.py).
    heard_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "heard.json")
    heard = json.load(open(heard_path)) if os.path.exists(heard_path) else {}
    for s in catalogue.sets():
        known.add(s["id"])
        if s["id"] not in book or not s["id"].startswith(args.only or ""):
            continue
        if book[s["id"]]["n"] != s["want"]:
            problems.append("%s: the book says %d sounds, the catalogue %d" % (s["id"], book[s["id"]]["n"], s["want"]))
        if bool(book[s["id"]].get("looped")) != (s["mode"] == "loop"):
            problems.append("%s: a loop in one of the book and the catalogue, not in the other" % s["id"])
        jobs.append((s, args.raw, heard))
    problems += ["%s: in the book, not in the catalogue" % k for k in book if k not in known]
    os.makedirs(OUT, exist_ok=True)
    with cf.ProcessPoolExecutor(max_workers=args.jobs) as pool:
        for files, bad in pool.map(process_set, jobs):
            manifest.update(files)
            problems += bad
    with open(manifest_path, "w") as f:
        json.dump(
            {
                "note": "Every sound in this folder: the prompt and take it was made from "
                "(tools/sounds/make.py), its length and level. Made by a machine, do not edit.",
                "model": MODEL,
                "files": dict(sorted(manifest.items())),
            },
            f,
            indent=1,
        )
        f.write("\n")
    for p in problems:
        print("PROBLEM", p)
    print("%d files, %d problems" % (len(manifest), len(problems)))
    return 1 if problems else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("step", choices=["generate", "process", "list"])
    ap.add_argument("--raw", default=os.path.join(ROOT, "target", "sounds-raw"))
    ap.add_argument("--only", help="only ids that start with this")
    ap.add_argument("--jobs", type=int, default=4)
    args = ap.parse_args()
    if args.step == "list":
        sets = catalogue.sets()
        print("%d sets, %d takes, %d sounds" % (len(sets), len(catalogue.takes()), sum(s["want"] for s in sets)))
        return 0
    return generate(args) if args.step == "generate" else process(args)


if __name__ == "__main__":
    sys.exit(main())

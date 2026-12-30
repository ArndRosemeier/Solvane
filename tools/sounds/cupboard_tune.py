#!/usr/bin/env python3
"""The dough's dance in the palace's cupboard (cook/party): 24 beats of 0.4 s on a
toy piano, a wooden box and a pot lid, ending on "shave and a haircut, two bits".
Written here rather than generated, because the dance goes by its beats
(game/src/towns/palace/life/kitchen/pantry/party.rs).

    python3 tools/sounds/cupboard_tune.py      writes assets/sounds/cook/party_1.ogg
"""
import pathlib
import subprocess

import numpy as np

RATE, BEAT = 44100, 0.4
OUT = pathlib.Path(__file__).resolve().parents[2] / "assets/sounds/cook/party_1.ogg"
NOTE = {n: 440 * 2 ** ((k - 9) / 12) for k, n in enumerate("c c# d d# e f f# g g# a a# b".split())}
# Beat, note, octave (0: from middle C).
TUNE = [
    (0, "c", 1), (0.5, "e", 1), (1, "g", 1), (2, "e", 1), (2.5, "g", 1), (3, "c", 2),
    (4, "a", 1), (4.5, "g", 1), (5, "e", 1), (6, "f", 1), (6.5, "e", 1), (7, "d", 1),
    (8, "c", 1), (8.5, "e", 1), (9, "g", 1), (10, "a", 1), (10.5, "b", 1), (11, "c", 2),
    (12, "a", 1), (12.5, "f", 1), (13, "a", 1), (14, "g", 1), (14.5, "e", 1), (15, "d", 1),
    (16, "c", 2), (17, "g", 1), (17.5, "g", 1), (18, "a", 1), (19, "g", 1), (21, "b", 1), (22, "c", 2),
]
BASS = [(0, "c"), (2, "c"), (4, "f"), (6, "g"), (8, "c"), (10, "f"), (12, "f"), (14, "g"), (16, "c"), (18, "f"), (19, "g"), (21, "g"), (22, "c")]


def ring(hz, long, parts, soft):
    """One struck tone: `parts` are (times the pitch, how loud, how fast it dies)."""
    t = np.arange(int(long * RATE)) / RATE
    x = sum(a * np.sin(2 * np.pi * hz * k * t) * np.exp(-t * d) for k, a, d in parts)
    return x * np.minimum(t / soft, 1)


def main():
    rng = np.random.default_rng(13)
    x = np.zeros(int((24 * BEAT + 1.4) * RATE))

    def lay(beat, tone, loud):
        # Small hands are never quite together.
        at = max(int((beat * BEAT + rng.normal(0, 0.006)) * RATE), 0)
        x[at:at + len(tone)] += loud * tone[:len(x) - at]

    for beat, note, octave in TUNE:
        hz = NOTE[note] * 2 ** octave
        lay(beat, ring(hz, 0.9, [(1, 1, 6), (2.76, 0.32, 13), (5.4, 0.12, 26)], 0.0015), 0.34 * rng.uniform(0.88, 1.06))
    for beat, note in BASS:
        lay(beat, ring(NOTE[note] / 2, 0.5, [(1, 1, 8), (2, 0.35, 14)], 0.004), 0.36)
    knock = ring(210, 0.16, [(1, 1, 34), (2.4, 0.5, 60)], 0.0008)
    for beat in [1, 3, 5, 7, 9, 11, 13, 15, 17, 18, 21, 22]:
        lay(beat, knock, 0.5 if beat < 21 else 0.85)
    lid = ring(1730, 0.5, [(1, 1, 12), (1.51, 0.7, 15), (2.23, 0.5, 20)], 0.0008)
    for beat in [3.5, 7.5, 11.5, 15.5, 22]:
        lay(beat, lid, 0.07)
    # The wood of the box round it: a few short echoes.
    for ms, share in [(11, 0.3), (19, 0.22), (31, 0.13)]:
        n = int(ms * RATE / 1000)
        x[n:] += share * x[:-n]
    x[-RATE // 3:] *= np.linspace(1, 0, RATE // 3)
    x *= 0.5 / np.abs(x).max()
    pcm = (x * 32767).astype("<i2").tobytes()
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "4", str(OUT)], input=pcm, check=True)


if __name__ == "__main__":
    main()

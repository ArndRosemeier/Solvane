"""Render the two canopy scores and their nocturnes offline.

From this directory run python canopy.py (numpy, scipy and ffmpeg).
No samples, remote services or game-time synthesis. A digit is a scale
degree starting at 1, a dash sustains it and a dot is a rest. Each bar
has eight eighth notes in Sylvaris and six in Vael-Root.
"""
import math
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from scipy import signal
from scipy.io import wavfile

from make import OUT, data, loudness, seconds

RATE = 44100
# The high fourth in the glass theme returns over the second-inversion
# dominant. The bough dance leans on the natural sixth of the Dorian mode.
GLASS = [
    "1--5--32 4---3-2- 3-5-8--7 6-----.. 5--23-45 6--5-32- 2---7--5 1-------",
    "3--56-78 9---8-5- 6--54-32 5-----.. 4-6-9--8 7--65-3- 2-35--2- 1-------",
    "8--5--32 4---3-2- 3-5-7--8 6---5-.. 3--24-56 5--4-32- 2---7--5 8-------",
    "5---3-2- 4----.32 3--1--7- 6-----.. 5---4-3- 2----.32 2-----.. 1-------",
]
BOUGH = [
    "1-235- 6--5-3 2-321- 5---.. 3-565- 8--7-5 6-532- 1-----",
    "5--658 9--8-7 6-568- 5---.. 3--235 6-532- 3-21-7 1-----",
    "1-235- 6--5-3 2-356- 5---.. 8-756- 5--3-2 3-532- 1-----",
    "3--5-3 6---53 2--3-1 5---.. 3--2-1 6---53 2---.. 1-----",
]
CHORDS = {
    "sylvaris": ["12261551", "16652551", "12261551", "12661551"],
    "vael_root": ["14253741", "17453471", "14251741", "14253471"],
}


class Score:
    def __init__(self, city, night):
        self.city, self.night = city, night
        self.glass = city == "sylvaris"
        self.rng = np.random.default_rng(431 + int(night) + 2 * self.glass)
        self.root = (62 if self.glass else 64) - (5 if night else 0)
        self.mode = [0, 2, 4, 6, 7, 9, 11] if self.glass else [0, 2, 3, 5, 7, 9, 10]
        self.meter = 8 if self.glass else 6
        tempo = (74 if self.glass else 85) - 12 * night
        self.tick = 30 / tempo
        self.bar = self.meter * self.tick
        self.audio = np.zeros((int((48 * self.bar + 7) * RATE), 2), dtype=np.float32)

    def note(self, instrument, start, degree, duration, level, pan):
        octave, step = divmod(degree - 1, 7)
        midi = self.root + self.mode[step] + 12 * octave
        hz = 440 * 2 ** ((midi - 69) / 12)
        i = int(RATE * (0.25 + start + self.rng.uniform(-0.018, 0.018)))
        if instrument in ("harp", "glass", "wood"):
            wave = self.strike(instrument, hz)
        else:
            wave = self.sustain(instrument, hz, duration)
        wave *= level * self.rng.uniform(0.90, 1.06)
        window = self.audio[i:i+len(wave)]
        for k, side in enumerate((-1, 1)):
            window[:, k] += wave[:len(window)] * math.sqrt(0.5 + 0.5 * side * pan)

    def strike(self, voice, hz):
        partials, decay = {
            "glass": ([(1, 1), (2.007, .27), (3.99, .13), (5.43, .052)], 1.02),
            "harp": ([(1, 1), (2, .5), (3.002, .22), (4.009, .08), (5.017, .08)], .64),
            "wood": ([(1, 1), (2, .23), (3.96, .14), (9.1, .05)], .23),
        }[voice]
        t = np.arange(int(6 * decay * RATE), dtype=np.float32) / RATE
        wave = np.zeros_like(t)
        for f, gain in partials:
            wave += gain * np.sin(2 * np.pi * f * hz * t) * np.exp(-t * f**.65 / decay)
        return wave * (1 - np.exp(-t * 270))

    def sustain(self, voice, hz, duration):
        flute = voice == "pipe"
        attack, release = (.062, .105) if flute else (min(duration * .4, .55), .51)
        t = np.arange(int(RATE * (duration + 6 * release)), dtype=np.float32) / RATE
        env = (1 - np.exp(-t / attack)) * np.exp(-np.maximum(t - duration, 0) / release)
        pulse = np.sin(t * self.rng.uniform(28, 33) + self.rng.uniform(0, 6))
        phase = 2 * np.pi * hz * t + hz * .00048 * pulse * (1 - np.exp(-t * 4))
        if flute:
            phase += hz * .0032 * np.exp(-t * 38)
            air = self.rng.normal(size=len(t)).astype('f')
            breath = signal.sosfilt(signal.butter(2, [950, 4100], fs=RATE, btype="bandpass", output="sos"), air)
            wave = np.sin(phase) + .21 * np.sin(2 * phase) + .084 * np.sin(3 * phase)
            wave += breath * (.04 + .14 * np.exp(-t * 16))
        else:
            wave = np.zeros_like(t)
            for detune in [-.0032, .0003, .0036]:
                p = phase * (1 + detune) + self.rng.uniform(0, 6)
                for k, gain in enumerate([.49, .24, .12, .063, .04, .02], 1):
                    wave += gain * np.sin(k * p)
        return wave * env * (1 + .038 * pulse)

    def play_bar(self, bar, chord, tune, verse):
        g, night = self.glass, self.night
        root = chord if chord < 5 else chord - 7
        at = (bar + .043 * math.sin(bar * math.pi / 4)) * self.bar
        swell = [.48, .82, .67, .97, .81, .55][verse]
        if bar >= 44:
            swell *= (48 - bar) / 4
        self.note("bow", at, root - 14, self.bar * .89, .14 * swell, -.08)
        if verse in (1, 2, 3, 4):
            self.note("bow", at + .06, root - 3, self.bar * .9, .075 * swell, .54)
        order = [0, 4, 7, 9, 11, 9, 7, 4] if g else [0, 4, 9, 7, 4, 9]
        for j, offset in enumerate(order):
            if (night or verse in (0, 5)) and j % 2:
                continue
            if j == len(order)-1 and bar % 4 == 3:
                continue
            delay = .04 * self.tick if j % 2 else 0
            self.note("harp", at + j * self.tick + delay, root - 7 + offset,
                      0, (.134 if j == 0 else .084) * swell, -.5 + .08 * j)
        if not g and not night and verse in (1, 3, 4):
            self.note("wood", at + 3 * self.tick, root - 3, 0, .079, .4)
        if verse == 0 and bar < 6:
            if bar in (0, 2, 4):
                self.note("glass" if g else "harp", at + self.tick, root + 7, 0, .052, .5)
            return
        assert len(tune) == self.meter
        for j, symbol in enumerate(tune):
            if not symbol.isdigit():
                continue
            length = 1
            while j + length < self.meter and tune[j + length] == "-":
                length += 1
            lead = "pipe"
            if verse in (0, 2, 5) or (night and verse == 4):
                lead = "glass" if g else "harp"
            pitch = int(symbol)
            t = at + j * self.tick
            self.note(lead, t, pitch, self.tick * (length - .18), .144 * swell, .21)
            if g and j == 0 and verse in (1, 3, 4):
                self.note("glass", t + .025, pitch + 7, 0, .041 * swell, -.46)

    def render(self):
        for verse, section in enumerate([3, 0, 1, 2, 1, 3] if not self.night else [3, 3, 0, 1, 2, 3]):
            tune = (GLASS if self.glass else BOUGH)[section].split()
            for bar, chord in enumerate(CHORDS[self.city][section]):
                self.play_bar(verse * 8 + bar, int(chord), tune[bar], verse)
        # Diffuse stereo tails with independent reflections in the two channels.
        dry = self.audio.mean(axis=1)
        t = np.arange(4 * RATE) / RATE
        for k in range(2):
            ir = self.rng.normal(size=len(t)) * np.exp(-t * (2 if self.glass else 3.1))
            ir[:int(.036 * RATE)] = 0
            ir = signal.sosfilt(signal.butter(2, 4600, fs=RATE, output="sos"), ir)
            ir *= .41 / np.linalg.norm(ir)
            self.audio[:, k] += signal.oaconvolve(dry, ir.astype('f'))[:len(dry)]
        self.audio[-6*RATE:] *= np.linspace(1., 0., 6 * RATE)[:, None]
        return .72 * np.tanh(self.audio * 1.8)


def write(city, night, folder, settings):
    name = city + ("_night" if night else "_day")
    raw = folder / (name + ".wav")
    wavfile.write(raw, RATE, Score(city, night).render())
    i, peak = loudness(raw)
    gain = min(settings["loudness_lufs"] - i, -1.5 - peak)
    out = OUT / (name + ".ogg")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(raw), "-af", f"volume={gain}dB",
                    "-c:a", "libvorbis", "-q:a", str(settings["vorbis_quality"]), str(out)], check=True)
    print(name, round(seconds(out), 1), loudness(out), flush=True)
    raw.unlink()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        for city in CHORDS:
            for night in (False, True):
                write(city, night, Path(folder), data()["made_with"])

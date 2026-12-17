"""Shared offline instruments, stereo room and Vorbis mastering for city scores."""
import math
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from scipy import signal
from scipy.io import wavfile

from make import OUT, data, loudness, seconds

RATE = 44100


class Ensemble:
    def __init__(self, city, night, seed, root, mode, meter, tempo):
        self.city, self.night = city, night
        self.rng = np.random.default_rng(seed)
        self.root, self.mode, self.meter = root, mode, meter
        self.tick = 30 / tempo
        self.bar = self.meter * self.tick
        self.audio = np.zeros((int((48 * self.bar + 7) * RATE), 2), dtype=np.float32)

    def melody(self, notes):
        """Yield the start, scale degree and length of each note in a bar."""
        if len(notes) != self.meter or any(c not in "123456789.-" for c in notes):
            raise ValueError(f"{self.city}: invalid bar {notes!r} in {self.meter}/8")
        for start, symbol in enumerate(notes):
            if symbol.isdigit():
                end = start + 1
                while end < self.meter and notes[end] == "-":
                    end += 1
                yield start, int(symbol), end - start

    def note(self, instrument, start, degree, duration, level, pan):
        octave, step = divmod(degree - 1, 7)
        midi = self.root + self.mode[step] + 12 * octave
        hz = 440 * 2 ** ((midi - 69) / 12)
        i = int(RATE * (0.25 + start + self.rng.uniform(-0.018, 0.018)))
        if instrument in ("harp", "glass", "wood", "anvil", "drum"):
            wave = self.strike(instrument, hz)
        else:
            wave = self.sustain(instrument, hz, duration)
        wave *= level * self.rng.uniform(0.90, 1.06)
        window = self.audio[i:i+len(wave)]
        for k, side in enumerate((-1, 1)):
            window[:, k] += wave[:len(window)] * math.sqrt(0.5 + 0.5 * side * pan)

    def strike(self, voice, hz):
        partials, decay = {
            "anvil": ([(1, 1), (2.736, .25), (4.11, .13), (6.28, .04)], .56),
            "drum": ([(1, 1), (1.55, .42), (2.4, .11), (3.15, .16)], .21),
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
        if voice == "horn":
            # The upper partials arrive with the breath, then recede before the tonic.
            bloom = (1 - np.exp(-t * 6)) * np.exp(-t * .47)
            wave = np.sin(phase) + (.36 + .42 * bloom) * np.sin(2 * phase)
            wave += bloom * (.58 * np.sin(3 * phase) + .28 * np.sin(4 * phase))
        elif voice == "choir":
            # A small section opening from a hum to a round vowel.
            wave = np.zeros_like(t)
            opening = (1 - np.exp(-t * 1.65)) * np.exp(-t * .27)
            for detune in [-.004, .001, .003]:
                p = phase * (1 + detune) + self.rng.uniform(0, 6)
                for k in range(1, 10):
                    vowel = np.exp(-((k * hz - 590) / 170)**2) + .52 * np.exp(-((k * hz - 1020) / 160)**2)
                    wave += (.44 / k**1.6 + .35 * vowel * opening) * np.sin(k * p)
        elif flute:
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

    def finish(self, decay):
        # Diffuse stereo tails with independent reflections in the two channels.
        dry = self.audio.mean(axis=1)
        t = np.arange(4 * RATE) / RATE
        for k in range(2):
            ir = self.rng.normal(size=len(t)) * np.exp(-t * (decay))
            ir[:int(.036 * RATE)] = 0
            ir = signal.sosfilt(signal.butter(2, 4600, fs=RATE, output="sos"), ir)
            ir *= .41 / np.linalg.norm(ir)
            self.audio[:, k] += signal.oaconvolve(dry, ir.astype('f'))[:len(dry)]
        self.audio[-6*RATE:] *= np.linspace(1., 0., 6 * RATE)[:, None]
        return .72 * np.tanh(self.audio * 1.8)


def write_all(scores):
    settings = data()["made_with"]
    with tempfile.TemporaryDirectory() as folder:
        for score in scores:
            write(score, Path(folder), settings)


def write(score, folder, settings):
    name = score.city + ("_night" if score.night else "_day")
    raw = folder / (name + ".wav")
    wavfile.write(raw, RATE, score.render())
    i, peak = loudness(raw)
    gain = min(settings["loudness_lufs"] - i, -1.5 - peak)
    out = OUT / (name + ".ogg")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(raw), "-af", f"volume={gain}dB",
                    "-c:a", "libvorbis", "-q:a", str(settings["vorbis_quality"]), str(out)], check=True)
    print(name, round(seconds(out), 1), loudness(out), flush=True)
    raw.unlink()

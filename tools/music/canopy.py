"""Render the two canopy scores and their nocturnes offline.

From this directory run python canopy.py (numpy, scipy and ffmpeg).
No samples, remote services or game-time synthesis. A digit is a scale
degree starting at 1, a dash sustains it and a dot is a rest. Each bar
has eight eighth notes in Sylvaris and six in Vael-Root.
"""
import math

from ensemble import Ensemble, write_all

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


class Score(Ensemble):
    def __init__(self, city, night):
        self.glass = city == "sylvaris"
        root = (62 if self.glass else 64) - (5 if night else 0)
        mode = [0, 2, 4, 6, 7, 9, 11] if self.glass else [0, 2, 3, 5, 7, 9, 10]
        tempo = (74 if self.glass else 85) - 12 * night
        super().__init__(city, night, 431 + int(night) + 2 * self.glass, root,
                         mode, 8 if self.glass else 6, tempo)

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
        for j, pitch, length in self.melody(tune):
            lead = "pipe"
            if verse in (0, 2, 5) or (night and verse == 4):
                lead = "glass" if g else "harp"
            t = at + j * self.tick
            self.note(lead, t, pitch, self.tick * (length - .18), .144 * swell, .21)
            if g and j == 0 and verse in (1, 3, 4):
                self.note("glass", t + .025, pitch + 7, 0, .041 * swell, -.46)

    def render(self):
        for verse, section in enumerate([3, 0, 1, 2, 1, 3] if not self.night else [3, 3, 0, 1, 2, 3]):
            tune = (GLASS if self.glass else BOUGH)[section].split()
            for bar, chord in enumerate(CHORDS[self.city][section]):
                self.play_bar(verse * 8 + bar, int(chord), tune[bar], verse)
        return self.finish(2 if self.glass else 3.1)


if __name__ == "__main__":
    write_all(Score(city, night) for city in CHORDS for night in (False, True))

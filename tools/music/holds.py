"""Six original city cues. Run python tools/music/holds.py to render the game masters.

Each line has eight bars. The first column holds the bass degrees, the second
the melody in eighth notes. A dot leaves space and a dash carries a note.
"""
import math

from ensemble import Ensemble, write_all


class HoldScore(Ensemble):
    decay = 2.08

    def render(self):
        night = self.night
        order = [3, 0, 1, 2, 1, 3] if not night else [3, 2, 3, 1, 0, 3]
        for verse, line in enumerate(order):
            chords, tune = self.lines[line]
            assert len(tune.split()) == len(chords) == 8
            for bar, (chord, notes) in enumerate(zip(chords, tune.split())):
                index = 8 * verse + bar
                at = self.bar * (index + .039 * math.sin(index * math.pi / 4))
                swell = [.42, .78, .68, 1., .77, .48][verse] * min(1., (48 - index) / 4)

                def play(voice, tick, degree, ticks, gain, pan):
                    self.note(voice, at + self.tick * tick, degree, ticks * self.tick, gain * swell, pan)

                bass = int(chord) if int(chord) < 5 else int(chord) - 7
                play("bow", 0, bass - 14, self.meter * .91, .158, -.08)
                lead = self.accompaniment(play, bass, verse, bar)
                if verse == 0 and bar in (1, 3, 5):
                    continue
                for j, pitch, length in self.melody(notes):
                    play(lead, j, pitch - (7 if lead == "horn" else 0), length - .1, .162, .16)
        return self.finish(self.decay)


class Forge(HoldScore):
    # A three-stroke call answered across the hall, with the last note
    # arriving one beat late. At night the hammer falls silent.
    lines = [
        ("17641551", "1--1-5-- 4---32-- 3-5-8--6 4-----.. 5--5-3-- 2--3-4-- 5---2-.. ..1-----"),
        ("36471551", "3--5-7-- 8---6-5- 6-84--5- 7---..54 3--5-8-- 9--7-5-- 4---3-2- 1-------"),
        ("14671551", "8-5-3--- 4---6-8- 6--5--3- 2---..45 5--3-1-- 2-4-5--- 7---2-.. ..1-----"),
        ("17461551", "1------- ..2---4- 6---5-4- 3-----.. 5---3--- 2-----4- 2---.... 1-------"),
    ]

    def __init__(self, night):
        super().__init__("khaz_durn", night, 714 + night, 62 - 5 * night,
                         [0, 2, 3, 5, 7, 8, 10], 8, 70 if night else 86)

    def accompaniment(self, play, bass, verse, bar):
        if not self.night and verse in (1, 2, 3, 4):
            play("drum", 0, -13, 0, .18, 0)
            for i, t in enumerate([0, 3, 5] if bar % 2 == 0 else [0, 4]):
                play("anvil", t, bass + (4 if i == 1 else 0), 0, .059 / (1 + i * .35), (-1)**i * .53)
        if verse in (2, 3, 4):
            play("choir", .4, bass - 3, 6, .075, -.28)
        for t, interval in [(0, 0), (3, 4), (5, 9)]:
            play("harp", t, bass - 7 + interval, 0, .098, .35)
        return ("harp" if self.night else "horn") if verse != 2 else "bow"


class Moot(HoldScore):
    # A lilting six. Long horn calls cross the gap between the pipe phrases.
    lines = [
        ("11411751", "1--35- 8--5.. 6-5-43 5---.. 3-5-8- 7--42- 5--2-3 1-----"),
        ("64174651", "6-8-9- 8--6-4 5--3-1 2---.. 4-6-8- 9--86- 5-32-- 1-----"),
        ("14711651", "8-5-3- 4--6-8 7--42- 3---.. 5-8-5- 6--3-1 2---35 1-----"),
        ("11417151", "1----- ...35- 6--4-- 5---.. 2--4-- 3--1-- 2---.. 1-----"),
    ]

    def __init__(self, night):
        super().__init__("kraghold", night, 871 + night, 65 - 7 * night,
                         [0, 2, 4, 5, 7, 9, 10], 6, 62 if night else 78)

    def accompaniment(self, play, bass, verse, bar):
        if bar % 2 and verse not in (0, 5):
            play("horn", 1.6, bass - 3, 4.7, .125, -.52)
        if not self.night and verse in (1, 3, 4):
            for t, volume in [(0, .138), (3, .084), (5, .04)]:
                play("drum", t, -14 if t == 0 else -10, 0, volume, -.24)
        for t, offset in [(0, 0), (2, 4), (3, 7), (5, 9)]:
            if not self.night or t % 3 == 0:
                play("harp", t, bass - 7 + offset, 0, .109, .43)
        return "horn" if verse in (0, 5) or (self.night and verse == 2) else "pipe"


class Underroots(HoldScore):
    decay = 1.48

    # Five beats divided 3 + 2. A descending semitone resolves into a
    # still bass. The drops in the second half answer at a distance.
    lines = [
        ("12147621", "5---4-2--- 3-2---6--- 5-----3-2- 4-------.. 7---6-4--- 6-5---3--- 4---3-2--- 1---------"),
        ("62437121", "8---6-5--- 6---4-2--- 4-6---8--- 7-------.. 4---7-6--- 5---3-5--- 6-4---2--- 1---------"),
        ("14261721", "3---5-8--- 6-----4--- 2---3-4--- 6---5-3--- 5-------.. 7---4-2--- 3-4---2--- 1---------"),
        ("12141721", "5-----.... 2-----3--- 1--------- 4-----6--- 5-----3--- 2-------.. 2-----.... 1---------"),
    ]

    def __init__(self, night):
        super().__init__("morrow", night, 903 + night, 59 - 2 * night,
                         [0, 1, 3, 5, 7, 8, 10], 10, 76 if night else 89)

    def accompaniment(self, play, bass, verse, bar):
        play("choir", .26, bass - 3, 9.2, .119, -.42)
        for t, offset, pan in [(0, 4, .54), (6, 9, -.6), (7.5, 9, .74)]:
            if t == 0 or bar % 2 == 0:
                play("glass", t, bass + offset, 0, .025 if t > 7 else .064, pan)
        if verse in (2, 4):
            play("bow", 5, bass + 2, 4.75, .055, .4)
        return "glass" if self.night and verse in (0, 2, 5) else "choir"


if __name__ == "__main__":
    write_all(city(night) for city in (Forge, Moot, Underroots) for night in (False, True))

//! Pitches, scales and chords. MIDI note numbers are the pitch unit (69 = A4 = 440 Hz).

pub const PITCH_NAMES: [&str; 12] = [
    "C", "C#", "D", "E♭", "E", "F", "F#", "G", "A♭", "A", "B♭", "B",
];

pub fn midi_to_freq(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

pub fn pitch_class(midi: i32) -> i32 {
    midi.rem_euclid(12)
}

/// Folds a note into [low, high] by octaves.
pub fn fold_into(pitch: i32, low: i32, high: i32) -> i32 {
    let mut p = pitch;
    while p < low {
        p += 12;
    }
    while p > high {
        p -= 12;
    }
    p
}

/// A key: tonic pitch class and the scale's intervals.
#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub root: i32,
    pub intervals: Vec<i32>,
}

impl Scale {
    pub fn new(root: i32, intervals: &[i32]) -> Self {
        Self {
            root: pitch_class(root),
            intervals: intervals.to_vec(),
        }
    }

    /// The note of a scale degree (0 = tonic; may be negative or beyond the octave) in `octave` (4 = middle C's).
    pub fn degree(&self, degree: i32, octave: i32) -> i32 {
        let n = self.intervals.len() as i32;
        let oct = degree.div_euclid(n);
        let idx = degree.rem_euclid(n) as usize;
        12 * (octave + 1 + oct) + self.root + self.intervals[idx]
    }

    pub fn contains(&self, midi: i32) -> bool {
        self.intervals
            .contains(&(pitch_class(midi) - self.root).rem_euclid(12))
    }

    /// Nearest note in the scale (ties go down).
    pub fn quantize(&self, midi: i32) -> i32 {
        for d in 0..12 {
            if self.contains(midi - d) {
                return midi - d;
            }
            if self.contains(midi + d) {
                return midi + d;
            }
        }
        midi
    }

    /// `steps` scale steps from a note (negative = down).
    pub fn step(&self, midi: i32, steps: i32) -> i32 {
        let mut m = self.quantize(midi);
        let dir = steps.signum();
        for _ in 0..steps.abs() {
            loop {
                m += dir;
                if self.contains(m) {
                    break;
                }
            }
        }
        m
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordType {
    Triad,
    Sus4,
    Add9,
}

impl ChordType {
    fn stack(self) -> &'static [i32] {
        match self {
            ChordType::Triad => &[0, 2, 4],
            ChordType::Sus4 => &[0, 3, 4],
            ChordType::Add9 => &[0, 2, 4, 8],
        }
    }
}

impl Scale {
    /// `steps` scale steps from a note, staying in [low, high]: a line that would leave
    /// the range turns round instead (an octave jump in the middle of a run is not a line).
    pub fn walk(&self, midi: i32, steps: i32, low: i32, high: i32) -> i32 {
        let to = self.step(midi, steps);
        if (low..=high).contains(&to) {
            return to;
        }
        let back = self.step(midi, -steps);
        if (low..=high).contains(&back) {
            back
        } else {
            fold_into(to, low, high)
        }
    }
}

/// A chord built by stacking scale steps on a degree.
#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    pub degree: i32,
    pub kind: ChordType,
    /// The root in the bass octave.
    pub root: i32,
    /// Pitch classes of the chord tones, root first.
    pub pitch_classes: Vec<i32>,
}

impl Chord {
    pub fn build(scale: &Scale, degree: i32, kind: ChordType) -> Self {
        let notes: Vec<i32> = kind
            .stack()
            .iter()
            .map(|d| scale.degree(degree + d, 2))
            .collect();
        Self {
            degree,
            kind,
            root: notes[0],
            pitch_classes: notes.iter().map(|n| pitch_class(*n)).collect(),
        }
    }

    pub fn has(&self, midi: i32) -> bool {
        self.pitch_classes.contains(&pitch_class(midi))
    }

    /// Every chord tone inside [low, high], rising.
    pub fn tones(&self, low: i32, high: i32) -> Vec<i32> {
        (low..=high).filter(|m| self.has(*m)).collect()
    }

    /// Is the third minor (3 semitones above the root)?
    pub fn minor(&self) -> bool {
        self.kind != ChordType::Sus4
            && (self.pitch_classes[1] - self.pitch_classes[0]).rem_euclid(12) == 3
    }

    /// Its name: the root and what kind of chord ("Dm", "Gsus4", "C(add9)").
    pub fn name(&self) -> String {
        let third = (self.pitch_classes[1] - self.pitch_classes[0]).rem_euclid(12);
        let fifth = (self.pitch_classes[2] - self.pitch_classes[0]).rem_euclid(12);
        let suffix = match (self.kind, third, fifth) {
            (ChordType::Sus4, _, _) => "sus4",
            (ChordType::Add9, 3, _) => "m(add9)",
            (ChordType::Add9, _, _) => "(add9)",
            (ChordType::Triad, 3, 6) => "dim",
            (ChordType::Triad, 4, 8) => "aug",
            (ChordType::Triad, 3, _) => "m",
            (ChordType::Triad, _, _) => "",
        };
        format!("{}{suffix}", PITCH_NAMES[self.pitch_classes[0] as usize])
    }

    /// Would this pitch rub a semitone against a chord tone (and is not one itself)?
    pub fn rubs(&self, midi: i32) -> bool {
        let pc = pitch_class(midi);
        !self.pitch_classes.contains(&pc)
            && self.pitch_classes.iter().any(|c| {
                let d = (pc - c).rem_euclid(12);
                d == 1 || d == 11
            })
    }

    /// A pitch a semitone off a chord tone moves onto the nearest chord tone; others stay.
    pub fn consonant(&self, midi: i32) -> i32 {
        if self.rubs(midi) {
            nearest(&self.tones(midi - 6, midi + 6), midi)
        } else {
            midi
        }
    }
}

/// The tone nearest to `p` (ties go to the lower); `p` itself when there are none.
pub fn nearest(tones: &[i32], p: i32) -> i32 {
    tones
        .iter()
        .copied()
        .min_by_key(|t| ((t - p).abs(), *t))
        .unwrap_or(p)
}

/// Voices a chord with `voices` notes inside [low, high], moving as little as possible
/// from `previous` (smooth voice leading); with no previous voicing, centred in the range.
pub fn voice_lead(
    chord: &Chord,
    previous: Option<&[i32]>,
    voices: usize,
    low: i32,
    high: i32,
) -> Vec<i32> {
    let tones = chord.tones(low, high);
    if tones.is_empty() {
        return Vec::new();
    }
    let prev = previous.filter(|p| !p.is_empty());
    let center = (low + high) as f32 / 2.0;
    let mut best: Vec<i32> = Vec::new();
    let mut best_cost = f32::INFINITY;
    for spread in 1..=2usize {
        for start in 0..tones.len() {
            let v: Vec<i32> = (0..voices)
                .filter_map(|i| tones.get(start + i * spread).copied())
                .collect();
            if v.len() < voices {
                continue;
            }
            let mut cost = match prev {
                Some(p) => v
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (n - p[i.min(p.len() - 1)]).abs() as f32)
                    .sum(),
                None => (v.iter().sum::<i32>() as f32 / v.len() as f32 - center).abs(),
            };
            if !v.iter().any(|n| pitch_class(*n) == chord.pitch_classes[0]) {
                cost += 3.0;
            }
            if cost < best_cost {
                best_cost = cost;
                best = v;
            }
        }
    }
    if best.is_empty() {
        tones.into_iter().take(voices).collect()
    } else {
        best
    }
}

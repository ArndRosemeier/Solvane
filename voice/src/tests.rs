use super::*;

/// Something the noise filter takes for a voice: a buzz of 130 to 190 Hz
/// shaped by two moving formants, in syllables of a quarter second.
fn voice(seconds: f32) -> Vec<f32> {
    let mut turn = 0.0f32;
    (0..(seconds * RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let hz = 160.0 + 30.0 * (t * 5.0).sin();
            turn = (turn + hz / RATE as f32).fract();
            let (f1, f2) = (
                550.0 + 200.0 * (t * 9.0).sin(),
                1500.0 + 500.0 * (t * 7.0).cos(),
            );
            let buzz: f32 = (1..24)
                .map(|h| {
                    let f = h as f32 * hz;
                    let near = |c: f32, w: f32| (-((f - c) / w).powi(2)).exp();
                    let size = near(f1, 180.0) + 0.6 * near(f2, 250.0) + 0.05;
                    size * (turn * h as f32 * std::f32::consts::TAU).sin()
                })
                .sum();
            let syllable = 0.25 + 0.75 * (t * std::f32::consts::PI * 4.0).sin().abs();
            buzz * syllable * 0.08
        })
        .collect()
}

/// A fan: noise without a voice.
fn noise(seconds: f32) -> Vec<f32> {
    let mut x = 1u32;
    (0..(seconds * RATE as f32) as usize)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (x as f32 / u32::MAX as f32 - 0.5) * 0.06
        })
        .collect()
}

fn pieces(speaker: &mut Speaker, sound: &[f32], talk: Talk) -> Vec<Vec<u8>> {
    let mut out = vec![];
    // As a microphone gives it: 10 ms at a time.
    for part in sound.chunks(480) {
        speaker
            .hear(part, 1.0, talk, |p| out.push(p.to_vec()))
            .unwrap();
    }
    out
}

/// Plays pieces that arrive at the given times (in 5 ms steps) for so many
/// steps. Returns how loud each step was.
fn listen(listener: &mut Listener, arrivals: &[(usize, &Vec<u8>)], steps: usize) -> Vec<f32> {
    let mut out = [0.0; 240];
    (0..steps)
        .map(|step| {
            for (_, p) in arrivals.iter().filter(|(at, _)| *at == step) {
                listener.take(p);
            }
            listener.fill(&mut out);
            loudness(&out)
        })
        .collect()
}

fn on_time(pieces: &[Vec<u8>]) -> Vec<(usize, &Vec<u8>)> {
    pieces.iter().enumerate().map(|(i, p)| (i * 4, p)).collect()
}

/// Steps of silence between the first and the last sound.
fn holes(loud: &[f32]) -> usize {
    let heard = |v: &&f32| **v > 0.002;
    let first = loud
        .iter()
        .position(|v| heard(&v))
        .expect("something is heard");
    let last = loud.iter().rposition(|v| heard(&v)).unwrap();
    loud[first..last].iter().filter(|v| !heard(v)).count()
}

#[test]
fn a_held_key_carries_a_voice_across_and_ends_when_let_go() {
    let mut speaker = Speaker::new(65_500).unwrap();
    let mut sent = pieces(&mut speaker, &voice(1.0), Talk::Held);
    assert_eq!(sent.len(), 50);
    assert!(speaker.speaking());
    sent.extend(pieces(&mut speaker, &voice(0.5), Talk::Off));
    assert!(!speaker.speaking() && sent.len() < 60, "{}", sent.len());
    assert!(sent.iter().all(|p| p.len() <= PIECE_MAX));
    let bytes: usize = sent.iter().map(Vec::len).sum();
    assert!(
        bytes / sent.len() < 110,
        "{} bytes a piece",
        bytes / sent.len()
    );

    let mut listener = Listener::new().unwrap();
    let loud = listen(&mut listener, &on_time(&sent), 260);
    let first = loud.iter().position(|l| *l > 0.002).unwrap();
    assert!(first < 24, "heard after {} ms", first * 5);
    assert_eq!(holes(&loud), 0);
    assert!(!listener.speaking());
}

#[test]
fn an_open_microphone_sends_voices_and_neither_a_fan_nor_silence() {
    let mut speaker = Speaker::new(0).unwrap();
    assert_eq!(pieces(&mut speaker, &noise(1.0), Talk::Open).len(), 0);
    let said = pieces(&mut speaker, &voice(0.6), Talk::Open);
    assert!(
        said.len() > 24,
        "{} of 30 pieces, with the start of it",
        said.len()
    );
    let after = pieces(&mut speaker, &noise(1.0), Talk::Open);
    assert!((1..40).contains(&after.len()), "{}", after.len());
    assert_eq!(after.last().unwrap()[2] & LAST, LAST);
    assert!(pieces(&mut speaker, &voice(0.2), Talk::Off).is_empty());
}

#[test]
fn a_quiet_voice_is_lifted_and_a_shout_does_not_break() {
    let heard = |gain: f32| {
        let mut speaker = Speaker::new(0).unwrap();
        let mut frame = vec![];
        for part in voice(2.0).chunks_exact(FRAME) {
            frame = part.iter().map(|s| s * gain).collect();
            let sure = speaker.cleaned(&mut frame);
            speaker.even_out(&mut frame, sure);
            assert!(frame.iter().all(|s| s.abs() <= 1.0));
        }
        loudness(&frame)
    };
    let (quiet, plain, shout) = (heard(0.25), heard(1.0), heard(6.0));
    assert!(
        plain / quiet < 2.2,
        "four times quieter comes out {} times",
        plain / quiet
    );
    assert!(
        shout / plain < 3.0,
        "six times louder comes out {} times",
        shout / plain
    );
}

#[test]
fn a_voice_survives_lost_late_and_swapped_pieces() {
    let mut speaker = Speaker::new(7).unwrap();
    let mut sent = pieces(&mut speaker, &voice(2.0), Talk::Held);
    sent.extend(pieces(&mut speaker, &noise(0.3), Talk::Off));
    // One in ten lost, every other one up to 40 ms late.
    let mut arrivals = on_time(&sent);
    arrivals.retain(|(at, _)| at / 4 % 10 != 6);
    for (i, a) in arrivals.iter_mut().enumerate() {
        a.0 += [0, 3, 8, 1, 6][i % 5];
    }
    let mut listener = Listener::new().unwrap();
    let loud = listen(&mut listener, &arrivals, 520);
    // (Between two syllables it may fade for less than a piece.)
    assert!(holes(&loud) < 4, "{} ms of silence", 5 * holes(&loud));
    assert!(!listener.speaking());
}

#[test]
fn a_hiccup_does_not_leave_the_listener_behind() {
    let mut speaker = Speaker::new(7).unwrap();
    let sent = pieces(&mut speaker, &voice(3.0), Talk::Held);
    // The network holds half a second back and then gives it all at once.
    let mut arrivals = on_time(&sent);
    for a in arrivals.iter_mut().filter(|a| (120..220).contains(&a.0)) {
        a.0 = 220;
    }
    let mut listener = Listener::new().unwrap();
    listen(&mut listener, &arrivals, 600);
    let most = listener.hold + 3 * 3;
    assert!(
        listener.waiting.len() <= most,
        "{} waiting",
        listener.waiting.len()
    );
}

#[test]
fn a_friend_who_starts_the_game_again_is_heard_and_nonsense_is_not() {
    let mut listener = Listener::new().unwrap();
    for start in [40_000, 39_950, 12] {
        let mut speaker = Speaker::new(start).unwrap();
        let mut sent = pieces(&mut speaker, &voice(1.2), Talk::Held);
        sent.extend(pieces(&mut speaker, &noise(0.3), Talk::Off));
        let loud = listen(&mut listener, &on_time(&sent), 360);
        let heard = loud.iter().filter(|l| **l > 0.002).count();
        assert!(heard > 200, "from {start}: {heard} steps");
    }
    for junk in [vec![], vec![1], vec![0; 3], vec![255; 80], vec![7; 5000]] {
        listener.take(&junk);
    }
    listen(&mut listener, &[], 100);
    assert!(!listener.speaking());
}

use super::*;

/// Runs `voices` as a play would, until `done` or half a second is over.
fn run(voices: &mut VoiceChat, world: &mut World, o: &Voice, now: (bool, bool), done: impl Fn(&VoiceChat, usize) -> bool) -> usize {
    let (began, mut sent) = (Instant::now(), 0);
    while began.elapsed() < Duration::from_millis(500) && !done(voices, sent) {
        sent += voices.talk(now.0, now.1).len();
        voices.keep(world, o);
        std::thread::sleep(Duration::from_millis(2));
    }
    sent
}

#[test]
fn the_microphone_opens_only_for_a_friend_and_a_held_key() {
    let (mut world, o) = (World::new(), Voice::default());
    let mut voices = VoiceChat::new(true);
    for now in [(false, false), (true, false), (false, true)] {
        voices.talk(now.0, now.1);
        voices.keep(&mut world, &o);
        assert!(voices.ear.is_none(), "open at {now:?}");
    }
    // Held, with a friend there: it opens and sends.
    assert!(run(&mut voices, &mut world, &o, (true, true), |_, sent| sent > 0) > 0);
    assert!(voices.live().is_some());
    // Shut by its sign, off in the settings or alone again: closed at once.
    voices.shut = true;
    voices.talk(true, true);
    voices.keep(&mut world, &o);
    assert!(voices.ear.is_none() && voices.own(&o) == Own::Shut);
    voices.shut = false;
    let off = Voice { microphone: Mic::Off, ..Voice::default() };
    voices.talk(true, true);
    voices.keep(&mut world, &off);
    assert!(voices.ear.is_none() && voices.own(&off) == Own::Hidden);
    // The play is gone (the title): nothing asks for it any more.
    voices.talk(true, true);
    voices.keep(&mut world, &o);
    assert!(voices.ear.is_some());
    voices.keep(&mut world, &o);
    assert!(voices.ear.is_none());
}

#[test]
fn a_friends_voice_comes_out_of_the_mixer_and_a_silenced_one_does_not() {
    let mut speaker = Speaker::new(7).unwrap();
    let mut said = vec![];
    let voice: Vec<f32> = (0..u64::from(RATE) / 4).map(made_up).collect();
    speaker.hear(&voice, Talk::Held, |p| said.push(p.to_vec())).unwrap();
    let (tell, pieces) = sync_channel(WAITING);
    let level = Arc::new(Meter::default());
    let mut heard = Heard { pieces, listener: Listener::new().unwrap(), level: level.clone() };
    said.iter().for_each(|p| tell.send(p.clone()).unwrap());
    let mut out = vec![0.0; RATE as usize / 5 * 2];
    assert!(heard.fill(&mut out) && level.get() > 0.0);
    assert!(out.iter().any(|s| s.abs() > 0.02));
    assert!(out.chunks(2).all(|two| two[0] == two[1]));
    // Gone from the world: its place in the mixer ends.
    drop(tell);
    assert!(!heard.fill(&mut out));

    let (mut world, mut voices) = (World::new(), VoiceChat::new(true));
    voices.hear(&mut world, 3, "Mira", said[0].clone());
    assert!(voices.talking(3).is_some() && voices.talking(4).is_none());
    voices.silence("Tarn");
    voices.hear(&mut world, 4, "Tarn", said[0].clone());
    assert!(voices.talking(4).is_none());
}

#[test]
fn a_failure_is_told_once_and_the_try_out_ends_with_it() {
    let mut voices = VoiceChat::new(true);
    voices.try_out();
    voices.trouble("it was unplugged".into());
    assert_eq!(voices.trying(), TryOut::No);
    assert_eq!(voices.take_problem().as_deref(), Some("it was unplugged"));
    voices.trouble("it was unplugged".into());
    assert_eq!(voices.take_problem(), None);
    assert_eq!(voices.problem(), Some("it was unplugged"));
}

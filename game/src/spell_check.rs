//! Native spell checks on a real pair of actors. The default script goes
//! through the host and watches Stage::due. The optional reel uses the same
//! bodies, with no combat or lingering damage ticks to contaminate the shots.

use super::*;
use engine::fx::FxPhase;

const MEZ: &str = "mesmerize";
const BOLT: &str = "mind_fracture";
const FIRST: f32 = 2.;
const SECOND: f32 = 6.;

pub(super) struct Review {
    elapsed: f64,
    caster: UnitId,
    target: UnitId,
    ready: bool,
    next: usize,
    delay: f32,
    mez: Cast,
    bolt: Cast,
    cleared: bool,
    checked: bool,
    reel: Option<Reel>,
}

#[derive(Default)]
struct Cast {
    shown: bool,
    launch: Option<f32>,
    impact: Option<f32>,
}

impl Cast {
    fn landed(&self) -> bool {
        self.shown && self.launch.zip(self.impact).is_some_and(|(a, b)| b > a)
    }
}

impl Review {
    pub(super) fn load(
        host: &mut Host,
        who: PlayerId,
        land: &Continent,
        effects: &SpellFx,
    ) -> EngineResult<Self> {
        let p = host
            .player(who)
            .ok_or_else(|| bad("the spell demo needs a local player"))?;
        let caster = p.unit;
        let [s, c] = flat::toward(p.yaw_deg);
        let x = p.feet[0] + 6. * s;
        let z = p.feet[2] + 6. * c;
        let target = host
            .spawn_mob(
                "redjaw_scout",
                1,
                [x, land.height(x, z), z],
                p.yaw_deg + 180.,
                usize::MAX,
                0,
            )
            .map_err(bad)?;
        host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(true)));
        host.apply_intent(who, Intent::AutoAttack(false));
        host.apply_intent(who, Intent::Target(Some(target as u32)));
        Ok(Self {
            elapsed: 0.,
            caster,
            target,
            ready: false,
            next: 0,
            delay: 0.,
            mez: Cast::default(),
            bolt: Cast::default(),
            cleared: false,
            checked: false,
            reel: (setting("SOLVANE_FX_REEL").as_deref() == Some("1"))
                .then(|| Reel::load(effects))
                .transpose()?,
        })
    }

    // Engine's frame.time includes loading. Verify counts only shown frames.
    pub(super) fn begin_frame(&mut self, dt: f32) {
        self.elapsed += f64::from(dt);
    }

    pub(super) fn step(&mut self, host: &mut Host, who: PlayerId, session: &mut Session) {
        if self.reel.is_some() || !self.ready {
            return;
        }
        let casts = [(FIRST, MEZ), (SECOND, BOLT)];
        if let Some(&(time, spell)) = casts.get(self.next) {
            if self.elapsed as f32 >= time + self.delay {
                session.act(host, who, Intent::UseAbility(spell.into()));
                self.next += 1;
            }
        }
    }

    /// Observe the exact events that reached the effects player, not the
    /// earlier rules tick. A resisted spell never passes for a visible aura.
    pub(super) fn event(&mut self, world: &mut World, event: &FightEvent, played: bool) {
        let now = self.elapsed as f32;
        if self.reel.is_some() {
            return;
        }
        match event {
            FightEvent::CastStarted {
                unit,
                target,
                ability,
                ..
            }
            | FightEvent::Used {
                unit,
                target,
                ability,
                ..
            } if *unit == self.caster && *target == self.target => {
                let cast = match ability.as_str() {
                    MEZ => &mut self.mez,
                    BOLT => &mut self.bolt,
                    _ => return,
                };
                if matches!(event, FightEvent::CastStarted { .. }) {
                    cast.shown = played;
                    world.report(format!("{ability}_cast_s"), now);
                } else {
                    cast.launch = Some(now);
                    world.report(format!("{ability}_launch_s"), now);
                }
            }
            FightEvent::StatusOn { unit, from, status }
                if *unit == self.target && *from == self.caster && status == "mesmerized" =>
            {
                if played {
                    self.mez.impact = Some(now);
                }
                world.report("mesmerize_aura_s", now);
            }
            FightEvent::StatusOff { unit, status }
                if *unit == self.target && status == "mesmerized" =>
            {
                self.cleared = self.mez.impact.is_some() && self.bolt.impact == Some(now);
                world.report("mesmerize_off_s", now);
            }
            FightEvent::Hit {
                user,
                target,
                cause: Cause::Ability(id),
                amount,
                ..
            } if *user == self.caster && *target == self.target && id == BOLT && *amount > 0. => {
                self.bolt.impact = Some(now);
                world.report("mind_fracture_hit_s", now);
            }
            FightEvent::Missed {
                user, target, kind, ..
            } if *user == self.caster && *target == self.target => {
                world.report("spell_miss", format!("{kind:?}"));
                // A real resist is a valid roll, but there is no aura to
                // inspect. Recast through the host and move the camera and
                // remaining cues together. Never force a hit in the rules.
                if self.next > 0 && self.delay < 6. {
                    self.next -= 1;
                    self.delay += 3.;
                    world.report("spell_retry_delay_s", self.delay);
                }
            }
            _ => {}
        }
    }

    pub(super) fn view(
        &mut self,
        world: &mut World,
        bodies: &Bodies,
        frame_pair: bool,
    ) -> EngineResult<()> {
        let now = self.elapsed as f32;
        let pair = bodies.get(self.caster).zip(bodies.get(self.target));
        self.ready = pair.is_some_and(|(a, b)| a.alive && b.alive);
        if now >= FIRST && (now < SECOND || self.reel.is_some()) {
            world.check("both spell actors are present and alive", self.ready);
        }
        if self.reel.is_none() && now >= 9. + self.delay && !self.checked {
            self.checked = true;
            world.check(
                "Mesmerize showed a cast and a delayed aura",
                self.mez.landed(),
            );
            world.check(
                "Mind-Fracture showed a cast and a delayed hit",
                self.bolt.landed(),
            );
            world.check("Mesmerize ended on the visible hit frame", self.cleared);
        }
        let Some((from, to)) = pair else {
            return Ok(());
        };
        let close = if let Some(reel) = &mut self.reel {
            reel.advance(world, from, to, now)?
        } else {
            (4.25..5.9).contains(&(now - self.delay))
        };
        if frame_pair {
            let a = world.world_transform(from.entity)?.w_axis.truncate();
            let b = world.world_transform(to.entity)?.w_axis.truncate();
            let forward = (b - a).with_y(0.).normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(forward);
            let (focus, shift) = if self.reel.is_none()
                && now >= SECOND - 0.35
                && self.next >= 1
                && self.mez.impact.is_some()
            {
                (a + Vec3::Y * 1.4 + forward * 2.4, -forward * 6.4)
            } else if close {
                (b + Vec3::Y * 1.1, side * 3.8 - forward * 1.8)
            } else {
                (a.lerp(b, 0.5) + Vec3::Y * 1.1, side * 6.7 - forward * 1.4)
            };
            world.look_at_up(focus + shift + Vec3::Y * 1.1, focus, Vec3::Y);
        }
        Ok(())
    }
}

// Three seconds per file, sorted by stem with moments last. At 60 Hz
// cue i starts at frame 120 + 180*i. See fx_reel_frames in the report.
// After the last moment fades, three bolts overlap two sustained effects.
struct Clip {
    name: String,
    fx: Fx,
    moment: bool,
    cast: bool,
}

struct Cue {
    time: f32,
    clip: usize,
    power: f32,
    on_caster: bool,
}

struct Reel {
    clips: Vec<Clip>,
    cues: Vec<Cue>,
    next: usize,
    handles: Vec<(FxHandle, Option<f32>)>,
    close: bool,
    checked: bool,
}

impl Reel {
    fn load(effects: &SpellFx) -> EngineResult<Self> {
        // Enumerate once during loading. Include timelines outside the
        // combat table (the two portal skins), but reuse loaded combat FX.
        let mut clips = Vec::new();
        for entry in std::fs::read_dir(root().join("assets/fx")).map_err(bad)? {
            let path = entry.map_err(bad)?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| bad("bad FX file name"))?;
            let fx = match effects.effect(name) {
                Some(loaded) => loaded.clone(),
                None => Fx::load(&path)?,
            };
            clips.push(Clip {
                name: name.into(),
                moment: effects.table.moments.values().any(|m| m == name),
                cast: fx
                    .layers
                    .iter()
                    .any(|l| matches!(l.phase, FxPhase::Cast | FxPhase::Travel)),
                fx,
            });
        }
        clips.sort_by(|a, b| (a.moment, &a.name).cmp(&(b.moment, &b.name)));
        let mut cues: Vec<_> = (0..clips.len())
            .map(|clip| Cue {
                time: FIRST + 3. * clip as f32,
                clip,
                power: 1.,
                on_caster: false,
            })
            .collect();
        let overlap = FIRST + 3. * clips.len() as f32 + 2.;
        for (dt, name, power, on_caster) in [
            (0., "aura_ward", 1., false),
            (0., "aura_mez", 1., false),
            // Same sign on two different body types, from the same camera.
            (0., "aura_mez", 1., true),
            (0., "psychic_bolt", 1., false),
            (0.32, "psychic_bolt", effects.table.power(30), false),
            (0.64, "psychic_bolt", effects.table.power[1], false),
        ] {
            let clip = clips
                .iter()
                .position(|c| c.name == name)
                .ok_or_else(|| bad(format!("missing overlap effect {name}")))?;
            cues.push(Cue {
                time: overlap + dt,
                clip,
                power,
                on_caster,
            });
        }
        Ok(Self {
            clips,
            cues,
            next: 0,
            handles: Vec::with_capacity(8),
            close: false,
            checked: false,
        })
    }

    fn advance(&mut self, world: &mut World, from: Body, to: Body, now: f32) -> EngineResult<bool> {
        while let Some(cue) = self.cues.get(self.next).filter(|cue| now >= cue.time) {
            if self.next == 0 {
                let frames: Vec<_> = self
                    .cues
                    .iter()
                    .map(|c| ((c.time * 60.).round() as u32, &self.clips[c.clip].name))
                    .collect();
                world.report("fx_reel_frames", frames);
            }
            let clip = &self.clips[cue.clip];
            let play = if clip.cast {
                FxPlay::between(from.entity, to.entity)
                    .height(from.height_m)
                    .cast_time(0.75)
            } else if clip.moment || cue.on_caster {
                FxPlay::on(from.entity).height(from.height_m)
            } else {
                FxPlay::on(to.entity).height(to.height_m)
            };
            self.close = !clip.cast && !clip.moment && self.next < self.clips.len();
            let handle = world.play_fx(&clip.fx, play.power(cue.power))?;
            let stop_at = clip
                .fx
                .layers
                .iter()
                .any(|layer| layer.phase == FxPhase::Status && layer.duration.is_none())
                .then_some(cue.time + 1.8);
            self.handles.push((handle, stop_at));
            self.next += 1;
            world.report("fx_reel_started", self.next);
            world.report("fx_reel_last", &clip.name);
        }

        // End sustained layers, let their actual fade run and verify that
        // the engine retired every handle belonging to this review.
        for (h, stop_at) in &mut self.handles {
            if stop_at.is_some_and(|t| now >= t) {
                world.stop_fx(*h);
                *stop_at = None;
            }
        }
        self.handles
            .retain(|(h, _)| world.fx_player().is_playing(*h));
        if !self.checked && self.cues.last().is_some_and(|c| now > c.time + 5.) {
            self.checked = true;
            world.check(
                "the reel showed every clip and the overlaps",
                self.next == self.cues.len(),
            );
            world.check("all reel effects finished", self.handles.is_empty());
            world.report("fx_reel_remaining", self.handles.len());
        }
        Ok(self.close)
    }
}

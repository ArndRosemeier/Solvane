//! A local account of a defeat, plus the choice to release or wait.
//! Both host and guests see the same fight events. A snapshot alone can
//! explain recovery, but cannot identify a killing blow.

use crate::host::{Avatar, Event, Host, Stamped, TICK_HZ};
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use solvane_rules::death::Recover;
use solvane_rules::inventory::coin_text;
use solvane_rules::{Cause, FightEvent, UnitId};
use std::collections::BTreeMap;
use std::path::Path;

pub struct DeathUi {
    skin: std::sync::Arc<UiSkin>,
    recap: Recap,
}

#[derive(Default)]
struct Recap {
    seat: Option<(PlayerId, UnitId)>,
    // Only positive hits on this player in the current fight count.
    attackers: BTreeMap<UnitId, u64>,
    defeat: Option<(u64, Vec<String>)>,
}

impl Recap {
    /// A fatal Hit and Died arrive in the same host drain. Never reach
    /// into an earlier batch for a missing cause, even from the same foe.
    fn observe(&mut self, host: &Host, who: PlayerId, events: &[Stamped]) -> Vec<String> {
        let Some(p) = host.player(who) else {
            *self = Self::default();
            return vec![];
        };
        let seat = Some((who, p.unit));
        if self.seat != seat {
            *self = Self {
                seat,
                ..Self::default()
            };
        }
        let mut last = None;
        let mut fell = false;
        for Stamped { tick, event } in events {
            match event {
                Event::Fight(FightEvent::Hit {
                    user,
                    target,
                    amount,
                    cause,
                    ..
                }) if *target == p.unit && *amount > 0.0 => {
                    last = Some((*tick, *user, cause));
                    if *user != p.unit {
                        self.attackers.insert(*user, *tick);
                    }
                }
                Event::Fight(FightEvent::Died { unit, killer }) if *unit == p.unit => {
                    let blow = last
                        .take()
                        .filter(|(at, user, _)| at == tick && user == killer);
                    self.defeat = blow.and_then(|(_, user, cause)| {
                        self.describe(host, p, user, cause, *tick)
                            .map(|lines| (*tick, lines))
                    });
                    self.attackers.clear();
                    fell = true;
                }
                Event::Fight(FightEvent::Disengaged { unit } | FightEvent::Revived { unit })
                    if *unit == p.unit =>
                {
                    self.attackers.clear();
                    last = None;
                }
                Event::MobGone { unit } | Event::MobSpawned { unit } => {
                    // A unit slot can be reused for a different creature.
                    self.attackers.remove(unit);
                    last = last.filter(|(_, user, _)| user != unit);
                }
                _ => {}
            }
        }
        // A party wipe can release everyone before the panel ever draws.
        // Send that recap to the combat log once.
        if p.dead_since.is_none() {
            let defeat = self.defeat.take();
            if fell {
                let mut lines = defeat.map(|(_, lines)| lines).unwrap_or_default();
                lines.extend(recovery(host, p));
                return lines;
            }
        }
        vec![]
    }

    fn describe(
        &self,
        host: &Host,
        p: &Avatar,
        killer: UnitId,
        cause: &Cause,
        tick: u64,
    ) -> Option<Vec<String>> {
        if killer == p.unit {
            // Unattributed harm uses the victim's own id too.
            return match cause {
                Cause::Status(id) if id == "falling" => Some(vec![
                    "You fell from a height.".into(),
                    "Look for a gentler descent.".into(),
                ]),
                Cause::Status(id) if id == "lava" => Some(vec![
                    "You burned in lava.".into(),
                    "Keep to the stone banks, or go round.".into(),
                ]),
                Cause::Status(id) if id == "drowning" => Some(vec![
                    "You drowned.".into(),
                    "Surface before your breath runs out.".into(),
                ]),
                Cause::Status(id) if id == "steam" => Some(vec![
                    "You were scalded by steam.".into(),
                    "It hisses before it blows. Step off when you hear it.".into(),
                ]),
                Cause::Status(id) if id == "foul_gas" => Some(vec![
                    "You choked on foul gas out of the ground.".into(),
                    "A yellow wisp creeps out before the cloud does. Step back, and let your foe stand in it.".into(),
                ]),
                Cause::Status(id) if id == "dust_in_the_eyes" => Some(vec![
                    "You choked on the dust of a puffball.".into(),
                    "It swells before it bursts. Step back, and let your foe stand in it.".into(),
                ]),
                Cause::Status(id) if id == "current" => Some(vec![
                    "The current in the water killed you.".into(),
                    "The cables spit sparks before it runs. Get up out of the water when they do.".into(),
                ]),
                Cause::Status(id) if id == "swoop" => Some(vec![
                    "A drake swept over you and froze you with its breath.".into(),
                    "Its shadow comes first, and rime where it will strike. It sits on a crag between its flights: kill it there, and the way is quiet.".into(),
                ]),
                Cause::Status(id) if id == "blight_censer" => Some(vec![
                    "You breathed the blight out of a censer.".into(),
                    "Its lid rattles before the cloud comes. Step back, and let your foe stand in it.".into(),
                ]),
                Cause::Status(id) if id == "circling_stone" => Some(vec![
                    "A flying stone struck you.".into(),
                    "They come by on a steady beat. Keep to the wall, or run along between two of them.".into(),
                ]),
                Cause::Status(id) if id == "lurker" => Some(vec![
                    "Something in the water took you.".into(),
                    "The water swells before it comes up. Step back from the edge, or kill what swims there.".into(),
                ]),
                Cause::Status(id) if matches!(id.as_str(), "thermal_fissure" | "choking_ash") => {
                    Some(vec![
                        format!(
                            "Final blow · {}",
                            crate::view::ability_or_status_name(host, id)
                        ),
                        "Wait for the hazard to subside before crossing.".into(),
                    ])
                }
                _ => None,
            };
        }
        if matches!(cause, Cause::Status(id) if id == crate::host::CREEPING_ROT) {
            return Some(vec![
                "The rot on the floor killed you.".into(),
                "It grows while you are near. Step off it, or break the knot it comes out of.".into(),
            ]);
        }
        let (foe, level) = host.unit_identity(killer)?;
        let attack = match cause {
            Cause::Swing => "weapon swing".to_owned(),
            Cause::Ability(id) | Cause::Status(id) => crate::view::ability_or_status_name(host, id),
        };
        let mut danger = format!("Foe level {} · Your level {}", level, p.kit.level);
        if let Some(rank) = host
            .mob(killer)
            .map(|m| &host.rules().ui.rank_names.of(m.rank).word)
            .filter(|word| !word.is_empty())
        {
            danger.push_str(&format!(" · {rank}"));
        }
        let mut lines = vec![format!("Final blow · {} · {attack}", foe), danger];
        let others: Vec<_> = self
            .attackers
            .iter()
            .filter(|(id, at)| {
                **id != killer && tick.saturating_sub(**at) <= (TICK_HZ * 10.) as u64
            })
            .filter_map(|(id, _)| host.unit_identity(*id).map(|(name, _)| name))
            .collect();
        if !others.is_empty() {
            let mut names = others[..others.len().min(2)].join(", ");
            if others.len() > 2 {
                names.push_str(&format!(" and {} more", others.len() - 2));
            }
            lines.push(format!("Also hit you in the last ten seconds · {names}"));
            lines.push("Try taking on one foe at a time.".into());
        } else if level > p.kit.level {
            lines.push("Look for a foe closer to your level.".into());
        } else {
            lines.push(format!("Ask a companion to help against {}.", foe));
        }
        Some(lines)
    }
}

fn recovery(host: &Host, p: &Avatar) -> Vec<String> {
    let Some(stone) = &p.kit.gravestone else {
        return vec![];
    };
    let rules = host.rules();
    let mut lines = crate::view::grave_effects(host, p, stone.coin);
    lines.push(format!(
        "Come within {} m of your marked grave to recover for free.",
        rules.walk_back_reach()
    ));
    // A keeper's or innkeeper's actual quote also depends on standing.
    let price = |how| rules.recovery_price(how, p.kit.level).ok().map(coin_text);
    if let (Some(keeper), Some(room)) = (price(Recover::GraveKeeper), price(Recover::InnRest)) {
        lines.push(format!("Grave-keeper · Base fee {keeper}"));
        lines.push(format!("Inn room · Base fee {room}"));
        if stone.coin > 0 {
            lines.push("Either fee can come out of the coin in your grave.".into());
        }
    }
    for gate in rules.services.kinds.values().filter_map(|s| s.gate.as_ref()) {
        lines.push(format!("Passage wizard · Gate to your grave {}, or on credit", coin_text(gate.grave_copper)));
    }
    if p.kit.debt > 0.0 {
        if let Ok(Some(walk)) = rules.recover(
            &mut p.kit.gravestone.clone(),
            Recover::WalkBack,
            &mut p.kit.progress(),
            0.,
        ) {
            lines.push(format!(
                "Walking back clears {:.0} of {:.0} XP debt. Paid recovery leaves it.",
                walk.debt_off, p.kit.debt
            ));
        }
    }
    lines
}

impl DeathUi {
    pub fn new(ui_dir: &Path) -> EngineResult<DeathUi> {
        Ok(DeathUi {
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            recap: Recap::default(),
        })
    }

    pub fn observe(&mut self, host: &Host, who: PlayerId, events: &[Stamped]) -> Vec<String> {
        self.recap.observe(host, who, events)
    }

    /// Draws the panel while `me` lies dead; the Release button (or Enter)
    /// gives [`Intent::Release`].
    pub fn draw(&self, frame: &Frame, host: &Host, me: PlayerId) -> Option<Intent> {
        let p = host.player(me)?;
        let since = p.dead_since?;
        let left = (host.rules().release_wait() - (host.time_s() - since)).max(0.0);
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let mut lines = self
            .recap
            .defeat
            .as_ref()
            .filter(|(at, _)| *at as f32 / TICK_HZ == since)
            .map(|(_, lines)| lines.clone())
            .unwrap_or_default();
        lines.extend(recovery(host, p));
        if p.kit.gravestone.is_none() && !host.rules().death_debt_applies(p.kit.level) {
            let from = host.rules().death.xp_debt.from_level;
            lines.push(format!("You keep your coin and experience. Graves begin at level {from}."));
        }
        if host.in_party() {
            lines.push("A friend's resurrection can still raise you here.".into());
        }
        lines.push(format!(
            "Release to wake at your bind point now, or wait {}:{:02}.",
            (left / 60.) as u32,
            (left % 60.) as u32
        ));
        let height = 130. + lines.iter().map(|line| ui.paragraph_height(600., line, "body")).sum::<f32>();
        let rect = Rect::from_center_size(pos2(ui.size().x * 0.5, 405.), vec2(640., height));
        // Its words must read over names, banners and a sunlit street.
        ui.window(
            Window::titled("death", rect, "You have fallen")
                .dim(0.72)
                .no_close_button()
                .no_escape(),
        );
        let mut y = rect.min.y + 62.;
        for line in &lines {
            y += ui.paragraph(pos2(rect.min.x + 20., y), 600., line, "body");
        }
        let b = Rect::from_center_size(pos2(rect.center().x, rect.max.y - 34.0), vec2(220.0, 40.0));
        let enter = frame
            .ui
            .ctx()
            .input(|i| i.key_pressed(engine::egui::Key::Enter));
        (ui.button("death-release", b, "Release", ButtonKind::Primary, true)
            .clicked
            || enter)
            .then_some(Intent::Release)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravestone::Gravestones;
    use crate::host::{Kit, OpenGround, Publisher};
    use solvane_rules::ItemOp;
    

    use solvane_rules::test_rules as rules;

    fn fixture(level: u32) -> (Host, PlayerId, UnitId, UnitId) {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.set_world("Veridia@Ava");
        let me = h
            .join_as("Ava", Kit::new("paladin", "human", level), [0.; 3], 0.)
            .unwrap();
        h.set_home(me, [50., 0., 0.]);
        let u = h.player(me).unwrap().unit;
        let foe = h
            .spawn_mob("redjaw_scout", 9, [0., 0., 4.], 0., 0, 0)
            .unwrap();
        h.take_events();
        (h, me, u, foe)
    }

    #[test]
    fn same_recap_on_a_guest_and_host_and_personal_marker_until_recovery() {
        let (mut h, me, u, foe) = fixture(rules().death.xp_debt.from_level);
        h.player_mut_for_test(me)
            .inventory
            .apply(rules(), ItemOp::Coin(340))
            .unwrap();
        let another = h
            .spawn_mob("redjaw_scout", 6, [0., 0., 5.], 0., 0, 0)
            .unwrap();
        h.take_events();
        let mut publisher = Publisher::new();
        let mut guest = Host::from_snapshot(
            rules(),
            OpenGround,
            "Downs",
            vec![],
            None,
            &publisher.snapshot(&h, 0.),
            me,
        )
        .unwrap();
        h.fight_mut_for_test()
            .harm_from(Some(another), u, 1., Cause::Swing);
        h.fight_mut_for_test()
            .harm_from(Some(foe), u, 50000., Cause::Status("burning".into()));
        h.tick();
        let events = h.take_events();
        guest
            .apply_tick(&publisher.tick(&h, &events, 0.), me)
            .unwrap();
        let received = guest.take_events();
        let mut local = Recap::default();
        let mut remote = Recap::default();
        local.observe(&h, me, &events);
        remote.observe(&guest, me, &received);
        assert_eq!(local.defeat, remote.defeat);
        let (at, lines) = local.defeat.unwrap();
        let p = h.player(me).unwrap();
        assert_eq!(Some(at as f32 / TICK_HZ), p.dead_since);
        assert!(lines[0].contains("Burning"));
        assert!(lines[1].contains("Foe level 9"));
        assert!(lines[2].contains("Also hit"));
        assert!(lines[3].contains("one foe"));
        let facts = recovery(&h, p).join(" ");
        assert!(facts.contains(&coin_text(340)) && facts.contains("Grave-keeper"));
        assert!(facts.contains("XP debt") && facts.contains("Gear bonuses"));
        let chat = events.iter()
            .filter_map(|e| crate::view::log_line(&h, me, &e.event).map(|s| s.0))
            .collect::<Vec<_>>().join(" ");
        assert!(chat.contains(&coin_text(340)) && chat.contains("Gear bonuses"));
        assert_eq!(Gravestones::location(&h, me), None);
        h.apply_intent(me, Intent::Release);
        let events = h.take_events();
        guest
            .apply_tick(&publisher.tick(&h, &events, 0.), me)
            .unwrap();
        assert_eq!(Gravestones::location(&guest, me), Some([0.; 3]));
        assert_eq!(Gravestones::location(&h, me), Some([0.; 3]));
        h.recover_stone(me, Recover::WalkBack, 0.);
        assert_eq!(Gravestones::location(&h, me), None);
    }

    #[test]
    fn protected_guest_keeps_their_purse_and_has_no_recovery_to_attempt() {
        let (mut h, me, u, foe) = fixture(1);
        h.grant_coin(me, 340);
        h.take_events();
        let mut publisher = Publisher::new();
        let mut guest = Host::from_snapshot(
            rules(), OpenGround, "Downs", vec![], None, &publisher.snapshot(&h, 0.), me,
        ).unwrap();
        h.fight_mut_for_test().harm_from(Some(foe), u, 50000., Cause::Swing);
        h.tick();
        let events = h.take_events();
        guest.apply_tick(&publisher.tick(&h, &events, 0.), me).unwrap();
        let p = guest.player(me).unwrap();
        assert!(p.dead_since.is_some());
        assert!(recovery(&guest, p).is_empty());
        h.apply_intent(me, Intent::Release);
        let events = h.take_events();
        guest.apply_tick(&publisher.tick(&h, &events, 0.), me).unwrap();
        let p = guest.player(me).unwrap();
        assert!(p.dead_since.is_none() && p.kit.gravestone.is_none());
        assert_eq!(p.inventory.coin(), 340);
        assert_eq!(Gravestones::location(&guest, me), None);
        let chat = guest.take_events().iter()
            .filter_map(|e| crate::view::log_line(&guest, me, &e.event).map(|s| s.0))
            .collect::<Vec<_>>().join(" ");
        assert!(chat.contains("You wake at your bind point."));
        assert!(!chat.contains("grave") && !chat.contains("debt") && !chat.contains("recover"));
    }

    #[test]
    fn missing_blow_gives_only_actual_recovery_terms() {
        let (mut h, me, u, foe) = fixture(8);
        h.fight_mut_for_test()
            .harm_from(Some(foe), u, 50000., Cause::Swing);
        h.tick();
        let mut events = h.take_events();
        events.retain(|e| !matches!(e.event, Event::Fight(FightEvent::Hit { .. })));
        let mut recap = Recap::default();
        recap.observe(&h, me, &events);
        assert!(recap.defeat.is_none());
        let p = h.player(me).unwrap();
        let facts = recovery(&h, p).join(" ");
        assert!(facts.contains("XP debt") && facts.contains("Paid recovery"));
        assert!(p.kit.gravestone.is_some() && p.kit.debt > 0.);
    }

    #[test]
    fn simultaneous_party_release_logs_only_the_local_defeat_once() {
        let (mut h, me, u, foe) = fixture(1);
        let friend = h.join("Sol", [0.; 3], 0.);
        let ally = h.player(friend).unwrap().unit;
        h.fight_mut_for_test()
            .harm_from(Some(foe), u, 50000., Cause::Swing);
        h.fight_mut_for_test()
            .harm_from(Some(foe), ally, 50000., Cause::Status("burning".into()));
        h.tick();
        let events = h.take_events();
        let mut recap = Recap::default();
        let log = recap.observe(&h, me, &events).join(" ");
        assert!(log.contains("weapon swing") && !log.contains("Burning"));
        assert!(!log.contains("grave") && !log.contains("Grave-keeper") && !log.contains("debt"));
        assert!(recap.observe(&h, me, &[]).is_empty());
    }
}

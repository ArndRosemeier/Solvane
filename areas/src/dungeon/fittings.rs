//! Optional machinery in hand-routed excavations. Compile the same parts as a
//! generated delve so server rules, click targets and solid jambs agree.
use super::delves::at_height;
use super::secrets::{MOUTH_WITHIN_M, SET_BACK_M, STONE_UP_M, WRITING_UP_M};
use super::*;
use solvane_base::flat::{self, Frame};
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Fitting {
    Cache {
        id: String,
        at: [f32; 3],
        name: String,
        yaw: f32,
        /// What it is kept in.
        look: ChestLook,
    },
    Mark {
        id: String,
        at: [f32; 3],
        label: String,
        name: String,
        /// It is worked, not read, and this is the way it faces.
        #[serde(default)]
        lever: Option<f32>,
        /// What one takes hold of. Only with `lever`.
        #[serde(default)]
        pull: Option<Pull>,
        /// What the writing is on, and the way that faces. Only without `lever`.
        #[serde(default)]
        on: Option<NoteOn>,
        #[serde(default)]
        yaw: Option<f32>,
    },
    Door {
        id: String,
        at: [f32; 3],
        yaw: f32,
        name: String,
        /// `key` (the default), `hand`, `boss` or `mimic`: see [`DoorOpens`].
        #[serde(default)]
        opens: Way,
        /// The mark that opens it, or the key that `boss` drops.
        #[serde(default)]
        key: Option<String>,
        /// Who drops its key, or whose fall opens it.
        #[serde(default)]
        boss: Option<String>,
        /// The only side it opens from. Left out: either.
        #[serde(default)]
        from: Option<DoorSide>,
        /// How often it has to be struck.
        #[serde(default)]
        blows: Option<u8>,
        /// The prompt, the refusal and the line for the party, in its own words.
        #[serde(default)]
        open: String,
        #[serde(default)]
        shut: String,
        #[serde(default)]
        says: String,
        #[serde(default)]
        look: DoorLook,
        /// The camp behind it that comes out at whoever opens it.
        #[serde(default)]
        rouses: Option<String>,
        /// The prompt for shutting it again. Left out: once open, it stays open.
        #[serde(default)]
        close: String,
        /// The bar that can lie across it. Only with `close`.
        #[serde(default)]
        bar: Option<DoorBar>,
        /// The camps whose people go through it and shut it behind them. Only with `close`.
        #[serde(default)]
        used_by: Vec<String>,
        /// Who has its `key` on them.
        #[serde(default)]
        carried_by: Vec<KeyCarrier>,
        /// The winch, lever or rope beside it. Only with `opens: hand`.
        #[serde(default)]
        handle: Option<DoorHandle>,
    },
    /// Something this place hides: see [`Secret`].
    Secret {
        id: String,
        /// For a wall: in the hidden passage, not far behind its mouth. For a loose stone or a
        /// writing: on the floor before the wall it is in. For a tripwire: under the middle of it.
        #[serde(default)]
        at: Option<[f32; 3]>,
        /// The way it faces: out of the hidden passage or the wall, into the room; along the
        /// passage for a tripwire.
        #[serde(default)]
        yaw: Option<f32>,
        is: Hides,
        /// The chest with the false bottom, instead of `at` and `yaw`.
        #[serde(default)]
        of: Option<String>,
        /// What lies behind the stone or under the bottom, or what is written.
        #[serde(default)]
        name: String,
        /// What gives a false wall away. At least one thing. The others are their own clue.
        #[serde(default)]
        clues: Vec<Clue>,
        /// From how far ordinary cunning notices it (m).
        #[serde(default)]
        distance_m: Option<f32>,
        /// The prompt for whoever has noticed it.
        open: String,
        /// The line for the party when it opens.
        #[serde(default)]
        says: String,
        /// The prompt for shutting it again. Left out: once open, it stays open.
        #[serde(default)]
        close: String,
        /// The camps whose people know of it and go through it. Only with `close`.
        #[serde(default)]
        used_by: Vec<String>,
    },
    /// The ground blows on a beat: it hisses first, then harms whoever stands on it.
    Vent {
        id: String,
        at: [f32; 3],
        radius: f32,
        period: f32,
        /// To a player, a companion or a pet, every half second. None for a gust.
        #[serde(default)]
        damage: f32,
        refuge: [f32; 3],
        /// What comes out of it: `melt` (the default), `steam`, `dust`, a `gust` of wind, or `current` (`at` is
        /// on the floor under a pool, and whoever stands in its water has it).
        #[serde(default)]
        of: VentOf,
        /// To an enemy who is in a fight, every half second. Left out: it spares them.
        #[serde(default)]
        foes: Option<f32>,
        /// Where a gust carries players (x, z in m/s), and nothing else.
        #[serde(default)]
        /// Of a `swoop`: from the middle to where the line of its flight ends (x, z in m).
        to: Option<[f32; 2]>,
        /// The camp whose first one sweeps over a `swoop`.
        #[serde(default)]
        by: Option<String>,
    },
    /// Deep mud over the floor: it slows every player, companion and pet who stands in it
    /// (`ai.json` `vents.mud`). Who lives there knows it. Reeds grow round it, on firm ground.
    Mire { id: String, at: [f32; 3], radius: f32 },
    /// Stones that circle `at` on their beat, `radius` out, and shove along whoever is in their way. Keep off
    /// their course, or run along with them. `at` is on the floor that they fly over.
    Orbit {
        id: String,
        at: [f32; 3],
        radius: f32,
        /// Once round, in seconds.
        period: f32,
        stones: u8,
        /// To a player, a companion or a pet whom one strikes. Left out: they fly where nobody can stand.
        #[serde(default)]
        damage: Option<f32>,
        /// To an enemy who is in a fight. Left out: it spares them.
        #[serde(default)]
        foes: Option<f32>,
    },
    /// Something large that swims round a pool under the water and snatches at its edge: one sees its wake,
    /// then the water swells, then it is there.
    Lurker {
        id: String,
        /// The pool it swims in.
        pool: String,
        /// Where it comes up, one after the other and round again (x, z). Close to an edge that one walks along.
        spots: Vec<[f32; 2]>,
        /// How far it reaches from there (m).
        radius: f32,
        /// How long it takes from one spot to the next, the snatch included (s).
        every: f32,
        /// To whom it strikes, and to an enemy who is in a fight.
        damage: f32,
        foes: f32,
        /// The creature whose doing it is. While that one fights, or once it is dead, the water is quiet.
        keeper: String,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum VentOf {
    /// Fire out of cracks with melt in them.
    #[default]
    Melt,
    /// White steam out of an iron valve.
    Steam,
    /// A puffball that swells, bursts and blinds whoever stands in its dust (`ai.json` `vents.dust`).
    Dust,
    /// Wind over open ground: it carries people along and hurts nobody.
    Gust,
    /// What runs through the water of a pool from a cable that hangs in it.
    Current,
    /// A cloud of blight out of a standing censer: it rolls down and lies on the floor.
    Censer,
    /// A winged beast that sweeps low over open ground and breathes frost on it. Its shadow comes first.
    Swoop,
}

/// What treasure is kept in. Its name should fit: a purse lies in no strongbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, serde::Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum ChestLook {
    /// The iron-bound box with a round lid.
    Trunk,
    /// Boards that lean out, a flat lid and rope to carry it by.
    SeaChest,
    /// Stone, under a slab that is pushed off.
    Coffer,
    /// Riveted iron.
    Strongbox,
    /// A split and hollowed log, roped.
    Log,
    /// Nailed boards of pale wood.
    Crate,
    /// Bronze on feet, with a lid like a roof.
    Casket,
    /// A tied sack.
    Sack,
    /// A barrel on end.
    Cask,
    /// A glazed pot with a lid.
    Crock,
    /// A small painted tin box.
    Tin,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    #[default]
    Key,
    Hand,
    Boss,
    Mimic,
}

/// What a secret is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Hides {
    /// A wall across a passage that gives way to whoever leans on it.
    Wall,
    /// A stone in a wall that comes out, with something behind it.
    Stone,
    /// A board in a chest with something under it.
    Bottom,
    /// Words scratched into a wall.
    Writing,
    /// A wire at the height of the shins: whoever walks through it is heard.
    Tripwire,
}

impl Hides {
    /// From how far ordinary cunning notices it (m), where its file does not say.
    fn notices_m(self) -> f32 {
        match self {
            Self::Wall => 7.,
            Self::Stone | Self::Tripwire => 5.,
            Self::Writing => 6.,
            Self::Bottom => 2.5,
        }
    }
}

#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct Fittings {
    pub secrets: Vec<Secret>,
    pub fixtures: Vec<DelveFixture>,
    pub hazards: Vec<HazardZone>,
    pub drops: Vec<(String, String, String)>,
}

/// The spots of a lurker on the water of its pool. At least two, all of them inside its round.
fn comes_up(file: &WarrenFile, pool: &str, spots: &[[f32; 2]]) -> Option<Vec<[f32; 3]>> {
    let pool = file.pools.iter().find(|p| p.id == pool)?;
    let inside = |s: &[f32; 2]| flat::dist(*s, pool.at) <= pool.radius_m;
    (spots.len() >= 2 && spots.iter().all(inside)).then(|| spots.iter().map(|s| [s[0], pool.level, s[1]]).collect())
}

impl Fittings {
    pub(super) fn build(file: &WarrenFile) -> Result<Self, WarrenError> {
        let mut set = Self::default();
        let mut ids = std::collections::BTreeSet::new();
        for f in &file.fittings {
            let (id, at) = match f {
                Fitting::Cache { id, at, .. }
                | Fitting::Mark { id, at, .. }
                | Fitting::Door { id, at, .. }
                | Fitting::Vent { id, at, .. }
                | Fitting::Orbit { id, at, .. }
                | Fitting::Mire { id, at, .. } => (id, *at),
                Fitting::Lurker { id, pool, spots, .. } => (id, comes_up(file, pool, spots).map_or([f32::NAN; 3], |s| s[0])),
                Fitting::Secret { id, .. } => (id, lies(file, f).map_or([f32::NAN; 3], |(at, _)| at)),
            };
            let invalid = || WarrenError(format!("{}: invalid fitting {id}", file.id));
            if id.is_empty() || !ids.insert(id) {
                return Err(invalid());
            }
            let (kind, yaw_deg, frame) = match f {
                Fitting::Cache { name, yaw, look, .. } => (
                    FixtureKind::Chest {
                        look: *look,
                        reward_id: format!("{id}_relic"),
                        reward_name: name.clone(),
                    },
                    *yaw,
                    None,
                ),
                Fitting::Mark { label, name, lever, pull, on, yaw, .. } => {
                    if lever.is_some() && (on.is_some() || yaw.is_some()) || lever.is_none() && pull.is_some() {
                        return Err(invalid());
                    }
                    let pull = pull.unwrap_or_default();
                    let mount = lever.map(|yaw_deg| LeverMount { yaw_deg, gap_m: 0., stand: true, pull });
                    let written = lever.is_none().then(|| on.unwrap_or_default());
                    let kind = FixtureKind::KeySource { label: label.clone(), key_name: name.clone(), lever: mount, written };
                    (kind, lever.or(*yaw).unwrap_or_default(), None)
                }
                Fitting::Door { yaw, .. } => (
                    FixtureKind::ProgressDoor(set.door(file, f, &mut ids).ok_or_else(invalid)?),
                    *yaw,
                    Some(DoorwayFrame::fitted(at, *yaw, 2.7, 3.2, 5., 5.)),
                ),
                Fitting::Secret { is, .. } => {
                    let (kind, secret) = hidden(file, f).ok_or_else(invalid)?;
                    let yaw = secret.yaw_deg;
                    set.secrets.push(secret);
                    let frame = (*is == Hides::Wall).then(|| DoorwayFrame::fitted(at, yaw, 2.7, 3., 5., 5.).thin(FALSE_WALL_M));
                    (kind, yaw, frame)
                }
                Fitting::Vent {
                    radius,
                    period,
                    damage,
                    refuge,
                    of,
                    foes,
                    to,
                    by,
                    ..
                } => {
                    let sweeps = *of == VentOf::Swoop;
                    let sound = match (of, to) {
                        (VentOf::Swoop, Some([x, z])) => *damage > 0. && *period >= SWOOP_PERIOD_S && foes.is_none() && (12.0..=40.0).contains(&x.hypot(*z)),
                        // Slower than a run, so that whoever leans into it holds out.
                        (VentOf::Gust, Some([x, z])) => *damage == 0. && foes.is_none() && (1.0..=5.0).contains(&x.hypot(*z)),
                        (VentOf::Gust | VentOf::Swoop, None) | (_, Some(_)) => false,
                        _ => *damage > 0. && foes.is_none_or(|f| f > 0.),
                    };
                    if *radius <= 0. || *period < 3. || !sound || by.is_some() != sweeps {
                        return Err(invalid());
                    }
                    let height_m = match of {
                        VentOf::Melt | VentOf::Steam | VentOf::Dust | VentOf::Censer => 2.6,
                        VentOf::Gust | VentOf::Swoop => 4.,
                        VentOf::Current => in_the_water(file, at).ok_or_else(invalid)?,
                    };
                    set.hazards.push(HazardZone {
                        id: id.clone(),
                        site: file.id.clone(),
                        kind: match of {
                            VentOf::Melt => HazardKind::ThermalFissure,
                            VentOf::Steam => HazardKind::Steam,
                            VentOf::Dust => HazardKind::Dust,
                            VentOf::Gust => HazardKind::Gust,
                            VentOf::Current => HazardKind::Current,
                            VentOf::Censer => HazardKind::Censer,
                            VentOf::Swoop => HazardKind::Swoop,
                        },
                        room: 0,
                        center: at,
                        radius_m: *radius,
                        height_m,
                        period_s: *period,
                        warn_frac: if sweeps { SWOOP_WARNS_S / period } else { 0.25 },
                        active_frac: if sweeps { SWOOP_LASTS_S / period } else { 0.23 },
                        damage_per_tick: *damage,
                        foes_per_tick: *foes,
                        push: to.filter(|_| !sweeps),
                        flies: by.clone().zip(*to).map(|(by, lane)| Flies { by, lane }),
                        escape_at: *refuge,
                        swims: vec![],
                        keeper: None,
                    });
                    continue;
                }
                Fitting::Orbit { radius, period, stones, damage, foes, .. } => {
                    // Slower than somebody who runs (7 m/s), and time enough between two stones to step out and back.
                    let speed = std::f32::consts::TAU * radius / period;
                    let between = period / f32::from(*stones);
                    if !(3. ..=30.).contains(radius) || !(1.0..=7.5).contains(&speed) || between < 4. || damage.is_some_and(|d| d <= 0.) {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone::orbit(id, &file.id, at, *radius, *period, *stones, [*damage, *foes]));
                    continue;
                }
                Fitting::Lurker { pool, spots, radius, every, damage, foes, keeper, .. } => {
                    let spots = comes_up(file, pool, spots).ok_or_else(invalid)?;
                    // Two seconds of swelling water at least, and it swims no faster than one can follow.
                    let far = |i: usize| flat::dist(spots[i], spots[(i + 1) % spots.len()]);
                    let fast = (0..spots.len()).any(|i| far(i) > every * 6.);
                    if !(2. ..=6.).contains(radius) || *every < 8. || fast || *damage <= 0. || *foes <= 0. || keeper.is_empty() {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone::lurker(id, &file.id, &spots, *radius, *every, keeper, [*damage, *foes]));
                    continue;
                }
                Fitting::Mire { radius, .. } => {
                    if !(1.5..=14.).contains(radius) {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone::mire(id, &file.id, at, *radius));
                    continue;
                }
            };
            set.fixtures.push(DelveFixture {
                id: id.clone(),
                at,
                yaw_deg,
                frame,
                kind,
                room: 0,
                link_id: None,
            });
        }
        Ok(set)
    }

    /// What door `f` asks for, with the key its boss drops. `None` for a door that says
    /// too little (its own words are not optional) or too much (blows on a lever's door).
    fn door<'a>(&mut self, file: &WarrenFile, f: &'a Fitting, ids: &mut std::collections::BTreeSet<&'a String>) -> Option<DoorSpec> {
        let Fitting::Door { id, at, name, opens, key, boss, from, blows, open, shut, says, look, rouses, close, bar, used_by, carried_by, handle, .. } = f else {
            return None;
        };
        let by_hand = matches!(opens, Way::Hand | Way::Mimic);
        let wants = [
            // (given, allowed, needed)
            (key.is_some(), *opens == Way::Key, *opens == Way::Key),
            (boss.is_some(), !by_hand, *opens == Way::Boss),
            (from.is_some(), by_hand, false),
            (blows.is_some(), *opens == Way::Hand, false),
            (!open.is_empty(), true, by_hand),
            (!shut.is_empty(), true, !by_hand || from.is_some() || handle.is_some()),
            (!carried_by.is_empty(), *opens == Way::Key && boss.is_none(), false),
            (!used_by.is_empty(), !close.is_empty(), false),
            (handle.is_some(), *opens == Way::Hand && blows.is_none() && from.is_none() && bar.is_none(), false),
        ];
        if wants.iter().any(|&(given, may, must)| given && !may || must && !given) || blows.is_some_and(|n| !(2..=5).contains(&n)) {
            return None;
        }
        if handle.as_ref().is_some_and(|h| flat::dist(h.at, *at) > DoorHandle::NEAR_M) {
            return None;
        }
        // Broken boards and a mimic's teeth do not shut again.
        let shuts = !close.is_empty();
        if shuts && (blows.is_some() || matches!(opens, Way::Boss | Way::Mimic))
            || bar.as_ref().is_some_and(|b| !shuts || b.outside.trim().is_empty() || !(2..=20).contains(&b.blows))
        {
            return None;
        }
        let opens = match (opens, key) {
            (Way::Key, Some(source)) => {
                if let Some(b) = boss {
                    if !ids.insert(source) || b.is_empty() {
                        return None;
                    }
                    self.drops.push((b.clone(), source.clone(), name.clone()));
                } else if !carried_by.is_empty() {
                    if !ids.insert(source) {
                        return None;
                    }
                } else if !file.fittings.iter().any(|q| matches!(q, Fitting::Mark { id, .. } if id == source)) {
                    return None;
                }
                DoorOpens::Key { source: source.clone(), name: name.clone() }
            }
            (Way::Hand, _) => DoorOpens::Hand { from: *from, blows: blows.unwrap_or(1) },
            (Way::Mimic, _) => DoorOpens::Mimic { from: *from },
            (Way::Boss, _) => {
                self.drops.push((boss.clone()?, id.clone(), name.clone()));
                DoorOpens::Boss
            }
            (Way::Key, None) => return None,
        };
        let open = if open.is_empty() { "Unlock door".into() } else { open.clone() };
        Some(DoorSpec {
            opens,
            open,
            shut: shut.clone(),
            says: says.clone(),
            look: *look,
            rouses: rouses.clone(),
            close: close.clone(),
            bar: bar.clone(),
            used_by: used_by.clone(),
            carried_by: carried_by.clone(),
            handle: handle.clone(),
        })
    }

    /// Stand the authored fittings on the carved floor under them: chests,
    /// key pedestals and the posts of levers. The file places them by hand
    /// in the open floor of a hall, so a lever keeps its place on its own
    /// post. A fitting with no floor under it is a mistake in the file.
    pub(super) fn mounted(mut self, warren: &Warren) -> Result<Self, WarrenError> {
        for fx in &mut self.fixtures {
            let id = &fx.id;
            let foot = match &mut fx.kind {
                FixtureKind::KeySource { .. } | FixtureKind::Chest { .. } => Some(&mut fx.at),
                FixtureKind::ProgressDoor(spec) => spec.handle.as_mut().map(|h| &mut h.at),
                _ => None,
            };
            if let Some(foot) = foot {
                let [x, y, z] = *foot;
                foot[1] = warren.dry_floor_below([x, y + 1.5, z], 4.).ok_or_else(|| {
                    WarrenError(format!(
                        "{}: no dry floor under {} at {:?}",
                        warren.id(),
                        id,
                        [x, y, z]
                    ))
                })?;
            }
        }
        // (The chests stand by now, and a false bottom lies in one.)
        let stand: std::collections::BTreeMap<String, [f32; 3]> = self.fixtures.iter().map(|fx| (fx.id.clone(), fx.at)).collect();
        for secret in &mut self.secrets {
            let at = settle(warren, secret, &stand).map_err(|why| {
                WarrenError(format!("{}: the secret {} {why} (at {:?}, yaw {})", warren.id(), secret.id, secret.at, secret.yaw_deg))
            })?;
            let fx = self.fixtures.iter_mut().find(|fx| fx.id == secret.id).expect("made together");
            fx.at = at;
        }
        for fx in &mut self.fixtures {
            let FixtureKind::ProgressDoor(door) = &fx.kind else { continue };
            let [wide, high] = across(warren, fx.at, fx.yaw_deg).ok_or_else(|| {
                WarrenError(format!("{}: the door {} does not stand across its passage (at {:?}, yaw {})", warren.id(), fx.id, fx.at, fx.yaw_deg))
            })?;
            fx.frame = Some(if door.look == DoorLook::Wall {
                DoorwayFrame::fitted(fx.at, fx.yaw_deg, 2.7, 3., wide.max(3.4), high.max(3.6)).thin(FALSE_WALL_M)
            } else {
                DoorwayFrame::fitted(fx.at, fx.yaw_deg, 2.7, 3.2, wide.max(5.), high.max(5.))
            });
        }
        Ok(self)
    }
}

/// How far the water of the pool round `at` stands over it, and a hand more: feet that
/// touch it are in it. `None` where there is none, or it is too shallow to wade in.
fn in_the_water(file: &WarrenFile, at: [f32; 3]) -> Option<f32> {
    let pool = file.pools.iter().find(|p| flat::dist(p.at, at) <= p.radius_m && p.level > at[1] + 0.2)?;
    Some(pool.level - at[1] + 0.05)
}

/// The longest writing (letters): it stands on one stone.
const WRITTEN_MOST: usize = 60;
/// How long the shadow of a `swoop` is there before the frost, and how long the frost lies (s).
pub const SWOOP_WARNS_S: f32 = 3.6;
pub const SWOOP_LASTS_S: f32 = 3.;
/// Its body is away about ten seconds, and sits for a while after that.
const SWOOP_PERIOD_S: f32 = 14.;
/// The widest passage a wire is drawn across (m).
const WIRE_MOST_M: f32 = 8.;

/// Where a fitting of kind `secret` is, and the way it faces: a false bottom as its chest.
fn lies(file: &WarrenFile, f: &Fitting) -> Option<([f32; 3], f32)> {
    let Fitting::Secret { at, yaw, is, of, .. } = f else { return None };
    let own = at.zip(*yaw);
    let Some(chest) = of else { return own.filter(|_| *is != Hides::Bottom) };
    if *is != Hides::Bottom || at.is_some() || yaw.is_some() {
        return None;
    }
    file.fittings.iter().find_map(|f| match f {
        // The boards of these are known, and they are deep enough.
        Fitting::Cache { id, at, yaw, look: ChestLook::SeaChest | ChestLook::Crate | ChestLook::Coffer, .. } if id == chest => Some((*at, *yaw)),
        _ => None,
    })
}

/// The fixture and the clues of a fitting of kind `secret`. `None` where it says too little, or
/// something its kind has no use for.
fn hidden(file: &WarrenFile, f: &Fitting) -> Option<(FixtureKind, Secret)> {
    let (at, yaw_deg) = lies(file, f)?;
    let Fitting::Secret { id, is, of, name, clues, distance_m, open, says, close, used_by, .. } = f else {
        return None;
    };
    let distance_m = distance_m.unwrap_or(is.notices_m());
    let mut kinds = clues.clone();
    kinds.sort_unstable();
    kinds.dedup();
    let wall = *is == Hides::Wall;
    let named = !name.trim().is_empty();
    let fits = match is {
        Hides::Wall => !clues.is_empty() && kinds.len() == clues.len() && !named && (used_by.is_empty() || !close.is_empty()),
        Hides::Stone | Hides::Bottom => named,
        Hides::Writing => named && name.chars().count() <= WRITTEN_MOST,
        Hides::Tripwire => !named,
    };
    let door_only = says.is_empty() && close.is_empty() && used_by.is_empty() && clues.is_empty();
    if !fits || distance_m <= 0. || open.trim().is_empty() || !wall && !door_only {
        return None;
    }
    let kind = if wall {
        FixtureKind::ProgressDoor(DoorSpec {
            opens: DoorOpens::Hand { from: None, blows: 1 },
            open: open.clone(),
            says: says.clone(),
            look: DoorLook::Wall,
            close: close.clone(),
            used_by: used_by.clone(),
            ..DoorSpec::keyed(String::new(), String::new())
        })
    } else {
        FixtureKind::Hidden { is: *is, label: open.clone(), name: name.clone() }
    };
    let secret = Secret { id: id.clone(), is: *is, within: of.clone(), at, yaw_deg, wide_m: 0., distance_m, clues: clues.clone() };
    Some((kind, secret))
}

/// Puts `secret` where it belongs in the carved rock, and says where one reaches it from.
/// `stand`: where the fittings stand.
fn settle(warren: &Warren, secret: &mut Secret, stand: &std::collections::BTreeMap<String, [f32; 3]>) -> Result<[f32; 3], String> {
    /// So near to the rock is whatever is set into it (m), and so far off may it be.
    const CLOSE_M: f32 = 0.12;
    const WALL_WITHIN_M: f32 = 4.;
    match secret.is {
        Hides::Wall => {
            secret.at = at_mouth(warren, secret.at, secret.yaw_deg).ok_or(format!("closes no passage that opens within {MOUTH_WITHIN_M} m before it"))?;
        }
        Hides::Bottom => {
            let chest = secret.within.as_ref().expect("checked with the file");
            secret.at = stand[chest];
        }
        Hides::Stone | Hides::Writing => {
            let up = if secret.is == Hides::Stone { STONE_UP_M } else { WRITING_UP_M };
            let [x, y, z] = secret.at;
            let into = flat::ahead([0.; 3], secret.yaw_deg, -1.);
            let m = warren.wall_mount([x, y, z], [into[0], into[2]], up, CLOSE_M, WALL_WITHIN_M).ok_or(format!("has no wall within {WALL_WITHIN_M} m behind it"))?;
            secret.at = flat::ahead(m.at, m.yaw_deg, -m.gap);
            return Ok(m.at);
        }
        Hides::Tripwire => {
            let [x, y, z] = secret.at;
            secret.at[1] = warren.dry_floor_below([x, y + 1.5, z], 4.).ok_or("has no dry floor under it")?;
            let [wide, _] = across(warren, secret.at, secret.yaw_deg).ok_or("does not lie across a passage")?;
            if wide > WIRE_MOST_M {
                return Err(format!("lies across {wide} m, more than {WIRE_MOST_M}"));
            }
            secret.wide_m = wide;
        }
    }
    Ok(secret.at)
}

/// Where the false wall of a passage stands so that its face ends with the walls of the room: from
/// `at` in the passage the way `yaw_deg` looks, a little behind where the passage opens out.
fn at_mouth(warren: &Warren, at: [f32; 3], yaw_deg: f32) -> Option<[f32; 3]> {
    const STEP_M: f32 = 0.1;
    /// So much wider (m, both sides together) is a room than the passage into it.
    const WIDER_M: f32 = 1.2;
    let frame = Frame::new(at, yaw_deg);
    let there = |z: f32| at_height(frame, [0., z], at[1]);
    let [passage, _] = across(warren, at, yaw_deg)?;
    let mouth = (1..).map(|i| i as f32 * STEP_M).take_while(|z| *z <= MOUTH_WITHIN_M).find(|&z| wider(warren, there(z), yaw_deg, passage + WIDER_M))?;
    let [x, y, z] = there(mouth - SET_BACK_M - FALSE_WALL_M * 0.5);
    Some([x, warren.dry_floor_below([x, y + 1.5, z], 4.)?, z])
}

/// How far the carved air reaches to either side of a door's middle, at most: one that
/// finds more stands along its passage, not across it, and closes nothing.
const HALF_PASSAGE_M: f32 = 8.;
/// How far apart (m) the air is felt for across a passage, and how high over its floor.
const ACROSS_STEP_M: f32 = 0.25;
const ACROSS_UP_M: [f32; 4] = [0.6, 1.4, 2.4, 3.6];

/// Whether `across` finds more than `wide` metres here, or no passage at all. It feels at the far
/// end first, where a passage has its rock: a false wall asks this up to ninety times, and every
/// start of the game and most tests of the dungeons pay for that.
fn wider(warren: &Warren, at: [f32; 3], yaw_deg: f32, wide: f32) -> bool {
    let frame = Frame::new(at, yaw_deg);
    let air = |x: f32, y: f32| warren.open(at_height(frame, [x, 0.], at[1] + y)) > 0.;
    let steps = ((wide * 0.5).min(HALF_PASSAGE_M) / ACROSS_STEP_M) as i32;
    for y in ACROSS_UP_M {
        if !air(0., y) {
            return y < 2.;
        }
        if [-1., 1.].iter().any(|side| (1..=steps).rev().all(|i| air(i as f32 * ACROSS_STEP_M * side, y))) {
            return true;
        }
    }
    false
}

/// How wide and high the passage is that the door at `at` stands in, both measured from its
/// middle, in the plane of its leaves. `None` where that is no passage.
fn across(warren: &Warren, at: [f32; 3], yaw_deg: f32) -> Option<[f32; 2]> {
    const STEP_M: f32 = ACROSS_STEP_M;
    let frame = Frame::new(at, yaw_deg);
    let air = |x: f32, y: f32| warren.open(at_height(frame, [x, 0.], at[1] + y)) > 0.;
    let far = |y: f32, side: f32| (1..).map(|i| i as f32 * STEP_M).find(|x| *x > HALF_PASSAGE_M || !air(x * side, y));
    let mut half = 0_f32;
    for y in ACROSS_UP_M {
        if !air(0., y) {
            // Under a low roof only the lower ones count.
            if y < 2. {
                return None;
            }
            break;
        }
        half = half.max(far(y, -1.)?).max(far(y, 1.)?);
    }
    let high = (4..).map(|i| i as f32 * STEP_M).find(|y| !air(0., *y) || *y > 30.)?;
    (half <= HALF_PASSAGE_M).then_some([half * 2., high])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall with a passage off it that leads to a small chamber, and a false wall in the passage.
    fn place(secret: serde_json::Value) -> Result<Warren, WarrenError> {
        with(vec![secret])
    }

    fn with(fittings: Vec<serde_json::Value>) -> Result<Warren, WarrenError> {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "p", "name": "P", "place": "p", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [
                { "id": "hall", "kind": "chamber", "at": [0, 0, 0], "size": [12, 7, 12], "pillars": [] },
                { "id": "way", "kind": "tunnel", "points": [[0, 0, 8], [0, 0, 26]], "width_m": 3.4, "height_m": 3.6 },
                { "id": "store", "kind": "chamber", "at": [0, 0, 30], "size": [6, 5, 6], "pillars": [] }
            ],
            "fittings": fittings
        }))
        .unwrap();
        Warren::new(file)
    }

    #[test]
    fn the_quick_look_for_a_mouth_sees_what_the_full_one_sees() {
        let w = with(vec![]).unwrap();
        let mut seen = [0; 2];
        for i in 0..24 {
            let at = [0.3, 0., 2. + i as f32];
            for more in [3., 4.7, 9.2, 17.2] {
                let full = across(&w, at, 180.).is_none_or(|[wide, _]| wide > more);
                assert_eq!(wider(&w, at, 180., more), full, "{at:?} {more}");
                seen[full as usize] += 1;
            }
        }
        assert!(seen.iter().all(|n| *n > 8), "{seen:?}");
    }

    fn wall(z: f32, yaw: f32) -> serde_json::Value {
        serde_json::json!({
            "kind": "secret", "is": "wall", "id": "false_wall", "at": [0, 0, z], "yaw": yaw,
            "clues": ["footprints", "scratches"], "open": "Lean on the wall", "says": "It turns."
        })
    }

    #[test]
    fn a_false_wall_stands_where_its_passage_opens_into_the_room() {
        let w = place(wall(14., 180.)).unwrap();
        let secret = &w.fittings.secrets[0];
        let [x, y, z] = secret.at;
        assert!(x.abs() < 0.01 && y.abs() < 0.4 && (10. ..13.).contains(&z), "{:?}", secret.at);
        // Rock on both sides of it, the room before it.
        assert!(w.open([2.6, 1.4, z]) < 0., "beside it");
        assert!(w.open([2.6, 1.4, z - 1.5]) > 0., "before it");
        let door = w.fittings.fixtures.iter().find(|f| f.id == "false_wall").unwrap();
        assert_eq!(door.at, secret.at);
        assert!(door.frame.is_some());
    }

    /// Set deep in a passage, or across no passage at all, it would hide nothing.
    #[test]
    fn a_false_wall_far_from_any_room_is_refused() {
        assert!(place(wall(19., 180.)).is_err());
        assert!(place(wall(0., 180.)).is_err());
    }

    fn small(is: &str, more: serde_json::Value) -> serde_json::Value {
        let mut f = serde_json::json!({ "kind": "secret", "is": is, "id": format!("a_{is}"), "open": "Try it" });
        f.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        f
    }

    #[test]
    fn small_finds_settle_at_the_wall_in_the_chest_and_across_the_way() {
        let w = with(vec![
            serde_json::json!({ "kind": "cache", "id": "box", "at": [3, 0, 2], "yaw": 30, "name": "Rope", "look": "sea_chest" }),
            small("stone", serde_json::json!({ "at": [9.5, 0, 0], "yaw": -90, "name": "A purse" })),
            small("writing", serde_json::json!({ "at": [0, 0, -9.5], "yaw": 0, "name": "Nobody paid." })),
            small("bottom", serde_json::json!({ "of": "box", "name": "A letter" })),
            small("tripwire", serde_json::json!({ "at": [0, 0, 18], "yaw": 0 })),
        ])
        .unwrap();
        let of = |is: Hides| w.fittings.secrets.iter().find(|s| s.is == is).unwrap();
        let fx = |id: &str| w.fittings.fixtures.iter().find(|f| f.id == id).unwrap();
        for (is, up) in [(Hides::Stone, STONE_UP_M), (Hides::Writing, WRITING_UP_M)] {
            let s = of(is);
            let at = |out: f32| {
                let [x, y, z] = flat::ahead(s.at, s.yaw_deg, out);
                w.open([x, y + up, z])
            };
            assert!(at(-0.15) < 0. && at(0.15) > 0., "{is:?} is at the wall: {:?}", s.at);
            let gap = flat::dist(fx(&s.id).at, s.at);
            assert!(gap < 0.8, "within reach: {gap}");
        }
        assert_eq!(of(Hides::Bottom).at, fx("box").at);
        assert_eq!(of(Hides::Bottom).yaw_deg, 30.);
        assert!((3. ..5.).contains(&of(Hides::Tripwire).wide_m), "{}", of(Hides::Tripwire).wide_m);
    }

    #[test]
    fn a_small_find_that_says_too_much_or_too_little_is_refused() {
        for bad in [
            small("stone", serde_json::json!({ "at": [9.5, 0, 0], "yaw": -90 })),
            small("stone", serde_json::json!({ "at": [0, 0, 0], "yaw": -90, "name": "Far from any wall" })),
            small("stone", serde_json::json!({ "at": [9.5, 0, 0], "yaw": -90, "name": "A purse", "clues": ["light"] })),
            small("writing", serde_json::json!({ "at": [0, 0, -9.5], "yaw": 0, "name": "x".repeat(WRITTEN_MOST + 1) })),
            small("bottom", serde_json::json!({ "of": "no_such_chest", "name": "A letter" })),
            small("tripwire", serde_json::json!({ "at": [0, 0, 0], "yaw": 0 })),
        ] {
            let said = bad.to_string();
            assert!(place(bad).is_err(), "{said}");
        }
    }
}

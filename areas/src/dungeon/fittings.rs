//! Optional machinery in hand-routed excavations. Compile the same parts as a
//! generated delve so server rules, click targets and solid jambs agree.
use super::*;
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Fitting {
    Cache {
        id: String,
        at: [f32; 3],
        name: String,
        yaw: f32,
    },
    Mark {
        id: String,
        at: [f32; 3],
        label: String,
        name: String,
        #[serde(default)]
        lever: Option<f32>,
    },
    Door {
        id: String,
        at: [f32; 3],
        yaw: f32,
        key: String,
        name: String,
        #[serde(default)]
        boss: Option<String>,
    },
    Vent {
        id: String,
        at: [f32; 3],
        radius: f32,
        period: f32,
        damage: f32,
        refuge: [f32; 3],
    },
}

#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct Fittings {
    pub fixtures: Vec<DelveFixture>,
    pub hazards: Vec<HazardZone>,
    pub drops: Vec<(String, String, String)>,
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
                | Fitting::Vent { id, at, .. } => (id, *at),
            };
            let invalid = || WarrenError(format!("{}: invalid fitting {id}", file.id));
            if id.is_empty() || !ids.insert(id) {
                return Err(invalid());
            }
            let (kind, yaw_deg, frame) = match f {
                Fitting::Cache { name, yaw, .. } => (
                    FixtureKind::Chest {
                        reward_id: format!("{id}_relic"),
                        reward_name: name.clone(),
                    },
                    *yaw,
                    None,
                ),
                Fitting::Mark {
                    label, name, lever, ..
                } => (
                    FixtureKind::KeySource {
                        label: label.clone(),
                        key_name: name.clone(),
                        lever: lever.map(|yaw_deg| LeverMount {
                            yaw_deg,
                            gap_m: 0.,
                            stand: true,
                        }),
                        written: lever.is_none(),
                    },
                    lever.unwrap_or_default(),
                    None,
                ),
                Fitting::Door {
                    yaw,
                    key,
                    name,
                    boss,
                    ..
                } => {
                    if let Some(b) = boss {
                        if !ids.insert(key) || b.is_empty() {
                            return Err(invalid());
                        }
                        set.drops.push((b.clone(), key.clone(), name.clone()));
                    } else if !file
                        .fittings
                        .iter()
                        .any(|q| matches!(q,Fitting::Mark{id,..} if id==key))
                    {
                        return Err(invalid());
                    }
                    (
                        FixtureKind::ProgressDoor {
                            key_source_id: key.clone(),
                            key_name: name.clone(),
                        },
                        *yaw,
                        Some(DoorwayFrame::fitted(at, *yaw, 2.7, 3.2, 5., 5.)),
                    )
                }
                Fitting::Vent {
                    radius,
                    period,
                    damage,
                    refuge,
                    ..
                } => {
                    if *radius <= 0. || *period < 3. || *damage <= 0. {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone {
                        id: id.clone(),
                        site: file.id.clone(),
                        kind: HazardKind::ThermalFissure,
                        room: 0,
                        center: at,
                        radius_m: *radius,
                        height_m: 2.6,
                        period_s: *period,
                        warn_frac: 0.25,
                        active_frac: 0.23,
                        damage_per_tick: *damage,
                        escape_at: *refuge,
                    });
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

    /// Stand the authored fittings on the carved floor under them: chests,
    /// key pedestals and the posts of levers. The file places them by hand
    /// in the open floor of a hall, so a lever keeps its place on its own
    /// post. A fitting with no floor under it is a mistake in the file.
    pub(super) fn mounted(mut self, warren: &Warren) -> Result<Self, WarrenError> {
        for fx in &mut self.fixtures {
            if let FixtureKind::KeySource { .. } | FixtureKind::Chest { .. } = fx.kind {
                let [x, y, z] = fx.at;
                fx.at[1] = warren.dry_floor_below([x, y + 1.5, z], 4.).ok_or_else(|| {
                    WarrenError(format!(
                        "{}: no dry floor under {} at {:?}",
                        warren.id(),
                        fx.id,
                        fx.at
                    ))
                })?;
            }
        }
        Ok(self)
    }
}

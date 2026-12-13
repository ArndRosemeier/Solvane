//! House Vane's table seal is shared world progress. All clients read the
//! Host latches, including a guest who arrives after the key was found.
use super::*;
use solvane_rules::inventory::{Goods, Thing};

pub const SEAL: &str = "duskhollow_keep/table_seal";
pub const DOOR: &str = "duskhollow_keep/high_table";
pub const RETURN: &str = "duskhollow_keep/kitchens";
pub const BOX: &str = "duskhollow_keep/pantry_silver";
/// Shared by the controller demo and the real-map clearance and reach check.
/// Stop at each named fixture and use the same interaction as a player.
pub const PROCESSION: &[([f32; 2], Option<&str>)] = &[
    ([0., -15.], None),
    ([-12., -15.], None),
    ([-12., -1.6], None),
    ([-13.6, -1.6], Some(SEAL)),
    ([0., 0.], None),
    ([crypt::COURT_X, 7.], None),
    ([crypt::COURT_X, 15.95], None),
    ([7., 15.95], Some(DOOR)),
    ([7., 21.5], None),
    ([8.8, 21.5], None),
    ([8.8, 30.9], None),
    ([8.8, 35.6], None),
    ([0., 35.6], None),
    ([-4.3, 35.6], None),
    ([-4.3, 21.], None),
    ([-9., 21.], None),
    ([-9., 24.8], Some(BOX)),
    ([-9., 21.], None),
    ([-5., 21.], None),
    ([-3.3, 20.], Some(RETURN)),
    ([-5., 20.], None),
    ([-5., 14.], None),
    ([3., -3.1], Some(GATE)),
    ([0., -3.1], None),
    ([0., -15.], None),
];
/// Branch from the east aisle, then rejoin before the kitchen shortcut.
pub fn procession(bell: bool) -> Vec<([f32; 2], Option<&'static str>)> {
    let mut walk = PROCESSION.to_vec();
    if bell {
        let turn = walk.iter().position(|(q, _)| *q == [0., 35.6]).unwrap();
        let detour = [
            [LIBRARY_X, 35.6],
            [LIBRARY_X, 43.],
            [7.5, 56.6],
            [0., 56.6],
            [0., 60.],
            [0., 56.6],
            [-7.5, 56.6],
            [-7.5, 43.],
            [0., 43.],
            [0., 52.8],
            [0., 43.],
            [LIBRARY_X, 43.],
            [LIBRARY_X, 35.6],
        ];
        walk.splice(turn..turn, detour.map(|p| (p, None)));
    }
    walk
}

/// Walk all four wings on a fresh world. The optional gallery has a dry
/// perimeter and the same return path during and after a release.
pub fn vault_procession() -> Vec<([f32; 2], Option<&'static str>)> {
    let mut walk = procession(true);
    let at = walk
        .iter()
        .position(|(p, _)| *p == [crypt::COURT_X, 15.95])
        .unwrap()
        + 1;
    let descent = [
        [crypt::ENTRY_X, 15.95],
        [crypt::ENTRY_X, -6.45],
        [crypt::ENTRY_X, -29.],
        [crypt::ENTRY_X, crypt::CELL],
    ];
    let mut branch: Vec<_> = descent.into_iter().map(|p| (p, None)).collect();
    branch.extend(
        [
            ([0., -13.], None),
            ([10., -13.], Some(vault::RELEASE)),
            ([10., -8.5], None),
            ([29., -8.5], None),
            ([29., -11.6], Some(vault::CACHE)),
            ([29., -8.5], None),
            ([10., -8.5], None),
            ([10., -13.], None),
            ([0., -13.], None),
            ([0., -20.], None),
            ([-2.7, -20.], Some(vault::KEY)),
            ([0., -20.], None),
            ([0., -24.65], Some(vault::DOOR.id)),
            ([0., -37.], None),
            ([0., -43.], None),
        ]
        .map(|([x, z], id)| ([crypt::ENTRY_X + x, crypt::CELL + z], id)),
    );
    branch.extend(descent.into_iter().rev().map(|p| (p, None)));
    branch.push(([crypt::COURT_X, 15.95], None));
    walk.splice(at..at, branch);
    walk
}
pub const SLUICE: &str = vault::RELEASE;
pub const RELIQUARY: &str = vault::CACHE;
const NAME: &str = "House Vane table seal";
pub(super) const KEY: Vec3 = Vec3::new(-15., 0., -1.6);
pub(super) const CHEST: Vec3 = Vec3::new(-9., 0.04, 26.);
pub(super) const HANDLE: Vec3 = Vec3::new(-3.05, 0., 18.87);

#[derive(Clone, Copy)]
pub(super) struct Portal {
    pub id: &'static str,
    pub at: Vec3,
    pub width: f32,
    pub height: f32,
    pub lever: Option<Vec3>,
}
pub(super) const FRONT: Portal = Portal {
    id: GATE,
    at: ENTRY,
    width: SPAN,
    height: BAR_HEIGHT,
    lever: Some(LEVER),
};
pub(super) const HIGH: Portal = Portal {
    id: DOOR,
    at: Vec3::new(7., crypt::BALCONY, 18.),
    width: 2.8,
    height: 3.,
    lever: None,
};
pub(super) const LOW: Portal = Portal {
    id: RETURN,
    at: Vec3::new(-5., 0., 18.),
    width: 3.,
    height: 3.2,
    lever: Some(HANDLE),
};

impl Portal {
    pub fn corners(self, origin: Vec3) -> [Vec3; 4] {
        let c = origin + self.at;
        let x = Vec3::X * self.width * 0.5;
        let y = Vec3::Y * self.height;
        [c - x, c + x, c + x + y, c - x + y]
    }
    pub(super) fn poses(self, origin: Vec3) -> [Place; 2] {
        let c = origin + self.at + Vec3::Y * (0.5 * self.height);
        [
            Place::new(c.x, c.y, c.z),
            Place::new(c.x, c.y + self.height + 0.35, c.z),
        ]
    }
    fn mechanism(self, origin: Vec3) -> Mechanism {
        let at = (origin + self.at).to_array();
        if let Some(p) = self.lever {
            Mechanism::barred(
                self.id,
                at,
                0.,
                self.width,
                self.height,
                (origin + p).to_array(),
            )
        } else {
            Mechanism::progress_door(self.id, at, 0., self.width, self.height, SEAL, NAME)
        }
    }
}

pub(super) fn install(host: &mut Host, origin: Vec3) -> Result<(), String> {
    host.install_mechanism(Mechanism::key_source(
        SEAL,
        (origin + KEY).to_array(),
        "Take House Vane table seal",
        NAME,
    ))?;
    for p in [FRONT, LOW, HIGH] {
        host.install_mechanism(p.mechanism(origin))?;
    }
    host.install_mechanism(Mechanism::chest(
        BOX,
        (origin + CHEST).to_array(),
        Thing::Goods(Goods {
            id: "vane_feast_silver".into(),
            name: "Six tarnished Vane spoons".into(),
            kind: "relic".into(),
            value: 165,
            weight: 0.45,
        }),
    ))
}

// Each movable piece has just two absolute poses. Re-entry and a replicated
// change use the same poses. Mutate only via Gatehouse::sync.
struct Part {
    id: &'static str,
    mesh: PreparedMesh,
    poses: [Place; 2],
    half: Option<Vec3>,
}
pub(super) struct Joinery(Vec<Part>);
impl Joinery {
    pub(super) fn prepare(origin: Vec3) -> EngineResult<Self> {
        let mut parts = vec![];
        let pose = |p: Vec3| Place::new(p.x, p.y, p.z);
        let lever = stone::lever()?.prepare();

        let mut door = Mesh::new();
        // Oak with iron straps, a pair of tall bronze chevrons and the
        // same gold seal as the stable. It slides into the wall overhead.
        for i in 0..14 {
            let x = (i as f32 - 6.5) * 0.20;
            door.add_box(
                [x, 0., 0.],
                [0.197, HIGH.height, 0.15],
                rgb(78 + 5 * (i % 4), 42, 30),
            )?;
        }
        let bronze = rgb(221, 156, 62);
        for y in [-1.34, -0.83, 0.83, 1.34] {
            door.add_box([0., y, 0.], [HIGH.width, 0.12, 0.20], rgb(46, 45, 49))?;
            for i in -4..=4 {
                door.add_box([i as f32 * 0.31, y, 0.], [0.048, 0.049, 0.23], bronze)?;
            }
        }
        for sign in [-1., 1.] {
            crate::towns::landmarks::beam(
                &mut door,
                Vec3::new(sign * 0.68, 0.54, -0.105),
                Vec3::new(0., -0.45, -0.105),
                0.077,
                bronze,
            )?;
        }
        door.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::Z, 0.23, 0.29, 12, bronze)?,
            Vec3::new(0., 0.28, 0.),
        )?;
        let panel = door.prepare();
        for p in [FRONT, LOW, HIGH] {
            let poses = p.poses(origin);
            let mesh = if let Some(at) = p.lever {
                let mount = pose(origin + at + Vec3::Y * 1.25);
                parts.push(Part {
                    id: p.id,
                    mesh: lever.clone(),
                    poses: [mount.with_pitch_deg(45.), mount.with_pitch_deg(135.)],
                    half: None,
                });
                stone::bars(p.width)?.prepare()
            } else {
                panel.clone()
            };
            parts.push(Part {
                id: p.id,
                mesh,
                poses,
                half: Some(Vec3::new(
                    p.width * 0.5,
                    p.height * 0.5,
                    Mechanism::HALF_DEPTH,
                )),
            });
        }
        let props = crate::pockets::props_dir();
        let model = |file: &str| -> EngineResult<PreparedMesh> {
            Ok(Model::load_with(
                props.join(format!("dungeon/prop_dungeon_chest_{file}.glb")),
                &props,
                &EngineLimits::default(),
            )?
            .prepare())
        };
        let base = model("base")?;
        let lid = model("lid")?;
        parts.push(Part {
            id: vault::DOOR.id,
            mesh: ossuary::door()?,
            poses: vault::DOOR.poses(origin + vault::AT),
            half: Some(Vec3::new(
                vault::DOOR.width * 0.5,
                vault::DOOR.height * 0.5,
                Mechanism::HALF_DEPTH,
            )),
        });
        for (id, at) in [
            (SEAL, KEY),
            (BOX, CHEST),
            (vault::KEY, vault::AT + vault::SIGNET),
            (vault::CACHE, vault::AT + vault::SHRINE),
        ] {
            let point = origin + at;
            let hinge = pose(point + Vec3::new(0., 0.44, 0.275)).with_yaw_deg(180.);
            parts.push(Part {
                id,
                mesh: base.clone(),
                poses: [pose(point).with_yaw_deg(180.); 2],
                half: None,
            });
            parts.push(Part {
                id,
                mesh: lid.clone(),
                poses: [hinge, hinge.with_pitch_deg(-100.)],
                half: None,
            });
        }
        let mut medallion = Mesh::new();
        medallion.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::Z, 0.18, 0.055, 12, bronze)?,
            Vec3::ZERO,
        )?;
        for side in [-1., 1.] {
            crate::towns::landmarks::beam(
                &mut medallion,
                Vec3::new(side * 0.105, 0.08, -0.03),
                Vec3::new(0., -0.10, -0.03),
                0.036,
                rgb(92, 30, 18),
            )?;
        }
        let seal = origin + KEY;
        parts.push(Part {
            id: SEAL,
            mesh: medallion.prepare(),
            poses: [
                pose(seal + Vec3::Y * 0.86).with_yaw_deg(-55.),
                pose(seal + Vec3::Y * 0.21).with_scale(0.01),
            ],
            half: None,
        });
        Ok(Self(parts))
    }
    pub(super) fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Vec<Mounted>> {
        let mut live = vec![];
        for part in self.0 {
            let open = host.mechanism_open(part.id);
            let entity = world.place_prepared(part.mesh, part.poses[open as usize])?;
            if let Some(half) = part.half {
                world.add_body(entity, Body::kinematic().shape(BodyShape::Box(half)))?;
            }
            live.push(Mounted {
                entity,
                id: part.id,
                poses: part.poses,
                open,
            });
        }
        Ok(live)
    }
}
pub(super) struct Mounted {
    entity: EntityId,
    id: &'static str,
    poses: [Place; 2],
    open: bool,
}
impl Mounted {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let open = host.mechanism_open(self.id);
        if self.open != open {
            world.set_place(self.entity, self.poses[open as usize])?;
            self.open = open;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        host::{Event, OpenGround, Publisher},
        intent::Intent,
    };
    use solvane_rules::save::WorldSave;

    #[test]
    fn a_split_party_can_finish_after_the_seal_finder_disconnects() {
        let rules = crate::dungeon::keep::tests::host_rules();
        let new_world = || Host::new(rules, OpenGround, "Keep", vec![]);
        let mut h = new_world();
        let origin = Vec3::new(2150., 6., 1850.);
        install(&mut h, origin).unwrap();
        let at = |q: Vec3| (origin + q).to_array();
        let use_it = |h: &mut Host, who, id: &str| h.apply_intent(who, Intent::Interact(id.into()));
        let guest = h.join("Ada", at(KEY + Vec3::X), 0.);
        let door = h.join("Bea", at(HIGH.at - Vec3::Z), 0.);
        let court = h.join("Cid", at(LOW.at - Vec3::Z), 0.);
        let back = h.join("Dee", at(HIGH.at + Vec3::Z), 0.);
        let pair = (h.player(door).unwrap().unit, h.player(back).unwrap().unit);
        let mut net = Publisher::new();
        let mut mirror = Host::from_snapshot(
            rules,
            OpenGround,
            "Keep",
            vec![],
            None,
            &net.snapshot(&h, 0.),
            court,
        )
        .unwrap();
        install(&mut mirror, origin).unwrap();
        assert!(!h.fight().sees(pair.0, pair.1));
        assert!(h.mechanism_hint(door).unwrap().contains(NAME));
        use_it(&mut h, door, DOOR);
        use_it(&mut h, court, RETURN);
        assert!(!h.mechanism_open(DOOR) && !h.mechanism_open(RETURN));
        use_it(&mut h, guest, SEAL);
        assert!(h.leave(guest));
        assert_eq!(h.mechanism_hint(door), Some("Unlock door"));
        use_it(&mut h, door, DOOR);
        assert!(h.fight().sees(pair.0, pair.1));
        h.put_player(door, at(HANDLE + Vec3::Z), 180.);
        use_it(&mut h, door, RETURN);
        mirror.apply_tick(&net.tick(&h, &[], 0.), court).unwrap();
        for id in [SEAL, DOOR, RETURN] {
            assert!(mirror.mechanism_open(id), "{id}");
        }
        for who in [court, door, court] {
            h.put_player(who, at(CHEST - Vec3::Z), 0.);
            use_it(&mut h, who, BOX);
        }
        assert_eq!(
            h.take_events()
                .iter()
                .filter(|e| matches!(&e.event, Event::CacheLooted { .. }))
                .count(),
            1
        );
        let mut late = Host::from_snapshot(
            rules,
            OpenGround,
            "Keep",
            vec![],
            None,
            &net.snapshot(&h, 0.),
            court,
        )
        .unwrap();
        install(&mut late, origin).unwrap();
        let save = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut reloaded = new_world();
        reloaded.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
        install(&mut reloaded, origin).unwrap();
        let mut fresh = new_world();
        install(&mut fresh, origin).unwrap();
        for id in [SEAL, DOOR, RETURN, BOX] {
            assert!(
                late.mechanism_open(id) && reloaded.mechanism_open(id),
                "{id}"
            );
            assert!(!fresh.mechanism_open(id));
        }
    }
}

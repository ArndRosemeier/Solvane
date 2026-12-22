//! A real round trip. Only the initial spawn is placed. Terrain, movement,
//! streaming, collision and the follow camera are the same as in play.
use super::*;
use solvane_base::flat;

pub(super) struct Walk {
    id: String,
    pub from: Vec3,
    pub yaw: f32,
    room: Vec3,
    time: f32,
    phase: u8,
    pause_until: f32,
}

impl Walk {
    pub fn new(land: &Continent) -> EngineResult<Self> {
        let id = setting("SOLVANE_HOLLOW").unwrap_or_else(|| "saltwick_cut".into());
        let w = land
            .dungeons
            .iter()
            .find(|w| w.id() == id)
            .ok_or_else(|| bad(format!("unknown dungeon {id}")))?;
        let yaw = w
            .hollow()
            .map(|h| h.yaw_deg)
            .or_else(|| w.delve().map(|d| d.yaw_deg))
            .ok_or_else(|| bad(format!("{id} needs a hollow or delve entrance")))?;
        let (s, c) = yaw.to_radians().sin_cos();
        let [x, _, z] = w.file().site.yard.at;
        let (x, z) = (x - s * 17., z - c * 17.);
        let (room, _) = w.chamber_spot("room_0", [0., 0.]).map_err(bad)?;
        Ok(Self {
            id,
            from: Vec3::new(x, land.height(x, z), z),
            room: Vec3::from_array(room),
            yaw,
            time: 0.,
            phase: 0,
            pause_until: 3.,
        })
    }

    pub fn step(&mut self, world: &mut World, host: &mut Host, who: PlayerId, dt: f32) {
        self.time += dt;
        let feet = Vec3::from_array(host.player(who).unwrap().feet);
        let target = if self.phase == 0 {
            self.room
        } else {
            self.from
        };
        let delta = target - feet;
        let distance = delta.length();
        if self.phase < 2 && self.time >= self.pause_until {
            if distance < 1.1 {
                host.apply_intent(
                    who,
                    Intent::Move {
                        forward: 0.,
                        right: 0.,
                    },
                );
                self.phase += 1;
                self.pause_until = self.time + 2.;
            } else {
                let yaw_deg = flat::yaw_of(delta);
                host.apply_intent(who, Intent::Face { yaw_deg });
                host.apply_intent(
                    who,
                    Intent::Move {
                        forward: 1.,
                        right: 0.,
                    },
                );
            }
        }
        world.report("hollow_id", self.id.clone());
        world.report("hollow_phase", self.phase as u32);
        world.report("hollow_remaining_m", distance);
        world.report("hollow_walk_s", self.time);
        world.check(
            "walk off the surface into the first chamber",
            self.time < 22. || self.phase >= 1,
        );
        world.check(
            "walk back out onto the approach",
            self.time < 42. || self.phase == 2,
        );
    }
}

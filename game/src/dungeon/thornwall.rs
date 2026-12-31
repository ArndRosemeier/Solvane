//! Thornwall Estate (#481): the grounds, the haunted court and the manor.
//! All dimensions are local to the gate at the end of the
//! Thornwall lane: +v leads in, +u is left when looking in (west). See
//! `docs/dungeons/thornwall.md` for the plan and `calibration/thornwall/`
//! for the concept views and the game-camera references.
//!
//! Solvane is not an MMO (Arnd, 2026-12-14): one party at most, often one
//! player. Camps are spaced so a solo player pulls one at a time, and the
//! house's views look back over places, never at other groups.
use crate::{
    encounters::{Camp, CreatureLooks, EncounterError, EncountersFile},
    host::{BuiltCover, Host},
};
use engine::prelude::*;
use solvane_areas::continent::{
    thornwall::{Estate, MANOR_DOOR, SITE},
    Continent,
};
use solvane_rules::Rules;

mod garden;
mod houses;
mod ornaments;
mod stone;

pub(crate) use houses::Floors;

/// Where the player arrives by the lane, outside the gate.
pub const START: [f32; 2] = [0., -24.];
/// The stable yard's view of the house: the first hunting spot.
pub const YARD: [f32; 2] = [34., 34.];
/// The dry fountain at the hub of the upper terrace.
pub const FOUNTAIN: [f32; 2] = [0., 82.];

/// One building of the plan, in the estate's frame: its centre, half its
/// size across (`hu`, along its front) and in depth (`hv`), and where its
/// door faces (unit, in the estate's u, v).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Footprint {
    pub(crate) at: [f32; 2],
    pub(crate) hu: f32,
    pub(crate) hv: f32,
    pub(crate) door: [f32; 2],
}

impl Footprint {
    const fn new(at: [f32; 2], hu: f32, hv: f32, door: [f32; 2]) -> Self {
        Self { at, hu, hv, door }
    }
    /// Its corners' extent along u and v (axis-aligned: doors face an axis).
    pub(crate) fn extent(self) -> ([f32; 2], [f32; 2]) {
        let (a, b) = if self.door[0] != 0. {
            (self.hv, self.hu)
        } else {
            (self.hu, self.hv)
        };
        (
            [self.at[0] - a, self.at[0] + a],
            [self.at[1] - b, self.at[1] + b],
        )
    }
}

/// The gate lodge just inside the gate, its door on the drive.
pub(crate) const LODGE: Footprint = Footprint::new([10.5, 8.], 4.6, 3.6, [-1., 0.]);
/// The long stable range along the west wall, doors to the yard.
pub(crate) const STABLES: Footprint = Footprint::new([63., 30.], 16., 4.8, [-1., 0.]);
/// The coach house closing the yard at the back: Captain Rook's hold.
pub(crate) const COACH_HOUSE: Footprint = Footprint::new([38., 53.], 9., 5., [0., -1.]);
/// The chapel on the east side of the haunted court, its door to the graves.
pub(crate) const CHAPEL: Footprint = Footprint::new([-55., 101.], 5.5, 9., [1., 0.]);
/// The intact west and centre of the house, its door on the forecourt.
pub(crate) const HOUSE: Footprint = {
    let [u, v] = MANOR_DOOR;
    let depth = 10.;
    Footprint::new([u, v + depth], 22., depth, [0., -1.])
};
/// The fallen east wing, beside the house (masonry shell, open to the sky).
pub(crate) const EAST_WING: ([f32; 2], [f32; 2]) = ([-34., -10.], [100., 120.]);
/// The roofless servants' range across the court.
pub(crate) const SERVANTS: ([f32; 2], [f32; 2]) = ([-66., -38.], [70., 80.]);
/// The walled kitchen garden right of the drive.
pub(crate) const KITCHEN_GARDEN: ([f32; 2], [f32; 2]) = ([-42., -10.], [12., 52.]);
/// The orangery's dome on the terrace above the mere.
pub(crate) const ORANGERY: ([f32; 2], f32) = ([-50., 134.], 11.);
/// Which way the orangery's door faces, turned from +v: down the slope
/// towards the court and the east wing.
pub(crate) const ORANGERY_DOOR_YAW: f32 = 140.;

/// Whether the estate point (u, v) lies on the floor of one of its roofed
/// buildings (with a little of their walls): no grass, flowers or scatter
/// grow there.
pub(crate) fn under_roof([u, v]: [f32; 2]) -> bool {
    [LODGE, STABLES, COACH_HOUSE, CHAPEL, HOUSE].iter().any(|f| {
        let ([u0, u1], [v0, v1]) = f.extent();
        (u0 - 0.6..u1 + 0.6).contains(&u) && (v0 - 0.6..v1 + 0.6).contains(&v)
    })
}

#[derive(Clone, Copy, engine_shelf::Keep)]
pub(crate) struct Site(Estate);

impl Site {
    pub(crate) fn point(self, u: f32, h: f32, v: f32) -> Vec3 {
        let [x, z] = self.0.world([u, v]);
        Vec3::new(x, self.0.floor() + h, z)
    }
    pub(crate) fn yaw(self) -> f32 {
        self.0.yaw()
    }
    pub(crate) fn place(self, u: f32, h: f32, v: f32, yaw_deg: f32) -> Place {
        let p = self.point(u, h, v);
        Place::new(p.x, p.y, p.z).with_yaw_deg(self.yaw() + yaw_deg)
    }
    /// The finished ground's height above the gate.
    pub(crate) fn level(self, u: f32, v: f32) -> f32 {
        self.0.level([u, v])
    }
}

/// Mutate only via Plan::prepare. All hosts share the same static collision.
#[derive(engine_shelf::Keep)]
pub struct Plan {
    stone: stone::Stone,
    rules: SiteRules,
}

#[derive(Clone, engine_shelf::Keep)]
pub struct SiteRules {
    site: Site,
    cover: BuiltCover,
    /// The manor's upper storeys, one walk map each (the ground floor is
    /// on `cover`, with the grounds).
    upper: Vec<BuiltCover>,
}

impl crate::wonders::BuiltFrame for SiteRules {
    fn dungeon(&self) -> &str {
        SITE
    }
    /// `offset` is (u, height above the gate, v) in the estate frame.
    fn wonder_frame(&self, offset: Vec3) -> (Vec3, BuiltCover) {
        (
            self.site.point(offset.x, offset.y, offset.z),
            self.cover.clone(),
        )
    }
}

impl SiteRules {
    /// A point of the estate's own frame (across, up over the gate, in) in the world.
    pub fn point(&self, [u, h, v]: [f32; 3]) -> Vec3 {
        self.site.point(u, h, v)
    }

    pub fn inside(&self, p: Vec3) -> bool {
        self.site.0.inside(p.x, p.z) && (p.y - self.site.0.floor()).abs() < 12.
    }

    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        host.install_built_cover(self.cover.clone());
        for storey in &self.upper {
            host.install_built_cover(storey.clone());
        }
        Ok(())
    }

    /// The estate's camps, turned with the lane's frame like their routes.
    pub fn camps(
        &self,
        file: &EncountersFile,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        file.check_map(SITE, rules, looks)?;
        Ok(self.population_sources(file))
    }

    /// Place authored sources without resolving remote patrols.
    pub fn population_sources(&self, file: &EncountersFile) -> Vec<Camp> {
        let mut camps = file.sources(SITE);
        // (What crews and clashes name is in world metres already, as in every other place.)
        for camp in camps.iter_mut().filter(|c| c.crew.is_none()) {
            // A camp up in the manor names its floor's height over the gate.
            camp.y = camp.y.map(|h| self.site.0.floor() + h);
            camp.place_in_site(self.site.0.world(camp.at), self.site.yaw());
        }
        camps
    }
}

impl Plan {
    pub fn prepare(land: &Continent) -> EngineResult<Self> {
        let site = Site(land.estate().ok_or_else(|| {
            EngineError::InvalidValue("Thornwall Estate must end the Thornwall lane".into())
        })?);
        let stone = stone::Stone::prepare(site)?;
        let floor = site.0.floor();
        let floors = Floors::new(site.0);
        // Inside the manor, only its own walls and furniture.
        let manor = {
            let ([u0, u1], [v0, v1]) = HOUSE.extent();
            stone
                .solids
                .iter()
                .filter(|(p, _)| {
                    let [u, v] = site.0.local(p.position.x, p.position.z);
                    (u0 - 1.0..u1 + 1.0).contains(&u) && (v0 - 1.0..v1 + 1.0).contains(&v)
                })
                .cloned()
                .collect::<Vec<_>>()
        };
        let upper = floors
            .manor_storeys()
            .into_iter()
            .map(|(y, holes)| {
                let mut boxes = manor.clone();
                boxes.extend(holes);
                BuiltCover::new(super::fittings::boxes(&boxes), y)
            })
            .collect();
        let cover =
            BuiltCover::stepped(super::fittings::boxes(&stone.solids), floor, move |x, z| {
                let [u, v] = site.0.local(x, z);
                let ground = floor + site.level(u, v);
                floors.floor([x, ground, z]).unwrap_or(ground)
            });
        Ok(Self {
            stone,
            rules: SiteRules { site, cover, upper },
        })
    }

    pub fn rules(&self) -> SiteRules {
        self.rules.clone()
    }

    pub fn spawn(self, world: &mut World) -> EngineResult<()> {
        self.stone.spawn(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(a: ([f32; 2], [f32; 2]), b: ([f32; 2], [f32; 2])) -> bool {
        a.0[0] >= b.0[0] && a.0[1] <= b.0[1] && a.1[0] >= b.1[0] && a.1[1] <= b.1[1]
    }

    fn apart(a: ([f32; 2], [f32; 2]), b: ([f32; 2], [f32; 2]), gap: f32) -> bool {
        a.0[1] + gap <= b.0[0]
            || b.0[1] + gap <= a.0[0]
            || a.1[1] + gap <= b.1[0]
            || b.1[1] + gap <= a.1[0]
    }

    #[test]
    fn nothing_grows_on_the_floors_of_the_roofed_buildings() {
        let [u, v] = MANOR_DOOR;
        assert!(under_roof([u, v + 2.]), "inside the manor's door");
        assert!(under_roof(HOUSE.at));
        assert!(under_roof(LODGE.at) && under_roof(CHAPEL.at) && under_roof(STABLES.at));
        assert!(!under_roof([u, v - 3.]), "the forecourt before the door");
        assert!(!under_roof(FOUNTAIN));
        assert!(!under_roof(YARD));
    }

    #[test]
    fn the_plan_fits_its_terraces_and_keeps_its_walks_open() {
        use solvane_areas::continent::thornwall::{DEPTH, HALF_U, STEP_V, TOP_V};
        let estate = ([-HALF_U + 1., HALF_U - 1.], [1., DEPTH - 1.]);
        let lower = ([-HALF_U + 1., HALF_U - 1.], [1., STEP_V - 1.]);
        let upper = ([-HALF_U + 1., HALF_U - 1.], [TOP_V + 1., DEPTH - 1.]);
        let houses = [LODGE, STABLES, COACH_HOUSE, CHAPEL, HOUSE].map(Footprint::extent);
        for (i, h) in houses.iter().enumerate() {
            assert!(inside(*h, estate), "building {i} leaves the walls");
            assert!(
                inside(*h, lower) || inside(*h, upper),
                "building {i} on the stair"
            );
            for o in &houses[i + 1..] {
                assert!(apart(*h, *o, 3.), "buildings {h:?} and {o:?} touch");
            }
        }
        let shells = [EAST_WING, SERVANTS, KITCHEN_GARDEN];
        for s in shells {
            assert!(inside(s, lower) || inside(s, upper), "{s:?}");
        }
        // The drive, the stair and the forecourt stay clear of every wall.
        let drive = ([-3., 3.], [-1., 72.]);
        for b in houses.iter().chain(&shells) {
            assert!(apart(*b, drive, 1.), "{b:?} blocks the drive");
        }
        // The east wing joins the house and never overlaps it.
        let house = HOUSE.extent();
        assert_eq!(EAST_WING.0[1], house.0[0]);
        assert_eq!(EAST_WING.1, house.1);
    }
}

//! The jointed rocks of tors, outcrops and boulder fields, in the stone of
//! the walls of their land. A list of region names said it before: a dark
//! limestone tor stood in the white Downs, granite under black basalt.
use super::*;

/// The stone a natural place's rocks are of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RockFamily {
    Granite,
    Limestone,
    Sandstone,
    Chalk,
    Basalt,
    Marble,
}

/// One rock of every shape: block, slab and boulder.
pub(super) type Shapes<T> = [Vec<T>; 3];

impl RockFamily {
    pub(super) const ALL: [Self; 6] =
        [Self::Granite, Self::Limestone, Self::Sandstone, Self::Chalk, Self::Basalt, Self::Marble];

    /// The family that breaks from walls of a texture set (recipe
    /// `ground.cliff`). Banks of earth and peat have no rock of their own.
    pub(super) fn of_walls(set: &str) -> Self {
        match set {
            "bedded_limestone" => Self::Limestone,
            "red_sandstone" => Self::Sandstone,
            "chalk_cliff" => Self::Chalk,
            "basalt_face" => Self::Basalt,
            "basalt_marble" => Self::Marble,
            _ => Self::Granite,
        }
    }

    /// Its look among [`Looks`].
    fn look(self) -> &'static str {
        match self {
            Self::Granite => "granite",
            Self::Limestone => "bedded_limestone",
            Self::Sandstone => "sandstone_boulder",
            Self::Chalk => "chalk_cliff",
            Self::Basalt => "basalt_block",
            Self::Marble => "basalt_marble",
        }
    }

    fn growth(self) -> Growth {
        let (moss, lichen, stains) = match self {
            Self::Granite => (0.26, 0.45, 0.30),
            Self::Limestone => (0.22, 0.42, 0.25),
            Self::Sandstone => (0.0, 0.16, 0.28),
            Self::Chalk => (0.08, 0.14, 0.30),
            Self::Basalt | Self::Marble => (0.18, 0.30, 0.22),
        };
        Growth { moss, lichen, stains }
    }

    /// The model seeds of a shape (0 block, 1 slab, 2 boulder).
    pub(super) fn seeds(self, shape: usize) -> &'static [u32] {
        const SEEDS: [Shapes3; 3] = [
            [&[641, 642, 643], &[644, 645], &[646, 647]],
            [&[651, 652, 653], &[654, 655], &[656, 657]],
            [&[671, 672, 673], &[674, 675], &[676, 677]],
        ];
        type Shapes3 = [&'static [u32]; 3];
        let row = match self {
            Self::Granite | Self::Basalt => 0,
            Self::Limestone | Self::Chalk => 1,
            Self::Sandstone | Self::Marble => 2,
        };
        SEEDS[row][shape]
    }

    /// The form of a shape. Only granite wears round: bedded rock and basalt
    /// break along their joints.
    pub(super) fn form(self, shape: usize) -> RockShape {
        match (shape, self) {
            (1, _) => RockShape::Slab,
            (2, Self::Granite) => RockShape::Boulder,
            _ => RockShape::Block,
        }
    }

    pub(super) fn build(self, looks: &Looks) -> EngineResult<Shapes<Rock>> {
        let one = |shape: usize| {
            let far = if shape == 2 { 1.2 } else { 1.25 };
            build_textured_rocks(looks, self.form(shape), self.seeds(shape), self.look(), Some(self.growth()), far)
        };
        Ok([one(0)?, one(1)?, one(2)?])
    }
}

/// Which of the three shapes a piece's name means.
pub(super) fn shape_of(name: &str) -> usize {
    match name {
        "block" => 0,
        "slab" => 1,
        _ => 2,
    }
}

#[test]
fn a_tor_is_of_the_rock_of_its_walls() {
    assert_eq!(RockFamily::of_walls("chalk_cliff"), RockFamily::Chalk);
    assert_eq!(RockFamily::of_walls("peat_bank"), RockFamily::Granite);
    // Each family has its own place in the table that `build` fills.
    assert!(RockFamily::ALL.iter().enumerate().all(|(i, f)| *f as usize == i));
    // Every kind of wall that breaks into loose stone has a family.
    for (set, _) in crate::land::wall_stones() {
        assert_ne!(RockFamily::of_walls(set), RockFamily::Granite, "{set}");
    }
}

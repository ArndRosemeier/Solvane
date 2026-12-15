//! A ship burial seen first through its own return gate. Both paths lead to
//! the foot of the boarding stair. Nothing needed for progress lives in the spur.
use super::*;

impl DelvePlan {
    /// The graph goal anchors the hull, deck fittings, lights and collision.
    pub fn ship_deck(&self) -> Option<&DelveRoom> {
        (self.archetype == DelveArchetype::ShipBurial).then(|| &self.rooms[self.graph.goal])
    }

    /// The inside edge of each gunwale leaves a continuous central lane.
    /// Both the hull renderer and collision use these same six chord boxes.
    pub fn ship_rails(&self) -> Vec<InfillBox> {
        let Some(deck) = self.ship_deck() else {
            return vec![];
        };
        let [x, y, z] = deck.center;
        let (s, c) = deck.yaw_deg.to_radians().sin_cos();
        let mut rails = Vec::with_capacity(6);
        let rim: [[f32; 2]; 4] = [[2.42, -8.5], [3.45, -4.], [3.45, 4.], [2.62, 8.5]];
        for side in [-1., 1.] {
            for span in rim.windows(2) {
                let ([a, b], [d, e]) = (span[0], span[1]);
                let (u, v) = (side * (a + d) * 0.5, (b + e) * 0.5);
                let (du, dv) = (side * (d - a), e - b);
                rails.push(InfillBox {
                    center: [x + c * u + s * v, y + 0.56, z + c * v - s * u],
                    half: [0.18, 0.56, du.hypot(dv) * 0.5],
                    yaw_deg: deck.yaw_deg + du.atan2(dv).to_degrees(),
                });
            }
        }
        rails
    }
}

pub(super) fn build(
    spec: &DelveSpec,
    ground: f32,
    seed: u64,
    attempt: u32,
) -> Result<Warren, WarrenError> {
    let (s, c) = spec.yaw_deg.to_radians().sin_cos();
    let world = |u: f32, d: f32, v: f32| {
        [
            spec.at[0] + u * c + v * s,
            ground - 5. - d,
            spec.at[1] + v * c - u * s,
        ]
    };
    const DECK: f32 = 14.;
    const BED: f32 = DECK + 1.8;
    let mut rng = Rng::new(seed);
    let bank = if rng.chance(0.5) { -1.0 } else { 1.0 };
    let inside = bank * 28.;
    let outside = bank * rng.range([54., 57.]);
    let mut gb = GraphBuilder::new();
    let mut rooms = Vec::new();
    let mut room =
        |name: &str, beat: Beat, size: RoomSize, u: f32, d: f32, v: f32, half: [f32; 3]| {
            let id = gb.room(name, beat, size, if d == DECK { 0 } else { -1 }, 1, &[name]);
            rooms.push(DelveRoom {
                id,
                piece_id: name.into(),
                beat,
                size,
                center: world(u, d, v),
                half,
                yaw_deg: spec.yaw_deg,
            });
            id
        };
    use RoomSize::*;
    let gatehouse = room(
        "landing",
        Beat::Entrance,
        Medium,
        0.,
        DECK,
        60.,
        [8., 6.8, 8.],
    );
    let fork = room("fork", Beat::Safe, Medium, inside, DECK, 60., [8., 6.2, 8.]);
    let watch = room(
        "keel_watch",
        Beat::Build,
        Medium,
        inside,
        BED,
        90.,
        [9., 7., 9.],
    );
    let shelf = room(
        "chalk_shelf",
        Beat::Safe,
        Small,
        outside,
        DECK,
        90.,
        [6., 5.8, 8.],
    );
    let stern = room(
        "stern",
        Beat::Safe,
        Medium,
        inside,
        BED,
        123.,
        [8., 6.5, 8.],
    );
    let keeper = room(
        "boarding",
        Beat::Climax,
        Large,
        0.,
        BED,
        123.,
        [9., 7.8, 9.],
    );
    let spur = room(
        "tide_chapel",
        Beat::Side,
        Small,
        outside,
        DECK,
        122.,
        [6.5, 6.2, 7.],
    );
    let deck = room(
        "longship",
        Beat::Foreshadow,
        Large,
        0.,
        DECK,
        90.,
        [11., 9., 14.],
    );

    // Spend distance on the unguarded path. Keep each descent between domes
    // so the level floors do not cut a step across the end of the ramp.
    let mut passages = Vec::new();
    let mut link = |a: usize, b: usize, via: &[[f32; 3]], width_m: f32, tag: &str| {
        let mut points = vec![rooms[a].center];
        points.extend_from_slice(via);
        points.push(rooms[b].center);
        let link_id = gb.link(a, b, LinkKind::Open, &[tag]);
        passages.push(DelvePassage {
            link_id,
            a,
            b,
            kind: LinkKind::Open,
            points,
            width_m,
            height_m: 5.6,
        });
    };
    link(gatehouse, fork, &[], 5.6, "procession");
    link(
        fork,
        watch,
        &[world(inside, DECK, 70.), world(inside, BED, 79.)],
        6.2,
        "patrol",
    );
    link(watch, stern, &[], 6.2, "patrol");
    link(fork, shelf, &[world(outside, DECK, 66.)], 4.5, "shelf");
    link(
        shelf,
        stern,
        &[world(outside, DECK, 101.), world(inside, BED, 112.)],
        4.5,
        "shelf",
    );
    link(shelf, spur, &[], 4.5, "votive");
    link(stern, keeper, &[], 5.8, "boarding");
    let foot = world(0., BED, 113.);
    let head = world(0., DECK, 107.);
    link(keeper, deck, &[foot, head], 4.6, "stair");

    // A single portcullis supplies both the reveal and the return. A second
    // permanent grate on the same line would seal the exit after the pull.
    let return_id = gb.apply_barred_return(deck, gatehouse);
    let gate = world(0., DECK, 73.);
    passages.push(DelvePassage {
        link_id: return_id,
        a: deck,
        b: gatehouse,
        kind: LinkKind::OneWay,
        points: vec![rooms[deck].center, gate, rooms[gatehouse].center],
        width_m: 4.4,
        height_m: 5.2,
    });
    let graph = gb.finish(gatehouse, deck);
    let fixtures = vec![
        DelveFixture {
            id: format!("{}/barred_return_0", spec.id),
            room: deck,
            link_id: Some(return_id),
            at: gate,
            yaw_deg: spec.yaw_deg,
            frame: Some(DoorwayFrame::fitted(
                gate,
                spec.yaw_deg,
                PORTCULLIS_WIDTH_M,
                PORTCULLIS_HEIGHT_M,
                4.4,
                5.2,
            )),
            kind: FixtureKind::BarredReturn {
                lever: world(-2.3, DECK, 82.),
                mount: None,
            },
        },
        DelveFixture {
            id: format!("{}/votive_chest", spec.id),
            room: spur,
            link_id: None,
            at: world(outside, DECK, 125.),
            yaw_deg: spec.yaw_deg + 180.,
            frame: None,
            kind: FixtureKind::Chest {
                reward_id: "tide_chapel_token".into(),
                reward_name: "Salt-worn Ferryman's Token".into(),
            },
        },
        DelveFixture {
            id: format!("{}/climax_reliquary", spec.id),
            room: deck,
            link_id: None,
            at: world(0.9, DECK, 86.4),
            yaw_deg: spec.yaw_deg,
            frame: None,
            kind: FixtureKind::Reliquary {
                reward_id: "mariners_sounding_lead".into(),
                reward_name: "The Mariner's Sounding Lead".into(),
            },
        },
    ];
    let pieces = carved_pieces(&rooms, &passages, &world, DECK);
    let mut warren = carved_warren(spec, seed, &world, pieces, vec![], "Ship burial")?;
    let landing = |[x, y, z]: [f32; 3], offset: f32| {
        warren
            .floor_below([x + offset * s, y + 1.5, z + offset * c], 3.5)
            .ok_or_else(|| WarrenError("missing boarding stair landing".into()))
    };
    let low = landing(foot, 0.35)?;
    let high = landing(head, -0.35)?;
    let stair = StairFlight {
        id: format!("{}/boarding_stair", spec.id),
        from_room: keeper,
        to_room: deck,
        bottom_at: [foot[0], low, foot[2]],
        top_at: [head[0], high, head[2]],
        yaw_deg: (spec.yaw_deg + 180.).rem_euclid(360.),
        width_m: 3.6,
        rise_m: high - low,
        run_m: 6.,
        steps: 12,
    };
    warren.delve = Some(DelvePlan {
        id: spec.id.clone(),
        name: spec.name.clone(),
        region: spec.region.clone(),
        town: spec.town.clone(),
        theme: spec.theme.clone(),
        archetype: spec.archetype,
        levels: spec.levels,
        seed: spec.seed,
        attempt,
        yaw_deg: spec.yaw_deg,
        axis: [s, c],
        floor_y: ground - 5. - DECK,
        graph,
        rooms,
        passages,
        fixtures,
        stairs: vec![stair],
        drops: vec![],
        landing_slabs: vec![],
        hazards: vec![],
        sumps: vec![],
    });
    Ok(warren)
}

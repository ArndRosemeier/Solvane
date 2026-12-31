//! Find a place first. Only the local, level-appropriate inhabitants of
//! that feature compete for it. Build patrol paths only for winning homes.
use super::*;
use crate::continent::PassageKind;

#[derive(Clone)]
pub(super) struct Den {
    pub(super) at: P2,
    pub(super) kind: &'static str,
}

pub(super) fn sheltered(c: &Continent, [x, z]: P2) -> bool {
    c.passage_floor(x, z)
        .is_some_and(|p| !p.shaft && p.half_m > 1.5)
        && c.rock_at(x, z)
            .is_some_and(|(rock, rise)| rock.spans().first().is_some_and(|s| s[0] - rise > 2.8))
        && c.water_level(x, z)
            .is_none_or(|w| w < c.height(x, z) - 0.25)
}

/// Prefer side chambers. Keep the mouths and the entire approach clear.
pub(super) fn passages(c: &Continent) -> BTreeMap<Cell, Vec<Den>> {
    let mut map = BTreeMap::<Cell, Vec<Den>>::new();
    for way in c.districts.iter().flat_map(|d| d.ways()) {
        let kind = match way.kind {
            PassageKind::Natural => "cave",
            PassageKind::Made => "tunnel",
        };
        let mut chosen = Vec::new();
        for at in way
            .rooms
            .iter()
            .map(|&(_, end, _)| end)
            .chain(way.line.iter().copied())
        {
            if way.mouths.iter().any(|&(p, _)| dist(p, at) < 20.)
                || chosen.iter().any(|&p| dist(p, at) < 90.)
                || !sheltered(c, at)
                || c.slope(at[0], at[1]) > rules::PACK_SLOPE
                || [[1.8, 0.], [-1.8, 0.], [0., 1.8], [0., -1.8]]
                    .iter()
                    .any(|[dx, dz]| !sheltered(c, [at[0] + dx, at[1] + dz]))
            {
                continue;
            }
            chosen.push(at);
            map.entry(overland_cell(at[0], at[1]))
                .or_default()
                .push(Den { at, kind });
            if chosen.len() == 2 {
                break;
            }
        }
    }
    map
}

pub(super) struct Survey<'a> {
    pub guide: &'a OverlandGuidelines,
    pub continent: &'a Continent,
    pub land: &'a dyn LifeLand,
    pub levels: &'a (dyn Fn(&str) -> Option<[u32; 2]> + Sync),
    pub enemies: &'a dyn Fn(&str, &str) -> bool,
}

#[derive(Clone)]
pub(super) struct Claim {
    pub at: P2,
    ri: usize,
    recipe: String,
    level: u32,
    seed: u64,
    faction: Option<String>,
    /// How far off its enemies' groups live ([`crate::life::RegionLife::faction_gap`]).
    gap: f32,
    territory: f32,
    pocket: Option<String>,
    underground: bool,
}

impl Claim {
    pub fn rank(&self) -> (bool, bool, u64) {
        (self.underground, self.pocket.is_some(), self.seed)
    }
    pub fn reach(&self) -> f32 {
        self.territory.max(if self.faction.is_some() {
            self.gap
        } else {
            rules::GROUP_GAP_M
        })
    }
    pub fn conflicts(&self, b: &Self, enemies: &dyn Fn(&str, &str) -> bool) -> bool {
        let d = dist(self.at, b.at);
        d < rules::GROUP_GAP_M
            || (self.recipe == b.recipe && d < self.territory)
            // (The nearer of the two gaps: each side looks only as far as its own.)
            || (d < self.gap.min(b.gap)
                && matches!((&self.faction,&b.faction),(Some(x),Some(y)) if enemies(x,y)||enemies(y,x)))
    }
}

impl Survey<'_> {
    fn protected(&self, a: P2, b: P2) -> bool {
        let band = self.guide.life.starters.width_m();
        self.guide.field.crosses_starter(a, b, 50., band)
    }

    /// `turn`: how often the groups of this cell have moved on (moves.rs).
    pub fn propose(&self, cell: Cell, dens: &[Den], turn: u64) -> Vec<Claim> {
        let c = self.continent;
        let (cx, cz) = cell;
        let seed = moves::seed_of(hash3(self.guide.seed, cx as i64, cz as i64), turn);
        let x = cx as f32 * OVERLAND_CELL_M;
        let z = cz as f32 * OVERLAND_CELL_M;
        let mut out = Vec::new();
        for (i, d) in dens.iter().enumerate() {
            if let Some(h) =
                self.choose(d.at, Some((d.kind, d.kind, true)), hash3(seed, i as i64, 1))
            {
                out.push(h);
            }
        }
        if let Some(plan) = &c.habitat_pockets {
            for i in plan.in_tile([x, z], [x + OVERLAND_CELL_M, z + OVERLAND_CELL_M]) {
                let pk = &plan.pockets[i];
                let key = hash3(self.guide.seed, pk.seed as i64, 2);
                let mut rng = Rng::new(key);
                // All intersecting cells try the same spot. Only its owner emits it.
                let at = pk.home_at(&mut rng);
                if overland_cell(at[0], at[1]) == cell
                    && c.map.regions[c.region_index(at[0], at[1])].id == pk.region
                {
                    // The lair stays; who lives in it moves on.
                    let key = moves::seed_of(key, turn);
                    if let Some(h) = self.choose(at, Some((&pk.kind, &pk.id, pk.den)), key) {
                        out.push(h);
                    }
                }
            }
        }
        // Oversample potential homes, never mobs per fight. The region's
        // per-km² weights and clump field thin these before terrain queries.
        const PROBES: i64 = 25;
        for i in 0..PROBES {
            let key = hash3(seed, i, 3);
            let mut rng = Rng::new(key);
            let p = [
                x + rng.f32() * OVERLAND_CELL_M,
                z + rng.f32() * OVERLAND_CELL_M,
            ];
            if let Some(h) = self.choose(p, None, key) {
                out.push(h);
            }
        }
        out.sort_unstable_by_key(|h| std::cmp::Reverse(h.rank()));
        let mut kept: Vec<Claim> = Vec::new();
        for h in out {
            if !kept.iter().any(|q| h.conflicts(q, self.enemies)) {
                kept.push(h);
            }
        }
        kept
    }

    fn choose(&self, p: P2, feature: Option<(&str, &str, bool)>, seed: u64) -> Option<Claim> {
        self.candidate(p, feature, seed, false)
    }

    pub fn supplement(&self, p: P2, seed: u64) -> Option<Claim> {
        self.candidate(p, None, seed, true)
    }

    fn candidate(
        &self,
        p: P2,
        feature: Option<(&str, &str, bool)>,
        seed: u64,
        extra: bool,
    ) -> Option<Claim> {
        let c = self.continent;
        let [x, z] = p;
        if !c.map.on_land(p) || c.embassy_clearance(x, z, crate::life::rules::EMBASSY_M) {
            return None;
        }
        let ri = c.region_index(x, z);
        let region = &c.map.regions[ri];
        // Any region with a life table lives, in the alpha or not.
        let life = &self.guide.life;
        let rl = life.regions.get(&region.id)?;
        let underground = matches!(feature, Some(("cave" | "tunnel", _, _)));
        if feature.is_none() && !extra {
            let clump = rl.clump.at(hash3(self.guide.seed, ri as i64, 0x90C), p);
            let density = self.guide.density[&region.id];
            if !Rng::new(seed ^ 0x5D)
                .chance((0.3 + 0.7 * clump) * density * OVERLAND_CELL_KM2 * 1.1)
            {
                return None;
            }
        }
        // (A giant's foot is as wide as a hut.)
        if c.near_giant(p, crate::life::rules::GIANT_M) {
            return None;
        }
        if self.protected(p, p) || self.guide.fixed.within_any(p, rules::GROUP_GAP_M) {
            return None;
        }
        // A lair's own mound or bank is steeper than the open land a pack
        // picks: there anything one can walk will do.
        let steepest = if feature.is_some() { rules::WALK_SLOPE } else { rl.pack_slope() };
        if !underground && (c.on_passage(x, z, 5.) || !pack_ground_ok(c, p, steepest)) {
            return None;
        }
        let kind = match feature {
            Some((kind, _, _)) => kind,
            None if rl.bog
                && [[14., 0.], [-14., 0.], [0., 14.], [0., -14.]]
                    .iter()
                    .any(|[dx, dz]| c.water_level(x + dx, z + dz).is_some()) =>
            {
                "marsh_bank"
            }
            None => self.land.habitat(x, z)?,
        };
        let level = band_level(self.guide.field.at(c, p), region);
        let slope = c.slope(x, z);
        let mut water = None;
        let weights: Vec<_> = rl
            .life
            .iter()
            .map(|line| {
                let r = &life.recipes[&line.recipe];
                let h = &life.habitats[&line.recipe];
                let Some(&w) = h.homes.get(kind) else {
                    return 0.;
                };
                if !r.is_overland()
                    || slope < h.slope[0]
                    || slope > h.slope[1]
                    || !fits_level(r, level, self.levels)
                    || h.lacks(c, p)
                {
                    return 0.;
                }
                if h.avoids
                    .get("road")
                    .is_some_and(|&gap| c.road_at(x, z).is_some_and(|r| r.distance < gap))
                    || h.avoids.get("town").is_some_and(|&gap| {
                        c.map.places.iter().any(|t| {
                            t.kind == "settlement"
                                && dist(t.at, p) < t.footprint_m.unwrap_or(0.) + gap
                        }) || c.holds.iter().any(|h| h.off_walls(x, z) < gap)
                    })
                    || h.avoids
                        .get("camp")
                        .is_some_and(|&gap| self.guide.fixed.within_site(p, gap))
                    || r.faction.as_ref().is_some_and(|f| {
                        self.guide
                            .fixed
                            .within_enemy(p, f, self.enemies, rl.faction_gap())
                    })
                {
                    return 0.;
                }
                let mut score = w * line.per_km2;
                if feature.is_some_and(|f| f.2)
                    && matches!(h.way.as_str(), "den" | "pack" | "loner")
                {
                    score *= 1.5;
                }
                if let Some(m) = h.water_m {
                    if *water.get_or_insert_with(|| water_distance(c, p)) > m {
                        score *= 0.35;
                    }
                }
                score
            })
            .collect();
        let idx = *sample_order(&weights, seed).first()?;
        let recipe = rl.life[idx].recipe.clone();
        let faction = life.recipes[&recipe].faction.clone();
        let territory = Population::territory(life.habitats[&recipe].territory_m);
        Some(Claim {
            at: p,
            ri,
            recipe,
            level,
            seed,
            faction,
            gap: rl.faction_gap(),
            territory,
            pocket: feature.map(|f| f.1.to_owned()),
            underground,
        })
    }

    pub fn materialize(&self, h: &Claim) -> Option<PlannedCamp> {
        let life = &self.guide.life;
        let r = &life.recipes[&h.recipe];
        let habitat = &life.habitats[&h.recipe];
        let build = |recipe: &crate::life::CampRecipe| {
            make(
                self.continent,
                &self.guide.field,
                recipe,
                &self.continent.map.regions[h.ri],
                h.ri,
                0,
                h.at,
                h.level,
                h.seed,
                self.levels,
                None,
                None,
            )
        };
        let stationary = || {
            let mut local = r.clone();
            local.patrol = None;
            if h.underground {
                local.spread_m = 1.8;
            }
            build(&local)
        };
        let mut camp = if h.underground || r.tends_home(habitat, h.pocket.is_some(), h.seed) {
            stationary()?
        } else {
            build(r)
                .filter(|c| {
                    c.patrol.as_ref().is_none_or(|(path, _)| {
                        let mut prev = h.at;
                        path.iter().chain(std::iter::once(&[0., 0.])).all(|p| {
                            let q = [p[0] + h.at[0], p[1] + h.at[1]];
                            let clear = !self.protected(prev, q);
                            prev = q;
                            clear
                        })
                    })
                })
                .or_else(stationary)?
        };
        let c = self.continent;
        for m in &camp.mobs {
            let at = [h.at[0] + m.at[0], h.at[1] + m.at[1]];
            if h.underground {
                if !sheltered(c, at) {
                    return None;
                }
            } else if c
                .water_level(at[0], at[1])
                .is_some_and(|w| w >= c.height(at[0], at[1]))
                || c.slope(at[0], at[1]) > rules::WALK_SLOPE
            {
                return None;
            }
        }
        let (cx, cz) = overland_cell(h.at[0], h.at[1]);
        camp.id = format!(
            "{OVERLAND_CAMP_PREFIX}{cx}_{cz}_{:016x}_{}",
            h.seed, h.recipe
        );
        camp.active = life.times(&self.continent.map.regions[h.ri].id, &h.recipe).to_vec();
        camp.pocket = h.pocket.clone();
        Some(camp)
    }
}

fn water_distance(c: &Continent, [x, z]: P2) -> f32 {
    let mut d = c
        .river_at(x, z)
        .map_or(f32::MAX, |r| r.distance)
        .min(c.lake_distance(x, z));
    if let Some(plan) = &c.habitat_pockets {
        for i in plan.in_tile([x - 400., z - 400.], [x + 400., z + 400.]) {
            let p = &plan.pockets[i];
            if matches!(p.kind.as_str(), "pond" | "spring" | "waterhole") {
                d = d.min(dist([x, z], p.at));
            }
        }
    }
    d
}

import json
p='C:/Projekte/Solvane-film/game/src/film.rs'; s=open(p,encoding='utf-8',newline='').read(); nl='\r\n' if '\r\n' in s else '\n'; s=s.replace('\r\n','\n')
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r("""//! - `front`: the camera's frame is the battle line of the nearest war front,
//!   wherever it stands at the moment.
""","""//! - `front`: the camera's frame follows the thick of the fighting on the
//!   nearest war front, or its battle line while nobody fights there.
""")
r("""/// The middle of the battle line of the front nearest to `at`, on the ground.
fn battle_line(host: &Host, land: &Continent, at: Vec3) -> Option<Vec3> {
    let away = |p: [f32; 2]| engine::flat::dist(p, [at.x, at.z]);
    let near = (host.front_views())
        .min_by(|a, b| away(a.front.centre()).total_cmp(&away(b.front.centre())))?;
    let [x, z] = near.front.point(near.line, 0.0);
    Some(Vec3::new(x, land.drawn_height(x, z), z))
}
""","""/// Two soldiers this near each other (m) are at it.
const BLOWS_M: f32 = 5.0;
/// How far a fight pulls the camera's frame (m), and how briskly it follows (1/s).
const FIGHT_M: f32 = 7.0;
const FOLLOW_RATE: f32 = 1.3;

/// The thick of the fighting on the front nearest to `at`: the middle of those
/// who fight around `from`, so that the frame stays with one fight while it
/// lasts. Else the middle of the nearest other fight, else of the battle line.
fn thick_of_it(host: &Host, at: Vec3, from: Option<Vec3>) -> Option<[f32; 2]> {
    use engine::flat::dist;
    let (n, near) = (host.front_views().enumerate()).min_by(|(_, a), (_, b)| {
        dist(a.front.centre(), at).total_cmp(&dist(b.front.centre(), at))
    })?;
    let line = near.front.point(near.line, 0.0);
    let from = from.map_or(line, |v| [v.x, v.z]);
    let there: Vec<(usize, [f32; 3])> = (host.mobs())
        .filter(|m| m.dead_since.is_none())
        .filter_map(|m| {
            let post = host.camps().get(m.camp)?.front.as_ref()?;
            (post.front == n && m.variant < post.lanes.len()).then_some((post.side, m.feet))
        })
        .collect();
    let fights: Vec<[f32; 3]> = (there.iter())
        .filter(|(side, p)| there.iter().any(|(s, q)| s != side && dist(*p, *q) < BLOWS_M))
        .map(|(_, p)| *p)
        .collect();
    let Some(next) = (fights.iter()).min_by(|a, b| dist(**a, from).total_cmp(&dist(**b, from))) else {
        return Some(line);
    };
    let hub = if dist(*next, from) < FIGHT_M { from } else { [next[0], next[2]] };
    let (mut sum, mut x, mut z) = (0.0, 0.0, 0.0);
    for p in &fights {
        let pull = (-(dist(*p, hub) / FIGHT_M).powi(2)).exp();
        (sum, x, z) = (sum + pull, x + pull * p[0], z + pull * p[2]);
    }
    Some([x / sum, z / sum])
}
""")
r("""        if scene.front {
            self.at = battle_line(host, here.continent, self.at).unwrap_or(self.at);
        }
""","""        if scene.front {
            self.follow_fight(host, here.continent, frame.dt);
        }
""")
r("""    fn go(
        &mut self,
""","""    /// Moves the camera's frame after the fight: a soft spring, so that it
    /// starts and stops gently however suddenly the fight moves on.
    fn follow_fight(&mut self, host: &Host, land: &Continent, dt: f32) {
        let Some([x, z]) = thick_of_it(host, self.at, self.fight.map(|(at, _)| at)) else {
            return;
        };
        let goal = Vec3::new(x, land.drawn_height(x, z), z);
        let (at, speed) = self.fight.unwrap_or((goal, Vec3::ZERO));
        let speed = speed + ((goal - at) * FOLLOW_RATE - speed * 2.0) * (FOLLOW_RATE * dt);
        self.at = at + speed * dt;
        self.fight = Some((self.at, speed));
    }

    fn go(
        &mut self,
""")
r("""    land_waits: u32,
}
""","""    land_waits: u32,
    /// Where the camera's frame is on a war front, and how fast it moves.
    fight: Option<(Vec3, Vec3)>,
}
""")
r("""            land_waits: 0,
        }))""","""            land_waits: 0,
            fight: None,
        }))""")
r("""        self.land_waits = 0;
        Ok(())""","""        self.land_waits = 0;
        self.fight = None;
        Ok(())""")
open(p,'w',encoding='utf-8',newline='').write(s.replace('\n',nl))
w='C:/Projekte/_runs/webfilm/wars.json'; j=json.load(open(w))
A=dict(eye=[-5.2,1.9,-5],look=[0.4,1.1,0.3],fov=42); B=dict(eye=[-0.5,1.7,-6.6],look=[0,1.15,0],fov=42); C=dict(eye=[5,2.0,-5],look=[-0.4,1.1,0.3],fov=42)
for s_ in j['scenes']: s_['keys']=[dict(A,t=0),dict(B,t=14),dict(C,t=28),dict(B,t=42)]
# Giants and drakes: farther back, looking higher.
A=dict(eye=[-11,2.3,-10],look=[0.5,2.4,0.5],fov=46); B=dict(eye=[-1,2.1,-13],look=[0,2.5,0],fov=46); C=dict(eye=[10,2.5,-10],look=[-0.5,2.4,0.5],fov=46)
next(s_ for s_ in j['scenes'] if s_['name']=='war-flats')['keys']=[dict(A,t=0),dict(B,t=14),dict(C,t=28),dict(B,t=42)]
json.dump(j,open(w,'w'),indent=1)

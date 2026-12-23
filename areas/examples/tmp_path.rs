use solvane_areas::dungeon::Warren;
use std::collections::BinaryHeap;
fn main() {
    let a: Vec<f32> = std::env::args().skip(2).map(|a| a.parse().unwrap()).collect();
    let id = std::env::args().nth(1).unwrap();
    let w = Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap().into_iter().find(|w| w.id() == id).unwrap();
    let (y0, need) = (a[0], a[5]);
    let (x0, z0, s) = (a[1].min(a[3]) - 12., a[2].min(a[4]) - 12., 0.2f32);
    let nx = ((a[1] - a[3]).abs() / s) as i32 + 120; let nz = ((a[2] - a[4]).abs() / s) as i32 + 120;
    let p = |i: i32, j: i32| [x0 + i as f32 * s, z0 + j as f32 * s];
    let floor = |i: i32, j: i32| { let [x, z] = p(i, j); w.floor_below([x, y0 + 2., z], 8.) };
    let room = |i: i32, j: i32| { let [x, z] = p(i, j); floor(i, j).map_or(-1., |f| [0.6, 1., 1.5, 2.].map(|u| w.open([x, f + u, z])).into_iter().fold(9f32, f32::min)) };
    let mut grid = vec![(-1f32, 0f32); (nx * nz) as usize];
    for j in 0..nz { for i in 0..nx { grid[(j * nx + i) as usize] = (room(i, j), floor(i, j).unwrap_or(-999.)); } }
    let at = |x: f32, z: f32| (((x - x0) / s).round() as i32, ((z - z0) / s).round() as i32);
    let (start, goal) = (at(a[1], a[2]), at(a[3], a[4]));
    let g = |c: (i32, i32)| if c.0 < 0 || c.1 < 0 || c.0 >= nx || c.1 >= nz { (-1., 0.) } else { grid[(c.1 * nx + c.0) as usize] };
    println!("start {:?} goal {:?}", g(start), g(goal));
    let mut best = vec![i64::MAX; (nx * nz) as usize]; let mut from = vec![(0, 0); (nx * nz) as usize];
    let mut heap = BinaryHeap::new(); heap.push((0i64, start)); best[(start.1 * nx + start.0) as usize] = 0;
    while let Some((c, n)) = heap.pop() {
        if n == goal { break; }
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let m = (n.0 + d.0, n.1 + d.1); let (r, f) = g(m);
            if r < need || (f - g(n).1).abs() > 0.2 { continue; }
            // room to every side of the line, for the second walker
            let tight = [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().filter(|e| g((m.0 + e.0, m.1 + e.1)).0 < need).count() as f32;
            let cost = -c + ((((d.0 * d.0 + d.1 * d.1) as f32).sqrt() * (1. + 3. * tight)) * 1000.) as i64;
            let k = (m.1 * nx + m.0) as usize;
            if cost < best[k] { best[k] = cost; from[k] = n; heap.push((-cost, m)); }
        }
    }
    let mut path = vec![goal]; while *path.last().unwrap() != start { let c = *path.last().unwrap(); let f = from[(c.1 * nx + c.0) as usize]; if f == (0, 0) { println!("no way"); return; } path.push(f); }
    path.reverse();
    let clear = |a: (i32, i32), b: (i32, i32)| (0..=40).all(|k| { let t = k as f32 / 40.; let c = ((a.0 as f32 + (b.0 - a.0) as f32 * t).round() as i32, (a.1 as f32 + (b.1 - a.1) as f32 * t).round() as i32); g(c).0 >= need });
    let mut i = 0; let mut out = vec![path[0]];
    while i + 1 < path.len() { let mut j = path.len() - 1; while j > i + 1 && !clear(path[i], path[j]) { j -= 1; } out.push(path[j]); i = j; }
    for c in out { let [x, z] = p(c.0, c.1); println!("({x:.1},{z:.1}) floor {:.1} room {:.2}", g(c).1, g(c).0); }
}

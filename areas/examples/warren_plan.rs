//! A plan of one floor of a dungeon as it is carved, without Engine:
//! `warren_plan <id> <floor y> <x0> <x1> <z0> <z1> [step]`. A digit is how many metres over
//! `y` the drawn floor lies (`.` level, `-` lower), blank is rock. Fittings are `F`.
use solvane_areas::dungeon::Warren;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n: Vec<f32> = a[1..].iter().map(|v| v.parse().expect("a number")).collect();
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), &a[0]).expect("warren");
    let (y, step) = (n[0], n.get(5).copied().unwrap_or(1.0));
    let cells = |lo: f32, hi: f32| (0..=((hi - lo) / step) as i32).map(move |i| lo + i as f32 * step);
    for z in cells(n[3], n[4]) {
        let row: String = cells(n[1], n[2])
            .map(|x| {
                let here = |p: &[f32; 3]| (p[0] - x).abs() <= step * 0.5 && (p[2] - z).abs() <= step * 0.5 && (p[1] - y).abs() < 2.0;
                if w.fittings.fixtures.iter().any(|f| here(&f.at)) {
                    return 'F';
                }
                match w.floor_below([x, y + 1.8, z], 4.0).filter(|_| w.open([x, y + 1.8, z]) > 0.0) {
                    None => ' ',
                    Some(f) if (f - y).abs() < 0.3 => '.',
                    Some(f) if f < y => '-',
                    Some(f) => char::from_digit((f - y).round().clamp(1.0, 9.0) as u32, 10).unwrap_or('+'),
                }
            })
            .collect();
        println!("{z:8.0} {row}");
    }
}

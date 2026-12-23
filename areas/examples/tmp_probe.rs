use solvane_areas::dungeon::Warren;
fn main() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "vault_of_the_pale_conclave").unwrap();
    let (a, b) = ([-1975.42f32, -32.92, 1648.58], [-1978.5f32, -30.31, 1656.0]);
    for i in -4..9 {
        let t = i as f32 / 8.0;
        let p = [a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t, a[2] + (b[2]-a[2])*t];
        let f = w.floor_below([p[0], p[1] + 1.5, p[2]], 3.0);
        let v: Vec<String> = (0..9).map(|k| format!("{:.2}", w.open([p[0], p[1] + k as f32 * 0.75, p[2]]))).collect();
        println!("{t:.2} {p:?} floor {f:?} open up {}", v.join(" "));
    }
}

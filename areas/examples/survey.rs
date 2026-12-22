//! Print a map's high points and height range, to place landmarks by hand.
use solvane_areas::Area;
fn main() {
    let dir = solvane_base::repo::data().join("areas");
    let map = std::env::args().nth(1).unwrap_or("suncoast_patch".into());
    let a = Area::load(&dir, &map).unwrap();
    let b = a.map.bounds;
    let mut pts = vec![];
    let mut z = b[1];
    while z <= b[3] {
        let mut x = b[0];
        while x <= b[2] {
            pts.push((a.height(x, z), x, z));
            x += 20.0;
        }
        z += 20.0;
    }
    pts.sort_by(|p, q| q.0.total_cmp(&p.0));
    println!("highest: {:?}", &pts[..5]);
    println!("lowest: {:?}", pts.last());
}

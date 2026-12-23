use solvane_areas::dungeon::Warren;
fn main() { let a: Vec<f32> = std::env::args().skip(2).map(|a| a.parse().unwrap()).collect(); let id = std::env::args().nth(1).unwrap();
 let w = Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap().into_iter().find(|w| w.id() == id).unwrap();
 // a line from (x,z) to (x,z), heights y0..y1: openness side view
 let mut y = a[5]; while y >= a[4] { let r: String = (0..=30).map(|k| { let t = k as f32/30.; let o = w.open([a[0]+(a[2]-a[0])*t, y, a[1]+(a[3]-a[1])*t]); if o >= 0.45 {" ."} else if o > 0. {" ,"} else {" #"} }).collect(); println!("{y:6.1}{r}"); y -= 0.5; } }

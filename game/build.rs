use engine_seams::{guard, MATHS, PROGRAM};

include!("../base/seams.rs");

fn main() {
    guard(&[MATHS, PROGRAM, SOLVANE].concat());
}

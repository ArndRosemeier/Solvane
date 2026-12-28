use engine_seams::{guard, MATHS, PROGRAM};

include!("../base/seams.rs");

/// The main thread's stack on Windows. The linker gives 1 MB unless told, where Linux and macOS
/// give 8, and the way from the program's start into the world takes most of that. It is address
/// space only: a page costs memory once it is used. `main_stack.rs` checks it at every start.
const MAIN_STACK: u32 = 16 << 20;

fn main() {
    guard(&[MATHS, PROGRAM, SOLVANE].concat());
    let target = |what: &str| std::env::var(what).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" {
        let arg = match target("CARGO_CFG_TARGET_ENV").as_str() {
            "msvc" => format!("/STACK:{MAIN_STACK}"),
            _ => format!("-Wl,--stack,{MAIN_STACK}"),
        };
        println!("cargo:rustc-link-arg-bins={arg}");
    }
}

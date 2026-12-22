// What has one home in Solvane, besides Engine's own list: for the build.rs
// of each crate, which includes this file (`include!("../base/seams.rs")`).

const SOLVANE: &[engine_seams::Seam] = &[
    engine_seams::Seam {
        what: "a path into the checkout",
        instead: "solvane_base::repo (for tests and tools; the game starts from its own folder)",
        code: &["env!("],
        home: &["repo.rs"],
    },
    engine_seams::Seam {
        what: "reading a data file",
        instead: "solvane_base::files::read_json",
        code: &["from_str(&text).map_err(", "from_slice(&bytes).map_err("],
        home: &["files.rs"],
    },
    engine_seams::Seam {
        what: "replacing a file the player keeps",
        instead: "solvane_base::files::write_whole",
        code: &["fs::rename("],
        home: &["files.rs"],
    },
];

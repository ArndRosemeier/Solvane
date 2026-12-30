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
    engine_seams::Seam {
        what: "making an id or a word ready to read",
        instead: "solvane_base::words::{capital, capitalise, spaced, title}",
        code: &[
            ".to_uppercase().chain(",
            ".to_uppercase().collect",
            ".to_uppercase().to_string()",
            ".to_uppercase(), _.as_str()",
            "extend(_.to_uppercase()",
            "make_ascii_uppercase(",
            ".replace('_', \" \")",
        ],
        home: &["words.rs"],
    },
    engine_seams::Seam {
        what: "copper as gold, silver and copper",
        instead: "solvane_rules::inventory::{coin_text, coins, from_coins}",
        code: &["/ 100 % 100", "/ 100) % 100", "% 10_000 / 100", "% 10_000) / 100"],
        home: &["inventory.rs"],
    },
    engine_seams::Seam {
        what: "the key of a weapon style or a weight of armour",
        instead: "WeaponStyle::key and ArmorWeight::key",
        code: &["Leather => \"leather\"", "OneHandShield => \"one_hand_shield\""],
        home: &["data.rs"],
    },
    engine_seams::Seam {
        what: "strewing a lattice of the sea's bed",
        instead: "land::seabed::floor::strew",
        code: &["(salt << 40), i, j)"],
        home: &["land/seabed/floor.rs"],
    },
    engine_seams::Seam {
        what: "easing out (a fast start that settles)",
        instead: "bar_ui::ease_out",
        code: &["fn ease_out("],
        home: &["bar_ui.rs"],
    },
    engine_seams::Seam {
        what: "a list of the windows that may be open",
        instead: "frame.ui.page_open() (Engine knows every window drawn)",
        code: &[
            ".is_open() || _.is_open()",
            ".is_open() || self._.is_open()",
            "!_.is_open() && !_.is_open()",
            "!self._.is_open() && !self._.is_open()",
        ],
        home: &[],
    },
];

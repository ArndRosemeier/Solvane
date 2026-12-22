//! The folders of the checkout this was built from, for tests, examples and
//! tools. An installed game is somewhere else: it finds its files from the
//! game folder it is started in, never from here. A player build
//! (`--features portable`) does not have this module.

use std::path::Path;

/// The checkout itself.
pub fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}

/// `data/`: the rules, the world and the looks.
pub fn data() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../data"))
}

/// `game/`: the folder the game runs from.
pub fn game() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../game"))
}

/// `assets/`: the licensed models, clips and music.
pub fn assets() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets"))
}

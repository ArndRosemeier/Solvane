//! The carved approach, buried cistern and two open tiers.
#[path = "support/temple.rs"]
mod temple;
fn main() -> engine::prelude::EngineResult<()> {
    temple::survey(
        "ziggurat_of_the_shattered_fang",
        &[
            "gate",
            "vault",
            "climb",
            "rift_altar",
            "shed_scales",
            "return",
        ],
        [3758., 57., 6938.],
        [4112., 137., 7216.],
        78.,
        0.28,
    )
}

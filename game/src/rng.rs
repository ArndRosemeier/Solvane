//! The game's own small seeded numbers that Engine's `engine::rng` does not
//! have. One copy each: the old copies were bit-identical, so every pick and
//! every pattern stays where it was.

/// One xorshift64* step: moves `state` on and returns the scrambled number.
/// `engine::rng::unit_of_u64` turns it into 0..1.
pub fn xorshift64_star(state: &mut u64) -> u64 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    state.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// A small repeatable hash of `n` in 0..1 (16 bits of it), for patterns
/// along passages and round doorways.
pub fn hash_unit32(n: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_its_reference_numbers() {
        let mut s = 1u64;
        assert_eq!(xorshift64_star(&mut s), 0x47E4_CE4B_896C_DD1D);
        assert_eq!(s, 0x200_0001);
        assert_eq!(hash_unit32(7), 34073.0 / 65535.0);
        assert_eq!(hash_unit32(1000), 6382.0 / 65535.0);
    }
}

//! Shared by Warren rooms and outdoor caves. A quadratic offset along the
//! chord, sampled densely enough for consecutive cuts to overlap on a bend.
use crate::world::P2;

pub(crate) struct Cut {
    pub at: P2,
    pub radius: f32,
    pub height: f32,
}

pub(crate) fn sweep(
    [x, z]: P2,
    bend: f32,
    radius: f32,
    start_height: f32,
    end_height: f32,
) -> impl ExactSizeIterator<Item = Cut> {
    let length = x.hypot(z);
    let count = (length.hypot(4. * bend) / (radius * 0.92)).ceil() as usize;
    (0..count).map(move |i| {
        let t = (i + 1) as f32 / count as f32;
        let turn = 4. * bend * t * (1. - t) / length;
        Cut {
            at: [x * t - z * turn, z * t + x * turn],
            radius: radius * (1.22 - 0.22 * t),
            height: end_height + (start_height - end_height) * (1. - t) * 0.45,
        }
    })
}

//! The same posts for visible people, service desks and guests. The
//! Underways use Cinderwick's market and wardrobe, on their own floors.
use super::{RaisedPost, StandingPost};
use solvane_rules::quests::below_market::{CARTOGRAPHER, ENGINEER, INN, KEEPER};

pub(crate) const POSTS: [(&str, [f32; 3], f32); 4] = [
    (INN, [-1607., -74.15, 3524.], 135.),
    (ENGINEER, [-1593., -74.19, 3524.], 225.),
    (CARTOGRAPHER, [-1607., -74.16, 3536.], 45.),
    (KEEPER, [-1557.5, -148., 3439.5], 55.),
];

pub(crate) const BED: [f32; 3] = [-1605.7, -74.11, 3522.7];

pub(super) fn post(id: &str) -> Option<StandingPost> {
    let (_, [x, y, z], yaw) = POSTS.into_iter().find(|p| p.0 == id)?;
    Some(StandingPost {
        spot: [x.into(), z.into(), f64::from(90. - yaw).to_radians()],
        deck: Some(RaisedPost::Underways(y)),
    })
}

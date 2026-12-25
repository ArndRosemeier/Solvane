//! Heights already worked out, kept per thread while the land is made.
//!
//! A height of the open land costs microseconds, and the same points are
//! asked over and over: a slope takes four of them a metre round its point,
//! and on the half-metre and two-metre grids of the ground maps those are
//! the neighbours' points too. The land of a [`Continent`] is a pure function
//! of the point, so a height worked out once is the height.
//!
//! A continent still being built changes its land from layer to layer, so
//! nothing is remembered by default. [`Remembered`] owns a share of a finished
//! one (nobody can change it any more), and only while its [`Remembered::scope`]
//! is held does [`Continent::height`] remember.
use crate::continent::Continent;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Heights kept per thread (a power of two): five rows of the widest ground
/// map, so the rows a slope reaches over are still there.
const KEPT: usize = 8_192;

/// One height: the point's bits, whose land it is (0: nobody's) and the value.
#[derive(Clone, Copy, Default)]
struct Slot {
    x: u32,
    z: u32,
    land: u32,
    height: f32,
}

thread_local! {
    /// The land remembered on this thread now: its number and where it lies.
    static NOW: Cell<(u32, *const ())> = const { Cell::new((0, std::ptr::null())) };
    static SLOTS: RefCell<Vec<Slot>> = const { RefCell::new(Vec::new()) };
}

/// A finished continent whose heights may be remembered.
pub struct Remembered<L = Continent> {
    land: Arc<L>,
    number: u32,
}

impl<L> Remembered<L> {
    pub fn new(land: Arc<L>) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        Self { land, number }
    }

    /// Remember this continent's heights on this thread until the guard goes.
    pub fn scope(&self) -> Scope<'_> {
        let now = (self.number, Arc::as_ptr(&self.land).cast());
        Scope {
            before: NOW.replace(now),
            _of: PhantomData,
        }
    }
}

impl Remembered {
    /// [`Continent::drawn_height`] for what walks on the ground frame after
    /// frame. The points between which the ground is drawn lie a metre apart,
    /// so a walker nearly always asks for points it asked for a moment ago.
    pub fn drawn_height(&self, x: f32, z: f32) -> f32 {
        let _kept = self.scope();
        self.land.drawn_height(x, z)
    }
}

/// See [`Remembered::scope`].
#[must_use = "heights are remembered only while the scope is held"]
pub struct Scope<'a> {
    before: (u32, *const ()),
    _of: PhantomData<(&'a (), *const ())>,
}

impl Drop for Scope<'_> {
    fn drop(&mut self) {
        NOW.set(self.before);
    }
}

/// The height at a point: remembered, or worked out by `work` (and
/// remembered, if `land` is the one whose scope is held).
pub(crate) fn height<L>(land: &L, x: f32, z: f32, work: impl FnOnce() -> f32) -> f32 {
    let (number, now) = NOW.get();
    if number == 0 || !std::ptr::eq(std::ptr::from_ref(land).cast(), now) {
        return work();
    }
    let (kx, kz) = (x.to_bits(), z.to_bits());
    let key = (u64::from(kx) << 32 | u64::from(kz)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let at = (key >> (64 - KEPT.trailing_zeros())) as usize;
    let kept = SLOTS.with_borrow(|s| s.get(at).copied());
    if let Some(s) = kept.filter(|s| s.land == number && s.x == kx && s.z == kz) {
        return s.height;
    }
    let height = work();
    SLOTS.with_borrow_mut(|s| {
        if s.is_empty() {
            s.resize(KEPT, Slot::default());
        }
        s[at] = Slot {
            x: kx,
            z: kz,
            land: number,
            height,
        };
    });
    height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_height_is_worked_out_once_for_its_own_land_and_only_in_scope() {
        let (one, other) = (Arc::new(1.0f32), Arc::new(2.0f32));
        let worked = Cell::new(0);
        let ask = |land: &f32, x: f32| {
            height(land, x, 7.0, || {
                worked.set(worked.get() + 1);
                land * x
            })
        };
        assert_eq!(
            (ask(&one, 3.0), ask(&one, 3.0), worked.get()),
            (3.0, 3.0, 2)
        );
        let kept = Remembered::new(one.clone());
        {
            let _kept = kept.scope();
            assert_eq!(
                (ask(&one, 3.0), ask(&one, 3.0), worked.get()),
                (3.0, 3.0, 3)
            );
            // Another land in between is itself, and is not remembered.
            assert_eq!(
                (ask(&other, 3.0), ask(&other, 3.0), worked.get()),
                (6.0, 6.0, 5)
            );
            let others = Remembered::new(other.clone());
            let inner = others.scope();
            assert_eq!(
                (ask(&other, 3.0), ask(&other, 3.0), worked.get()),
                (6.0, 6.0, 6)
            );
            drop(inner);
            // Many more points than are kept: each still its own height.
            for i in 0..3 * KEPT {
                assert_eq!(ask(&one, i as f32), i as f32);
            }
            assert_eq!(ask(&one, 3.0), 3.0);
        }
        let before = worked.get();
        ask(&one, 3.0);
        assert_eq!(worked.get(), before + 1);
    }
}

//! A limit on the work of a bake.

use std::cell::Cell;

/// The most steps of a bake. Terrain that takes more is refused.
pub(super) const MOST_STEPS: u64 = 100_000_000;

/// The steps that a bake may still take.
///
/// Its checks and its triangulation compare everything with everything at worst, so each counts its
/// steps here, whatever makes them many. The count depends only on the terrain and the plane, and so
/// is the same on every platform.
#[derive(Debug)]
pub(super) struct Work {
    left: Cell<u64>,
}

/// The bake would take more steps than it may.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TooMuchWork;

impl Work {
    /// Work of at most `most` steps.
    pub fn new(most: u64) -> Self {
        Self {
            left: Cell::new(most),
        }
    }

    /// Takes `steps` from what is left, or fails if there are not so many.
    #[inline]
    pub fn take(&self, steps: u64) -> Result<(), TooMuchWork> {
        match self.left.get().checked_sub(steps) {
            Some(left) => {
                self.left.set(left);
                Ok(())
            }
            None => Err(TooMuchWork),
        }
    }

    /// The steps left.
    #[cfg(test)]
    pub fn left(&self) -> u64 {
        self.left.get()
    }
}

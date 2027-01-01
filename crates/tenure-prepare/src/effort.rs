//! Limits on the work and the memory that a town can take.

use tenure_buildings::failure::Failure;
use tenure_buildings::site::Site;

use crate::access::{Bounds, bounds};
use crate::faulty;
use crate::tree::{Search, Tree};

/// The most steps for one town, of about a nanosecond each
const MOST_STEPS: u64 = 60_000_000_000;

/// The steps to compare a path with a corner of an outline near it
const CORNER: u64 = 350;
/// The steps to compare a path with a well near it, or with a line
const LINE: u64 = 150;
/// The steps to compare a box with the bounds of a search
const TEST: u64 = 5;
/// The steps for each box that is found
const FOUND: u64 = 20;
/// The steps to add an object or a patch to a town
pub(crate) const WORK: u64 = 2_000;

/// The estimated bytes for what is laid out in one town, at 64-bit sizes. WebAssembly's 4 GiB also
/// have to hold the town's record and spare capacity in growing lists.
const MOST_ROOM: u64 = 2_800_000_000;
/// The bytes of a work with its names
const WORK_ROOM: u64 = 300;

/// How much work has gone into laying out a town, and how much memory it takes. A city can have hundreds
/// of thousands of lots, but not if every path has to be compared with thousands of buildings.
#[derive(Debug, Default)]
pub struct Effort {
    steps: u64,
    /// The bytes of what has been laid out so far
    room: u64,
}

impl Effort {
    /// Allows only some steps, so that a small town can be past the limit.
    #[cfg(test)]
    pub(crate) fn left(steps: u64) -> Self {
        Self {
            steps: MOST_STEPS - steps,
            room: 0,
        }
    }

    /// Allows only some bytes.
    #[cfg(test)]
    pub(crate) fn room_for(bytes: u64) -> Self {
        Self {
            steps: 0,
            room: MOST_ROOM - bytes,
        }
    }

    /// The bytes so far
    #[cfg(test)]
    pub(crate) fn held(&self) -> u64 {
        self.room
    }

    /// Counts some steps for each of a number of things, before they are taken.
    pub(crate) fn spend(&mut self, steps: u64, things: u64) -> Result<(), Failure> {
        let steps = steps.saturating_mul(things);
        self.steps = self.steps.saturating_add(steps);
        if self.steps > MOST_STEPS {
            return Err(faulty("Too much in the town to lay out"));
        }
        Ok(())
    }

    /// Counts the bytes of each of a number of things, before they are stored.
    pub(crate) fn hold(&mut self, bytes: u64, things: u64) -> Result<(), Failure> {
        let bytes = bytes.saturating_mul(things);
        self.room = self.room.saturating_add(bytes);
        if self.room > MOST_ROOM {
            return Err(faulty("Too much memory needed to lay out the town"));
        }
        Ok(())
    }

    /// Counts back the bytes of things that aren't stored any more.
    pub(crate) fn release(&mut self, bytes: u64, things: u64) {
        let bytes = bytes.saturating_mul(things);
        self.room = self.room.saturating_sub(bytes);
    }

    /// Counts the steps and the bytes of some works.
    pub(crate) fn add(&mut self, works: u64) -> Result<(), Failure> {
        self.spend(WORK, works)?;
        self.hold(WORK_ROOM, works)
    }

    /// Counts the comparison of some shapes with the corners of outlines.
    pub(crate) fn compare(&mut self, shapes: u64, corners: u64) -> Result<(), Failure> {
        self.spend(shapes.saturating_mul(CORNER), corners)
    }

    /// Counts the comparison of some strips with lines.
    pub(crate) fn cross(&mut self, strips: u64, lines: u64) -> Result<(), Failure> {
        self.spend(strips.saturating_mul(LINE), lines)
    }

    /// Counts the comparison of some strips with buildings and wells. Only those within reach of the
    /// strips take long.
    pub(crate) fn pass<'s>(
        &mut self,
        strips: u64,
        reach: &Bounds,
        sites: impl IntoIterator<Item = &'s Site>,
        wells: u64,
    ) -> Result<(), Failure> {
        let sites = sites.into_iter().map(|site| {
            let near = !bounds(&site.ring, 0.0).apart(reach);
            site.ring.len() as u64 * if near { CORNER } else { 5 }
        });
        self.spend(strips, sites.sum::<u64>() + LINE * wells)
    }

    /// Finds the boxes that meet one, and counts the work.
    pub(crate) fn search(&mut self, tree: &Tree, near: &Bounds) -> Result<Vec<usize>, Failure> {
        self.found(tree.near(near), TEST)
    }

    /// Includes boxes that just touch. Far from the origin, even a box with a small margin can
    /// round to a single point on the edge of another box.
    pub(crate) fn touching(&mut self, tree: &Tree, near: &Bounds) -> Result<Vec<usize>, Failure> {
        let found = tree.matching(&|b| {
            b.east >= near.west
                && b.west <= near.east
                && b.north >= near.south
                && b.south <= near.north
        });
        self.found(found, TEST)
    }

    /// Finds the boxes that aren't apart from one, and counts the work.
    pub(crate) fn about(&mut self, tree: &Tree, near: &Bounds) -> Result<Vec<usize>, Failure> {
        self.found(tree.about(near), TEST)
    }

    /// Counts a search with a given cost for the test of one box.
    pub(crate) fn found(&mut self, found: Search, test: u64) -> Result<Vec<usize>, Failure> {
        self.spend(test, found.tested)?;
        self.spend(FOUND, found.places.len() as u64)?;
        Ok(found.places)
    }

    /// Counts the room for some places that a lot keeps.
    pub(crate) fn keep(&mut self, mut places: Vec<usize>) -> Result<Vec<usize>, Failure> {
        self.spend(1, places.len() as u64)?;
        self.hold(8, places.len() as u64)?;
        places.shrink_to_fit();
        Ok(places)
    }
}

//! The exact search for the facilities nearest to each home.

use super::network::Network;
use super::place::{Place, Site};
use super::search::{FAR, Queue};

/// The facilities of a kind that a home chooses from.
pub(super) const FEW: usize = 4;

/// A facility near a home, ordered by distance and then by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nearby {
    /// The level distance to it.
    pub level: u32,
    /// Its number in the list of its kind.
    pub facility: u16,
}

/// A facility on a street segment, ordered by segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Alongside {
    /// The segment, by its position in [`Network::segments`].
    segment: u32,
    facility: u16,
    /// The level distance from the segment's start.
    level: u32,
    /// The straight line from the street.
    aside: u32,
}

/// The four facilities of one kind that are nearest to each node of the foot network, by exact
/// level distance, from which those nearest to any home are found.
///
/// Of two that are equally near, the one with the lower number comes first, so facilities are
/// numbered in identifier order.
#[derive(Clone, Debug)]
pub struct NearestFew {
    /// The numbers of the facilities nearest to each node, the nearest first. A place in a list
    /// whose distance is [`FAR`] is empty.
    facilities: Vec<[u16; FEW]>,
    levels: Vec<[u32; FEW]>,
    /// The facilities on segments, in order.
    alongside: Vec<Alongside>,
    catchment: Option<u32>,
}

impl NearestFew {
    /// Searches outward from all of `facilities` at once, each given once with its number. A
    /// facility that isn't on the network is near nothing.
    ///
    /// No home has a facility farther away than the `catchment`, in metres, if there is one.
    #[must_use]
    pub fn new(
        network: &Network,
        facilities: impl IntoIterator<Item = (u16, Place)>,
        catchment: Option<u32>,
    ) -> Self {
        let nodes = network.nodes().len();
        let mut few = Self {
            facilities: vec![[0; FEW]; nodes],
            levels: vec![[FAR; FEW]; nodes],
            alongside: Vec::new(),
            catchment,
        };
        let mut waiting = Queue::default();
        for (facility, place) in facilities {
            let Some(ends) = network.ends(&place) else {
                continue;
            };
            for end in ends {
                if let Some(level) = sum(end.level, place.aside) {
                    waiting.push(level, (facility, end.node));
                }
            }
            if let Some(segment) = segment(network, &place) {
                few.alongside.push(Alongside {
                    segment,
                    facility,
                    level: ends[0].level,
                    aside: place.aside,
                });
            }
        }
        few.alongside.sort_unstable();

        let mut reached = Vec::new();
        while let Some(level) = waiting.take_nearest(&mut reached) {
            // Every segment has a level distance above 0, so whatever is added from here on is
            // farther. All that is equally near is therefore taken together, in order of number.
            reached.sort_unstable();
            for &(_, (facility, node)) in &reached {
                let Some(free) = few.free(node, facility) else {
                    continue;
                };
                few.facilities[node as usize][free] = facility;
                few.levels[node as usize][free] = level;
                for arm in network.arms(node) {
                    if few.free(arm.to, facility).is_none() {
                        continue;
                    }
                    if let Some(farther) = sum(level, arm.level) {
                        waiting.push(farther, (facility, arm.to));
                    }
                }
            }
        }
        few
    }

    /// The place for `facility` in the list of `node`, unless the list is full or has it already.
    fn free(&self, node: u32, facility: u16) -> Option<usize> {
        let levels = &self.levels[node as usize];
        let free = levels.iter().position(|&level| level == FAR)?;
        let held = &self.facilities[node as usize][..free];
        (!held.contains(&facility)).then_some(free)
    }

    /// The facilities nearest to `home`, at most four, the nearest first. The network is the one
    /// that was searched.
    pub fn of(&self, network: &Network, home: &Place) -> impl Iterator<Item = Nearby> + use<> {
        let mut few = [None; FEW];
        if let Some(ends) = network.ends(home) {
            for end in ends {
                let node = end.node as usize;
                let near = self.facilities[node].iter().zip(&self.levels[node]);
                for (&facility, &level) in near {
                    let level = sum(level, end.level).and_then(|level| sum(level, home.aside));
                    insert(&mut few, facility, level);
                }
            }
            // Those on the home's own segment are also reached along it.
            let segment = segment(network, home);
            for other in segment.map_or(&[][..], |segment| self.on(segment)) {
                let level = sum(other.level.abs_diff(ends[0].level), other.aside);
                let level = level.and_then(|level| sum(level, home.aside));
                insert(&mut few, other.facility, level);
            }
        }
        let limit = self.catchment.map(|metres| u64::from(metres) * 10);
        let within = move |near: &Nearby| limit.is_none_or(|limit| u64::from(near.level) <= limit);
        few.into_iter().flatten().filter(within)
    }

    /// The facilities on a segment.
    fn on(&self, segment: u32) -> &[Alongside] {
        let start = self.alongside.partition_point(|on| on.segment < segment);
        let rest = &self.alongside[start..];
        &rest[..rest.partition_point(|on| on.segment == segment)]
    }
}

/// The segment that a place is on, by its position in the network.
fn segment(network: &Network, place: &Place) -> Option<u32> {
    match place.site {
        Site::Segment(segment, _) => network.segment(segment),
        Site::Node(_) => None,
    }
}

/// The sum of two level distances, or `None` if there is no way that long.
fn sum(first: u32, second: u32) -> Option<u32> {
    first.checked_add(second).filter(|&level| level != FAR)
}

/// Puts a facility in its place among the nearest, if it is one of them and there is a way to it. A
/// facility that is there already keeps the lesser of its distances.
fn insert(few: &mut [Option<Nearby>; FEW], facility: u16, level: Option<u32>) {
    let Some(level) = level else {
        return;
    };
    let new = Nearby { level, facility };
    let before = few.iter().flatten().take_while(|&&near| near < new).count();
    if few[..before]
        .iter()
        .flatten()
        .any(|near| near.facility == facility)
    {
        return;
    }
    // Those after it move along by one, over its own place if it has one, or else over the last.
    let after = &mut few[before..];
    let own = after
        .iter()
        .position(|near| near.is_none_or(|near| near.facility == facility));
    let moved = own.map_or(after.len(), |own| own + 1);
    if moved > 0 {
        after[..moved].rotate_right(1);
        after[0] = Some(new);
    }
}

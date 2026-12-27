//! The exact search for the facilities nearest to each home.

use super::network::Network;
use super::place::{Place, Site};
use super::runner::{Runner, share};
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
        let mut lists = vec![[NOTHING; FEW]; network.nodes().len()];
        let mut alongside = Vec::new();
        let mut waiting = Queue::default();
        for (facility, place) in facilities {
            let Some(ends) = network.ends(&place) else {
                continue;
            };
            for end in ends {
                if let Some(level) = sum(end.level, place.aside)
                    && improve(&mut lists[end.node as usize], facility, level)
                {
                    waiting.push(level, (facility, end.node));
                }
            }
            if let Some(segment) = segment(network, &place) {
                alongside.push(Alongside {
                    segment,
                    facility,
                    level: ends[0].level,
                    aside: place.aside,
                });
            }
        }
        alongside.sort_unstable();

        // A node's list has the nearest facilities by the ways found so far. No facility that a
        // node has no room for is among the four of any other by a way through that node.
        while let Some((level, (facility, node))) = waiting.pop() {
            if !lists[node as usize].contains(&key(facility, level)) {
                // Nearer facilities, or a shorter way to this one, have been found since.
                continue;
            }
            for arm in network.arms(node) {
                if let Some(farther) = sum(level, arm.level)
                    && improve(&mut lists[arm.to as usize], facility, farther)
                {
                    waiting.push(farther, (facility, arm.to));
                }
            }
        }
        Self {
            facilities: lists.iter().map(|list| list.map(facility_of)).collect(),
            levels: lists.iter().map(|list| list.map(level_of)).collect(),
            alongside,
            catchment,
        }
    }

    /// Searches for the facilities of several kinds, each given as for [`NearestFew::new`] with its
    /// catchment. The kinds are divided among the threads of `runner`, which makes no difference to
    /// the results.
    #[must_use]
    pub fn of_kinds<F>(
        network: &Network,
        kinds: impl IntoIterator<Item = (F, Option<u32>)>,
        runner: &dyn Runner,
    ) -> Vec<Self>
    where
        F: IntoIterator<Item = (u16, Place)> + Send,
    {
        let kinds: Vec<_> = kinds.into_iter().collect();
        let mut found: Vec<Option<Self>> = kinds.iter().map(|_| None).collect();
        share(
            runner,
            kinds.into_iter().zip(&mut found).collect(),
            |tasks| {
                for ((facilities, catchment), found) in tasks {
                    *found = Some(Self::new(network, facilities, catchment));
                }
            },
        );
        found.into_iter().flatten().collect()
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

/// A facility and the level distance to it as one number, in the order of [`Nearby`].
fn key(facility: u16, level: u32) -> u64 {
    u64::from(level) << 16 | u64::from(facility)
}

fn facility_of(key: u64) -> u16 {
    key as u16
}

fn level_of(key: u64) -> u32 {
    (key >> 16) as u32
}

/// An empty place in the list of a node, which comes after every facility and whose distance is
/// [`FAR`].
const NOTHING: u64 = (FAR as u64) << 16 | u16::MAX as u64;

/// Puts a facility in its place in the list of a node, if it is one of the nearest there and the
/// list doesn't have it as near already. Gives whether it did.
fn improve(list: &mut [u64; FEW], facility: u16, level: u32) -> bool {
    let new = key(facility, level);
    if new >= list[FEW - 1] {
        return false;
    }
    let held = |&key: &u64| key != NOTHING && facility_of(key) == facility;
    let own = list.iter().position(held);
    if own.is_some_and(|own| list[own] <= new) {
        return false;
    }
    // Those after it move along by one, over its own place if it has one, or else over the last.
    let last = own.unwrap_or(FEW - 1);
    let before = list.iter().take_while(|&&key| key < new).count();
    list[before..=last].rotate_right(1);
    list[before] = new;
    true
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

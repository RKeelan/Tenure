//! Reading trips and routes from the travel tables.

use tenure_core::geom::{Point, Rect};
use tenure_core::query::piece_length;

use super::compass::Direction;
use super::level::nearest;
use super::network::{Arm, Network};
use super::place::{End, Place, Site};
use super::tables::Tables;
use super::zones::{Grouping, MOST_FOOT_ZONES, Zones};

/// A network with its travel tables, which estimate the distance between any two places on it.
#[derive(Clone, Debug)]
pub struct TravelTables {
    network: Network,
    tables: Tables,
}

/// How far it is from one place to another. The level distance is the same back, but the length may
/// not be: of two ways that take equally long, each direction may use another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trip {
    /// The level distance, in metres.
    pub level: u64,
    /// The measured length, in metres.
    pub length: u64,
}

impl Trip {
    /// A trip of a level distance and a length in decimetres.
    pub(super) fn rounded((level, length): (u64, u64)) -> Self {
        let metres = |decimetres: u64| nearest(decimetres.into(), 10) as u64;
        Self {
            level: metres(level),
            length: metres(length),
        }
    }
}

/// How a trip is estimated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rule {
    /// Along the segment that both places are on.
    Along,
    /// Between the ends of the places' segments that are first and last on the shortest way, in a
    /// network with a zone for each node.
    Exact(End, End),
    /// By the straight line, between zones that are the same or touch.
    Near(u16, u16),
    /// By the centres of the zones.
    Far(u16, u16),
}

impl TravelTables {
    /// Makes the tables of a foot network on `plane`, with the grouping that the run keeps, if it
    /// has one already.
    #[must_use]
    pub fn new(network: Network, plane: Rect, kept: Option<Grouping>) -> Self {
        Self::with_zones(network, plane, MOST_FOOT_ZONES, kept)
    }

    /// Makes the tables of a network that has at most `most` zones.
    pub(super) fn with_zones(
        network: Network,
        plane: Rect,
        most: usize,
        kept: Option<Grouping>,
    ) -> Self {
        let zones = Zones::new(&network, plane, most, kept);
        let tables = Tables::new(&network, zones);
        Self { network, tables }
    }

    /// The network.
    #[must_use]
    pub fn network(&self) -> &Network {
        &self.network
    }

    /// How its nodes are grouped into zones, for the next tables to keep.
    #[must_use]
    pub fn grouping(&self) -> Grouping {
        self.tables.zones.grouping
    }

    /// The estimate for a trip between two places, or `None` if there is no way.
    #[must_use]
    pub fn trip(&self, from: &Place, to: &Place) -> Option<Trip> {
        self.way(from, to).map(Trip::rounded)
    }

    /// The level distance and the length of a trip, in decimetres.
    pub(super) fn way(&self, from: &Place, to: &Place) -> Option<(u64, u64)> {
        let (a, b) = (self.network.ends(from)?, self.network.ends(to)?);
        let (level, length) = match self.rule(from, to, &a, &b)? {
            Rule::Along => {
                let level = a[0].level.abs_diff(b[0].level);
                (level.into(), a[0].length.abs_diff(b[0].length).into())
            }
            Rule::Exact(a, b) => self.between_ends(&a, &b)?,
            Rule::Near(from_zone, to_zone) => self.near(from, to, &a, &b, [from_zone, to_zone]),
            Rule::Far(from_zone, to_zone) => {
                let (level, length) = self.tables.between(from_zone, to_zone)?;
                let start = self.start(&a, from_zone, to_zone);
                let end = self.start(&b, to_zone, from_zone);
                let sum = 10 * i64::from(level) + start.1 + end.1;
                let sum = u64::try_from(sum).unwrap_or(0).max(self.least(from, to));
                (sum, in_proportion(sum, length.into(), level.into()))
            }
        };
        let aside = u64::from(from.aside) + u64::from(to.aside);
        Some((level + aside, length + aside))
    }

    /// The segments of the way from one place to another, up to the first node in the zone of the
    /// other, or `None` if there is no way. The segments that the places are on are left out.
    #[must_use]
    pub fn route(&self, from: &Place, to: &Place) -> Option<Route<'_>> {
        let (a, b) = (self.network.ends(from)?, self.network.ends(to)?);
        let zone_of = |end: &End| self.tables.zones.of(end.node);
        let last = match to.site {
            Site::Segment(segment, _) => self.network.segment(segment),
            Site::Node(_) => None,
        };
        let (mut node, goal) = match self.rule(from, to, &a, &b)? {
            Rule::Along => {
                return Some(Route {
                    tables: self,
                    node: a[0].node,
                    goal: None,
                    last: None,
                });
            }
            Rule::Exact(a, b) => (a.node, zone_of(&b)?),
            Rule::Near(_, goal) => (nearer(&a).node, goal),
            Rule::Far(zone, goal) => (self.start(&a, zone, goal).0, goal),
        };
        // A way that sets off along the segment that the place is on starts from its other end, unless
        // it is at its goal already.
        if self.tables.zones.of(node) != Some(goal)
            && let Site::Segment(segment, _) = from.site
            && let Some(next) = self.tables.next(node, goal)
            && self.network.segment(segment) == Some(self.network.arms(node)[next].segment)
        {
            node = self.network.arms(node)[next].to;
        }
        Some(Route {
            tables: self,
            node,
            goal: Some(goal),
            last,
        })
    }

    /// How a trip between two places is estimated, given the ends of their segments, or `None` if
    /// there is no way.
    pub(super) fn rule(
        &self,
        from: &Place,
        to: &Place,
        a: &[End; 2],
        b: &[End; 2],
    ) -> Option<Rule> {
        if let (Site::Segment(from, _), Site::Segment(to, _)) = (from.site, to.site)
            && from == to
        {
            return Some(Rule::Along);
        }
        let zones = &self.tables.zones;
        if zones.grouping == Grouping::Nodes {
            let pairs = a.iter().flat_map(|a| b.iter().map(move |b| (a, b)));
            let ways = pairs.filter_map(|(a, b)| Some((self.between_ends(a, b)?.0, a, b)));
            // The first among equals.
            let (_, a, b) = ways.min_by_key(|&(level, ..)| level)?;
            return Some(Rule::Exact(*a, *b));
        }
        let (from, to) = (zones.of(nearer(a).node)?, zones.of(nearer(b).node)?);
        if zones.near_position(from, to).is_some() {
            return Some(Rule::Near(from, to));
        }
        let joined = self.tables.between(from, to).is_some();
        joined.then_some(Rule::Far(from, to))
    }

    /// The level distance and measured length of the way between two places by an end of each one's
    /// segment, in a network with a zone for each node.
    fn between_ends(&self, a: &End, b: &End) -> Option<(u64, u64)> {
        let zones = &self.tables.zones;
        let (level, length) = self.tables.between(zones.of(a.node)?, zones.of(b.node)?)?;
        let sum =
            |a: u32, between: u16, b: u32| u64::from(a) + 10 * u64::from(between) + u64::from(b);
        Some((
            sum(a.level, level, b.level),
            sum(a.length, length, b.length),
        ))
    }

    /// The node at which a trip from a place in `zone` to one in `other` starts, and how much farther
    /// the trip is than from the zone's centre, if the zones don't touch.
    fn start(&self, ends: &[End; 2], zone: u16, other: u16) -> (u32, i64) {
        let direction = Direction::new(self.centre(zone), self.centre(other));
        let inside = ends
            .iter()
            .filter(|end| self.tables.zones.of(end.node) == Some(zone));
        let ways = inside.map(|end| {
            let corrections = direction.points.map(|point| {
                let metres = self.tables.correction(end.node, point)?;
                Some(10 * i128::from(metres))
            });
            // The other zone is itself one of those at the nearer point.
            let correction = match corrections {
                [Some(first), Some(second)] => direction.blend([first, second]),
                [first, second] => first.or(second).expect("one of the points has zones"),
            };
            (end.node, i64::from(end.level) + correction as i64)
        });
        ways.min_by_key(|&(_, way)| way)
            .expect("a place's zone is that of one of its ends")
    }

    /// The level distance and the length of a trip between zones that are the same or touch: the
    /// straight line, multiplied by the detours of the zones along the two lines of the compass that
    /// it lies between. The level distance is kept within the limits that the distances to the
    /// centres nearby give, and the length changes in proportion.
    fn near(
        &self,
        from: &Place,
        to: &Place,
        a: &[End; 2],
        b: &[End; 2],
        zones: [u16; 2],
    ) -> (u64, u64) {
        let straight = piece_length(from.at, to.at);
        let direction = Direction::new(from.at, to.at);
        let ways = direction.lines().map(|line| {
            let detour = self.tables.detour(zones, line);
            [detour.level, detour.length].map(|sum| in_proportion(straight, sum, detour.straight))
        });
        let [level, length] = [0, 1].map(|kind| {
            let ways = [ways[0][kind], ways[1][kind]];
            direction.blend(ways.map(i128::from)) as u64
        });

        let mut least = self.least(from, to);
        let mut most = u64::MAX;
        let zones = &self.tables.zones;
        for zone in a.iter().filter_map(|end| zones.of(end.node)) {
            for &centre in &zones.near[usize::from(zone)] {
                let (Some(a), Some(b)) = (self.reach(a, centre), self.reach(b, centre)) else {
                    continue;
                };
                most = most.min(a.0 + b.0);
                if a.1 && b.1 {
                    least = least.max(a.0.abs_diff(b.0));
                }
            }
        }
        let limited = level.max(least).min(most);
        (limited, in_proportion(limited, length, level))
    }

    /// The level distance from a place to the centre of a zone, by the ends of its segment from
    /// which it is known, and whether that is both.
    fn reach(&self, ends: &[End; 2], centre: u16) -> Option<(u64, bool)> {
        let ways = ends.map(|end| {
            let near = self.tables.near(end.node, centre)?;
            Some(u64::from(end.level) + 10 * u64::from(near))
        });
        let least = ways.iter().flatten().min()?;
        Some((*least, ways.iter().all(Option::is_some)))
    }

    /// The least level distance that a way between two places could have.
    fn least(&self, from: &Place, to: &Place) -> u64 {
        piece_length(from.at, to.at) * u64::from(self.network.least_works()) / 1000
    }

    fn centre(&self, zone: u16) -> Point {
        let node = self.tables.zones.centres[usize::from(zone)];
        self.network.nodes()[node as usize].at
    }
}

/// The nearer end of a place's segment, by level distance, or the segment's start if they are
/// equally near.
fn nearer(ends: &[End; 2]) -> &End {
    if ends[1].level < ends[0].level {
        &ends[1]
    } else {
        &ends[0]
    }
}

/// `amount × part / whole`, rounded to the nearest with halves up, or `amount` if `whole` is 0.
fn in_proportion(amount: u64, part: u64, whole: u64) -> u64 {
    if whole == 0 {
        return amount;
    }
    let product = u128::from(amount) * u128::from(part);
    u64::try_from(nearest(product, whole.into())).unwrap_or(u64::MAX)
}

/// The segments of a way, each with the node that it leads to.
#[derive(Clone, Debug)]
pub struct Route<'a> {
    tables: &'a TravelTables,
    /// The node that it has come to.
    node: u32,
    /// The zone that it goes to, if it leaves the segment that it starts on.
    goal: Option<u16>,
    /// The segment that the destination is on, by its position in the network, if it is on one.
    last: Option<u32>,
}

impl Iterator for Route<'_> {
    type Item = Arm;

    fn next(&mut self) -> Option<Arm> {
        let tables = &self.tables.tables;
        let goal = self.goal?;
        if tables.zones.of(self.node) == Some(goal) {
            return None;
        }
        let next = tables.next(self.node, goal)?;
        let arm = self.tables.network.arms(self.node)[next];
        if self.last == Some(arm.segment) {
            return None;
        }
        self.node = arm.to;
        Some(arm)
    }
}

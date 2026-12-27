//! The networks of a city together, and the trips that goods make on them: on foot, by cart and by
//! boat.

use std::cmp::Reverse;

use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{StreetNode, StreetSegment, Streets};
use tenure_core::plane::Plane;
use tenure_core::ruleset::markets::Mode;
use tenure_core::table::Handle;

use super::level::SegmentState;
use super::levy::{LevyPoint, LevyPoints, join};
use super::network::Network;
use super::place::{Place, Site};
use super::rebuild::rebuild;
use super::runner::{Alone, Runner};
use super::search::Nearest;
use super::tables::Making;
use super::trip::{TravelTables, Trip};
use super::zones::{Grouping, MOST_CARRIAGE_ZONES, MOST_FOOT_ZONES, Zones};

/// How goods go by land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByLand {
    /// Where walkers go, as with a porter.
    Foot,
    /// Only where carts and pack animals can go.
    Cart,
}

impl ByLand {
    /// How a mode of carriage goes on land inside the city, which depends on whether it has
    /// capital.
    #[must_use]
    pub fn of(mode: &Mode) -> Self {
        if mode.capital.is_empty() {
            Self::Foot
        } else {
            Self::Cart
        }
    }
}

/// A trip by boat, with the carriage by land at either end of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoatTrip {
    /// By land from the origin to a landing.
    pub to_landing: Trip,
    /// By boat from that landing to another.
    pub on_water: Trip,
    /// By land from there to the destination.
    pub from_landing: Trip,
}

/// The levy points that goods pass on a trip by boat, in order. One that they pass on several of the
/// ways is only among those of the first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoatLevies<'a> {
    /// By land from the origin to a landing.
    pub to_landing: Vec<&'a LevyPoint>,
    /// By boat from that landing to another.
    pub on_water: Vec<&'a LevyPoint>,
    /// By land from there to the destination.
    pub from_landing: Vec<&'a LevyPoint>,
}

/// How the nodes of each network are grouped into zones, for the networks that the city has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Groupings {
    /// The foot network's.
    pub foot: Option<Grouping>,
    /// The cart network's.
    pub cart: Option<Grouping>,
    /// The water network's.
    pub water: Option<Grouping>,
}

/// The networks of a city with their tables, and the ways between them.
#[derive(Clone, Debug)]
pub struct CityTravel {
    foot: TravelTables,
    cart: Option<Carts>,
    water: Option<Boats>,
    levies: LevyPoints,
}

/// The cart network of a city that has one.
#[derive(Clone, Debug)]
struct Carts {
    tables: TravelTables,
    /// The cart end of each node of the foot network.
    ends: Nearest,
}

/// The water network of a city that has one.
#[derive(Clone, Debug)]
struct Boats {
    tables: TravelTables,
    /// The nodes where goods change between land and water, by their positions in the network, in
    /// order.
    landings: Vec<u32>,
    /// The landing nearest to each node of the foot network.
    on_foot: Nearest,
    /// The landing nearest to each node of the cart network, if there is one.
    by_cart: Option<Nearest>,
}

/// A point of a network that a place is reached from, and the level distance and the length of the
/// way between the two, in decimetres.
#[derive(Clone, Copy)]
struct Access {
    place: Place,
    way: (u64, u64),
    trail: Trail,
}

/// What the way of an [`Access`] goes by, for the levy points on it.
#[derive(Clone, Copy, Default)]
struct Trail {
    /// The node of the foot network from which the way to a cart end is that of the search, and the
    /// segment by which goods come there from the node that their place is at, if they do.
    to_end: Option<(u32, Option<u32>)>,
    /// The node of the network by land from which the way to a landing is that of the search.
    to_landing: Option<u32>,
}

/// How a cart goes between two places.
enum CartWay {
    /// Along the segment that both are on.
    Within,
    /// Along the segment that joins a place at a node to the other, with the segment if both are at
    /// nodes that are not the same.
    Along(Option<u32>),
    /// From one point of the cart network to another.
    Between(Access, Access),
}

/// The networks of a city, before their tables are made.
#[derive(Clone, Debug)]
pub struct CityNetworks {
    foot: Network,
    cart: Option<Network>,
    water: Option<Network>,
    levies: LevyPoints,
    /// The nodes of the water network where goods change between land and water, in order.
    landings: Vec<u32>,
}

impl CityNetworks {
    /// Makes the networks of a city over the ground of `heights`, given the nodes of its gateways,
    /// the state of each segment and its levy points.
    #[must_use]
    pub fn new(
        streets: &Streets,
        heights: &HeightGrid,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
        levies: LevyPoints,
    ) -> Self {
        let foot = Network::foot(streets, heights, &state).with_levies(&levies);
        let cart = Network::cart(streets, heights, gateways, &state);
        let water = Network::water(streets, heights, gateways, &state);
        let nodes = (0..).zip(water.iter().flat_map(Network::nodes));
        let landings = nodes
            .filter(|(_, node)| foot.node(node.handle).is_some() || gateways.contains(&node.handle))
            .map(|(at, _)| at)
            .collect();
        Self {
            foot,
            cart: cart.map(|network| network.with_levies(&levies)),
            water: water.map(|network| network.with_levies(&levies)),
            levies,
            landings,
        }
    }

    /// Makes the tables of a city on `plane`, given the groupings that the run keeps. The searches
    /// are divided among the threads of `runner`, which makes no difference to the tables.
    #[must_use]
    pub fn tables(self, plane: &Plane, kept: Groupings, runner: &dyn Runner) -> CityTravel {
        let Self {
            foot,
            cart,
            water,
            levies,
            landings,
        } = self;
        let making =
            |network, most, kept| Making::new(network, Zones::new(network, plane, most, kept));
        let mut makings = vec![making(&foot, MOST_FOOT_ZONES, kept.foot)];
        // The cart ends, and then the landings on the foot and the cart network.
        let mut ends: Vec<(&Network, Vec<u32>)> = Vec::new();
        if let Some(cart) = &cart {
            makings.push(making(cart, MOST_CARRIAGE_ZONES, kept.cart));
            let nodes = cart.nodes().iter();
            let nodes = nodes.filter_map(|node| foot.node(node.handle));
            ends.push((&foot, nodes.collect()));
        }
        if let Some(water) = &water {
            makings.push(making(water, MOST_CARRIAGE_ZONES, kept.water));
            for land in std::iter::once(&foot).chain(&cart) {
                let nodes = landings.iter().map(|&at| water.nodes()[at as usize]);
                let nodes = nodes.filter_map(|node| land.node(node.handle));
                ends.push((land, nodes.collect()));
            }
        }
        let (tables, nearest) = rebuild(makings, &ends, runner);

        let (mut tables, mut nearest) = (tables.into_iter(), nearest.into_iter());
        let mut made = |network| {
            let tables = tables.next().expect("each network has its tables");
            TravelTables::made(network, tables)
        };
        let mut nearest = || nearest.next().expect("each search has its result");
        let foot = made(foot);
        let cart = cart.map(|network| Carts {
            tables: made(network),
            ends: nearest(),
        });
        let water = water.map(|network| Boats {
            tables: made(network),
            landings,
            on_foot: nearest(),
            by_cart: cart.is_some().then(&mut nearest),
        });
        CityTravel {
            foot,
            cart,
            water,
            levies,
        }
    }

    /// The foot network, which finds the places of buildings and parcels for every network.
    #[must_use]
    pub fn foot(&self) -> &Network {
        &self.foot
    }
}

impl CityTravel {
    /// Makes the networks and tables of a city on `plane` over the ground of `heights`, given the
    /// nodes of its gateways, the state of each segment, its levy points, and the groupings that the
    /// run keeps.
    ///
    /// The city may have a cart network or a water network on one day and not on another, as
    /// segments open and close.
    ///
    /// It is all done on the thread that calls this. [`CityNetworks`] can divide the searches among
    /// several.
    #[must_use]
    pub fn new(
        streets: &Streets,
        heights: &HeightGrid,
        plane: &Plane,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
        levies: LevyPoints,
        kept: Groupings,
    ) -> Self {
        let networks = CityNetworks::new(streets, heights, gateways, state, levies);
        networks.tables(plane, kept, &Alone)
    }

    /// The foot network, which also finds the places of buildings and parcels for every network.
    #[must_use]
    pub fn foot(&self) -> &TravelTables {
        &self.foot
    }

    /// How the nodes of each network are grouped into zones, for the next tables to keep.
    #[must_use]
    pub fn groupings(&self) -> Groupings {
        Groupings {
            foot: Some(self.foot.grouping()),
            cart: self.cart.as_ref().map(|cart| cart.tables.grouping()),
            water: self.water.as_ref().map(|water| water.tables.grouping()),
        }
    }

    /// The estimate for a trip by land between two places of the foot network, or `None` if there
    /// is no way. For a cart it includes the way to a cart end of a place that carts don't reach, by
    /// the pair of cart ends that makes the trip shortest, unless it is shorter to go along the
    /// segment that joins the two places.
    #[must_use]
    pub fn by_land(&self, by: ByLand, from: &Place, to: &Place) -> Option<Trip> {
        let Some(cart) = self.cart_network(by) else {
            return self.foot.trip(from, to);
        };
        let (way, _) = self.cart_way(cart, from, to)?;
        Some(Trip::rounded(way))
    }

    /// The levy points that goods pass on the way that [`by_land`](Self::by_land) measures, in
    /// order, or `None` if there is no way. Whether they owe the levies there is for the reader to
    /// say. Each point is there once. The point of a work on a segment that either place is on is
    /// left out.
    #[must_use]
    pub fn levies_by_land(&self, by: ByLand, from: &Place, to: &Place) -> Option<Vec<&LevyPoint>> {
        let Some(cart) = self.cart_network(by) else {
            return Some(self.named(&self.foot.levies(from, to)?, from, to));
        };
        let mut passed = Vec::new();
        match self.cart_way(cart, from, to)?.1 {
            CartWay::Within => {}
            CartWay::Along(segment) => {
                let foot = self.foot.network();
                join(&mut passed, at_place(foot, from));
                let points = segment.map(|segment| foot.tolls().on_segment(segment));
                join(&mut passed, points.into_iter().flatten());
                join(&mut passed, at_place(foot, to));
            }
            CartWay::Between(start, end) => {
                let out = self.access_levies(from, &start, None);
                join(&mut passed, out);
                let between = cart.tables.levies(&start.place, &end.place)?;
                join(&mut passed, between);
                let back = self.access_levies(to, &end, None);
                join(&mut passed, back.into_iter().rev());
            }
        }
        Some(self.named(&passed, from, to))
    }

    /// The way of a cart between two places: its level distance and its length in decimetres, and
    /// what it goes by.
    fn cart_way(&self, cart: &Carts, from: &Place, to: &Place) -> Option<((u64, u64), CartWay)> {
        if cart.tables.network().segments().is_empty() {
            return None;
        }
        if let (Site::Segment(a, _), Site::Segment(b, _)) = (from.site, to.site)
            && a == b
        {
            return Some((self.foot.way(from, to)?, CartWay::Within));
        }
        let foot = self.foot.network();
        let mut best = if cart.reaches(from) && cart.reaches(to) {
            None
        } else {
            let along = along(foot, from, to).or_else(|| along(foot, to, from));
            along.map(|(way, segment)| (way, CartWay::Along(segment)))
        };
        let ends = cart.access(foot, to);
        for start in cart.access(foot, from) {
            for end in &ends {
                let Some(between) = cart.tables.way(&start.place, &end.place) else {
                    continue;
                };
                let way = sum(sum(start.way, between), end.way);
                // The first among equals, which are in the order of the cart ends.
                if best.as_ref().is_none_or(|(best, _)| way.0 < best.0) {
                    best = Some((way, CartWay::Between(start, *end)));
                }
            }
        }
        best
    }

    /// The estimate for a trip by boat between two places, whose goods go `by` land to a landing
    /// and from another. It is `None` if there is no way, or both places use the same landing.
    #[must_use]
    pub fn by_boat(&self, by: ByLand, from: &Place, to: &Place) -> Option<BoatTrip> {
        let water = self.water.as_ref()?;
        let (from, to) = self.landings(water, by, from, to)?;
        Some(BoatTrip {
            to_landing: Trip::rounded(from.way),
            on_water: water.tables.trip(&from.place, &to.place)?,
            from_landing: Trip::rounded(to.way),
        })
    }

    /// The levy points that goods pass on the ways that [`by_boat`](Self::by_boat) measures, or
    /// `None` if there is no way. As by land, the point of a work on a segment that either place is
    /// on is left out.
    #[must_use]
    pub fn levies_by_boat(&self, by: ByLand, from: &Place, to: &Place) -> Option<BoatLevies<'_>> {
        let water = self.water.as_ref()?;
        let (start, end) = self.landings(water, by, from, to)?;
        let by_cart = self.cart_network(by).and(water.by_cart.as_ref());
        let landings = Some(by_cart.unwrap_or(&water.on_foot));
        let on_water = water.tables.levies(&start.place, &end.place)?;
        let mut passed = self.access_levies(from, &start, landings);
        let landed = passed.len();
        join(&mut passed, on_water);
        let left = passed.len();
        let back = self.access_levies(to, &end, landings);
        join(&mut passed, back.into_iter().rev());
        Some(BoatLevies {
            to_landing: self.named(&passed[..landed], from, to),
            on_water: self.named(&passed[landed..left], from, to),
            from_landing: self.named(&passed[left..], from, to),
        })
    }

    /// The landings that two places use, unless it is the same one.
    fn landings(
        &self,
        water: &Boats,
        by: ByLand,
        from: &Place,
        to: &Place,
    ) -> Option<(Access, Access)> {
        let (from, to) = (self.landing(water, by, from)?, self.landing(water, by, to)?);
        (from.place.site != to.place.site).then_some((from, to))
    }

    /// The points of `passed`, but for those of works on the segments that two places are on.
    fn named(&self, passed: &[u32], from: &Place, to: &Place) -> Vec<&LevyPoint> {
        let own = |point: &LevyPoint| match *point {
            LevyPoint::Work { segment, .. } => [from, to]
                .iter()
                .any(|place| matches!(place.site, Site::Segment(own, _) if own == segment)),
            LevyPoint::Gate { .. } | LevyPoint::Leg { .. } => false,
        };
        let points = passed.iter().map(|&number| self.levies.point(number));
        points.filter(|point| !own(point)).collect()
    }

    /// The levy points on the way out from a place to a point that it is reached from, given the
    /// ways to the landings if that is one.
    fn access_levies(&self, place: &Place, to: &Access, landings: Option<&Nearest>) -> Vec<u32> {
        let mut passed = Vec::new();
        if let Some((node, segment)) = to.trail.to_end
            && let Some(cart) = &self.cart
        {
            let foot = self.foot.network();
            if let Some(segment) = segment {
                join(&mut passed, at_place(foot, place));
                let points = foot.tolls().on_segment(segment);
                join(&mut passed, points);
            }
            join(&mut passed, cart.ends.levies(node));
        }
        if let (Some(node), Some(landings)) = (to.trail.to_landing, landings) {
            join(&mut passed, landings.levies(node));
        }
        passed
    }

    /// The cart network, if goods that go `by` land use it.
    fn cart_network(&self, by: ByLand) -> Option<&Carts> {
        self.cart.as_ref().filter(|_| by == ByLand::Cart)
    }

    /// The landing of a place.
    fn landing(&self, water: &Boats, by: ByLand, from: &Place) -> Option<Access> {
        if let Site::Node(node) = from.site
            && let Some(node) = water.tables.network().node(node)
            && water.landings.binary_search(&node).is_ok()
        {
            return Some(Access {
                place: *from,
                way: (0, 0),
                trail: Trail::default(),
            });
        }
        let foot = self.foot.network();
        let (Some(cart), Some(landings)) = (self.cart_network(by), &water.by_cart) else {
            let (level, node, length, by) = nearest(foot, &water.on_foot, from)?;
            let trail = Trail {
                to_landing: Some(by),
                ..Trail::default()
            };
            return at_node(foot, node, (level, length), trail);
        };
        let network = cart.tables.network();
        let ways = cart.access(foot, from).into_iter().filter_map(|start| {
            let (level, node, length, by) = nearest(network, landings, &start.place)?;
            let way = sum(start.way, (level, length));
            let trail = Trail {
                to_landing: Some(by),
                ..start.trail
            };
            Some((way.0, node, way.1, trail))
        });
        // The first among equals, which are in the order of the cart ends.
        let nearest = ways.min_by_key(|&(level, node, length, _)| (level, node, length));
        let (level, node, length, trail) = nearest?;
        at_node(network, node, (level, length), trail)
    }
}

impl Carts {
    /// Whether a place is on the cart network.
    fn reaches(&self, place: &Place) -> bool {
        self.tables.network().ends(place).is_some()
    }

    /// Where a cart may come to for a place of the foot network: the place itself, or the cart end
    /// of each node beside it, in identifier order.
    fn access(&self, foot: &Network, place: &Place) -> Vec<Access> {
        if self.reaches(place) {
            return vec![Access {
                place: *place,
                way: (0, 0),
                trail: Trail::default(),
            }];
        }
        let ways = beside(foot, place).into_iter();
        let ways = ways.filter_map(|(node, way, segment)| {
            let end = self.ends.get(node)?;
            let whole = sum(way, (end.level.into(), end.length.into()));
            Some((end.node, whole, Reverse(way), (node, segment)))
        });
        let mut ways: Vec<_> = ways.collect();
        // The nearest way to each cart end, and among equals the one that sets off by the
        // farther node. The other goes back past the place.
        ways.sort_unstable();
        ways.dedup_by_key(|&mut (end, ..)| end);
        ways.into_iter()
            .filter_map(|(end, way, _, by)| {
                let trail = Trail {
                    to_end: Some(by),
                    ..Trail::default()
                };
                at_node(foot, end, way, trail)
            })
            .collect()
    }
}

/// The one of the nodes of `ends` that is nearest to a place, the first in identifier order among
/// equals: the level distance, the node, the length, and the node at the end of the place's segment
/// that the way goes by, which among equals is the farther, since the way by the other goes back past
/// the place. The way includes the line to a place that no street serves.
fn nearest(network: &Network, ends: &Nearest, place: &Place) -> Option<(u64, u32, u64, u32)> {
    let aside = u64::from(place.aside);
    let ways = network.ends(place)?.into_iter().filter_map(|end| {
        let reach = ends.get(end.node)?;
        let level = u64::from(end.level) + u64::from(reach.level);
        let length = u64::from(end.length) + u64::from(reach.length);
        let way = (level + aside, reach.node, length + aside);
        Some((way, Reverse(end.level), end.node))
    });
    let ((level, node, length), _, by) = ways.min()?;
    Some((level, node, length, by))
}

/// A node of `network` that is reached by `way`.
fn at_node(network: &Network, node: u32, way: (u64, u64), trail: Trail) -> Option<Access> {
    let place = network.node_place(network.nodes()[node as usize].handle)?;
    Some(Access { place, way, trail })
}

/// A node beside a place, the way along the segment to it, and the segment if the place is at the
/// node at its other end.
type Beside = (u32, (u64, u64), Option<u32>);

/// The nodes that a place is at or that one segment joins it to. The ways include the line to a
/// place that no street serves.
fn beside(foot: &Network, place: &Place) -> Vec<Beside> {
    let Some(ends) = foot.ends(place) else {
        return Vec::new();
    };
    let aside = u64::from(place.aside);
    let way = |level: u32, length: u32| (u64::from(level) + aside, u64::from(length) + aside);
    let mut ways = ends
        .map(|end| (end.node, way(end.level, end.length), None))
        .to_vec();
    if let Site::Node(_) = place.site {
        let arms = foot.arms(ends[0].node).iter();
        ways.extend(arms.map(|arm| (arm.to, way(arm.level, arm.length), Some(arm.segment))));
    }
    ways
}

/// The way from a place to one at a node, if that is a node beside it, and the segment if the place
/// is at the node at its other end.
fn along(foot: &Network, from: &Place, to: &Place) -> Option<((u64, u64), Option<u32>)> {
    let Site::Node(node) = to.site else {
        return None;
    };
    let node = foot.node(node)?;
    let ways = beside(foot, from).into_iter();
    let ways = ways.filter(|&(at, ..)| at == node);
    let (way, segment) = ways.map(|(_, way, segment)| (way, segment)).min()?;
    let aside = u64::from(to.aside);
    Some((sum(way, (aside, aside)), segment))
}

/// The levy point of the gate's node that a place is at, if it is at one.
fn at_place(foot: &Network, place: &Place) -> Option<u32> {
    let Site::Node(node) = place.site else {
        return None;
    };
    foot.tolls().at_node(foot.node(node)?)
}

fn sum(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    (a.0 + b.0, a.1 + b.1)
}

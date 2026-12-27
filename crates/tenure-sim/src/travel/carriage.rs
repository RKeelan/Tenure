//! The networks of a city together, and the trips that goods make on them: on foot, by cart and by
//! boat.

use tenure_core::geom::Rect;
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{StreetNode, StreetSegment, Streets};
use tenure_core::ruleset::markets::Mode;
use tenure_core::table::Handle;

use super::level::SegmentState;
use super::network::Network;
use super::place::{Place, Site};
use super::search::Nearest;
use super::trip::{TravelTables, Trip};
use super::zones::{Grouping, MOST_CARRIAGE_ZONES};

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
struct Access {
    place: Place,
    way: (u64, u64),
}

impl CityTravel {
    /// Makes the networks and tables of a city on `plane` over the ground of `heights`, given the
    /// nodes of its gateways, the state of each segment, and the groupings that the run keeps.
    ///
    /// The city may have a cart network or a water network on one day and not on another, as
    /// segments open and close.
    #[must_use]
    pub fn new(
        streets: &Streets,
        heights: &HeightGrid,
        plane: Rect,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
        kept: Groupings,
    ) -> Self {
        let tables =
            |network, kept| TravelTables::with_zones(network, plane, MOST_CARRIAGE_ZONES, kept);
        let foot = TravelTables::new(Network::foot(streets, heights, &state), plane, kept.foot);
        let cart = Network::cart(streets, heights, gateways, &state)
            .map(|network| Carts::new(tables(network, kept.cart), foot.network()));
        let water = Network::water(streets, heights, gateways, &state).map(|network| {
            let cart = cart.as_ref().map(|cart| cart.tables.network());
            Boats::new(tables(network, kept.water), foot.network(), cart, gateways)
        });
        Self { foot, cart, water }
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
        if cart.tables.network().segments().is_empty() {
            return None;
        }
        if let (Site::Segment(a, _), Site::Segment(b, _)) = (from.site, to.site)
            && a == b
        {
            return self.foot.trip(from, to);
        }
        let foot = self.foot.network();
        let mut best = if cart.reaches(from) && cart.reaches(to) {
            None
        } else {
            along(foot, from, to).or_else(|| along(foot, to, from))
        };
        let ends = cart.access(foot, to);
        for start in cart.access(foot, from) {
            for end in &ends {
                let Some(between) = cart.tables.way(&start.place, &end.place) else {
                    continue;
                };
                let way = sum(sum(start.way, between), end.way);
                // The first among equals, which are in the order of the cart ends.
                if best.is_none_or(|best| way.0 < best.0) {
                    best = Some(way);
                }
            }
        }
        best.map(Trip::rounded)
    }

    /// The estimate for a trip by boat between two places, whose goods go `by` land to a landing
    /// and from another. It is `None` if there is no way, or both places use the same landing.
    #[must_use]
    pub fn by_boat(&self, by: ByLand, from: &Place, to: &Place) -> Option<BoatTrip> {
        let water = self.water.as_ref()?;
        let (from, to) = (self.landing(water, by, from)?, self.landing(water, by, to)?);
        if from.place.site == to.place.site {
            return None;
        }
        Some(BoatTrip {
            to_landing: Trip::rounded(from.way),
            on_water: water.tables.trip(&from.place, &to.place)?,
            from_landing: Trip::rounded(to.way),
        })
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
            });
        }
        let foot = self.foot.network();
        let (Some(cart), Some(landings)) = (self.cart_network(by), &water.by_cart) else {
            return at_node(foot, nearest(foot, &water.on_foot, from)?);
        };
        let network = cart.tables.network();
        let ways = cart.access(foot, from).into_iter().filter_map(|start| {
            let (level, node, length) = nearest(network, landings, &start.place)?;
            Some((start.way.0 + level, node, start.way.1 + length))
        });
        at_node(network, ways.min()?)
    }
}

impl Carts {
    fn new(tables: TravelTables, foot: &Network) -> Self {
        let nodes = tables.network().nodes().iter();
        let ends: Vec<u32> = nodes.filter_map(|node| foot.node(node.handle)).collect();
        Self {
            ends: Nearest::new(foot, &ends),
            tables,
        }
    }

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
            }];
        }
        let ways = beside(foot, place).into_iter().filter_map(|(node, way)| {
            let end = self.ends.get(node)?;
            let level = way.0 + u64::from(end.level);
            Some((end.node, level, way.1 + u64::from(end.length)))
        });
        let mut ways: Vec<(u32, u64, u64)> = ways.collect();
        // The nearest way to each cart end.
        ways.sort_unstable();
        ways.dedup_by_key(|&mut (node, ..)| node);
        ways.into_iter()
            .filter_map(|(node, level, length)| at_node(foot, (level, node, length)))
            .collect()
    }
}

impl Boats {
    fn new(
        tables: TravelTables,
        foot: &Network,
        cart: Option<&Network>,
        gateways: &[Handle<StreetNode>],
    ) -> Self {
        let network = tables.network();
        let landings: Vec<u32> = (0..)
            .zip(network.nodes())
            .filter(|(_, node)| foot.node(node.handle).is_some() || gateways.contains(&node.handle))
            .map(|(at, _)| at)
            .collect();
        let on = |land: &Network| {
            let handles = landings
                .iter()
                .map(|&at| network.nodes()[at as usize].handle);
            let starts: Vec<u32> = handles.filter_map(|handle| land.node(handle)).collect();
            Nearest::new(land, &starts)
        };
        Self {
            on_foot: on(foot),
            by_cart: cart.map(on),
            landings,
            tables,
        }
    }
}

/// The one of the nodes of `ends` that is nearest to a place, the first in identifier order among
/// equals, between the level distance and the length of the way there. The way includes the line to
/// a place that no street serves.
fn nearest(network: &Network, ends: &Nearest, place: &Place) -> Option<(u64, u32, u64)> {
    let aside = u64::from(place.aside);
    let ways = network.ends(place)?.into_iter().filter_map(|end| {
        let reach = ends.get(end.node)?;
        let level = u64::from(end.level) + u64::from(reach.level);
        let length = u64::from(end.length) + u64::from(reach.length);
        Some((level + aside, reach.node, length + aside))
    });
    ways.min()
}

/// A node of `network`, by its position between the level distance and the length of the way there.
fn at_node(network: &Network, (level, node, length): (u64, u32, u64)) -> Option<Access> {
    let handle = network.nodes()[node as usize].handle;
    Some(Access {
        place: network.node_place(handle)?,
        way: (level, length),
    })
}

/// The nodes that a place is at or that one segment joins it to, with the way along the segment to
/// each. The way includes the line to a place that no street serves.
fn beside(foot: &Network, place: &Place) -> Vec<(u32, (u64, u64))> {
    let Some(ends) = foot.ends(place) else {
        return Vec::new();
    };
    let mut ways = ends.map(|end| (end.node, end.level, end.length)).to_vec();
    if let Site::Node(_) = place.site {
        let arms = foot.arms(ends[0].node).iter();
        ways.extend(arms.map(|arm| (arm.to, arm.level, arm.length)));
    }
    let aside = u64::from(place.aside);
    ways.into_iter()
        .map(|(node, level, length)| {
            let way = (u64::from(level) + aside, u64::from(length) + aside);
            (node, way)
        })
        .collect()
}

/// The way from a place to one at a node, if that is a node beside it.
fn along(foot: &Network, from: &Place, to: &Place) -> Option<(u64, u64)> {
    let Site::Node(node) = to.site else {
        return None;
    };
    let node = foot.node(node)?;
    let ways = beside(foot, from).into_iter();
    let way = ways.filter(|way| way.0 == node).map(|way| way.1).min()?;
    let aside = u64::from(to.aside);
    Some((way.0 + aside, way.1 + aside))
}

fn sum(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    (a.0 + b.0, a.1 + b.1)
}

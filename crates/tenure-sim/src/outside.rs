//! The ways from the outside markets to the gateways of the city, as "Filling a run" in
//! `docs/specs/run-state.md` specifies.
//!
//! The document has the gateways and the ruleset has the outside markets, but neither says which
//! market lies behind which gateway, or how far away it is. Whoever starts a run does.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use tenure_core::document::Id;
use tenure_core::layers::region::{Gateway, Gateways};
use tenure_core::table::Handle;

mod saved;

/// The way from an outside market to a gateway of the city.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsideRoute {
    /// The gateway.
    pub gateway: Handle<Gateway>,
    /// The outside market, as its position among those that the ruleset declares.
    pub market: u8,
    /// The kind of leg that the way is from the market to the gateway, as its position among those
    /// that the ruleset declares.
    pub inward: u8,
    /// The kind of leg that it is from the gateway to the market.
    pub outward: u8,
    /// The length of the way, in metres.
    pub metres: NonZeroU32,
}

/// The ways from the outside markets to the gateways of a city, at most one for each gateway and
/// market.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutsideRoutes {
    /// The ways by the identifier of the gateway and the market, so that their order does not
    /// depend on the order in which they are added.
    routes: BTreeMap<(Id, u8), OutsideRoute>,
}

impl OutsideRoutes {
    /// Adds `route`, whose gateway is one of `gateways`, and returns whether it was added. It is
    /// not if the market has a way to the gateway already.
    ///
    /// # Panics
    ///
    /// If `gateways` does not have the gateway.
    pub fn add(&mut self, gateways: &Gateways, route: OutsideRoute) -> bool {
        let gateway = gateways.id(route.gateway);
        let gateway = gateway.expect("the gateway of a way is one of the city's");
        let key = (gateway.clone(), route.market);
        if self.routes.contains_key(&key) {
            return false;
        }
        self.routes.insert(key, route);
        true
    }

    /// The ways, in the order of the identifiers of their gateways and then of the ruleset's
    /// outside markets.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &OutsideRoute> {
        self.routes.values()
    }
}

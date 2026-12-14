//! Consignments (mechanism M24): the standing orders by which a kind of actor moves its own goods,
//! from where they are collected to its stores, between its stores, or to an outside market to be
//! sold for it, in quantities the order sets and not the price. The stores, depots and routes
//! they use are places of the city document.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::gateway::{TradeContext, check_mark};
use super::{Attachment, MarketsSection, StoreKind, check_share};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{at_least_one, positive_quantity};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::switch::{SwitchCondition, check_when};

/// A consignment (M24): a standing order by which the actors of a kind move a good of one of their
/// funds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Consignment {
    /// The consignment's identifier.
    pub id: Id,
    /// The switch values under which the order stands; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of actor (M35) whose order it is.
    pub actor_kind: Id,
    /// The kind of fund (M37) of the actor whose goods it moves.
    pub fund: Id,
    /// The good, which is neither a flow good nor the money good.
    pub good: Id,
    /// Where the goods are taken from.
    pub origin: Origin,
    /// Where they are taken to.
    pub destination: Destination,
    /// How much is sent.
    pub quantity: ConsignedQuantity,
    /// The mark (M1) whose days are the season in which the trips are made. Absent, any day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The number of trips in a year, at least 1, spread over the season.
    pub trips: Number<u32>,
    /// Who carries the goods.
    pub carrier: Carrier,
    /// The depots on the way, each kind given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depots: Vec<Depot>,
    /// For an outside market, the agent's commission, as a share of the proceeds in thousandths
    /// from 1 to 1000. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commission: Option<Number<u32>>,
    /// For an outside market, the kind of fund (M37) of the actor to which the proceeds are paid.
    /// Absent, the fund whose goods were sold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proceeds: Option<Id>,
}

impl Declared for Consignment {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where a consignment takes goods from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Origin {
    /// The actor's stores of a kind (M20).
    Store {
        /// The kind of store.
        store_kind: Id,
    },
    /// The collection point of a levy (M42).
    Collection {
        /// The levy.
        levy: Id,
    },
    /// The actor's depots of a kind of store attached to depots.
    Depot {
        /// The kind of store.
        store_kind: Id,
    },
    /// Gateways of a kind (M23), where the actor's goods arrive from outside.
    Gateway {
        /// The kind of gateway.
        gateway_kind: Id,
    },
}

/// Where a consignment takes goods to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Destination {
    /// The actor's stores of a kind (M20).
    Store {
        /// The kind of store.
        store_kind: Id,
    },
    /// An outside market (M23), where the goods are sold for the actor.
    OutsideMarket {
        /// The outside market.
        outside_market: Id,
    },
}

/// How much a consignment sends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ConsignedQuantity {
    /// A quota for the year.
    Quota {
        /// The quota, at least 1, in thousandths of the good's unit or in items.
        quantity: Number<Quantity>,
    },
    /// A share of what the origin receives.
    Share {
        /// The share, in thousandths from 1 to 1000.
        share: Number<u32>,
    },
    /// Whatever the origin holds above a reserve.
    AboveReserve {
        /// The reserve, at least 0, in thousandths of the good's unit or in items.
        reserve: Number<Quantity>,
    },
}

/// Who carries a consignment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Carrier {
    /// The actor's own fleet: its capital in a carriage mode (M21), crewed from its institutional
    /// households (M34) of a kind, to whom it pays wages and rations.
    Fleet {
        /// The carriage mode.
        mode: Id,
        /// The kind of institutional household its crews come from.
        crews: Id,
    },
    /// Carriers hired at the tariff of a carriage mode (M21).
    Hired {
        /// The carriage mode.
        mode: Id,
    },
    /// Carriage owed to the actor under a labour obligation (M33).
    Owed {
        /// The labour obligation.
        obligation: Id,
    },
    /// The payers of the levy at whose collection point the goods are taken, as part of what they
    /// owe (M7), up to a distance.
    Payer {
        /// The distance in metres up to which they carry, at least 1.
        distance: Number<u32>,
    },
}

/// A depot on the way of a consignment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Depot {
    /// The kind of store (M20), attached to depots, of the depots.
    pub store_kind: Id,
    /// The stock that each depot keeps of the good. Absent, it keeps none and only passes the
    /// goods on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// How a depot makes up a shortfall of its target by buying locally. Absent, it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase: Option<DepotPurchase>,
}

/// The stock that a depot keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// The switch values under which it is kept; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The stock, at least 1, in thousandths of the good's unit or in items.
    pub quantity: Number<Quantity>,
}

/// How a depot buys locally to make up a shortfall of its target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DepotPurchase {
    /// The switch values under which it buys; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of fund (M37) of the actor from which it buys.
    pub fund: Id,
}

impl MarketsSection {
    /// The declared consignment `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No consignment is declared with the identifier `id`.
    pub fn consignment(&self, id: &Id, field: &str) -> Result<&Consignment, FieldError> {
        self.consignments
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no consignment `{id}`")))
    }

    /// Checks the consignments.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_consignments(&self, context: &TradeContext<'_>) -> Result<(), FieldError> {
        for consignment in &self.consignments {
            self.check_consignment(consignment, context)
                .map_err(|error| error.within(&format!("consignments[{}]", consignment.id)))?;
        }
        Ok(())
    }

    fn check_consignment(
        &self,
        consignment: &Consignment,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        check_when(consignment.when.as_ref(), context.switches)?;
        let good = &consignment.good;
        if context.goods.good(good, "good")?.is_flow() {
            return Err(FieldError::new(
                "good",
                format!("`{good}` is a flow good, which is never carried"),
            ));
        }
        if Some(good) == context.money_good {
            return Err(FieldError::new(
                "good",
                format!(
                    "`{good}` is the money good, which is held as money at par (M5), not moved \
                     as a stock"
                ),
            ));
        }
        match &consignment.origin {
            Origin::Store { store_kind } => {
                self.store_kind(store_kind, "origin.store_kind")?;
            }
            Origin::Depot { store_kind } => {
                self.depot(store_kind, "origin.store_kind")?;
            }
            Origin::Gateway { gateway_kind } => {
                let gateway = self.gateway_kind(gateway_kind, "origin.gateway_kind")?;
                if gateway
                    .inward
                    .as_ref()
                    .is_some_and(|inward| !inward.contains(good))
                {
                    return Err(FieldError::new(
                        "origin.gateway_kind",
                        format!("`{good}` does not pass inward through gateways of the kind"),
                    ));
                }
            }
            Origin::Collection { .. } => {}
        }
        let sold = match &consignment.destination {
            Destination::Store { store_kind } => {
                self.store_kind(store_kind, "destination.store_kind")?;
                false
            }
            Destination::OutsideMarket { outside_market } => {
                let market = self.outside_market(outside_market, "destination.outside_market")?;
                if !market
                    .goods
                    .iter()
                    .any(|traded| traded.good == *good && traded.buys.is_some())
                {
                    return Err(FieldError::new(
                        "destination.outside_market",
                        format!("the outside market `{outside_market}` does not buy `{good}`"),
                    ));
                }
                if !self.gateways.iter().any(|gateway| {
                    gateway
                        .outward
                        .as_ref()
                        .is_none_or(|outward| outward.contains(good))
                }) {
                    return Err(FieldError::new(
                        "destination.outside_market",
                        format!("no kind of gateway lets `{good}` pass outward"),
                    ));
                }
                true
            }
        };
        match &consignment.quantity {
            ConsignedQuantity::Quota { quantity } => positive_quantity(quantity, "a yearly quota")
                .map_err(|error| error.within("quantity.quantity"))?,
            ConsignedQuantity::Share { share } => {
                check_share(share, "a share of receipts")
                    .map_err(|error| error.within("quantity.share"))?;
            }
            ConsignedQuantity::AboveReserve { reserve } => {
                if reserve.get().0 < 0 {
                    return Err(FieldError::new(
                        "quantity.reserve",
                        format!("a reserve is at least 0, not {}", reserve.get().0),
                    ));
                }
            }
        }
        if let Some(season) = &consignment.season {
            check_mark(season, context.calendar).map_err(|error| error.within("season"))?;
        }
        at_least_one(&consignment.trips, "a number of trips")
            .map_err(|error| error.within("trips"))?;
        if let Carrier::Fleet { mode, .. } | Carrier::Hired { mode } = &consignment.carrier {
            self.carriage_mode(mode, "carrier.mode")?;
            if let Origin::Gateway { gateway_kind } = &consignment.origin
                && !self
                    .gateway_kind(gateway_kind, "origin.gateway_kind")?
                    .modes
                    .contains(mode)
            {
                return Err(FieldError::new(
                    "carrier.mode",
                    format!(
                        "the mode `{mode}` does not reach gateways of the kind `{gateway_kind}`"
                    ),
                ));
            }
        }
        if let Carrier::Payer { distance } = &consignment.carrier {
            if !matches!(consignment.origin, Origin::Collection { .. }) {
                return Err(FieldError::new(
                    "carrier",
                    "only the payers of a levy carry it, so the origin is a levy's collection \
                     point",
                ));
            }
            at_least_one(distance, "a distance in metres")
                .map_err(|error| error.within("carrier.distance"))?;
        }
        for (at, depot) in consignment.depots.iter().enumerate() {
            self.check_depot(consignment, at, depot, context)
                .map_err(|error| error.within(&format!("depots[{at}]")))?;
        }
        if !sold {
            let field = if consignment.commission.is_some() {
                Some("commission")
            } else if consignment.proceeds.is_some() {
                Some("proceeds")
            } else {
                None
            };
            if let Some(field) = field {
                return Err(FieldError::new(
                    field,
                    "only goods sent to an outside market are sold, with proceeds and an agent's \
                     commission",
                ));
            }
        }
        if let Some(commission) = &consignment.commission {
            check_share(commission, "a commission").map_err(|error| error.within("commission"))?;
        }
        Ok(())
    }

    fn check_depot(
        &self,
        consignment: &Consignment,
        at: usize,
        depot: &Depot,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        self.depot(&depot.store_kind, "store_kind")?;
        if consignment.depots[..at]
            .iter()
            .any(|earlier| earlier.store_kind == depot.store_kind)
        {
            return Err(FieldError::new(
                "store_kind",
                format!("`{}` is given twice", depot.store_kind),
            ));
        }
        if let Some(target) = &depot.target {
            check_when(target.when.as_ref(), context.switches)
                .map_err(|error| error.within("target"))?;
            positive_quantity(&target.quantity, "a target stock")
                .map_err(|error| error.within("target.quantity"))?;
        }
        if let Some(purchase) = &depot.purchase {
            if depot.target.is_none() {
                return Err(FieldError::new(
                    "purchase",
                    "a depot buys to make up a shortfall of its target stock, and it has none",
                ));
            }
            check_when(purchase.when.as_ref(), context.switches)
                .map_err(|error| error.within("purchase"))?;
        }
        Ok(())
    }

    /// The declared kind of store `id`, which is attached to depots, or an error in the field
    /// `field`.
    fn depot(&self, id: &Id, field: &str) -> Result<&StoreKind, FieldError> {
        let store = self.store_kind(id, field)?;
        if !store
            .attached
            .iter()
            .any(|attachment| matches!(attachment, Attachment::Depot {}))
        {
            return Err(FieldError::new(
                field,
                format!("the kind of store `{id}` does not lie at depots"),
            ));
        }
        Ok(store)
    }
}

#[cfg(test)]
mod tests;

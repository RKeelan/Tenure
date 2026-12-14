//! Kinds of gateway and outside markets (mechanism M23). A gateway of the city document is of a
//! kind, which gives the modes that reach it, its capacity, the goods open to pass it, the
//! closures and delays laid on them, and the caps on trade with each partner. An outside market
//! is a named place in the outside world with a price for each good it sells or buys, which the
//! scenario binds to gateways with the outside legs between.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{MarketsSection, Mode, check_multiple};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Calendar, Date, DateExpr, DatedDay, Holder, check_unique};
use crate::ruleset::goods::{GoodsSection, at_least_one, positive_quantity};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::{MAX_FACTOR, UnitPrice};
use crate::ruleset::number::Number;
use crate::ruleset::production::ProductionSection;
use crate::ruleset::switch::{SwitchCondition, Switches, at_most, check_when};

/// A kind of gateway (M23): what every gateway of the kind in the city document shares.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GatewayKind {
    /// The kind's identifier.
    pub id: Id,
    /// The modes of carriage (M21) that reach it, at least one, each given once.
    pub modes: Vec<Id>,
    /// What passes it in a day, by season: the first entry whose season holds applies. Only the
    /// last may be without a season. On a day in no entry's season it is closed. Absent, it has
    /// no limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacity: Vec<Capacity>,
    /// The goods open to pass inward, each given once. Absent, every good but a flow good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inward: Option<Vec<Id>>,
    /// The goods open to pass outward, each given once. Absent, every good but a flow good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outward: Option<Vec<Id>>,
    /// The closures of goods under a switch, for every outside market or for one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closures: Vec<Closure>,
    /// The delays laid on arrivals, as a quarantine (M61) is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delays: Vec<Delay>,
    /// The caps on the yearly value of trade with outside markets, each market given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub caps: Vec<TradeCap>,
}

impl Declared for GatewayKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What passes a gateway in a day during a season.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    /// The mark (M1) whose days are the season. Absent, every day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The tonnes of chargeable mass that pass in a day, at least 1.
    pub tonnes: Number<u32>,
}

/// The way goods pass a gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Passage {
    /// Into the city.
    Inward,
    /// Out of the city.
    Outward,
}

/// The closure of goods at a gateway while a switch has some values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Closure {
    /// The switch values under which the goods are closed.
    pub when: SwitchCondition,
    /// The way they are closed. Absent, both ways.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Passage>,
    /// The goods closed, each given once. Absent, every good.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<Id>,
    /// The outside market from or to which they are closed. Absent, every one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_market: Option<Id>,
}

/// A delay laid on arrivals at a gateway.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Delay {
    /// The switch values under which it is laid; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The outside market whose arrivals it is laid on. Absent, every arrival.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_market: Option<Id>,
    /// The days of the delay, at least 1.
    pub days: Number<u32>,
}

/// A cap on the yearly value of trade through a gateway with one outside market.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TradeCap {
    /// The outside market.
    pub outside_market: Id,
    /// The most money its trade comes to in a year, at least 1 base unit.
    pub money: Number<Money>,
}

/// An outside market (M23): a named place in the outside world that sells and buys goods at its
/// own prices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutsideMarket {
    /// The market's identifier.
    pub id: Id,
    /// The weather region (M15) it lies in, whose harvest factor its harvest prices read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Id>,
    /// The goods it sells or buys, at least one, each given once.
    pub goods: Vec<OutsideGood>,
    /// The terms of payment. Absent, the whole price is paid on the day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<PaymentTerms>,
}

impl Declared for OutsideMarket {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What an outside market sells and buys of a good.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutsideGood {
    /// The good, which is not a flow good.
    pub good: Id,
    /// What it sells of the good, to be imported. Absent, it does not sell it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sells: Option<Offer>,
    /// What it buys of the good, to be exported. Absent, it does not buy it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buys: Option<Offer>,
}

/// The price at which an outside market sells or buys a good, and how much.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// The price.
    pub price: OutsidePrice,
    /// The most it sells or takes in a year, at least 1, in thousandths of the good's unit or in
    /// items. Absent, it has no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<Number<Quantity>>,
}

/// How an outside market's price for a good is set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum OutsidePrice {
    /// A price that does not change.
    Fixed {
        /// The price.
        price: UnitPrice,
    },
    /// A table of prices by date: each holds from its date until the next, and the first holds
    /// before its date.
    Dated {
        /// The prices, at least one, in order of date.
        entries: Vec<DatedPrice>,
    },
    /// A multiple of the good's reference price (M18) that rises as the harvest factor (M15) of
    /// the market's region falls, and falls as it rises without reaching nothing. The simulation
    /// holds the price it computes between the smallest positive price and `Price::MAX`.
    Harvest {
        /// The crop group whose harvest factor it reads.
        group: Id,
        /// The multiple of the reference price at a harvest factor of 1000, in thousandths, from
        /// 1 to 1,000,000.
        factor: Number<u32>,
        /// The rise in the price, as a share of that multiple, for each 1000 thousandths by
        /// which the harvest factor falls below 1000, and in proportion for less. Above 1000 the
        /// multiple is divided by one plus the same share of the rise above 1000, so a harvest
        /// factor has no value at which the price reaches nothing. In thousandths, at most
        /// 1,000,000.
        response: Number<u32>,
    },
}

/// A price of an outside market from a date.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DatedPrice {
    /// The first day on which it holds.
    pub from: Date,
    /// The price.
    pub price: UnitPrice,
}

/// The terms on which an outside market is paid and pays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentTerms {
    /// The share of the goods' price paid on the day, in thousandths, from 0 to 999.
    pub share: Number<u32>,
    /// When the rest falls due, as a row of the ledger (M7) with the outside world as creditor
    /// or debtor: the first day of a date expression after the trade.
    pub due: DateExpr,
}

/// What the checks of kinds of gateway, outside markets and consignments read besides the
/// section.
pub(super) struct TradeContext<'a> {
    pub calendar: &'a Calendar,
    pub switches: &'a Switches,
    pub goods: &'a GoodsSection,
    pub money_good: Option<&'a Id>,
    pub production: &'a ProductionSection,
}

impl MarketsSection {
    /// The declared kind of gateway `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No kind of gateway is declared with the identifier `id`.
    pub fn gateway_kind(&self, id: &Id, field: &str) -> Result<&GatewayKind, FieldError> {
        self.gateways
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no kind of gateway `{id}`")))
    }

    /// The declared mode of carriage `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No mode of carriage is declared with the identifier `id`.
    pub fn carriage_mode(&self, id: &Id, field: &str) -> Result<&Mode, FieldError> {
        self.carriage
            .as_ref()
            .and_then(|carriage| carriage.modes.get(id.as_str()))
            .ok_or_else(|| FieldError::new(field, format!("there is no mode of carriage `{id}`")))
    }

    /// The declared outside market `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No outside market is declared with the identifier `id`.
    pub fn outside_market(&self, id: &Id, field: &str) -> Result<&OutsideMarket, FieldError> {
        self.outside_markets
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no outside market `{id}`")))
    }

    /// Whether some outside market sells the good `good`, if `sells`, or buys it, if not.
    pub(super) fn traded_outside(&self, good: &Id, sells: bool) -> bool {
        self.outside_markets.iter().any(|market| {
            market.goods.iter().any(|traded| {
                traded.good == *good
                    && if sells {
                        traded.sells.is_some()
                    } else {
                        traded.buys.is_some()
                    }
            })
        })
    }

    /// Checks the kinds of gateway.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_gateways(&self, context: &TradeContext<'_>) -> Result<(), FieldError> {
        for gateway in &self.gateways {
            self.check_gateway(gateway, context)
                .map_err(|error| error.within(&format!("gateways[{}]", gateway.id)))?;
        }
        Ok(())
    }

    fn check_gateway(
        &self,
        gateway: &GatewayKind,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        if gateway.modes.is_empty() {
            return Err(FieldError::new(
                "modes",
                "no mode of carriage reaches the gateway",
            ));
        }
        check_unique(&gateway.modes, "modes")?;
        for (at, mode) in gateway.modes.iter().enumerate() {
            self.carriage_mode(mode, &format!("modes[{at}]"))?;
        }
        for (at, capacity) in gateway.capacity.iter().enumerate() {
            let field = format!("capacity[{at}]");
            match &capacity.season {
                Some(season) => check_mark(season, context.calendar)
                    .map_err(|error| error.within(&format!("{field}.season")))?,
                None if at + 1 < gateway.capacity.len() => {
                    return Err(FieldError::new(
                        field,
                        "an entry without a season holds on every day, so it can only be the last",
                    ));
                }
                None => {}
            }
            at_least_one(&capacity.tonnes, "a capacity in tonnes")
                .map_err(|error| error.within(&format!("{field}.tonnes")))?;
        }
        if let Some(inward) = &gateway.inward {
            check_goods(inward, context.goods).map_err(|error| error.within("inward"))?;
        }
        if let Some(outward) = &gateway.outward {
            check_goods(outward, context.goods).map_err(|error| error.within("outward"))?;
        }
        for (at, closure) in gateway.closures.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("closures[{at}]"));
            check_when(Some(&closure.when), context.switches).map_err(within)?;
            check_goods(&closure.goods, context.goods)
                .map_err(|error| within(error.within("goods")))?;
            if let Some(market) = &closure.outside_market {
                self.outside_market(market, "outside_market")
                    .map_err(within)?;
            }
        }
        for (at, delay) in gateway.delays.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("delays[{at}]"));
            check_when(delay.when.as_ref(), context.switches).map_err(within)?;
            if let Some(market) = &delay.outside_market {
                self.outside_market(market, "outside_market")
                    .map_err(within)?;
            }
            at_least_one(&delay.days, "a delay in days")
                .map_err(|error| within(error.within("days")))?;
        }
        for (at, cap) in gateway.caps.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("caps[{at}]"));
            self.outside_market(&cap.outside_market, "outside_market")
                .map_err(within)?;
            if gateway.caps[..at]
                .iter()
                .any(|earlier| earlier.outside_market == cap.outside_market)
            {
                return Err(within(FieldError::new(
                    "outside_market",
                    format!("`{}` has an earlier cap", cap.outside_market),
                )));
            }
            if cap.money.get().0 < 1 {
                return Err(within(FieldError::new(
                    "money",
                    "a cap on the value of trade is at least 1 base unit",
                )));
            }
        }
        Ok(())
    }

    /// Checks the outside markets.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule, with its path from the top of the file.
    pub(super) fn check_outside_markets(
        &self,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        for market in &self.outside_markets {
            self.check_outside_market(market, context)
                .map_err(|error| error.within(&format!("outside_markets[{}]", market.id)))?;
        }
        Ok(())
    }

    fn check_outside_market(
        &self,
        market: &OutsideMarket,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        let variation = context.production.harvest_variation.as_ref();
        if let Some(region) = &market.region
            && variation
                .and_then(|variation| variation.regions.get(region.as_str()))
                .is_none()
        {
            return Err(FieldError::new(
                "region",
                format!("there is no weather region `{region}`"),
            ));
        }
        if market.goods.is_empty() {
            return Err(FieldError::new(
                "goods",
                "the market sells and buys no good",
            ));
        }
        for (at, traded) in market.goods.iter().enumerate() {
            let within = |error: FieldError| error.within(&format!("goods[{at}]"));
            let good = context.goods.good(&traded.good, "good").map_err(within)?;
            if good.is_flow() {
                return Err(within(FieldError::new(
                    "good",
                    format!(
                        "`{}` is a flow good, which is never carried through a gateway",
                        good.id
                    ),
                )));
            }
            if market.goods[..at]
                .iter()
                .any(|earlier| earlier.good == traded.good)
            {
                return Err(within(FieldError::new(
                    "good",
                    format!("`{}` is given twice", traded.good),
                )));
            }
            if traded.sells.is_none() && traded.buys.is_none() {
                return Err(within(FieldError::new(
                    "",
                    format!("the market neither sells nor buys `{}`", traded.good),
                )));
            }
            for (key, offer) in [("sells", &traded.sells), ("buys", &traded.buys)] {
                if let Some(offer) = offer {
                    self.check_offer(offer, market, &traded.good, context)
                        .map_err(|error| within(error.within(key)))?;
                }
            }
            if let (Some(sells), Some(buys)) = (&traded.sells, &traded.buys)
                && let (OutsidePrice::Fixed { price: sells }, OutsidePrice::Fixed { price: buys }) =
                    (&sells.price, &buys.price)
                && buys.compare(sells) == std::cmp::Ordering::Greater
            {
                return Err(within(FieldError::new(
                    "buys.price.price",
                    "the market buys the good dearer than it sells it",
                )));
            }
        }
        if let Some(terms) = &market.terms {
            check_terms(terms, context.calendar).map_err(|error| error.within("terms"))?;
        }
        Ok(())
    }

    fn check_offer(
        &self,
        offer: &Offer,
        market: &OutsideMarket,
        good: &Id,
        context: &TradeContext<'_>,
    ) -> Result<(), FieldError> {
        match &offer.price {
            OutsidePrice::Fixed { price } => {
                price.check().map_err(|error| error.within("price.price"))?
            }
            OutsidePrice::Dated { entries } => {
                check_dated(entries, context.calendar).map_err(|error| error.within("price"))?;
            }
            OutsidePrice::Harvest {
                group,
                factor,
                response,
            } => {
                let reference = self.reference(good).ok_or_else(|| {
                    FieldError::new(
                        "price",
                        format!(
                            "`{good}` is the money good, which has no reference price for a \
                             harvest price to multiply"
                        ),
                    )
                })?;
                if market.region.is_none() {
                    return Err(FieldError::new(
                        "price",
                        "a harvest price reads the harvest factor of the market's region, and \
                         the market has none",
                    ));
                }
                if context
                    .production
                    .harvest_variation
                    .as_ref()
                    .and_then(|variation| variation.groups.get(group.as_str()))
                    .is_none()
                {
                    return Err(FieldError::new(
                        "price.group",
                        format!("there is no crop group `{group}`"),
                    ));
                }
                check_multiple(factor, reference).map_err(|error| error.within("price.factor"))?;
                at_most(response, MAX_FACTOR, "a response in thousandths")
                    .map_err(|error| error.within("price.response"))?;
            }
        }
        if let Some(quantity) = &offer.quantity {
            positive_quantity(quantity, "a yearly quantity")
                .map_err(|error| error.within("quantity"))?;
        }
        Ok(())
    }
}

/// Checks that a mark of the calendar is declared.
pub(super) fn check_mark(mark: &Id, calendar: &Calendar) -> Result<(), FieldError> {
    if calendar.marks.get(mark.as_str()).is_none() {
        return Err(FieldError::new("", format!("there is no mark `{mark}`")));
    }
    Ok(())
}

/// Checks a list of goods: each is declared, is not a flow good, and is given once.
fn check_goods(goods: &[Id], declared: &GoodsSection) -> Result<(), FieldError> {
    check_unique(goods, "")?;
    for (at, id) in goods.iter().enumerate() {
        let field = format!("[{at}]");
        if declared.good(id, &field)?.is_flow() {
            return Err(FieldError::new(
                field,
                format!("`{id}` is a flow good, which is never carried through a gateway"),
            ));
        }
    }
    Ok(())
}

/// Checks a table of prices by date: it has an entry, each date is a day of the calendar, all are
/// of the declared year or none is, and they are in order.
fn check_dated(entries: &[DatedPrice], calendar: &Calendar) -> Result<(), FieldError> {
    if entries.is_empty() {
        return Err(FieldError::new("entries", "the table has no price"));
    }
    let mut previous: Option<DatedDay> = None;
    for (at, entry) in entries.iter().enumerate() {
        let field = format!("entries[{at}]");
        let day = calendar
            .check_dated_day(&entry.from)
            .map_err(|error| error.within(&format!("{field}.from")))?;
        if let Some(previous) = previous {
            let declared = |day: DatedDay| matches!(day, DatedDay::Declared { .. });
            if declared(previous) != declared(day) {
                return Err(FieldError::new(
                    format!("{field}.from"),
                    "the dates of a table are all in the declared year or none is",
                ));
            }
            if day <= previous {
                return Err(FieldError::new(
                    format!("{field}.from"),
                    "the date is not after the date before it",
                ));
            }
        }
        previous = Some(day);
        entry
            .price
            .check()
            .map_err(|error| error.within(&format!("{field}.price")))?;
    }
    Ok(())
}

fn check_terms(terms: &PaymentTerms, calendar: &Calendar) -> Result<(), FieldError> {
    if terms.share.get() >= 1000 {
        return Err(FieldError::new(
            "share",
            format!(
                "{} is too large for the share paid on the day, which is at most 999: with the \
                 whole price paid on the day, there are no terms",
                terms.share.get()
            ),
        ));
    }
    if let DateExpr::FromStart { days } = &terms.due
        && days.get() == 0
    {
        return Err(FieldError::new(
            "due.days",
            "the rest falls due after the day of the trade, so a due date counted from it is at \
             least 1 day",
        ));
    }
    calendar
        .check_expr(&terms.due, Holder::Obligation)
        .map_err(|error| error.within("due"))
}

#[cfg(test)]
mod tests;

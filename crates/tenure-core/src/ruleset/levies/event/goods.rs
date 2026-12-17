//! Levies on events of goods (M42): the places and kinds of sale they are charged at, their
//! rates by load and by quantity, and the fields only they have: who must use a facility, and
//! whether a toll is taken again at each station.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{EventLevy, EventPayer, LevyEvent, in_money};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::levies::{Levy, Sections, share};
use crate::ruleset::markets::Passage;
use crate::ruleset::number::Number;
use crate::ruleset::ordered::{check_uncovered, covers, covers_one};
use crate::ruleset::switch::at_most;

/// The point that goods pass, at which a toll is charged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TollPoint {
    /// Any leg of a kind (M22), as a river is tolled along its length.
    Leg {
        /// The kind of leg.
        leg_kind: Id,
    },
    /// A work of a kind (M55) that goods pass, such as a bridge, a gate or a quay; not a building.
    Work {
        /// The kind of work.
        work: Id,
    },
}

/// A kind of sale of goods outside a market.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SaleKind {
    /// By retail, to households.
    Retail,
    /// At auction.
    Auction,
    /// By wholesale, between traders.
    Wholesale,
}

/// A sum for each load of a mode of carriage (M21).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoadRate {
    /// The mode.
    pub mode: Id,
    /// The sum for one unit of it, such as a cart or a boat, at least 1.
    pub amount: Number<i64>,
}

/// A sum for each unit of a good.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuantityRate {
    /// The good.
    pub good: Id,
    /// The sum for each unit of it, each kilogram, litre or item, at least 1.
    pub amount: Number<i64>,
}

/// An entry of a levy's schedule, which sets its rate where each condition it gives holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduleEntry {
    /// The goods it is for, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<Id>,
    /// The way goods cross a gateway that it is for. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Passage>,
    /// The statuses (M25) of the payers it is for, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The rate, in thousandths of the levy's rate, at most 1,000,000.
    pub factor: Number<u32>,
}

/// Who must use a facility, rather than work the recipe themselves or elsewhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FacilityBinding {
    /// Those bound, at least one, each given once.
    pub users: Vec<BoundUser>,
    /// The share of them that comply, in thousandths, from 1 to 1000. Absent, all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compliance: Option<Number<u32>>,
}

/// Those of the jurisdiction bound to use a facility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum BoundUser {
    /// Every household.
    Household {},
    /// Every establishment (M30) of a kind.
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
}

/// A grant of a levy for a term and a work, paid into a restricted fund (M37).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LevyGrant {
    /// The fund of the kind of actor that lays the levy, restricted to a term and a work, whose
    /// term and work are the grant's.
    pub fund: Id,
}

impl LevyEvent {
    /// Whether it is an event of goods.
    pub(super) fn of_goods(&self) -> bool {
        matches!(
            self,
            Self::Passage { .. }
                | Self::MarketEntry { .. }
                | Self::MarketSale { .. }
                | Self::GoodsSale { .. }
                | Self::Crossing { .. }
                | Self::FirstSale { .. }
                | Self::Facility { .. }
        )
    }

    /// Whether it is a sale of goods.
    pub(super) fn sells_goods(&self) -> bool {
        matches!(
            self,
            Self::MarketSale { .. } | Self::GoodsSale { .. } | Self::FirstSale { .. }
        )
    }

    /// Whether goods are carried at it: past a point, into a market or across a gateway.
    fn carries(&self) -> bool {
        matches!(
            self,
            Self::Passage { .. } | Self::MarketEntry { .. } | Self::Crossing { .. }
        )
    }

    /// Whether it is the use of a facility that works the recipe `recipe`.
    #[must_use]
    pub fn uses_facility(&self, recipe: &Id) -> bool {
        matches!(self, Self::Facility { recipe: used } if used == recipe)
    }
}

/// Checks an event of goods.
pub(super) fn check_occurrence(
    event: &LevyEvent,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let markets = sections.markets;
    match event {
        LevyEvent::Passage {
            point: TollPoint::Leg { leg_kind },
        } => {
            markets.leg_kind(leg_kind, "point.leg_kind")?;
        }
        LevyEvent::MarketEntry { forms } | LevyEvent::MarketSale { forms } => {
            check_unique(forms, "forms")?;
            for (at, form) in forms.iter().enumerate() {
                markets.form(form, &format!("forms[{at}]"))?;
            }
        }
        LevyEvent::GoodsSale { sales } => {
            for (at, sale) in sales.iter().enumerate() {
                if sales[..at].contains(sale) {
                    return Err(FieldError::new(format!("sales[{at}]"), "it is given twice"));
                }
            }
        }
        LevyEvent::Crossing { gateway_kinds, .. } => {
            check_unique(gateway_kinds, "gateway_kinds")?;
            for (at, kind) in gateway_kinds.iter().enumerate() {
                markets.gateway_kind(kind, &format!("gateway_kinds[{at}]"))?;
            }
        }
        LevyEvent::FirstSale { goods } => {
            if goods.is_empty() {
                return Err(FieldError::new("goods", "it gives no good"));
            }
            check_goods(goods, sections, "goods")?;
        }
        LevyEvent::Facility { recipe } if !sections.production.recipe(recipe, "recipe")?.custom => {
            return Err(FieldError::new(
                "recipe",
                format!(
                    "`{recipe}` is not worked on a customer's goods, so no one uses a facility to \
                     have it worked"
                ),
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Checks goods named in the field `field`: each declared, not a flow good, and given once.
fn check_goods(goods: &[Id], sections: &Sections<'_>, field: &str) -> Result<(), FieldError> {
    check_unique(goods, field)?;
    for (at, good) in goods.iter().enumerate() {
        check_good(good, sections, &format!("{field}[{at}]"))?;
    }
    Ok(())
}

/// Checks a good named in the field `field`: it is declared and not a flow good.
fn check_good(good: &Id, sections: &Sections<'_>, field: &str) -> Result<(), FieldError> {
    if sections.terms.goods.good(good, field)?.is_flow() {
        return Err(FieldError::new(
            field,
            format!("`{good}` is a flow good, which is never carried or sold"),
        ));
    }
    Ok(())
}

/// Checks a rate that only an event of goods has: by load, by quantity, on the value, or a share
/// of the goods.
pub(super) fn check_rate(
    levy: &Levy,
    event: &EventLevy,
    rate: &super::EventRate,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    use super::EventRate;
    let needs = |ok: bool, events: &str| {
        if ok {
            Ok(())
        } else {
            Err(FieldError::new(
                "kind",
                format!(
                    "only {events} is charged at this rate, and the event is `{}`",
                    event.event.kind()
                ),
            ))
        }
    };
    match rate {
        EventRate::Load { rates } => {
            needs(
                event.event.carries(),
                "goods passing a point, entering a market or crossing a gateway",
            )?;
            if rates.is_empty() {
                return Err(FieldError::new("rates", "it gives no rate"));
            }
            for (at, load) in rates.iter().enumerate() {
                let field = format!("rates[{at}]");
                check_load(load, &event.event, sections).map_err(|error| error.within(&field))?;
                if rates[..at].iter().any(|earlier| earlier.mode == load.mode) {
                    return Err(FieldError::new(
                        format!("{field}.mode"),
                        format!("`{}` is given twice", load.mode),
                    ));
                }
            }
            Ok(())
        }
        EventRate::Quantity { rates } => {
            needs(event.event.of_goods(), "an event of goods")?;
            if rates.is_empty() {
                return Err(FieldError::new("rates", "it gives no rate"));
            }
            for (at, rate) in rates.iter().enumerate() {
                let field = format!("rates[{at}]");
                check_good(&rate.good, sections, &format!("{field}.good"))?;
                if rates[..at].iter().any(|earlier| earlier.good == rate.good) {
                    return Err(FieldError::new(
                        format!("{field}.good"),
                        format!("`{}` is given twice", rate.good),
                    ));
                }
                if let LevyEvent::FirstSale { goods } = &event.event
                    && !goods.contains(&rate.good)
                {
                    return Err(FieldError::new(
                        format!("{field}.good"),
                        format!("`{}` is not one of the goods first sold", rate.good),
                    ));
                }
                if rate.amount.get() < 1 {
                    return Err(FieldError::new(
                        format!("{field}.amount"),
                        "an amount is at least 1",
                    ));
                }
            }
            Ok(())
        }
        EventRate::Value { rate } => {
            needs(event.event.of_goods(), "an event of goods")?;
            share(rate, 1000, "a share", "rate")?;
            in_money(levy, "a share of the goods' value")
        }
        EventRate::Share { rate } => {
            needs(event.event.of_goods(), "an event of goods")?;
            share(rate, 1000, "a share", "rate")?;
            in_money(levy, "a share of the goods, stated at their value,")
        }
        _ => Ok(()),
    }
}

/// Checks a rate by load: its mode is declared, can use the leg a toll is charged on and reach a
/// gateway it is charged at, and its amount is at least 1.
fn check_load(
    load: &LoadRate,
    event: &LevyEvent,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let markets = sections.markets;
    let mode = markets.carriage_mode(&load.mode, "mode")?;
    match event {
        LevyEvent::Passage {
            point: TollPoint::Leg { leg_kind },
        } if !mode.legs.contains(leg_kind) => {
            return Err(FieldError::new(
                "mode",
                format!("`{}` does not use legs of the kind `{leg_kind}`", load.mode),
            ));
        }
        LevyEvent::Crossing { gateway_kinds, .. }
            if !gateway_kinds.is_empty()
                && !gateway_kinds.iter().any(|kind| {
                    markets
                        .gateways
                        .get(kind.as_str())
                        .is_some_and(|gateway| gateway.modes.contains(&load.mode))
                }) =>
        {
            return Err(FieldError::new(
                "mode",
                format!("`{}` reaches none of the kinds of gateway", load.mode),
            ));
        }
        _ => {}
    }
    if load.amount.get() < 1 {
        return Err(FieldError::new("amount", "an amount is at least 1"));
    }
    Ok(())
}

/// Checks the fields of a levy on an event after its rate, in their order: its payer, schedule,
/// stations, binding and grant.
pub(super) fn check_rest(
    levy: &Levy,
    event: &EventLevy,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let occurrence = &event.event;
    let sale = occurrence.sells_goods()
        || matches!(
            occurrence,
            LevyEvent::Sale { .. } | LevyEvent::PersonSale { .. }
        );
    match event.payer {
        Some(EventPayer::Seller | EventPayer::Buyer) if !sale => {
            return Err(FieldError::new(
                "payer",
                "only a sale has a seller and a buyer to choose between",
            ));
        }
        Some(EventPayer::Carrier) if !occurrence.carries() => {
            return Err(FieldError::new(
                "payer",
                "only goods passing a point, entering a market or crossing a gateway have a \
                 carrier",
            ));
        }
        _ => {}
    }
    for (at, entry) in event.schedule.iter().enumerate() {
        check_entry(entry, occurrence, sections)
            .and_then(|()| {
                check_uncovered(
                    &event.schedule,
                    at,
                    "schedule",
                    "entry",
                    |earlier, later| {
                        covers(&earlier.goods, &later.goods)
                            && covers_one(earlier.direction.as_ref(), later.direction.as_ref())
                            && covers(&earlier.statuses, &later.statuses)
                    },
                )
            })
            .map_err(|error| error.within(&format!("schedule[{at}]")))?;
    }
    if event.stations && !matches!(occurrence, LevyEvent::Passage { .. }) {
        return Err(FieldError::new(
            "stations",
            "only a toll on goods passing a point is taken again along a route",
        ));
    }
    if let Some(binding) = &event.binding {
        if !matches!(occurrence, LevyEvent::Facility { .. }) {
            return Err(FieldError::new(
                "binding",
                "only the use of a facility binds anyone to use it",
            ));
        }
        check_binding(binding, sections).map_err(|error| error.within("binding"))?;
    }
    if let Some(compulsion) = &event.compulsion {
        check_compulsion(levy, occurrence, compulsion, sections)
            .map_err(|error| error.within("compulsion"))?;
    }
    if let Some(grant) = &event.grant {
        check_grant(levy, grant, sections).map_err(|error| error.within("grant"))?;
    }
    Ok(())
}

/// Checks an entry of a schedule: it gives a condition; its goods are of an event of goods,
/// declared, not flow goods, and given once; its direction is of a crossing of either direction;
/// its statuses are declared and given once; and its factor is at most 1,000,000.
fn check_entry(
    entry: &ScheduleEntry,
    event: &LevyEvent,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if entry.goods.is_empty() && entry.direction.is_none() && entry.statuses.is_empty() {
        return Err(FieldError::new(
            "",
            "it gives no condition, so it is the levy's own rate",
        ));
    }
    if !entry.goods.is_empty() {
        if !event.of_goods() {
            return Err(FieldError::new(
                "goods",
                "only an event of goods is charged by good",
            ));
        }
        check_goods(&entry.goods, sections, "goods")?;
    }
    if entry.direction.is_some()
        && !matches!(
            event,
            LevyEvent::Crossing {
                direction: None,
                ..
            }
        )
    {
        return Err(FieldError::new(
            "direction",
            "only a crossing of a gateway either way is charged by direction",
        ));
    }
    check_unique(&entry.statuses, "statuses")?;
    for (at, status) in entry.statuses.iter().enumerate() {
        sections
            .society
            .status(status, &format!("statuses[{at}]"))?;
    }
    at_most(&entry.factor, 1_000_000, "a factor").map_err(|error| error.within("factor"))
}

/// Checks who must use a facility: at least one, each given once, with declared kinds of
/// establishment, and a share that complies from 1 to 1000.
fn check_binding(binding: &FacilityBinding, sections: &Sections<'_>) -> Result<(), FieldError> {
    if binding.users.is_empty() {
        return Err(FieldError::new("users", "it binds no one"));
    }
    for (at, user) in binding.users.iter().enumerate() {
        let field = format!("users[{at}]");
        if binding.users[..at].contains(user) {
            return Err(FieldError::new(field, "it is given twice"));
        }
        if let BoundUser::Establishment { establishment_kind } = user {
            sections
                .work
                .establishment_kind(establishment_kind, &format!("{field}.establishment_kind"))?;
        }
    }
    if let Some(compliance) = &binding.compliance {
        share(compliance, 1000, "a share that complies", "compliance")?;
    }
    Ok(())
}

/// Checks the compulsory purchase of a further share of the cargo at a crossing that goods enter
/// by: it is declared, made by the kind of actor that lays the levy, and a purchase from
/// importers at every kind of gateway the levy is charged at.
fn check_compulsion(
    levy: &Levy,
    occurrence: &LevyEvent,
    compulsion: &Id,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let LevyEvent::Crossing {
        gateway_kinds,
        direction,
    } = occurrence
    else {
        return Err(FieldError::new(
            "",
            "only goods crossing a gateway give a further share of the cargo",
        ));
    };
    if *direction == Some(Passage::Outward) {
        return Err(FieldError::new(
            "",
            "the levy is charged on goods going out, and a further share is bought from importers",
        ));
    }
    let Some(found) = sections.compulsions.get(compulsion.as_str()) else {
        return Err(FieldError::new(
            "",
            format!("there is no compulsory purchase `{compulsion}`"),
        ));
    };
    if levy.actor_kind.as_ref() != Some(&found.actor_kind) {
        return Err(FieldError::new(
            "",
            format!(
                "`{compulsion}` is made by `{}`, not by the kind of actor that lays the levy",
                found.actor_kind
            ),
        ));
    }
    if !found.buys_from_importers_at(gateway_kinds) {
        return Err(FieldError::new(
            "",
            format!(
                "`{compulsion}` is not a purchase from importers at every kind of gateway the \
                 levy is charged at"
            ),
        ));
    }
    Ok(())
}

/// Checks a grant: the levy is paid to the actor that lays it, into a fund of its kind that is
/// restricted to a term and a work.
fn check_grant(levy: &Levy, grant: &LevyGrant, sections: &Sections<'_>) -> Result<(), FieldError> {
    let Some(actor_kind) = &levy.actor_kind else {
        return Ok(());
    };
    if levy.payee.is_some() {
        return Err(FieldError::new(
            "",
            "a grant is paid into a fund of the actor that lays the levy, which has another payee",
        ));
    }
    let kind = sections.actors.actor_kind(actor_kind, "fund")?;
    let fund = kind.fund(&grant.fund, "fund")?;
    if !matches!(
        fund.restriction,
        Some(crate::ruleset::actors::Restriction::Term { .. })
    ) {
        return Err(FieldError::new(
            "fund",
            format!(
                "`{}` is not restricted to a term and a work, so it holds no grant",
                grant.fund
            ),
        ));
    }
    Ok(())
}

impl super::EventLevy {
    /// The fund into which a grant of the levy is paid, if it is granted.
    #[must_use]
    pub fn granted_to(&self) -> Option<&Id> {
        self.grant.as_ref().map(|grant| &grant.fund)
    }
}

#[cfg(test)]
mod tests;

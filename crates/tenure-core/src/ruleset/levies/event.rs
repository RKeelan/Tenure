//! Levies on events (M42) of goods, persons and holdings: the event a levy is charged at, its
//! base and rate, which party pays it, its schedule, and the fields of tolls, facilities and
//! grants.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Levy, LevyBase, Sections, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::Filling;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::is_false;
use crate::ruleset::holdings::{HolderKind, Tenure, may_be_granted};
use crate::ruleset::markets::Passage;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::Denomination;
use crate::ruleset::society::{Entry, Power};

mod goods;

pub use goods::{
    BoundUser, FacilityBinding, LevyGrant, LoadRate, QuantityRate, SaleKind, ScheduleEntry,
    TollPoint,
};

/// What a levy on an event gives besides the fields every levy has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventLevy {
    /// The event at which it is charged.
    pub event: LevyEvent,
    /// Its base and rate.
    pub rate: EventRate,
    /// Which party pays it, for a sale or goods carried. Absent, the seller of a sale, the owner
    /// of goods carried, and at any other event the party the event gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<EventPayer>,
    /// The rates by good, by direction and by the payer's status, tried in order. Absent, the
    /// levy's rate everywhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schedule: Vec<ScheduleEntry>,
    /// For goods passing a point, whether it is taken again at each such point along a route;
    /// false if absent, once a route.
    #[serde(default, skip_serializing_if = "is_false")]
    pub stations: bool,
    /// For the use of a facility, who must use it. Absent, its use is free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<FacilityBinding>,
    /// For a crossing of a gateway, the compulsory purchase (M43) of a further share of the cargo
    /// from the importers. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compulsion: Option<Id>,
    /// A grant for a term and a work, paid into a restricted fund (M37). Absent, it is not one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<LevyGrant>,
}

/// The event of another mechanism at which a levy is charged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LevyEvent {
    /// Goods passing a point, as a toll.
    Passage {
        /// The point.
        point: TollPoint,
    },
    /// Goods entering a market (M17).
    MarketEntry {
        /// The forms of the market, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        forms: Vec<Id>,
    },
    /// A sale of goods at a market.
    MarketSale {
        /// The forms of the market, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        forms: Vec<Id>,
    },
    /// A sale of goods anywhere in the jurisdiction.
    GoodsSale {
        /// The kinds of sale, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sales: Vec<SaleKind>,
    },
    /// Goods crossing a gateway (M23), as a customs duty.
    Crossing {
        /// The kinds of gateway, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        gateway_kinds: Vec<Id>,
        /// The way they cross. Absent, either.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<Passage>,
    },
    /// The first sale of a product, as a cloth sealed or a block of metal stamped.
    FirstSale {
        /// The goods, at least one, each given once.
        goods: Vec<Id>,
    },
    /// The use of a facility that works a recipe (M13) on the user's own goods, paid by the
    /// user, as a fee for milling.
    Facility {
        /// The recipe, of the custom form.
        recipe: Id,
    },
    /// The sale of a person under a bond (M26), from one master to another.
    PersonSale {
        /// The bond, under which a person may be sold.
        bond: Id,
    },
    /// A status transition (M25), paid by the person who makes it.
    Transition {
        /// The transition.
        transition: Id,
    },
    /// A marriage of a holder of a status that owes a fine on it, paid by the household of the
    /// holder who marries.
    Marriage {
        /// The status.
        status: Id,
    },
    /// Admission to a body (M35), paid by the household admitted.
    Admission {
        /// The kind of actor of the body, which has members.
        actor_kind: Id,
    },
    /// The enrolment of an apprentice under a term of hire (M31) that gives a premium, paid by
    /// the apprentice's household.
    Enrolment {
        /// The term of hire.
        hire: Id,
    },
    /// Entry to an office (M36), paid by the holder.
    Office {
        /// The office.
        office: Id,
        /// Whether it is charged at the overlord's confirmation of an heir in an office filled
        /// by inheritance, rather than at entry; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        confirmation: bool,
    },
    /// Days of a labour obligation (M33) not served, paid by the household that owes them, for
    /// a levy that obligations name as their fine.
    Default {},
    /// The sale of a holding (M40), paid by the seller or the buyer.
    Sale {
        /// The tenures of the holdings, each given once, whose holders may sell. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tenures: Vec<Id>,
    },
    /// The succession of an heir to a holding (M41), paid by the heir.
    Succession {
        /// The heirs it is charged on. Absent, any heir.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heir: Option<HeirKin>,
        /// The tenures of the holdings, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tenures: Vec<Id>,
    },
    /// The entry of a new holder to a holding other than by succession, as a tenant to whom it
    /// is let or regranted, paid by the entrant.
    Tenant {
        /// The tenures of the holdings, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tenures: Vec<Id>,
    },
    /// The acquisition of a holding by a corporate actor (M35), which never dies, paid by the
    /// actor.
    Acquisition {
        /// The tenures of the holdings, each given once, under which actors may hold. Absent,
        /// any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tenures: Vec<Id>,
    },
    /// An estate passing at the death of a household head (M41), paid from it by the heirs.
    Estate {},
    /// A legacy from an estate's free part to an actor or purpose (M47), paid from it.
    Legacy {},
}

/// The heirs a levy on a succession is charged on, or an exemption applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum HeirKin {
    /// A child of the body or the spouse of the one who died.
    Direct,
    /// Any other heir, such as an adopted heir.
    Collateral,
}

/// The base and rate of a levy on an event, in the unit of its terms' denomination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum EventRate {
    /// A customary sum.
    Sum {
        /// The sum, at least 1.
        amount: Number<i64>,
    },
    /// A sum for each load of a mode of carriage, such as a cart or a boat.
    Load {
        /// The sums, at least one, each for a mode given once.
        rates: Vec<LoadRate>,
    },
    /// A sum for each unit of a good, by weight, piece or volume.
    Quantity {
        /// The sums, at least one, each for a good given once.
        rates: Vec<QuantityRate>,
    },
    /// A share of the goods' value at the city's price, in money.
    Value {
        /// The share, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A share of the goods themselves, stated at their value at the city's price, so in money,
    /// and settled with the goods.
    Share {
        /// The share, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A share of the price of a sale, or of a holding's value by the price rule (M40) where it
    /// passes otherwise.
    Price {
        /// The share, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A share of the value of the estate or the legacy, in money.
    Estate {
        /// The share, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A rate on a year of a due of the holding, in the due's unit.
    Due {
        /// The due.
        due: Id,
        /// The rate, in thousandths, from 1 to 1,000,000.
        rate: Number<u32>,
    },
    /// A rate on the holding's net revenue in the last completed year, in money.
    Revenue {
        /// The rate, in thousandths, from 1 to 1,000,000.
        rate: Number<u32>,
    },
    /// One head of the best of the livestock that the one who died held, valued at the city's
    /// price, so the terms are in money.
    BestBeast {
        /// The livestock from which the best head is taken, at least one, each given once.
        goods: Vec<Id>,
    },
}

/// Which party to a sale, or to goods carried, pays a levy on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EventPayer {
    /// The seller, out of the price.
    Seller,
    /// The buyer, on top of the price.
    Buyer,
    /// The carrier of goods, rather than their owner.
    Carrier,
}

impl LevyEvent {
    /// The kind's name, as written.
    fn kind(&self) -> &'static str {
        match self {
            Self::Passage { .. } => "passage",
            Self::MarketEntry { .. } => "market-entry",
            Self::MarketSale { .. } => "market-sale",
            Self::GoodsSale { .. } => "goods-sale",
            Self::Crossing { .. } => "crossing",
            Self::FirstSale { .. } => "first-sale",
            Self::Facility { .. } => "facility",
            Self::PersonSale { .. } => "person-sale",
            Self::Transition { .. } => "transition",
            Self::Marriage { .. } => "marriage",
            Self::Admission { .. } => "admission",
            Self::Enrolment { .. } => "enrolment",
            Self::Office { .. } => "office",
            Self::Default {} => "default",
            Self::Sale { .. } => "sale",
            Self::Succession { .. } => "succession",
            Self::Tenant { .. } => "tenant",
            Self::Acquisition { .. } => "acquisition",
            Self::Estate {} => "estate",
            Self::Legacy {} => "legacy",
        }
    }

    /// The tenures of the holdings it is charged on, for an event of holdings, empty for any.
    fn tenures(&self) -> Option<&[Id]> {
        match self {
            Self::Sale { tenures }
            | Self::Succession { tenures, .. }
            | Self::Tenant { tenures }
            | Self::Acquisition { tenures } => Some(tenures),
            _ => None,
        }
    }

    /// Whether an estate passes to heirs at it: a succession or an estate passing.
    #[must_use]
    pub fn passes_estate(&self) -> bool {
        matches!(self, Self::Succession { .. } | Self::Estate {})
    }

    /// Whether it is charged at a succession to a holding of the tenure `tenure`.
    #[must_use]
    pub fn succession_to(&self, tenure: &Id) -> bool {
        match self {
            Self::Succession { tenures, .. } => tenures.is_empty() || tenures.contains(tenure),
            _ => false,
        }
    }
}

impl Levy {
    /// The levy's fields as a levy on an event, if it is one.
    #[must_use]
    pub fn event(&self) -> Option<&EventLevy> {
        match &self.base {
            LevyBase::Event(event) => Some(event.as_ref()),
            _ => None,
        }
    }
}

/// Checks the fields of the levy on an event `event` of the levy `levy`, in their order, with
/// their paths from the base.
pub(super) fn check_event(
    levy: &Levy,
    event: &EventLevy,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    check_occurrence(&event.event, sections).map_err(|error| error.within("event"))?;
    check_rate(levy, event, sections).map_err(|error| error.within("rate"))?;
    goods::check_rest(levy, event, sections)
}

/// Checks the event of a levy on an event.
fn check_occurrence(event: &LevyEvent, sections: &Sections<'_>) -> Result<(), FieldError> {
    let society = sections.society;
    let actors = sections.actors;
    match event {
        LevyEvent::PersonSale { bond } => {
            let found = society.bond(bond, "bond")?;
            if !found.powers.contains(&Power::Sell)
                && !found
                    .entry
                    .iter()
                    .any(|entry| matches!(entry, Entry::Sale { .. }))
                && found.outside_sale.is_none()
            {
                return Err(FieldError::new(
                    "bond",
                    format!(
                        "no person under `{bond}` is sold: its master may not sell, no household \
                         sells into it, and the outside world does not buy"
                    ),
                ));
            }
        }
        LevyEvent::Transition { transition } => {
            society.transition(transition, "transition")?;
        }
        LevyEvent::Marriage { status } => {
            society.status(status, "status")?;
        }
        LevyEvent::Admission { actor_kind } => {
            actors.body(actor_kind, "actor_kind")?;
        }
        LevyEvent::Enrolment { hire } => {
            if sections.work.term_of_hire(hire, "hire")?.premium.is_none() {
                return Err(FieldError::new(
                    "hire",
                    format!("`{hire}` gives no premium, so no apprentice is enrolled under it"),
                ));
            }
        }
        LevyEvent::Office {
            office,
            confirmation,
        } => {
            let (_, found) = actors.office(office, "office")?;
            if *confirmation && found.filling != (Filling::Inheritance { confirmed: true }) {
                return Err(FieldError::new(
                    "confirmation",
                    format!(
                        "`{office}` is not filled by inheritance with the heir confirmed, so no \
                         one is confirmed in it"
                    ),
                ));
            }
        }
        LevyEvent::Sale { tenures } => {
            check_tenures(
                tenures,
                sections,
                "no tenure's holders may sell",
                |tenure| {
                    if may_be_granted(
                        tenure
                            .rights
                            .as_ref()
                            .and_then(|rights| rights.sell.as_ref()),
                    ) {
                        Ok(())
                    } else {
                        Err("its holders may never sell")
                    }
                },
            )?;
        }
        LevyEvent::Succession { tenures, .. } => {
            check_tenures(tenures, sections, "no tenure is declared", |_| Ok(()))?;
        }
        LevyEvent::Tenant { tenures } => {
            check_tenures(
                tenures,
                sections,
                "no tenure's holdings are held of anyone, so no one enters one as a tenant",
                |tenure| {
                    if tenure.has_superior() {
                        Ok(())
                    } else {
                        Err("its holdings are held of no one, so no one enters one as a tenant")
                    }
                },
            )?;
        }
        LevyEvent::Acquisition { tenures } => {
            check_tenures(tenures, sections, "no tenure is open to actors", |tenure| {
                if tenure.holders.is_empty()
                    || tenure
                        .holders
                        .iter()
                        .any(|holder| matches!(holder, HolderKind::Actor { .. }))
                {
                    Ok(())
                } else {
                    Err("no actor may hold under it")
                }
            })?;
        }
        LevyEvent::Default {} | LevyEvent::Estate {} | LevyEvent::Legacy {} => {}
        _ => goods::check_occurrence(event, sections)?,
    }
    Ok(())
}

/// Checks the tenures of an event of holdings: each declared, given once, and meeting `fits`; or,
/// with none given, which is any, some declared tenure meeting it, `none` saying why none does.
fn check_tenures(
    tenures: &[Id],
    sections: &Sections<'_>,
    none: &str,
    fits: impl Fn(&Tenure) -> Result<(), &'static str>,
) -> Result<(), FieldError> {
    if tenures.is_empty() {
        if sections
            .holdings
            .tenures
            .iter()
            .any(|tenure| fits(tenure).is_ok())
        {
            return Ok(());
        }
        return Err(FieldError::new(
            "tenures",
            format!("{none}, so the event never occurs and the levy is never laid"),
        ));
    }
    check_unique(tenures, "tenures")?;
    for (at, id) in tenures.iter().enumerate() {
        let field = format!("tenures[{at}]");
        let tenure = sections.holdings.tenure(id, &field)?;
        fits(tenure).map_err(|why| FieldError::new(field, format!("`{id}`: {why}")))?;
    }
    Ok(())
}

/// Checks that a levy's terms are in money, as a rate on a value in money is.
fn in_money(levy: &Levy, what: &str) -> Result<(), FieldError> {
    if levy.terms.denomination == (Denomination::Money {}) {
        Ok(())
    } else {
        Err(FieldError::new(
            "",
            format!("{what} is in money, and the terms are not"),
        ))
    }
}

/// Checks the base and rate of a levy on an event against its event and terms.
fn check_rate(levy: &Levy, event: &EventLevy, sections: &Sections<'_>) -> Result<(), FieldError> {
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
    let holding = event.event.tenures().is_some();
    match &event.rate {
        EventRate::Sum { amount } => {
            if amount.get() < 1 {
                return Err(FieldError::new("amount", "an amount is at least 1"));
            }
            Ok(())
        }
        EventRate::Price { rate } => {
            if let LevyEvent::PersonSale { bond } = &event.event {
                share(rate, 1000, "a share", "rate")?;
                let price = sections
                    .society
                    .bonds
                    .get(bond.as_str())
                    .and_then(|bond| bond.price.as_ref());
                let Some(price) = price else {
                    return Err(FieldError::new(
                        "",
                        format!("`{bond}` gives no price to take a share of"),
                    ));
                };
                if price.terms.denomination != levy.terms.denomination {
                    return Err(FieldError::new(
                        "",
                        format!(
                            "a share of the price is in the unit of `{bond}`'s price, and the \
                             terms are not"
                        ),
                    ));
                }
                return Ok(());
            }
            if event.event.sells_goods() {
                share(rate, 1000, "a share", "rate")?;
                return in_money(levy, "a share of the price of goods");
            }
            needs(holding, "a sale, or a holding passing")?;
            share(rate, 1000, "a share", "rate")?;
            if sections.holdings.price.is_none() {
                return Err(FieldError::new(
                    "",
                    "no price rule gives a holding a value to take a share of",
                ));
            }
            in_money(levy, "a share of a holding's value")
        }
        EventRate::Estate { rate } => {
            needs(
                matches!(event.event, LevyEvent::Estate {} | LevyEvent::Legacy {}),
                "an estate or a legacy passing",
            )?;
            share(rate, 1000, "a share", "rate")?;
            in_money(levy, "a share of an estate's value")
        }
        EventRate::Due { due, rate } => {
            needs(holding, "a holding passing")?;
            let found = sections
                .levies
                .get(due.as_str())
                .ok_or_else(|| FieldError::new("due", format!("there is no levy `{due}`")))?;
            let Some(other) = found.due() else {
                return Err(FieldError::new(
                    "due",
                    format!("`{due}` is not a due, a levy on a holding"),
                ));
            };
            if let Some(tenure) = &other.tenure
                && let Some(tenures) = event.event.tenures()
                && (tenures.is_empty() || tenures.iter().any(|id| id != tenure))
            {
                return Err(FieldError::new(
                    "due",
                    format!(
                        "`{due}` is charged only on holdings of `{tenure}`, and the event is not \
                         only of them"
                    ),
                ));
            }
            share(rate, 1_000_000, "a rate", "rate")?;
            let unit = &levy.terms.denomination;
            if found.terms.denomination != *unit
                || other
                    .land_terms
                    .iter()
                    .any(|land| land.terms.denomination != *unit)
            {
                return Err(FieldError::new(
                    "",
                    format!(
                        "a rate on `{due}` is in its unit, and `{due}` is not owed in the terms' \
                         denomination on every kind of land"
                    ),
                ));
            }
            Ok(())
        }
        EventRate::Revenue { rate } => {
            needs(holding, "a holding passing")?;
            share(rate, 1_000_000, "a rate", "rate")?;
            in_money(levy, "a rate on a holding's revenue")
        }
        EventRate::BestBeast { goods } => {
            needs(
                event.event.passes_estate(),
                "a succession or an estate passing",
            )?;
            if goods.is_empty() {
                return Err(FieldError::new("goods", "it gives no good"));
            }
            check_unique(goods, "goods")?;
            for (at, good) in goods.iter().enumerate() {
                let field = format!("goods[{at}]");
                if sections.terms.goods.good(good, &field)?.livestock.is_none() {
                    return Err(FieldError::new(field, format!("`{good}` is not livestock")));
                }
            }
            in_money(levy, "the value of a head")
        }
        rate => goods::check_rate(levy, event, rate, sections),
    }
}

#[cfg(test)]
mod tests;

//! The terms of an obligation (mechanism M7), which every section that creates obligations
//! shares: a wage, a rent, a levy and a loan each hold an [`ObligationTerms`].
//!
//! The terms say what the amount an instance gives is stated in, how it is divided into parts
//! when a row of the ledger is created, in what else each part may be settled and who chooses,
//! when it falls due, where goods are delivered and who carries them, and whether the creditor's
//! side can be sold. The amount itself, and when rows are created, are the instance's. The
//! ledger is run state. A section checks the terms it holds with [`ObligationTerms::check`].

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::{Calendar, DateExpr, Holder};
use super::goods::GoodsSection;
use super::money::MoneySection;
use super::number::Number;
use super::switch::{Switched, Switches, at_most};
use crate::document::Id;

/// The terms on which an obligation is denominated and settled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObligationTerms {
    /// What the amount is stated in.
    pub denomination: Denomination,
    /// The parts the amount is divided into when a row is created, with their shares. Absent,
    /// the whole is one part in the denomination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Switched<Vec<Component>>>,
    /// What else each part may be settled in, and who chooses. Absent, a part is settled only in
    /// its own denomination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement: Option<Switched<Settlement>>,
    /// The days on which a row falls due, which may be counted from its start. Absent, a row
    /// falls due on the day it is created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<DateExpr>,
    /// Where goods are delivered and who carries them. Only terms under which goods can be owed
    /// or paid have it; absent, the payer carries them to the payee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<Switched<Delivery>>,
    /// Whether the creditor's side can be transferred, so that the row is a claim that may be
    /// sold; false if absent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transferable: bool,
    /// For a claim on an actor, the fund (M37) at which it is payable on presentation, and the
    /// good it is payable in. Only a transferable obligation has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeemed: Option<Redemption>,
}

/// What an obligation, or a part of one, is stated in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Denomination {
    /// The money of account, in base units.
    Money {},
    /// A good (M9), in thousandths of its SI unit or in items.
    Good {
        /// The good.
        good: Id,
    },
    /// A reckoning unit of the rate tables (M8).
    ReckoningUnit {
        /// The reckoning unit.
        unit: Id,
    },
    /// Days of labour of a labour group (M32).
    Labour {
        /// The labour group.
        group: Id,
    },
}

impl Denomination {
    fn is_labour(&self) -> bool {
        matches!(self, Self::Labour { .. })
    }
}

impl fmt::Display for Denomination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money {} => f.write_str("money"),
            Self::Good { good } => write!(f, "the good `{good}`"),
            Self::ReckoningUnit { unit } => write!(f, "the reckoning unit `{unit}`"),
            Self::Labour { group } => write!(f, "days of the labour group `{group}`"),
        }
    }
}

/// A part of an obligation: a share of its amount, in a denomination of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// The share of the amount, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// What the part is stated in.
    pub denomination: Denomination,
    /// How the share of the amount is converted into the part's denomination. Only a part in
    /// another denomination than the obligation's has it, and it must.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Conversion>,
}

/// What an obligation's parts may be settled in, besides their own denominations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Settlement {
    /// The media of settlement in order of preference, at least one.
    pub media: Vec<Medium>,
    /// Who chooses among a part's own denomination and the media.
    pub chosen_by: Party,
}

/// A medium of settlement: a denomination a part may be settled in, at a rate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Medium {
    /// What is paid.
    pub denomination: Denomination,
    /// How a part is converted into it.
    pub rate: Conversion,
}

/// How an amount in one denomination is converted into another. Each side is valued in money:
/// money at its amount, the money good at par (M5), and a good or a reckoning unit at the rate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Conversion {
    /// The rates of a rate table (M8), which has an entry for each good and reckoning unit on
    /// either side.
    Table {
        /// The rate table.
        table: Id,
    },
    /// Each good's market price times a factor. Neither side is a reckoning unit.
    Market {
        /// The factor in thousandths, at least 1.
        factor: Number<u32>,
    },
}

/// A party to an obligation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Party {
    /// The debtor.
    Payer,
    /// The creditor.
    Payee,
}

/// Where goods owed are delivered, and who carries them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    /// The place of delivery.
    pub place: DeliveryPlace,
    /// Who bears the carriage; the payer if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carriage: Option<Party>,
    /// The distance in metres beyond which the payer's duty to carry ends, at least 1. Only a
    /// delivery the payer carries to a place other than its own has it; absent, the duty has no
    /// limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<Number<u32>>,
}

/// The place where goods owed are delivered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DeliveryPlace {
    /// The payee's store.
    Payee {},
    /// The payer's store, or the field for a crop, where the payee takes them.
    Payer {},
    /// The payee's nearest store of a kind (M20), such as a depot.
    Store {
        /// The kind of store.
        store_kind: Id,
    },
}

/// Where and in what a claim on an actor is payable on presentation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Redemption {
    /// The kind of fund (M37) of the issuer that redeems it, as far as the fund holds the money
    /// or the good.
    pub fund: Id,
    /// The good it is payable in. Absent, it is payable in money.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<Id>,
}

/// What the terms of an obligation are checked against: the calendar for their dates, the
/// switches for their switched values, the section of money for its rate tables, reckoning
/// units and money good, and the section of goods for the goods they name.
#[derive(Clone, Copy)]
pub struct TermsContext<'a> {
    /// The calendar.
    pub calendar: &'a Calendar,
    /// The switches.
    pub switches: &'a Switches,
    /// The section of money and obligations.
    pub money: &'a MoneySection,
    /// The section of goods.
    pub goods: &'a GoodsSection,
}

impl ObligationTerms {
    /// Checks the terms.
    ///
    /// # Errors
    ///
    /// The first field found, in the order denomination, components, settlement, due, delivery,
    /// redemption, that breaks a rule, with its path from the terms:
    ///
    /// - a good or a reckoning unit that is not declared;
    /// - components with no part, a part given twice, a share of 0 or above 1000, shares that do
    ///   not sum to 1000, or a part's rate missing or needless;
    /// - no medium, or one given twice;
    /// - a conversion from or to days of labour, between a denomination and itself, by a table
    ///   that is missing or has no entry for a side, or at market price for a reckoning unit or by
    ///   a factor of 0;
    /// - a due date that breaks a rule of date expressions;
    /// - a delivery for terms under which no good is owed or paid, or a limit of distance on a
    ///   carriage the payer does not bear, to its own place, or of 0;
    /// - a redemption for an obligation that is not transferable, or in a good that is not
    ///   declared.
    pub fn check(&self, context: &TermsContext<'_>) -> Result<(), FieldError> {
        check_denomination(&self.denomination, context)
            .map_err(|error| error.within("denomination"))?;
        if let Some(components) = &self.components {
            components
                .check(context.switches, |parts| {
                    self.check_components(parts, context)
                })
                .map_err(|error| error.within("components"))?;
        }
        if let Some(settlement) = &self.settlement {
            let parts = self.part_denominations();
            settlement
                .check(context.switches, |settlement| {
                    check_settlement(settlement, &parts, context)
                })
                .map_err(|error| error.within("settlement"))?;
        }
        if let Some(due) = &self.due {
            context
                .calendar
                .check_expr(due, Holder::Obligation)
                .map_err(|error| error.within("due"))?;
        }
        if let Some(delivery) = &self.delivery {
            if !self.involves_goods() {
                return Err(FieldError::new(
                    "delivery",
                    "no good is owed or paid under these terms, so nothing is delivered",
                ));
            }
            delivery
                .check(context.switches, check_delivery)
                .map_err(|error| error.within("delivery"))?;
        }
        if let Some(redeemed) = &self.redeemed {
            if !self.transferable {
                return Err(FieldError::new(
                    "redeemed",
                    "only a transferable obligation is a claim payable on presentation",
                ));
            }
            if let Some(good) = &redeemed.good {
                context
                    .goods
                    .good(good, "good")
                    .map_err(|error| error.within("redeemed"))?;
            }
        }
        Ok(())
    }

    fn check_components(
        &self,
        parts: &[Component],
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        if parts.is_empty() {
            return Err(FieldError::new("", "there is no part"));
        }
        let mut total = 0_u64;
        for (at, part) in parts.iter().enumerate() {
            let field = format!("[{at}]");
            let share = part.share.get();
            if share == 0 {
                return Err(FieldError::new(
                    format!("{field}.share"),
                    "a part's share is at least 1",
                ));
            }
            at_most(&part.share, 1000, "a share in thousandths")
                .map_err(|error| error.within(&format!("{field}.share")))?;
            total += u64::from(share);
            check_denomination(&part.denomination, context)
                .map_err(|error| error.within(&format!("{field}.denomination")))?;
            if parts[..at]
                .iter()
                .any(|earlier| earlier.denomination == part.denomination)
            {
                return Err(FieldError::new(
                    format!("{field}.denomination"),
                    format!("{} is a part twice", part.denomination),
                ));
            }
            match (&part.rate, part.denomination == self.denomination) {
                (Some(_), true) => {
                    return Err(FieldError::new(
                        format!("{field}.rate"),
                        "the part is in the obligation's own denomination, so it is not converted",
                    ));
                }
                (None, false) => {
                    return Err(FieldError::new(
                        format!("{field}.rate"),
                        format!(
                            "the part is in {}, not the obligation's denomination, so it needs a \
                             rate",
                            part.denomination
                        ),
                    ));
                }
                (None, true) => {}
                (Some(rate), false) => {
                    check_conversion(&self.denomination, &part.denomination, rate, context)
                        .map_err(|error| error.within(&format!("{field}.rate")))?;
                }
            }
        }
        if total != 1000 {
            return Err(FieldError::new(
                "",
                format!("the parts' shares sum to {total}, not 1000"),
            ));
        }
        Ok(())
    }

    /// The denomination of every part under any value of a switch, each once.
    fn part_denominations(&self) -> Vec<&Denomination> {
        let mut parts = Vec::new();
        let mut add = |denomination| {
            if !parts.contains(&denomination) {
                parts.push(denomination);
            }
        };
        match &self.components {
            None => add(&self.denomination),
            Some(components) => {
                for list in branches(components) {
                    list.iter().for_each(|part| add(&part.denomination));
                }
            }
        }
        parts
    }

    /// Whether a good is owed or paid under some value of a switch.
    fn involves_goods(&self) -> bool {
        let is_good =
            |denomination: &Denomination| matches!(denomination, Denomination::Good { .. });
        self.part_denominations().into_iter().any(is_good)
            || self.settlement.as_ref().is_some_and(|settlement| {
                branches(settlement)
                    .flat_map(|settlement| &settlement.media)
                    .any(|medium| is_good(&medium.denomination))
            })
    }
}

/// Every value a switched value may take.
fn branches<T>(value: &Switched<T>) -> Box<dyn Iterator<Item = &T> + '_> {
    match value {
        Switched::Fixed(value) => Box::new(std::iter::once(value)),
        Switched::BySwitch(by) => Box::new(by.values.values().chain(&by.default)),
    }
}

/// Checks that a good or a reckoning unit is declared. Labour groups are references to another
/// section.
fn check_denomination(
    denomination: &Denomination,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if let Denomination::Good { good } = denomination {
        context.goods.good(good, "good")?;
    }
    if let Denomination::ReckoningUnit { unit } = denomination
        && context
            .money
            .rate_tables
            .reckoning_units
            .get(unit.as_str())
            .is_none()
    {
        return Err(FieldError::new(
            "unit",
            format!("there is no reckoning unit `{unit}`"),
        ));
    }
    Ok(())
}

fn check_settlement(
    settlement: &Settlement,
    parts: &[&Denomination],
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if settlement.media.is_empty() {
        return Err(FieldError::new("media", "there is no medium of settlement"));
    }
    for (at, medium) in settlement.media.iter().enumerate() {
        let field = format!("media[{at}]");
        check_denomination(&medium.denomination, context)
            .map_err(|error| error.within(&format!("{field}.denomination")))?;
        if settlement.media[..at]
            .iter()
            .any(|earlier| earlier.denomination == medium.denomination)
        {
            return Err(FieldError::new(
                format!("{field}.denomination"),
                format!("{} is a medium twice", medium.denomination),
            ));
        }
        if parts.iter().all(|part| **part == medium.denomination) {
            return Err(FieldError::new(
                format!("{field}.denomination"),
                format!(
                    "every part is in {}, so it is not another medium",
                    medium.denomination
                ),
            ));
        }
        for part in parts.iter().filter(|part| ***part != medium.denomination) {
            check_conversion(part, &medium.denomination, &medium.rate, context)
                .map_err(|error| error.within(&format!("{field}.rate")))?;
        }
    }
    Ok(())
}

/// Checks a conversion from `from` into `to`.
fn check_conversion(
    from: &Denomination,
    to: &Denomination,
    conversion: &Conversion,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if let Some(labour) = [from, to].into_iter().find(|side| side.is_labour()) {
        return Err(FieldError::new(
            "",
            format!("{labour} are served, not converted (M33), so they are not settled at a rate"),
        ));
    }
    match conversion {
        Conversion::Table { table } => {
            let Some(rates) = context.money.rate_tables.tables.get(table.as_str()) else {
                return Err(FieldError::new(
                    "table",
                    format!("there is no rate table `{table}`"),
                ));
            };
            let money_good = context.money.money_good.as_ref().map(|money| &money.good);
            for side in [from, to] {
                let has_entry = match side {
                    Denomination::Money {} | Denomination::Labour { .. } => true,
                    Denomination::Good { good } if Some(good) == money_good => true,
                    Denomination::Good { good } => rates
                        .entries
                        .iter()
                        .any(|entry| entry.good.as_ref() == Some(good)),
                    Denomination::ReckoningUnit { unit } => rates
                        .entries
                        .iter()
                        .any(|entry| entry.unit.as_ref() == Some(unit)),
                };
                if !has_entry {
                    return Err(FieldError::new(
                        "table",
                        format!("the rate table `{table}` has no entry for {side}"),
                    ));
                }
            }
            Ok(())
        }
        Conversion::Market { factor } => {
            if let Some(unit) = [from, to]
                .into_iter()
                .find(|side| matches!(side, Denomination::ReckoningUnit { .. }))
            {
                return Err(FieldError::new(
                    "",
                    format!("{unit} has no market price, so it is converted by a rate table"),
                ));
            }
            if factor.get() == 0 {
                return Err(FieldError::new("factor", "a factor is at least 1"));
            }
            Ok(())
        }
    }
}

fn check_delivery(delivery: &Delivery) -> Result<(), FieldError> {
    if let Some(distance) = &delivery.distance {
        if delivery.carriage == Some(Party::Payee) {
            return Err(FieldError::new(
                "distance",
                "the payee bears the carriage, so the payer has no duty to carry",
            ));
        }
        if delivery.place == (DeliveryPlace::Payer {}) {
            return Err(FieldError::new(
                "distance",
                "the goods are delivered at the payer's, so the payer carries them nowhere",
            ));
        }
        if distance.get() == 0 {
            return Err(FieldError::new(
                "distance",
                "a distance is at least 1 metre",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

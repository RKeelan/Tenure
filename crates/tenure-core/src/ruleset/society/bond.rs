//! Bonds (mechanism M26): the kinds of bond by which a master holds a person's labour, each
//! attached to the status its persons hold. `docs/specs/ruleset.md` specifies the encoding.
//!
//! A bond says how a person enters it, the price at which a person under it is sold or valued,
//! what the master may do with the person, whether the outside world buys, how long it lasts, who
//! stands for it, and whether the person may live apart. How a person leaves a bond, by
//! redemption, at the end of its term or otherwise, is a status transition, and a bond is checked
//! to have one for each way it ends.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Birth, Sex, SocietySection, at_least_one, check_bounds, is_false};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms, TermsContext};
use crate::ruleset::ordered::{check_uncovered, covers_one};
use crate::ruleset::switch::at_most;

/// A kind of bond, by which a master (a household, an actor or an institutional household) holds
/// a person's labour. Each bond of the kind is a row of run state joining a person and a master.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    /// The bond's identifier.
    pub id: Id,
    /// The status that a person under the bond holds in its dimension, which is bondable.
    pub status: Id,
    /// The ways a person enters the bond, at least one, each kind given once.
    pub entry: Vec<Entry>,
    /// The price at which a person under the bond is sold, valued or redeemed. Given if the bond
    /// is entered by purchase or sale, the master may sell or pledge the person, the outside world
    /// buys, or the price is repaid at the end of the term and the bond is entered other than for
    /// a debt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Price>,
    /// What the master may do with the person, each given once. Absent, the master may do none of
    /// them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub powers: Vec<Power>,
    /// Whether, and where, the outside world buys persons under the bond. Absent, it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_sale: Option<OutsideSale>,
    /// How long the bond lasts. Absent, it has no term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<Term>,
    /// Whether a group of households stands for the bond jointly, keeping a person under it in
    /// the master's service and replacing one who dies or is redeemed, a duty that passes to
    /// their descendants; false if absent, when the person alone stands for it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub joint: bool,
    /// Whether the master may grant the person a fund of money to manage; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub fund: bool,
    /// Whether the person may head a household that lives apart from the master's, and what it
    /// gives the master. Absent, the person lives in the master's household.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apart: Option<Apart>,
}

impl Declared for Bond {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A way a person enters a bond.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Entry {
    /// Purchase from the outside world (M23), up to a yearly number the scenario gives.
    Purchase {
        /// The gateways at which persons are bought, each given once. Absent, any gateway.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        gateways: Vec<Id>,
    },
    /// Birth to a mother under the bond, whose master the child serves.
    Birth {},
    /// Sale by a household of a member or of its head, as a step of its recourse (M50). The
    /// price goes to the household.
    Sale {
        /// The members a household may sell, at least one, each given once.
        who: Vec<Member>,
    },
    /// The pledge of a member of a debtor's household, or of the debtor, as the security of a
    /// loan (M49), serving the creditor in place of interest.
    Pledge {
        /// The members a debtor may pledge, at least one, each given once.
        who: Vec<Member>,
    },
    /// Default on a loan (M49), on which the creditor takes a member of the debtor's household,
    /// or the debtor, into service.
    #[serde(rename = "default")]
    LoanDefault {
        /// The members a creditor may take, at least one, each given once.
        who: Vec<Member>,
    },
    /// A sentence.
    Sentence {},
    /// Captives delivered to an actor by a campaign (M59).
    Captives {},
}

impl Entry {
    /// The entry's kind, as the JSON names it.
    fn kind(&self) -> &'static str {
        match self {
            Self::Purchase { .. } => "purchase",
            Self::Birth {} => "birth",
            Self::Sale { .. } => "sale",
            Self::Pledge { .. } => "pledge",
            Self::LoanDefault { .. } => "default",
            Self::Sentence {} => "sentence",
            Self::Captives {} => "captives",
        }
    }
}

/// A member of a household who may be sold, pledged or taken into a bond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Member {
    /// The head of the household.
    Head,
    /// The head's spouse.
    Spouse,
    /// A child of the head.
    Child,
}

/// What a master may do with a person under a bond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Power {
    /// Sell the person to another master.
    Sell,
    /// Leave the person by will. A bond the master may not bequeath does not pass with the
    /// master's estate.
    Bequeath,
    /// Pledge the person as security for a loan (M49).
    Pledge,
    /// Hire the person out, taking the wage (M31).
    HireOut,
}

/// The price of a person under a bond, as sums by sex, age and occupation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Price {
    /// The terms on which the price is stated and paid (M7). Its denomination is not days of
    /// labour.
    pub terms: ObligationTerms,
    /// The sums, tried in order: a person's price is the first whose conditions the person
    /// meets. The last has no condition.
    pub sums: Vec<PriceSum>,
}

/// A sum of a bond's price, for the persons who meet its conditions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PriceSum {
    /// The person's sex. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// Bounds on the person's age in years. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// The person's occupation (M30), for a skill the price reflects. Absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occupation: Option<Id>,
    /// The sum in the unit of the terms' denomination, at least 1: base units of money,
    /// thousandths of a good's SI unit, items of a counted good, or thousandths of a reckoning
    /// unit. Given if and only if there are no day wages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Number<i64>>,
    /// The sum as a multiple of the reference day wage of the person's labour group (M32), in
    /// thousandths of a day wage, from 1 to 10,000,000, for terms in money. Given if and only if
    /// there is no amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_wages: Option<Number<u32>>,
}

/// The most day wages a sum of a bond's price is, in thousandths of a day wage.
pub const MAX_DAY_WAGES: u32 = 10_000_000;

impl PriceSum {
    /// Whether the sum gives no condition, so that every person meets it.
    fn is_unconditional(&self) -> bool {
        self.sex.is_none() && self.age.is_none() && self.occupation.is_none()
    }
}

/// Bounds on a person's age in years: at least one, and when both are given, the lower below the
/// upper.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgeBounds {
    /// The least age that meets the bounds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<Number<u32>>,
    /// The age that meets the bounds is below this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<Number<u32>>,
}

impl AgeBounds {
    /// The bounds' values, without their notes and sources.
    pub(crate) fn values(&self) -> (Option<u32>, Option<u32>) {
        (
            self.at_least.as_ref().map(Number::get),
            self.below.as_ref().map(Number::get),
        )
    }

    /// Whether every age that `later` admits, or any age where it is absent, is one that
    /// `earlier` admits, or any age where it is absent.
    pub(crate) fn covers(earlier: Option<&Self>, later: Option<&Self>) -> bool {
        let (earlier_least, earlier_below) = earlier.map_or((None, None), Self::values);
        let (later_least, later_below) = later.map_or((None, None), Self::values);
        earlier_least.unwrap_or(0) <= later_least.unwrap_or(0)
            && match (earlier_below, later_below) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(earlier), Some(later)) => later <= earlier,
            }
    }

    /// Checks that the bounds give at least one bound and admit some age, for persons who, as
    /// `admitted` says, fall in a group or may hold an office.
    pub(crate) fn check(&self, admitted: &str) -> Result<(), FieldError> {
        let (at_least, below) = self.values();
        check_bounds(at_least.map(i64::from), below.map(i64::from))?;
        if below == Some(0) {
            return Err(FieldError::new(
                "below",
                format!("no age is below 0, so no person {admitted}"),
            ));
        }
        Ok(())
    }
}

/// The sale of persons under a bond to the outside world (M23), which pays the price under its
/// terms at a gateway, where the person leaves the map.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutsideSale {
    /// The gateways at which the outside world buys, at least one, each given once.
    pub gateways: Vec<Id>,
    /// The share of those sold out who are redeemed by kin or return, in thousandths, at most
    /// 1000; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub returns: Option<Number<u32>>,
}

/// How long a bond lasts: at least one of a number of years and repayment, and with both, it ends
/// at whichever comes first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Term {
    /// The years it lasts from entry, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<Number<u32>>,
    /// What the person or kin repay to end it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repaid: Option<Repayment>,
}

/// What is repaid to end a bond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Repayment {
    /// The price at which the person entered, or the debt for which the person was pledged or
    /// taken.
    Price,
    /// That, and the cost of the person's keep since.
    PriceAndKeep,
}

/// What a person under a bond who heads a household apart gives the master: at least one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    /// The share of the takings of the household's work, in thousandths, from 1 to 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub takings: Option<Number<u32>>,
    /// The labour obligation (M33) by which it owes the master days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labour: Option<Id>,
}

impl SocietySection {
    /// The declared bond `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No bond is declared with the identifier `id`.
    pub fn bond(&self, id: &Id, field: &str) -> Result<&Bond, FieldError> {
        self.bonds
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no bond `{id}`")))
    }

    /// Checks the bond `bond`, after the statuses and dimensions.
    pub(super) fn check_bond(
        &self,
        bond: &Bond,
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        self.check_bond_status(bond)?;
        check_entry(bond)?;
        if let Some(price) = &bond.price {
            check_price(price, context).map_err(|error| error.within("price"))?;
        } else if let Some(reason) = needs_price(bond) {
            return Err(FieldError::new(
                "price",
                format!("the bond has no price, and {reason}"),
            ));
        }
        for (at, power) in bond.powers.iter().enumerate() {
            if bond.powers[..at].contains(power) {
                return Err(FieldError::new(
                    format!("powers[{at}]"),
                    "the power is given twice",
                ));
            }
            if *power == Power::HireOut && self.status(&bond.status, "status")?.own_wages {
                return Err(FieldError::new(
                    format!("powers[{at}]"),
                    format!(
                        "a master who hires out a person takes the wage, and the status `{}` \
                         receives its own wages",
                        bond.status
                    ),
                ));
            }
        }
        if let Some(sale) = &bond.outside_sale {
            check_gateways(&sale.gateways, "gateways")
                .map_err(|error| error.within("outside_sale"))?;
            if let Some(returns) = &sale.returns {
                at_most(returns, 1000, "a share in thousandths")
                    .map_err(|error| error.within("outside_sale.returns"))?;
            }
        }
        if let Some(term) = &bond.term {
            match (&term.years, &term.repaid) {
                (None, None) => return Err(FieldError::new("term", "it gives no term")),
                (Some(years), _) => at_least_one(years, "a term in years")
                    .map_err(|error| error.within("term.years"))?,
                (None, Some(_)) => {}
            }
        }
        if bond.joint
            && !bond
                .entry
                .iter()
                .any(|entry| matches!(entry, Entry::Sale { .. }))
        {
            return Err(FieldError::new(
                "joint",
                "households stand jointly for a member they sold, so the bond is entered by sale",
            ));
        }
        if let Some(apart) = &bond.apart {
            match (&apart.takings, &apart.labour) {
                (None, None) => {
                    return Err(FieldError::new(
                        "apart",
                        "a household apart gives the master a share of its takings or days of \
                         labour, and it gives neither",
                    ));
                }
                (Some(takings), _) => {
                    let within = |error: FieldError| error.within("apart.takings");
                    at_least_one(takings, "a share of takings").map_err(within)?;
                    at_most(takings, 1000, "a share in thousandths").map_err(within)?;
                }
                (None, Some(_)) => {}
            }
        }
        self.check_bond_exits(bond)
    }

    /// Checks the status of the bond `bond`: it is declared and bondable, it is not one a person
    /// takes when nothing else gives one, or by a draw at birth, and it passes to children if and
    /// only if the bond is entered by birth, from the mother.
    fn check_bond_status(&self, bond: &Bond) -> Result<(), FieldError> {
        let status = self.status(&bond.status, "status")?;
        if !status.bondable {
            return Err(FieldError::new(
                "status",
                format!("the status `{}` is not bondable", status.id),
            ));
        }
        let Some(dimension) = self.dimensions.get(status.dimension.as_str()) else {
            // The status is checked first, so its dimension is declared.
            return Ok(());
        };
        if dimension.default == status.id {
            return Err(FieldError::new(
                "status",
                format!(
                    "`{}` is the default of the dimension `{}`, which a person holds with no \
                     master",
                    status.id, dimension.id
                ),
            ));
        }
        if let Birth::Drawn { shares, .. } = &dimension.birth
            && shares.iter().any(|share| share.status == status.id)
        {
            return Err(FieldError::new(
                "status",
                format!(
                    "`{}` is drawn at birth in the dimension `{}`, so a child would hold it with \
                     no master",
                    status.id, dimension.id
                ),
            ));
        }
        let by_birth = bond
            .entry
            .iter()
            .position(|entry| matches!(entry, Entry::Birth {}));
        match by_birth {
            Some(at) if !status.passes_to_children => Err(FieldError::new(
                format!("entry[{at}]"),
                format!(
                    "a child is born under the bond only if it takes the status `{}`, which ends \
                     with its holder",
                    status.id
                ),
            )),
            Some(at) if dimension.birth != (Birth::Mother {}) => Err(FieldError::new(
                format!("entry[{at}]"),
                format!(
                    "a child born under the bond serves its mother's master, so the dimension \
                     `{}` takes a child's status from the mother",
                    dimension.id
                ),
            )),
            None if status.passes_to_children => Err(FieldError::new(
                "status",
                format!(
                    "`{}` passes to children, and the bond is not entered by birth, so a child \
                     would hold it with no master",
                    status.id
                ),
            )),
            _ => Ok(()),
        }
    }
}

/// Checks a bond's ways of entry: there is one, no kind is given twice, and each list of members
/// and gateways is given once each.
fn check_entry(bond: &Bond) -> Result<(), FieldError> {
    if bond.entry.is_empty() {
        return Err(FieldError::new("entry", "no one can enter the bond"));
    }
    for (at, entry) in bond.entry.iter().enumerate() {
        let field = format!("entry[{at}]");
        if bond.entry[..at]
            .iter()
            .any(|earlier| discriminant(earlier) == discriminant(entry))
        {
            return Err(FieldError::new(
                field,
                format!("entry by `{}` is given twice", entry.kind()),
            ));
        }
        match entry {
            Entry::Purchase { gateways } => {
                check_unique(gateways, "gateways").map_err(|error| error.within(&field))?;
            }
            Entry::Sale { who } | Entry::Pledge { who } | Entry::LoanDefault { who } => {
                check_members(who).map_err(|error| error.within(&field))?;
            }
            Entry::Birth {} | Entry::Sentence {} | Entry::Captives {} => {}
        }
    }
    Ok(())
}

/// Checks a list of members: there is one, and none is given twice.
fn check_members(who: &[Member]) -> Result<(), FieldError> {
    if who.is_empty() {
        return Err(FieldError::new("who", "it names no member"));
    }
    for (at, member) in who.iter().enumerate() {
        if who[..at].contains(member) {
            return Err(FieldError::new(
                format!("who[{at}]"),
                "the member is given twice",
            ));
        }
    }
    Ok(())
}

/// Checks a list of gateways: there is one, and none is given twice.
fn check_gateways(gateways: &[Id], field: &str) -> Result<(), FieldError> {
    if gateways.is_empty() {
        return Err(FieldError::new(field, "it names no gateway"));
    }
    check_unique(gateways, field)
}

/// Why the bond `bond` needs a price, if it does.
fn needs_price(bond: &Bond) -> Option<&'static str> {
    let entered_by = |kind: &str| bond.entry.iter().any(|entry| entry.kind() == kind);
    if entered_by("purchase") || entered_by("sale") {
        Some("a person enters it by purchase or sale")
    } else if bond
        .powers
        .iter()
        .any(|power| matches!(power, Power::Sell | Power::Pledge))
    {
        Some("the master may sell or pledge a person under it")
    } else if bond.outside_sale.is_some() {
        Some("the outside world buys persons under it")
    } else if bond.term.as_ref().is_some_and(|term| term.repaid.is_some())
        && bond
            .entry
            .iter()
            .any(|entry| !matches!(entry, Entry::Pledge { .. } | Entry::LoanDefault { .. }))
    {
        Some("it ends when the price is repaid, and a person enters it other than for a debt")
    } else {
        None
    }
}

/// Checks a bond's price: its terms, which are not in days of labour, and its sums.
fn check_price(price: &Price, context: &TermsContext<'_>) -> Result<(), FieldError> {
    if matches!(price.terms.denomination, Denomination::Labour { .. }) {
        return Err(FieldError::new(
            "terms.denomination",
            "a price is paid, and days of labour are served, not paid",
        ));
    }
    price
        .terms
        .check(context)
        .map_err(|error| error.within("terms"))?;
    if price.sums.is_empty() {
        return Err(FieldError::new("sums", "the price gives no sum"));
    }
    for (at, sum) in price.sums.iter().enumerate() {
        let field = format!("sums[{at}]");
        if sum.is_unconditional() != (at + 1 == price.sums.len()) {
            return Err(FieldError::new(
                field,
                if sum.is_unconditional() {
                    "a sum without a condition is met by every person, so it can only be the last"
                } else {
                    "the last sum has no condition, so that every person has a price"
                },
            ));
        }
        if let Some(age) = &sum.age {
            check_bounds(
                age.at_least.as_ref().map(|age| i64::from(age.get())),
                age.below.as_ref().map(|age| i64::from(age.get())),
            )
            .map_err(|error| error.within(&format!("{field}.age")))?;
        }
        check_uncovered(&price.sums, at, "sums", "sum", |earlier, later| {
            covers_one(earlier.sex.as_ref(), later.sex.as_ref())
                && AgeBounds::covers(earlier.age.as_ref(), later.age.as_ref())
                && covers_one(earlier.occupation.as_ref(), later.occupation.as_ref())
        })
        .map_err(|error| error.within(&field))?;
        match (&sum.amount, &sum.day_wages) {
            (Some(amount), None) => {
                if amount.get() < 1 {
                    return Err(FieldError::new(
                        format!("{field}.amount"),
                        "a sum is at least 1",
                    ));
                }
            }
            (None, Some(day_wages)) => {
                let within = |error: FieldError| error.within(&format!("{field}.day_wages"));
                if price.terms.denomination != (Denomination::Money {}) {
                    return Err(within(FieldError::new(
                        "",
                        format!(
                            "a day wage is a sum of money, so a price in day wages is in money, \
                             not {}",
                            price.terms.denomination
                        ),
                    )));
                }
                at_least_one(day_wages, "a number of day wages").map_err(within)?;
                at_most(
                    day_wages,
                    MAX_DAY_WAGES,
                    "a number of day wages in thousandths",
                )
                .map_err(within)?;
            }
            _ => {
                return Err(FieldError::new(
                    field,
                    "a sum gives an amount or a number of day wages, exactly one",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

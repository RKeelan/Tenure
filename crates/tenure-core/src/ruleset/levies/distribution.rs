//! Distributions (M46): transfers of a good or of money from an actor to eligible households, at
//! a price that may be nothing, with what is given and how much, when it is collected, who is
//! eligible, the form of the list or the stock it is given from, when it is open, and where it is
//! collected.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::direct::positive;
use super::{LevyOccasion, Sections, share};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::actors::Purpose;
use crate::ruleset::calendar::{DateExpr, check_unique};
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::markets::{Channel, MarketsSection};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::{UnitPrice, positive_money};
use crate::ruleset::number::Number;
use crate::ruleset::society::{AgeBounds, Sex, check_bounds, check_dates};
use crate::ruleset::switch::{SwitchCondition, Switched};

/// A distribution (M46): a good, the goods of a need, or money, given by an actor to eligible
/// households on the days of collection, at a price that may be nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Distribution {
    /// Its identifier.
    pub id: Id,
    /// The kind of actor (M35) that gives it, in the jurisdiction of each actor of the kind.
    pub actor_kind: Id,
    /// What it gives.
    pub gives: Given,
    /// How much each household or person receives at each collection, at least 1: thousandths of
    /// the good's SI unit or items, thousandths of a unit of the need, or base units of money.
    pub quantity: Number<i64>,
    /// Whom the quantity is for.
    pub per: Per,
    /// What a child receives in place of the quantity, for a distribution to each person. Absent,
    /// a child receives as much as anyone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child: Option<ChildShare>,
    /// The days of collection, at least one, each given once. The household's trip to collect is
    /// spread over the days to the next.
    pub collection: Vec<DateExpr>,
    /// The price a household pays for what it receives, for a good. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<UnitPrice>,
    /// Who is eligible, every condition given holding. Absent, every household in the
    /// jurisdiction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eligible: Option<Eligible>,
    /// Whether it is given to the holders of places on a list, to all who are eligible up to the
    /// stock on hand, or with a budget that buys the good.
    pub form: DistributionForm,
    /// When it is open. Absent, always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<Opening>,
    /// Where it is collected.
    pub facility: Facility,
}

impl Declared for Distribution {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a distribution gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Given {
    /// A good (M9), in the form it is given in, such as grain, bread or cooked food, each a good
    /// of its own.
    Good {
        /// The good.
        good: Id,
    },
    /// The goods of a need (M11), any of its members.
    Need {
        /// The need.
        need: Id,
    },
    /// Money, from the actor's fund.
    Money {},
}

/// Whom a distribution's quantity is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Per {
    /// Each household, or each place on a list, which a household holds.
    Household,
    /// Each eligible person of the household.
    Person,
}

/// What a child receives from a distribution to each person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChildShare {
    /// The age, in years, at least 1, below which a person is a child.
    pub below: Number<u32>,
    /// The share of the quantity a child receives, in thousandths, from 1 to 999.
    pub share: Number<u32>,
}

/// Who is eligible for a distribution, every condition given holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Eligible {
    /// The statuses (M25) of eligible persons, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The sex of eligible persons. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// The bounds on eligible persons' age, in years. Absent, any age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<AgeBounds>,
    /// Whether only those resident in the jurisdiction are eligible; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub residents: bool,
    /// The classes (M27) of eligible households, by rank or by need, each given once. Absent,
    /// any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// Whether only households with no earner are eligible, a test of need; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_earner: bool,
    /// The classes whose households are never eligible, each given once, none of `classes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<Id>,
}

/// The form of a distribution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DistributionForm {
    /// A list of places, each held by an eligible household.
    List {
        /// The most places on the list, at least 1.
        cap: Number<u32>,
        /// How a vacant place is filled.
        vacancy: Vacancy,
        /// Whether a place can be sold or left by will; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        transferable: bool,
    },
    /// Open to all who are eligible, as far as the stock on hand goes, or for money as far as
    /// the fund's charge for it goes.
    Open {},
    /// A budget in money with which the actor buys the good (M17) for each collection, as far
    /// as it goes.
    Budget {
        /// The money for each collection, in base units of the money of account, at least 1.
        money: Number<Money>,
    },
}

/// How a vacant place on a distribution's list is filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Vacancy {
    /// By lot among eligible applicants.
    Lot,
    /// By an eligible member of the late holder's household first, and otherwise by lot.
    Household,
}

/// When a distribution is open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Opening {
    /// On marks of the calendar.
    Marks {
        /// The marks, at least one, each given once.
        marks: Vec<Id>,
    },
    /// On an occasion, as a levy's occasion (M42) is defined, other than a fund's deficit.
    Occasion {
        /// The occasion.
        occasion: LevyOccasion,
    },
    /// While a switch (M3) has some values, as one set by a trigger.
    Switch {
        /// The switch and its values.
        on: SwitchCondition,
    },
}

/// Where a distribution is collected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Facility {
    /// The kind of establishment (M30) of the facility, which the actor runs.
    pub establishment_kind: Id,
    /// The distance in metres, at least 1, within which households collect at a facility.
    /// Absent, every eligible household of the jurisdiction collects at its nearest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catchment: Option<Number<u32>>,
}

impl Distribution {
    /// Whether it gives goods from the actor's stock, as one of a good or a need that does not
    /// buy them with a budget does.
    #[must_use]
    pub fn from_stock(&self) -> bool {
        !matches!(self.gives, Given::Money {})
            && !matches!(self.form, DistributionForm::Budget { .. })
    }
}

/// Checks a distribution, in the order of its fields.
pub(super) fn check_distribution(
    distribution: &Distribution,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    sections
        .actors
        .actor_kind(&distribution.actor_kind, "actor_kind")?;
    check_given(&distribution.gives, sections).map_err(|error| error.within("gives"))?;
    positive(&distribution.quantity, "quantity")?;
    if let Some(child) = &distribution.child {
        let within = |error: FieldError| error.within("child");
        if distribution.per != Per::Person {
            return Err(within(FieldError::new(
                "",
                "the distribution is to each household, so no child receives a share of its own",
            )));
        }
        at_least_one(&child.below, "an age").map_err(|error| within(error.within("below")))?;
        share(&child.share, 999, "a share", "share").map_err(within)?;
    }
    if distribution.collection.is_empty() {
        return Err(FieldError::new(
            "collection",
            "it gives no day of collection, so nothing is collected",
        ));
    }
    for (at, date) in distribution.collection.iter().enumerate() {
        let field = format!("collection[{at}]");
        check_dates(date, sections.terms, sections.production)
            .map_err(|error| error.within(&field))?;
        if distribution.collection[..at].contains(date) {
            return Err(FieldError::new(field, "the date is already given"));
        }
    }
    if let Some(price) = &distribution.price {
        if !matches!(distribution.gives, Given::Good { .. }) {
            return Err(FieldError::new(
                "price",
                "only a good is given at a price, and the distribution gives none",
            ));
        }
        price.check().map_err(|error| error.within("price"))?;
    }
    if let Some(eligible) = &distribution.eligible {
        check_eligibility(eligible, distribution.per, sections)
            .map_err(|error| error.within("eligible"))?;
    }
    check_form(distribution).map_err(|error| error.within("form"))?;
    if let Some(open) = &distribution.open {
        check_opening(open, sections).map_err(|error| error.within("open"))?;
    }
    let facility = &distribution.facility;
    sections
        .work
        .establishment_kind(&facility.establishment_kind, "facility.establishment_kind")?;
    if let Some(catchment) = &facility.catchment {
        at_least_one(catchment, "a distance")
            .map_err(|error| error.within("facility.catchment"))?;
    }
    check_supply(distribution, sections)
}

/// Checks what a distribution gives: a declared good that is neither a flow good nor the money
/// good, or a declared need.
fn check_given(given: &Given, sections: &Sections<'_>) -> Result<(), FieldError> {
    match given {
        Given::Good { good } => {
            if sections.terms.goods.good(good, "good")?.is_flow() {
                return Err(FieldError::new(
                    "good",
                    format!("`{good}` is a flow good, which is used where it is drawn"),
                ));
            }
            if sections
                .terms
                .money
                .money_good
                .as_ref()
                .is_some_and(|money| money.good == *good)
            {
                return Err(FieldError::new(
                    "good",
                    format!("`{good}` is the money good, which a grant of money gives"),
                ));
            }
        }
        Given::Need { need } => {
            if sections.terms.goods.needs.get(need.as_str()).is_none() {
                return Err(FieldError::new(
                    "need",
                    format!("there is no need `{need}`"),
                ));
            }
        }
        Given::Money {} => {}
    }
    Ok(())
}

/// Checks who is eligible for a distribution to each household or person, as `per` says: at
/// least one condition; declared statuses and classes, each given once; a sex and an age only of
/// persons, with bounds that check; and excluded classes that are not eligible ones.
fn check_eligibility(
    eligible: &Eligible,
    per: Per,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if eligible.statuses.is_empty()
        && eligible.sex.is_none()
        && eligible.age.is_none()
        && !eligible.residents
        && eligible.classes.is_empty()
        && !eligible.no_earner
        && eligible.excluded.is_empty()
    {
        return Err(FieldError::new(
            "",
            "it gives no condition, so it is the same as giving none",
        ));
    }
    let society = sections.society;
    check_unique(&eligible.statuses, "statuses")?;
    for (at, status) in eligible.statuses.iter().enumerate() {
        society.status(status, &format!("statuses[{at}]"))?;
    }
    let field = match (eligible.sex.is_some(), eligible.age.is_some()) {
        (true, _) => Some("sex"),
        (false, true) => Some("age"),
        (false, false) => None,
    };
    if let Some(field) = field
        && per == Per::Household
    {
        return Err(FieldError::new(
            field,
            "a household has no sex or age, so only a distribution to each person tests them",
        ));
    }
    if let Some(age) = &eligible.age {
        let (at_least, below) = age.values();
        check_bounds(at_least.map(i64::from), below.map(i64::from))
            .map_err(|error| error.within("age"))?;
    }
    check_unique(&eligible.classes, "classes")?;
    for (at, class) in eligible.classes.iter().enumerate() {
        society.class(class, &format!("classes[{at}]"))?;
    }
    check_unique(&eligible.excluded, "excluded")?;
    for (at, class) in eligible.excluded.iter().enumerate() {
        let field = format!("excluded[{at}]");
        society.class(class, &field)?;
        if eligible.classes.contains(class) {
            return Err(FieldError::new(
                field,
                format!("`{class}` is an eligible class, so it is not also excluded"),
            ));
        }
    }
    Ok(())
}

/// Checks a distribution's form: a list has at least one place, and a budget buys a good.
fn check_form(distribution: &Distribution) -> Result<(), FieldError> {
    match &distribution.form {
        DistributionForm::List { cap, .. } => {
            at_least_one(cap, "a number of places").map_err(|error| error.within("cap"))
        }
        DistributionForm::Open {} => Ok(()),
        DistributionForm::Budget { money } => {
            if !matches!(distribution.gives, Given::Good { .. }) {
                return Err(FieldError::new(
                    "kind",
                    "a budget buys a good, and the distribution gives none",
                ));
            }
            positive_money(money, "a budget").map_err(|error| error.within("money"))
        }
    }
}

/// Checks when a distribution is open: on declared marks, each given once; on an occasion other
/// than a fund's deficit, a chance being from 1 to 999; or while a switch has values that check.
fn check_opening(open: &Opening, sections: &Sections<'_>) -> Result<(), FieldError> {
    match open {
        Opening::Marks { marks } => {
            if marks.is_empty() {
                return Err(FieldError::new("marks", "it gives no mark"));
            }
            check_unique(marks, "marks")?;
            for (at, mark) in marks.iter().enumerate() {
                if sections.terms.calendar.marks.get(mark.as_str()).is_none() {
                    return Err(FieldError::new(
                        format!("marks[{at}]"),
                        format!("there is no mark `{mark}`"),
                    ));
                }
            }
        }
        Opening::Occasion { occasion } => match occasion {
            LevyOccasion::Chance { chance } => {
                share(chance, 999, "a chance", "occasion.chance")?;
            }
            LevyOccasion::Deficit {} => {
                return Err(FieldError::new(
                    "occasion.kind",
                    "a fund's deficit rule draws money in, and a distribution gives it out",
                ));
            }
            LevyOccasion::Scenario { .. } => {}
        },
        Opening::Switch { on } => {
            on.check(sections.terms.switches)
                .map_err(|error| error.within("on"))?;
        }
    }
    Ok(())
}

/// Checks that a distribution of money or with a budget is paid for by a charge of a fund of its
/// kind of actor. One from stock is checked against the stockholding rules that supply it by
/// [`check_stocked`], in the final pass, once their owners are resolved.
fn check_supply(distribution: &Distribution, sections: &Sections<'_>) -> Result<(), FieldError> {
    if distribution.from_stock() {
        return Ok(());
    }
    let kind = &distribution.actor_kind;
    let paid = sections
        .actors
        .actor_kind(kind, "actor_kind")?
        .funds
        .iter()
        .any(|fund| {
            fund.charges.iter().any(|charge| {
                matches!(&charge.purpose, Purpose::Distribution { distribution: id } if *id == distribution.id)
            })
        });
    if !paid {
        return Err(FieldError::new(
            "form",
            format!(
                "the distribution gives money or buys the good, and no charge of a fund of \
                 `{kind}` pays for it"
            ),
        ));
    }
    Ok(())
}

/// Checks that a distribution from stock is supplied by a stockholding rule (M19) of `markets`
/// whose channel names it, which the final pass has resolved as a rule of a fund of its kind of
/// actor.
pub(super) fn check_stocked(
    distribution: &Distribution,
    markets: &MarketsSection,
) -> Result<(), FieldError> {
    if !distribution.from_stock() {
        return Ok(());
    }
    let supplied = markets.stockholding.as_ref().is_some_and(|stockholding| {
        stockholding.rules.iter().any(|rule| {
            rule.channel.as_ref().is_some_and(|channel| {
                channels(channel)
                    .into_iter()
                    .any(|(_, channel)| names(channel, &distribution.id))
            })
        })
    });
    if supplied {
        Ok(())
    } else {
        Err(FieldError::new(
            "form",
            format!(
                "the distribution gives goods from stock, and no stockholding rule of a fund of \
                 `{}` lets stock go to it",
                distribution.actor_kind
            ),
        ))
    }
}

/// Whether the channel `channel` is to the distribution `id`.
fn names(channel: &Channel, id: &Id) -> bool {
    matches!(channel, Channel::Distribution { distribution } if distribution == id)
}

/// Each value that a stockholding rule's channel takes, with the field it is given in, relative to
/// the channel.
pub(crate) fn channels(channel: &Switched<Channel>) -> Vec<(String, &Channel)> {
    match channel {
        Switched::Fixed(channel) => vec![(String::new(), channel)],
        Switched::BySwitch(by) => by
            .values
            .iter()
            .map(|(value, channel)| (format!(".values.{value}"), channel))
            .chain(
                by.default
                    .iter()
                    .map(|channel| (".default".to_owned(), channel)),
            )
            .collect(),
    }
}

#[cfg(test)]
mod tests;

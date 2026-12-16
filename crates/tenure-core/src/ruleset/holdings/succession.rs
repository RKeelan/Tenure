//! Succession (M41): the rules by which an estate is divided when a household head dies, by
//! status or class for the estate as a whole, and by tenure for a holding, the tenure's rule
//! coming first.
//!
//! Whether a holding may be divided, and down to what size, is the tenure's right to divide;
//! whether it may be left by will is its right to bequeath. Manumission at a master's death is a
//! transition prompted by the master's death, and a bond passes with the estate where the master
//! may bequeath it. None of these is stated here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::assessment::covers;
use super::{Context, Tenure};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::number::Number;
use crate::ruleset::society::{SocietySection, Status};
use crate::ruleset::switch::at_most;
use estate::check_minority;
pub(super) use estate::reaches;

mod estate;

pub use estate::{
    Claim, Debts, DivisionInLife, MarriagePayment, MarriagePortion, Minority, NoHeir, Portioned,
};

/// A rule of succession for the estates of the households it applies to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EstateRule {
    /// The statuses (M25), each given once, of which the head holds one. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The classes (M27), each given once, of which the household is in one. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// How the children share the estate.
    pub children: Children,
    /// What the spouse, or a child of some statuses, takes in place of a share by `children`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provisions: Vec<Provision>,
    /// The free part, the share of the estate the head may leave to actors and purposes, in
    /// thousandths from 1 to 1000. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free: Option<Number<u32>>,
    /// The adoption of an heir by a head with no child. Absent, none adopts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adoption: Option<Adoption>,
    /// How long the heirs first hold the estate undivided, as one household. Absent, it is
    /// divided at once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undivided: Option<Undivided>,
    /// The former master's share of a freed person's estate, in thousandths from 1 to 1000, taken
    /// before the free part. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master: Option<Number<u32>>,
    /// What a child takes from the household at marriage. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portion: Option<MarriagePortion>,
    /// The payment the household makes to a bride's household at a son's marriage, at a
    /// `marriage` rung of its ladder of wants. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<MarriagePayment>,
    /// The division of households above an assessment band among their sons in the head's life.
    /// Absent, none divides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub division: Option<DivisionInLife>,
    /// How far the debts pass to the heirs. Absent, only as far as the estate goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debts: Option<Debts>,
    /// Where an estate without an heir goes, other than its holdings with a superior.
    pub no_heir: NoHeir,
    /// A superior's claim on the goods of a head who leaves no heir living in the household.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<Claim>,
}

impl EstateRule {
    /// Whether the rule gives no condition, so that it applies to every household.
    fn is_unconditional(&self) -> bool {
        self.statuses.is_empty() && self.classes.is_empty()
    }
}

/// How the children share an estate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Children {
    /// The eldest child takes it whole.
    Eldest {},
    /// The eldest son takes it whole.
    EldestSon {},
    /// The sons share it equally.
    Sons {
        /// The extra share of the eldest, in thousandths of a son's share, at least 1. Absent,
        /// none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        eldest: Option<Number<u32>>,
    },
    /// All the children share it equally.
    All {
        /// The extra share of the eldest, in thousandths of a child's share, at least 1. Absent,
        /// none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        eldest: Option<Number<u32>>,
    },
}

impl Children {
    /// Whether one child takes the estate whole.
    fn one_heir(&self) -> bool {
        matches!(self, Self::Eldest {} | Self::EldestSon {})
    }
}

/// What an heir other than by `children` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Provision {
    /// Whom it is for.
    pub heir: Beneficiary,
    /// What it gives.
    pub takes: Provided,
}

/// Whom a provision is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Beneficiary {
    /// The spouse of the head.
    Spouse {},
    /// A child who holds one of some statuses.
    Child {
        /// The statuses, at least one, each given once, none in another provision.
        statuses: Vec<Id>,
    },
}

/// What a provision gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Provided {
    /// A share of the estate left after the free part, held for life and then reverting to the
    /// heirs by `children`. A child's share is held together by all the children it is for.
    Life {
        /// The share, in thousandths from 1 to 1000, the shares for life of a rule coming to at
        /// most 1000.
        share: Number<u32>,
    },
    /// Support for life, which the other heirs owe.
    Support {},
}

/// The adoption of an heir by a head with no child.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Adoption {
    /// The share of heads with no child who adopt each year, in thousandths from 1 to 1000.
    pub rate: Number<u32>,
    /// Whom they adopt, at least one, each given once, in order of preference.
    pub of: Vec<Adoptee>,
}

/// Whom a head with no child adopts, who moves to the adopting household.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Adoptee {
    /// A younger son of another household whose head holds the same statuses.
    YoungerSon,
    /// A daughter's husband.
    SonInLaw,
}

/// How long the heirs first hold an estate undivided, as one household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Undivided {
    /// For a number of years.
    Years {
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// Until a yearly chance of division falls.
    Chance {
        /// The share of undivided estates divided each year, in thousandths from 1 to 1000.
        rate: Number<u32>,
    },
}

/// The rule of succession for a holding under a tenure, which comes before the estate's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HoldingSuccession {
    /// Whether the holding passes whole to one heir or is divided among the heirs. Absent, as the
    /// estate's rule divides the estate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passes: Option<Passing>,
    /// The least age in years, at least 1, of an heir who may hold it. Absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<Number<u32>>,
    /// How the holding is held while the heir is under the age, for a rule with an age. Absent,
    /// an heir under age is passed over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minority: Option<Minority>,
    /// Whether the heir must be able to do the service the holding owes; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub serves: bool,
    /// The superior's approval of the heir. Absent, none is needed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval: Option<Approval>,
}

/// How a holding passes to the heirs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Passing {
    /// Whole to one heir.
    Whole {
        /// The heir.
        heir: OneHeir,
    },
    /// Divided among the heirs by their shares, down to the floor of the tenure's right to
    /// divide.
    Divided {},
}

/// The one heir who takes a holding whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OneHeir {
    /// The eldest child.
    Eldest,
    /// The eldest son.
    EldestSon,
}

/// The superior's approval of the heir to a holding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    /// The share of heirs it refuses, in thousandths from 1 to 999.
    pub refused: Number<u32>,
}

/// Checks a share in thousandths from 1 to `max`, named `what`, in the field `field`.
fn share(number: &Number<u32>, max: u32, what: &str, field: &str) -> Result<(), FieldError> {
    let within = |error: FieldError| error.within(field);
    at_least_one(number, what).map_err(within)?;
    at_most(number, max, what).map_err(within)
}

/// Checks the rules of succession of estates against the statuses, classes, bonds, transitions
/// and ladders of wants of the section of society, the kinds of actor of the section of corporate
/// actors, and the section's own tenures and assessment.
pub(super) fn check_estates(rules: &[EstateRule], context: &Context<'_>) -> Result<(), FieldError> {
    if rules.is_empty() {
        return Err(FieldError::new("", "it gives no rule"));
    }
    for (at, rule) in rules.iter().enumerate() {
        check_estate(rule, at, rules, context.society)
            .and_then(|()| context.check_estate_ends(rules, at))
            .map_err(|error| error.within(&format!("[{at}]")))?;
    }
    Ok(())
}

fn check_estate(
    rule: &EstateRule,
    at: usize,
    rules: &[EstateRule],
    society: &SocietySection,
) -> Result<(), FieldError> {
    let unconditional = rule.is_unconditional();
    if unconditional != (at + 1 == rules.len()) {
        return Err(FieldError::new(
            "",
            if unconditional {
                "a rule without a condition always applies, so it can only be the last"
            } else {
                "the last rule has no condition, so that one applies to every household"
            },
        ));
    }
    if rules[..at].iter().any(|earlier| {
        covers(&earlier.statuses, &rule.statuses) && covers(&earlier.classes, &rule.classes)
    }) {
        return Err(FieldError::new(
            "",
            "an earlier rule applies wherever this one does, so this one never applies",
        ));
    }
    check_unique(&rule.statuses, "statuses")?;
    for (index, id) in rule.statuses.iter().enumerate() {
        let field = format!("statuses[{index}]");
        let status = society.status(id, &field)?;
        if !heads_household(society, status) {
            return Err(FieldError::new(
                field,
                format!(
                    "a holder of `{id}` lives in the master's household, so heads no household \
                     whose estate passes"
                ),
            ));
        }
    }
    check_unique(&rule.classes, "classes")?;
    for (index, id) in rule.classes.iter().enumerate() {
        society.class(id, &format!("classes[{index}]"))?;
    }
    if !rule.statuses.is_empty()
        && !rule.classes.is_empty()
        && !rule.classes.iter().any(|class| {
            rule.statuses
                .iter()
                .any(|status| class_admits(society, class, status))
        })
    {
        return Err(FieldError::new(
            "classes",
            "no class it names is open to a status it names, so no household meets the rule",
        ));
    }
    if let Children::Sons {
        eldest: Some(eldest),
    }
    | Children::All {
        eldest: Some(eldest),
    } = &rule.children
    {
        at_least_one(eldest, "an extra share").map_err(|error| error.within("children.eldest"))?;
    }
    check_provisions(&rule.provisions, society).map_err(|error| error.within("provisions"))?;
    if let Some(free) = &rule.free {
        share(free, 1000, "a free part", "free")?;
    }
    if let Some(adoption) = &rule.adoption {
        share(&adoption.rate, 1000, "a rate", "adoption.rate")?;
        if adoption.of.is_empty() {
            return Err(FieldError::new("adoption.of", "it names no one to adopt"));
        }
        for (index, adoptee) in adoption.of.iter().enumerate() {
            if adoption.of[..index].contains(adoptee) {
                return Err(FieldError::new(
                    format!("adoption.of[{index}]"),
                    "it is given twice",
                ));
            }
        }
    }
    if let Some(undivided) = &rule.undivided {
        if rule.children.one_heir() {
            return Err(FieldError::new(
                "undivided",
                "one child takes the estate whole, so there are no heirs to hold it undivided",
            ));
        }
        match undivided {
            Undivided::Years { years } => at_least_one(years, "a number of years")
                .map_err(|error| error.within("undivided.years"))?,
            Undivided::Chance { rate } => {
                share(rate, 1000, "a rate", "undivided.rate")?;
            }
        }
    }
    Ok(())
}

fn check_provisions(provisions: &[Provision], society: &SocietySection) -> Result<(), FieldError> {
    let mut held = 0;
    for (at, provision) in provisions.iter().enumerate() {
        let field = format!("[{at}]");
        let earlier = &provisions[..at];
        match &provision.heir {
            Beneficiary::Spouse {} => {
                if earlier
                    .iter()
                    .any(|earlier| earlier.heir == Beneficiary::Spouse {})
                {
                    return Err(FieldError::new(
                        format!("{field}.heir"),
                        "the spouse is given twice",
                    ));
                }
            }
            Beneficiary::Child { statuses } => {
                let list = format!("{field}.heir.statuses");
                if statuses.is_empty() {
                    return Err(FieldError::new(list, "it names no status"));
                }
                check_unique(statuses, &list)?;
                for (index, id) in statuses.iter().enumerate() {
                    let field = format!("{list}[{index}]");
                    let status = society.status(id, &field)?;
                    let before = earlier.iter().any(|earlier| {
                        matches!(&earlier.heir, Beneficiary::Child { statuses } if statuses.contains(id))
                    });
                    if before {
                        return Err(FieldError::new(
                            field,
                            format!("an earlier provision is for a child who holds `{id}`"),
                        ));
                    }
                    if matches!(provision.takes, Provided::Life { .. }) && !status.holds_property {
                        return Err(FieldError::new(
                            field,
                            format!(
                                "the holders of `{id}` do not hold property, so a child who holds \
                                 it holds no share for life"
                            ),
                        ));
                    }
                }
            }
        }
        if let Provided::Life { share: life } = &provision.takes {
            share(life, 1000, "a share", &format!("{field}.takes.share"))?;
            held += life.get();
            if held > 1000 {
                return Err(FieldError::new(
                    format!("{field}.takes.share"),
                    format!(
                        "the shares for life come to {held}, more than 1000, the whole of what is \
                         left after the free part"
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Whether a holder of the status `status` may head a household: it is not bondable, or its bond
/// lets the person live apart from the master.
fn heads_household(society: &SocietySection, status: &Status) -> bool {
    !status.bondable
        || society
            .bonds
            .iter()
            .any(|bond| bond.status == status.id && bond.apart.is_some())
}

/// Whether the class `class` is open to a household whose head holds the status `status`: it
/// names no status, names it, or names none of its dimension.
fn class_admits(society: &SocietySection, class: &Id, status: &Id) -> bool {
    let Some(class) = society.classes.get(class.as_str()) else {
        return false;
    };
    let dimension = |id: &Id| society.statuses.get(id.as_str()).map(|s| &s.dimension);
    class.statuses.is_empty()
        || class.statuses.contains(status)
        || !class
            .statuses
            .iter()
            .any(|id| dimension(id).is_some() && dimension(id) == dimension(status))
}

impl Context<'_> {
    /// Checks the rule of succession for holdings under the tenure `tenure`.
    pub(super) fn check_succession(
        &self,
        tenure: &Tenure,
        succession: &HoldingSuccession,
    ) -> Result<(), FieldError> {
        if !tenure.term.outlasts_the_holder() {
            return Err(FieldError::new(
                "",
                "the term does not outlast the holder, so no holding under it passes to an heir",
            ));
        }
        if !tenure.admits_households() {
            return Err(FieldError::new(
                "",
                "only actors hold under the tenure, and an actor has no heirs",
            ));
        }
        if *succession == HoldingSuccession::default() {
            return Err(FieldError::new("", "it gives no rule"));
        }
        if succession.passes == Some(Passing::Divided {})
            && tenure
                .rights
                .as_ref()
                .and_then(|rights| rights.divide.as_ref())
                .is_none()
        {
            return Err(FieldError::new(
                "passes",
                "the tenure gives no right to divide, so a holding under it is not divided",
            ));
        }
        if let Some(age) = &succession.age {
            at_least_one(age, "an age").map_err(|error| error.within("age"))?;
        }
        if let Some(minority) = &succession.minority {
            check_minority(tenure, succession.age.is_some(), minority)
                .map_err(|error| error.within("minority"))?;
        }
        if succession.serves && !self.owes_service(&tenure.id) {
            return Err(FieldError::new(
                "serves",
                "no labour obligation arises from holdings of the tenure, so there is no service \
                 for the heir to do",
            ));
        }
        if let Some(approval) = &succession.approval {
            if !tenure.has_superior() {
                return Err(FieldError::new(
                    "approval",
                    "the tenure is held of no one, so there is no superior to approve the heir",
                ));
            }
            share(
                &approval.refused,
                999,
                "a share refused",
                "approval.refused",
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

//! What a rule of succession (M41) gives besides the heirs' shares: the former master's share of a
//! freed person's estate, portions at marriage and the payment at a son's marriage, division in
//! life, debts, an estate without an heir, and a superior's claim on an unfree person's goods;
//! and the minority of an heir to a holding.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::Context;
use super::super::assessment::Need;
use super::{EstateRule, Tenure, class_admits, heads_household, share};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::goods::is_false;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::ordered::covers;
use crate::ruleset::society::{Class, SocietySection, Status, Want};

/// What a child takes from the household at marriage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarriagePortion {
    /// The children who take one.
    pub to: Portioned,
    /// The share of the household's wealth at the marriage, in thousandths from 1 to 999.
    pub share: Number<u32>,
    /// Whether it is counted against the child's share of the estate; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub counted: bool,
    /// Whether a daughter's portion stays her own and passes to her children; false if absent,
    /// when it passes to her husband's household.
    #[serde(default, skip_serializing_if = "is_false")]
    pub kept: bool,
}

/// The children who take a portion at marriage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Portioned {
    /// Daughters.
    Daughters,
    /// Sons.
    Sons,
    /// All children.
    All,
}

/// The payment a groom's household makes to the bride's at a marriage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarriagePayment {
    /// The sum, at least 1, in base units of the money of account.
    pub money: Number<Money>,
}

/// The division of a household among its sons in the head's life.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DivisionInLife {
    /// The assessment band (M39), in the band or a higher one of which a household divides,
    /// declared in at least one scale.
    pub band: Id,
    /// The share of such households that divide each year, in thousandths from 1 to 1000.
    pub rate: Number<u32>,
}

/// How far the debts of an estate pass to the heirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Debts {
    /// In full.
    Full,
    /// Only as far as the estate goes.
    Estate,
}

/// Where an estate without an heir goes, other than its holdings with a superior.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum NoHeir {
    /// The body (M35) of the head's status.
    Body {},
    /// An actor of a kind, as the ruler.
    Actor {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// The head's former master.
    Master {},
}

/// A superior's claim on the goods of a head who leaves no heir living in the household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// The kind of actor (M35) of which the head holds, whose actor makes the claim.
    pub actor_kind: Id,
}

/// How a holding is held while its heir is under age.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Minority {
    /// The superior takes the holding's net revenue until the heir is of age.
    Wardship {
        /// The sum, at least 1, in base units of the money of account, for which the superior
        /// may sell the right. Absent, it may not sell it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sale: Option<Number<Money>>,
    },
    /// A share is left to the widow and the rest is held by a substitute.
    Substitute {
        /// The widow's share, in thousandths from 1 to 999.
        widow: Number<u32>,
    },
}

/// The ladders of wants of the class `class` and of its grades.
fn ladder_rungs(class: &Class) -> impl Iterator<Item = &Want> {
    class
        .ladder
        .iter()
        .chain(
            class
                .grades
                .iter()
                .filter_map(|grade| grade.ladder.as_ref()),
        )
        .flat_map(|ladder| ladder.rungs.iter().map(|rung| &rung.want))
}

/// Whether a household of the class `class` can reach the rule at `at` among `rules`, which are
/// tried in order: the rule applies to some household of the class to which no earlier rule
/// applies.
///
/// The earlier rules that name the class or none catch every household of the class if one of
/// them names no status, and otherwise each household whose head holds a status one of them names.
/// A head holds one status in each dimension, and the class admits each independently of the
/// others, so a household escapes them all if and only if, in each dimension in which its head
/// may hold some status, it may hold one that none of them names. It then comes to the rule if
/// the rule names the class or none, and names no status or such a status.
pub(in crate::ruleset::holdings) fn reaches(
    rules: &[EstateRule],
    at: usize,
    class: &Id,
    society: &SocietySection,
) -> bool {
    let names_class = |rule: &EstateRule| covers(&rule.classes, std::slice::from_ref(class));
    let earlier: Vec<&EstateRule> = rules[..at]
        .iter()
        .filter(|rule| names_class(rule))
        .collect();
    if !names_class(&rules[at]) || earlier.iter().any(|rule| rule.statuses.is_empty()) {
        return false;
    }
    let held = |status: &&Status| {
        heads_household(society, status) && class_admits(society, class, &status.id)
    };
    let escapes = |status: &&Status| {
        held(status)
            && !earlier
                .iter()
                .any(|rule| rule.statuses.contains(&status.id))
    };
    let escaped = society.dimensions.iter().all(|dimension| {
        let mut of_dimension = society
            .statuses
            .iter()
            .filter(|status| status.dimension == dimension.id);
        !of_dimension.clone().any(|status| held(&status))
            || of_dimension.any(|status| escapes(&status))
    });
    escaped
        && (rules[at].statuses.is_empty()
            || rules[at].statuses.iter().any(|id| {
                society
                    .statuses
                    .get(id.as_str())
                    .is_some_and(|status| escapes(&status))
            }))
}

impl Context<'_> {
    /// Whether a holder of the status `status` has a former master: some transition from a
    /// bondable status gives it.
    fn freed(&self, status: &Id) -> bool {
        self.society.transitions.iter().any(|transition| {
            (transition.to == *status || transition.also.contains(status))
                && self
                    .society
                    .statuses
                    .get(transition.from.as_str())
                    .is_some_and(|from| from.bondable)
        })
    }

    /// Checks that the rule's statuses all have a former master, for the field `field`.
    fn check_freed(&self, rule: &EstateRule, field: &str) -> Result<(), FieldError> {
        if rule.statuses.is_empty() {
            return Err(FieldError::new(
                field,
                "the rule is for any status, and only a holder of one that a transition from a \
                 bondable status gives has a former master",
            ));
        }
        if let Some(status) = rule.statuses.iter().find(|status| !self.freed(status)) {
            return Err(FieldError::new(
                field,
                format!(
                    "no transition from a bondable status gives `{status}`, so its holders have \
                     no former master"
                ),
            ));
        }
        Ok(())
    }

    /// Checks what a rule of succession gives besides the heirs' shares.
    pub(super) fn check_estate_ends(
        &self,
        rules: &[EstateRule],
        at: usize,
    ) -> Result<(), FieldError> {
        let rule = &rules[at];
        if let Some(master) = &rule.master {
            self.check_freed(rule, "master")?;
            share(master, 1000, "a share", "master")?;
        }
        if let Some(portion) = &rule.portion {
            share(&portion.share, 999, "a share", "portion.share")?;
            if portion.kept && portion.to == Portioned::Sons {
                return Err(FieldError::new(
                    "portion.kept",
                    "only sons take a portion, so no wife keeps one",
                ));
            }
        }
        if let Some(payment) = &rule.payment {
            positive_money(&payment.money, "a payment")
                .map_err(|error| error.within("payment.money"))?;
            let paid = self.society.classes.iter().any(|class| {
                reaches(rules, at, &class.id, self.society)
                    && ladder_rungs(class).any(|want| *want == Want::Marriage {})
            });
            if !paid {
                return Err(FieldError::new(
                    "payment",
                    "no class whose households can come to the rule has a rung that makes the \
                     payment, so it is never made",
                ));
            }
        }
        if let Some(division) = &rule.division {
            if rule.children.one_heir() {
                return Err(FieldError::new(
                    "division",
                    "one child takes the estate whole, so the sons do not divide it in life",
                ));
            }
            self.holdings.read_assessment(
                Need::Bands,
                "division.band",
                "a household has no band to divide by",
            )?;
            let declared = self.holdings.assessment.iter().any(|assessment| {
                assessment
                    .bands
                    .iter()
                    .any(|scale| scale.bands.iter().any(|band| band.id == division.band))
            });
            if !declared {
                return Err(FieldError::new(
                    "division.band",
                    format!("no scale of the assessment has a band `{}`", division.band),
                ));
            }
            share(&division.rate, 1000, "a rate", "division.rate")?;
        }
        match &rule.no_heir {
            NoHeir::Body {} => {
                if rule.statuses.is_empty() {
                    return Err(FieldError::new(
                        "no_heir",
                        "the rule is for any status, and some status has no body",
                    ));
                }
                for status in &rule.statuses {
                    if self
                        .society
                        .statuses
                        .get(status.as_str())
                        .is_some_and(|status| status.body.is_none())
                    {
                        return Err(FieldError::new(
                            "no_heir",
                            format!("`{status}` has no body for the estate to go to"),
                        ));
                    }
                }
            }
            NoHeir::Actor { actor_kind } => {
                self.actors.actor_kind(actor_kind, "no_heir.actor_kind")?;
            }
            NoHeir::Master {} => self.check_freed(rule, "no_heir")?,
        }
        if let Some(claim) = &rule.claim {
            self.actors
                .actor_kind(&claim.actor_kind, "claim.actor_kind")?;
            if rule.statuses.is_empty() {
                return Err(FieldError::new(
                    "claim",
                    "the rule is for any status, and a claim is on the goods of the holders of \
                     stated statuses",
                ));
            }
            let held = self.holdings.tenures.iter().any(|tenure: &Tenure| {
                tenure.held_of(&claim.actor_kind)
                    && tenure.admits_households()
                    && rule
                        .statuses
                        .iter()
                        .any(|status| tenure.admits_status(status, self.society))
            });
            if !held {
                return Err(FieldError::new(
                    "claim.actor_kind",
                    format!(
                        "no tenure held of `{}` is open to a status the rule names, so no head \
                         holds of it",
                        claim.actor_kind
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// Checks how a holding under `tenure` is held while its heir is under age, where `age` says
/// whether the rule gives an age.
pub(super) fn check_minority(
    tenure: &Tenure,
    age: bool,
    minority: &Minority,
) -> Result<(), FieldError> {
    if !age {
        return Err(FieldError::new(
            "",
            "the rule gives no age, so no heir is under age",
        ));
    }
    match minority {
        Minority::Wardship { sale } => {
            if !tenure.has_superior() {
                return Err(FieldError::new(
                    "",
                    "the tenure is held of no one, so there is no superior to take the revenue",
                ));
            }
            if let Some(sale) = sale {
                positive_money(sale, "a sum").map_err(|error| error.within("sale"))?;
            }
        }
        Minority::Substitute { widow } => share(widow, 999, "a share", "widow")?,
    }
    Ok(())
}

#[cfg(test)]
mod tests;

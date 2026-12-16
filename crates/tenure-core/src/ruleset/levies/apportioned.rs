//! Apportioned levies (M42): totals owed by a community and divided among its members by a key,
//! with the community and its key, how the total is set, and who assesses the shares.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Levy, Sections, assessment_unit, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::{ActorKind, Key};
use crate::ruleset::holdings::HoldingsSection;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::Denomination;

/// What an apportioned levy gives besides the fields every levy has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApportionedLevy {
    /// The community that owes the total, and how it is divided.
    pub community: Community,
    /// How the total is set.
    pub total: Total,
    /// Who assesses the members' shares. Absent, the members, for a community with a body, and
    /// the payee's officers otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessors: Option<Assessors>,
}

/// The community that owes an apportioned levy, and the levels at which its total is divided.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Community {
    /// Each body of a kind, such as a town, which divides its total among its members by its
    /// key (M35).
    Body {
        /// The kind of actor of the body, which has members and a key.
        actor_kind: Id,
    },
    /// The jurisdiction, whose total is divided among the bodies of a kind within it by a key,
    /// each of which divides its quota among its members by its own key, as quotas by ward and
    /// then by household are.
    Bodies {
        /// The kind of actor of the bodies, which has members and a key.
        actor_kind: Id,
        /// The key by which the total is divided among the bodies.
        key: Key,
    },
    /// The liable households of the jurisdiction, which have no body, among which the payee's
    /// officers divide the total, each household owing its own share.
    Households {
        /// The key by which the total is divided among the households.
        key: Key,
    },
}

/// How the total of an apportioned levy is set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Total {
    /// A sum or quantity fixed for each community, set in the city document or the scenario, or
    /// at a past assessment and unchanged since.
    Fixed {},
    /// A rate set each year on the community's assessed total (M39), which grows as new land is
    /// added, in the assessment's unit.
    Rate {
        /// The rate, in thousandths, from 1 to 1,000,000.
        rate: Number<u32>,
    },
    /// What a charge of a fund (M37) of the kind of actor that lays the levy needs this term.
    Charge {
        /// The fund.
        fund: Id,
        /// The charge, of the fund.
        charge: Id,
    },
}

/// Who assesses the members' shares of an apportioned levy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Assessors {
    /// The members, at no cost.
    Members,
    /// The payee's officers.
    Officers,
}

impl Levy {
    /// The levy's fields as an apportioned levy, if it is one.
    #[must_use]
    pub fn apportioned(&self) -> Option<&ApportionedLevy> {
        match &self.base {
            super::LevyBase::Apportioned(apportioned) => Some(apportioned.as_ref()),
            _ => None,
        }
    }
}

impl Community {
    /// The kind of actor of the bodies that owe the levy, or among which it is divided.
    #[must_use]
    pub fn body(&self) -> Option<&Id> {
        match self {
            Self::Body { actor_kind } | Self::Bodies { actor_kind, .. } => Some(actor_kind),
            Self::Households { .. } => None,
        }
    }
}

/// Checks that the kind of actor `actor_kind`, in the field `field`, is a body with a key.
fn body_with_key<'a>(
    actor_kind: &Id,
    sections: &'a Sections<'_>,
) -> Result<&'a ActorKind, FieldError> {
    let kind = sections.actors.actor_kind(actor_kind, "actor_kind")?;
    if kind.rules.as_ref().and_then(|rules| rules.key).is_none() {
        return Err(FieldError::new(
            "actor_kind",
            format!("`{actor_kind}` has no key to divide the total among its members by"),
        ));
    }
    Ok(kind)
}

/// Checks a key that the levy gives, which reads the assessment or its bands.
fn check_key(key: Key, holdings: &HoldingsSection, among: &str) -> Result<(), FieldError> {
    match key {
        Key::Assessment => holdings.check_assessment(
            "key",
            &format!("{among} have no assessment to divide the total by"),
        ),
        Key::Band => holdings.check_band_scales(
            "key",
            &format!("{among} have no band to divide the total by"),
        ),
        Key::Heads | Key::Households | Key::Frontage | Key::Wealth => Ok(()),
    }
}

/// Checks the fields of the apportioned levy `apportioned` of the levy `levy`, in their order,
/// with their paths from the base.
pub(super) fn check_apportioned(
    levy: &Levy,
    apportioned: &ApportionedLevy,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let holdings = sections.holdings;
    let within = |error: FieldError| error.within("community");
    match &apportioned.community {
        Community::Body { actor_kind } => {
            body_with_key(actor_kind, sections).map_err(within)?;
        }
        Community::Bodies { actor_kind, key } => {
            body_with_key(actor_kind, sections).map_err(within)?;
            if *key == Key::Band {
                return Err(within(FieldError::new(
                    "key",
                    "a body has no band of assessment to divide the total by",
                )));
            }
            check_key(*key, holdings, "the bodies").map_err(within)?;
        }
        Community::Households { key } => {
            check_key(*key, holdings, "households").map_err(within)?;
        }
    }
    match &apportioned.total {
        Total::Fixed {} => {}
        Total::Rate { rate } => {
            holdings.check_assessment(
                "total",
                "a community has no assessed total to charge a rate on",
            )?;
            share(rate, 1_000_000, "a rate", "total.rate")?;
            if !assessment_unit(holdings, &levy.terms) {
                return Err(FieldError::new(
                    "total",
                    "a rate on the assessment is in the assessment's unit, and the terms are not",
                ));
            }
        }
        Total::Charge { fund, charge } => {
            if levy.terms.denomination != (Denomination::Money {}) {
                return Err(FieldError::new(
                    "total",
                    "a fund's charge is in money, and the terms are not",
                ));
            }
            // Only a due may leave out the kind of actor that lays it, so this one has it.
            let kind = levy
                .actor_kind
                .as_ref()
                .and_then(|kind| sections.actors.actors.get(kind.as_str()));
            if let Some(kind) = kind {
                let fund = kind.fund(fund, "total.fund")?;
                if fund.charges.get(charge.as_str()).is_none() {
                    return Err(FieldError::new(
                        "total.charge",
                        format!("the fund `{}` has no charge `{charge}`", fund.id),
                    ));
                }
            }
        }
    }
    if apportioned.assessors == Some(Assessors::Members)
        && matches!(apportioned.community, Community::Households { .. })
    {
        return Err(FieldError::new(
            "assessors",
            "households without a body have no members to assess their shares, so the payee's \
             officers do",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;

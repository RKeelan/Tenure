//! Standings and kinds of settlement (M52). A standing is a switch held for each place, with what
//! it covers, who grants it and to whom, how it is gained, what it requires and how it is lost.
//! What it switches is conditioned on the switch where each such thing is declared. A kind of
//! settlement is a named set of standings.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, SettlementsSection};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::levies::{Community, LevyBase, LevyPayee, StandsFor};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::ordered::check_uncovered;
use crate::ruleset::switch::Scope;

/// A standing (M52): a switch held for each place, under some of whose values a place holds the
/// standing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Standing {
    /// The switch, which is held for each place, and the standing's identifier.
    pub id: Id,
    /// The values of the switch under which a place holds the standing, at least one, each given
    /// once, and not every value.
    pub held: Vec<Id>,
    /// The places that hold it.
    pub scope: StandingScope,
    /// For a settlement, whether it covers building outside the wall; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub suburbs: bool,
    /// The protected radius, in metres, at least 1, within which no second market may be granted.
    /// Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<Number<u32>>,
    /// The kind of actor (M35) that grants it. Absent, no actor; the scenario or a command sets
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grantor: Option<Id>,
    /// Whether the grantor's overlord must confirm a grant; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub confirmed: bool,
    /// Who it is granted to. Absent, no one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grantee: Option<Grantee>,
    /// The ways it is gained besides the switch's setters and triggers, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gained: Vec<Gain>,
    /// What a place must have to gain and keep it. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires: Option<Requirements>,
    /// The ways it is lost besides the switch's setters and triggers, each kind given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lost: Vec<Loss>,
    /// In Scenario mode, whether the player may seek it, give it, or both, each given once.
    /// Absent, neither.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub player: Vec<PlayerRole>,
}

impl Declared for Standing {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl Standing {
    /// The remittance that is the yearly sum by which the standing is bought, if it is.
    fn yearly(&self) -> Option<&Id> {
        self.gained.iter().find_map(|gain| match gain {
            Gain::Petition {
                price: Price::Yearly { remittance },
            } => Some(remittance),
            _ => None,
        })
    }
}

/// The places that hold a standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum StandingScope {
    /// A settlement.
    Settlement,
    /// A district or ward.
    District,
    /// A rural unit.
    RuralUnit,
}

/// Who a standing is granted to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Grantee {
    /// An actor of a kind, such as a body of residents, a ruler or a lord.
    Actor {
        /// The kind of actor (M35).
        actor_kind: Id,
    },
    /// The ward that holds it, for a standing of districts.
    Ward {},
}

/// A way a standing is gained.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Gain {
    /// By petition, at a price.
    Petition {
        /// The price.
        price: Price,
    },
    /// By foundation (M53).
    Foundation {},
    /// By the presence of a work of a kind (M55) in condition.
    Work {
        /// The kind of work.
        work: Id,
    },
}

/// The price of a standing gained by petition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Price {
    /// A lump sum, paid into a fund of the grantor.
    Lump {
        /// The sum, in base units of the money of account, at least 1.
        money: Number<Money>,
        /// Where the grantee finds it.
        from: LumpSource,
        /// The grantor's fund (M37) it is paid into.
        fund: Id,
    },
    /// A yearly sum for ever: a remittance (M45) that stands for the standing.
    Yearly {
        /// The remittance.
        remittance: Id,
    },
}

/// Where a grantee finds the lump sum for a standing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LumpSource {
    /// A fund (M37) of the grantee.
    Fund {
        /// The fund.
        fund: Id,
    },
    /// Its members, by an apportioned levy (M42).
    Levy {
        /// The levy, which is apportioned.
        levy: Id,
    },
}

/// What a place must have to gain and keep a standing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    /// Other standings it must hold, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standings: Vec<Id>,
    /// The least number of households, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub households: Option<Number<u32>>,
    /// Whether it must have enough households of a class to fill the offices the standing
    /// switches; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub offices: bool,
}

/// A way a standing is lost.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Loss {
    /// Revoked by the grantor or an overlord.
    Revoked {},
    /// Revoked after a number of terms of arrears of the yearly sum.
    Arrears {
        /// The terms, at least 1.
        terms: Number<u32>,
    },
    /// Lapsed when the offices it switches go unfilled.
    Offices {},
    /// Lapsed when its market draws no sellers for a number of years.
    Market {
        /// The years, at least 1.
        years: Number<u32>,
    },
    /// Lapsed when the work it rests on fails.
    Work {},
    /// Ended when an overlord removes the actor that holds it, with the households attached to
    /// that actor (M62).
    Removal {},
}

impl Loss {
    /// The loss's kind, as the ruleset writes it.
    fn name(&self) -> &'static str {
        match self {
            Self::Revoked {} => "revoked",
            Self::Arrears { .. } => "arrears",
            Self::Offices {} => "offices",
            Self::Market { .. } => "market",
            Self::Work {} => "work",
            Self::Removal {} => "removal",
        }
    }
}

/// What the player may do with a standing in Scenario mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PlayerRole {
    /// Seek it by petition.
    Seek,
    /// Give it, as its grantor.
    Give,
}

impl PlayerRole {
    /// The role's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Seek => "seek",
            Self::Give => "give",
        }
    }
}

/// A kind of settlement (M52): a named set of standings. A place is of the first kind, in the
/// order of the list, whose standings it holds every one of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettlementKind {
    /// The kind's identifier.
    pub id: Id,
    /// The standings, each given once. Absent, none, so that every place not of an earlier kind
    /// is of this one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standings: Vec<Id>,
}

impl Declared for SettlementKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Checks a standing against its switch, the kinds of actor, funds, levies and remittances it
/// names, the section's kinds of work and the other standings.
pub(super) fn check_standing(
    standing: &Standing,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let switch = sections
        .terms
        .switches
        .get(standing.id.as_str())
        .ok_or_else(|| FieldError::new("id", format!("there is no switch `{}`", standing.id)))?;
    if switch.scope != Scope::Place {
        return Err(FieldError::new(
            "id",
            format!("the switch `{}` is not held for each place", standing.id),
        ));
    }
    if standing.held.is_empty() {
        return Err(FieldError::new("held", "it gives no value"));
    }
    check_unique(&standing.held, "held")?;
    for (at, value) in standing.held.iter().enumerate() {
        if !switch.values.contains(value) {
            return Err(FieldError::new(
                format!("held[{at}]"),
                format!("`{value}` is not a value of the switch `{}`", switch.id),
            ));
        }
    }
    if standing.held.len() == switch.values.len() {
        return Err(FieldError::new(
            "held",
            "it gives every value of the switch, so every place holds the standing",
        ));
    }
    if standing.suburbs && standing.scope != StandingScope::Settlement {
        return Err(FieldError::new(
            "suburbs",
            "only a standing of settlements covers building outside the wall",
        ));
    }
    if let Some(radius) = &standing.radius {
        at_least_one(radius, "a radius").map_err(|error| error.within("radius"))?;
    }
    if let Some(grantor) = &standing.grantor {
        sections.actors.actor_kind(grantor, "grantor")?;
    } else if standing.confirmed {
        return Err(FieldError::new(
            "confirmed",
            "it has no grantor, so no overlord confirms a grant",
        ));
    }
    match &standing.grantee {
        Some(Grantee::Actor { actor_kind }) => {
            sections
                .actors
                .actor_kind(actor_kind, "grantee.actor_kind")?;
        }
        Some(Grantee::Ward {}) if standing.scope != StandingScope::District => {
            return Err(FieldError::new(
                "grantee",
                "only a standing of districts is granted to a ward",
            ));
        }
        _ => {}
    }
    for (at, gain) in standing.gained.iter().enumerate() {
        let field = format!("gained[{at}]");
        if standing.gained[..at].contains(gain) {
            return Err(FieldError::new(field, "the way is given twice"));
        }
        check_gain(standing, gain, section, sections).map_err(|error| error.within(&field))?;
    }
    if let Some(requires) = &standing.requires {
        check_requirements(standing, requires, section)
            .map_err(|error| error.within("requires"))?;
    }
    for (at, loss) in standing.lost.iter().enumerate() {
        let field = format!("lost[{at}]");
        if standing.lost[..at]
            .iter()
            .any(|earlier| earlier.name() == loss.name())
        {
            return Err(FieldError::new(
                field,
                format!("`{}` is given twice", loss.name()),
            ));
        }
        check_loss(standing, loss).map_err(|error| error.within(&field))?;
    }
    for (at, role) in standing.player.iter().enumerate() {
        let field = format!("player[{at}]");
        if standing.player[..at].contains(role) {
            return Err(FieldError::new(
                field,
                format!("`{}` is given twice", role.name()),
            ));
        }
        let petition = standing
            .gained
            .iter()
            .any(|gain| matches!(gain, Gain::Petition { .. }));
        match role {
            PlayerRole::Seek if !petition => {
                return Err(FieldError::new(
                    field,
                    "it is not gained by petition, so the player cannot seek it",
                ));
            }
            PlayerRole::Give if standing.grantor.is_none() => {
                return Err(FieldError::new(
                    field,
                    "it has no grantor, so the player cannot give it",
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Checks a way a standing is gained: a petition needs a grantor and a grantee that is an actor,
/// whose funds and levies pay the price, and a work is a declared kind of work.
fn check_gain(
    standing: &Standing,
    gain: &Gain,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let price = match gain {
        Gain::Petition { price } => price,
        Gain::Foundation {} => return Ok(()),
        Gain::Work { work } => return section.work(work, "work").map(|_| ()),
    };
    let (
        Some(grantor),
        Some(Grantee::Actor {
            actor_kind: grantee,
        }),
    ) = (&standing.grantor, &standing.grantee)
    else {
        return Err(FieldError::new(
            "",
            "a petition needs a grantor and a grantee that is an actor",
        ));
    };
    let within = |error: FieldError| error.within("price");
    match price {
        Price::Lump { money, from, fund } => {
            positive_money(money, "a lump sum").map_err(|error| within(error.within("money")))?;
            match from {
                LumpSource::Fund { fund } => {
                    sections
                        .actors
                        .fund(grantee, fund, "from.fund", "from.fund")
                        .map_err(within)?;
                }
                LumpSource::Levy { levy } => {
                    let found = sections.levies.levy(levy, "from.levy").map_err(within)?;
                    let LevyBase::Apportioned(apportioned) = &found.base else {
                        return Err(within(FieldError::new(
                            "from.levy",
                            format!("`{levy}` is not an apportioned levy"),
                        )));
                    };
                    let paid_to_grantee = match &found.payee {
                        None => found.actor_kind.as_ref() == Some(grantee),
                        Some(LevyPayee::Joint { payees }) => {
                            payees.iter().any(|payee| payee.actor_kind == *grantee)
                        }
                        Some(LevyPayee::Office { .. } | LevyPayee::Household {}) => false,
                    };
                    if !paid_to_grantee {
                        return Err(within(FieldError::new(
                            "from.levy",
                            format!("`{levy}` is not paid to the grantee, `{grantee}`"),
                        )));
                    }
                    if let Community::Body { actor_kind } = &apportioned.community
                        && actor_kind != grantee
                    {
                        return Err(within(FieldError::new(
                            "from.levy",
                            format!(
                                "`{levy}` is apportioned among the members of `{actor_kind}`, \
                                 not of the grantee, `{grantee}`"
                            ),
                        )));
                    }
                }
            }
            sections
                .actors
                .fund(grantor, fund, "fund", "fund")
                .map_err(within)?;
        }
        Price::Yearly { remittance } => {
            let found = sections
                .levies
                .remittance(remittance, "remittance")
                .map_err(within)?;
            let stands = matches!(
                &found.stands_for,
                Some(StandsFor::Standing { standing: id }) if *id == standing.id
            );
            if !stands {
                return Err(within(FieldError::new(
                    "remittance",
                    format!("`{remittance}` does not stand for `{}`", standing.id),
                )));
            }
            if found.payer.actor_kind() != Some(grantee)
                || found.payee.actor_kind() != Some(grantor)
            {
                return Err(within(FieldError::new(
                    "remittance",
                    format!(
                        "`{remittance}` is not paid by the grantee, `{grantee}`, to the grantor, \
                         `{grantor}`"
                    ),
                )));
            }
        }
    }
    Ok(())
}

/// Checks what a standing requires: something, other standings that are declared, each given
/// once and not the standing itself, and a least number of households of at least 1.
fn check_requirements(
    standing: &Standing,
    requires: &Requirements,
    section: &SettlementsSection,
) -> Result<(), FieldError> {
    if requires.standings.is_empty() && requires.households.is_none() && !requires.offices {
        return Err(FieldError::new("", "it requires nothing"));
    }
    check_unique(&requires.standings, "standings")?;
    for (at, other) in requires.standings.iter().enumerate() {
        let field = format!("standings[{at}]");
        if *other == standing.id {
            return Err(FieldError::new(field, "a standing does not require itself"));
        }
        section.standing(other, &field)?;
        if requires_through(other, &standing.id, section) {
            return Err(FieldError::new(
                field,
                format!(
                    "`{other}` requires `{}`, directly or through other standings, so neither can \
                     be gained",
                    standing.id
                ),
            ));
        }
    }
    if let Some(households) = &requires.households {
        at_least_one(households, "a number of households")
            .map_err(|error| error.within("households"))?;
    }
    Ok(())
}

/// Whether the standing `from` requires the standing `to`, directly or through the standings it
/// requires.
fn requires_through(from: &Id, to: &Id, section: &SettlementsSection) -> bool {
    let mut stack = vec![from];
    let mut seen = BTreeSet::new();
    while let Some(next) = stack.pop() {
        if !seen.insert(next) {
            continue;
        }
        let Some(found) = section.standings.get(next.as_str()) else {
            continue;
        };
        let Some(requires) = &found.requires else {
            continue;
        };
        if requires.standings.contains(to) {
            return true;
        }
        stack.extend(&requires.standings);
    }
    false
}

/// Checks a way a standing is lost against the ways it is granted and gained.
fn check_loss(standing: &Standing, loss: &Loss) -> Result<(), FieldError> {
    match loss {
        Loss::Revoked {} if standing.grantor.is_none() => Err(FieldError::new(
            "",
            "it has no grantor, so no grantor or overlord revokes it",
        )),
        Loss::Removal {} if !matches!(standing.grantee, Some(Grantee::Actor { .. })) => {
            Err(FieldError::new(
                "",
                "its grantee is not an actor, so no overlord removes the actor that holds it",
            ))
        }
        Loss::Arrears { terms } => {
            if standing.yearly().is_none() {
                return Err(FieldError::new(
                    "",
                    "it is not bought by a yearly sum, so it has no arrears",
                ));
            }
            at_least_one(terms, "a number of terms").map_err(|error| error.within("terms"))
        }
        Loss::Market { years } => {
            at_least_one(years, "a number of years").map_err(|error| error.within("years"))
        }
        Loss::Work {}
            if !standing
                .gained
                .iter()
                .any(|gain| matches!(gain, Gain::Work { .. })) =>
        {
            Err(FieldError::new(
                "",
                "it is not gained by a work, so it rests on none",
            ))
        }
        _ => Ok(()),
    }
}

/// Checks a kind of settlement: its standings are declared and each given once, and no earlier
/// kind's standings are all among them, since a place holding them would be of the earlier kind.
pub(super) fn check_settlement_kind(
    kinds: &[SettlementKind],
    at: usize,
    section: &SettlementsSection,
) -> Result<(), FieldError> {
    let kind = &kinds[at];
    check_unique(&kind.standings, "standings")?;
    let mut scope = None;
    for (index, standing) in kind.standings.iter().enumerate() {
        let field = format!("standings[{index}]");
        let found = section.standing(standing, &field)?;
        match scope {
            Some((first, other)) if other != found.scope => {
                return Err(FieldError::new(
                    field,
                    format!(
                        "`{standing}` is held by places of another scope than `{first}`, so no \
                         place holds both"
                    ),
                ));
            }
            Some(_) => {}
            None => scope = Some((standing, found.scope)),
        }
    }
    check_uncovered(
        kinds,
        at,
        "settlement_kinds",
        "kind of settlement",
        |earlier, later| {
            earlier
                .standings
                .iter()
                .all(|standing| later.standings.contains(standing))
        },
    )
}

#[cfg(test)]
mod tests;

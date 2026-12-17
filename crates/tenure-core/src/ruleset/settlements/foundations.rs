//! Foundations (M53): the templates by which an actor of a kind founds a settlement, a district
//! or a village, with its partners and agent, how it comes by the land, the layout it asks of the
//! generator, the package of terms it offers, its outlay, how it is peopled and how its lots are
//! allotted.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Gain, Sections, SettlementsSection, StandingScope};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::ActorKind;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::holdings::{HoldingsSection, Occasion};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::switch::{SwitchCondition, at_most};
use crate::ruleset::work::ExitTo;

/// A foundation template (M53), by which an actor of a kind founds a place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Foundation {
    /// The template's identifier.
    pub id: Id,
    /// The switch values under which it may be used; absent, it always may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The kind of actor (M35) that founds with it.
    pub founder: Id,
    /// The places it founds.
    pub founds: StandingScope,
    /// The founder's partners, each kind of actor given once, with their shares.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub partners: Vec<Partner>,
    /// The founder's agent and what the agent receives. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Agent>,
    /// The ways the founder may come by the land, at least one, each kind given once.
    pub land: Vec<FoundingLand>,
    /// The layout asked of the generator, as priors (M63). Absent, the generator's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    /// The package of terms offered. Absent, none beyond the lots' grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<Package>,
    /// The founder's outlay. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outlay: Option<FoundingOutlay>,
    /// The ways the place is peopled, at least one, each kind given once.
    pub settlers: Vec<Settlers>,
    /// The order in which lots are allotted. Absent, in order of arrival.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allotment: Option<Allotment>,
}

impl Declared for Foundation {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A partner in a foundation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Partner {
    /// The kind of actor.
    pub actor_kind: Id,
    /// Its share of the outlay and of what the place returns, in thousandths, at least 1. The
    /// founder's share is what the partners' leave, at least 1.
    pub share: Number<u32>,
}

/// A founder's agent, such as a locator, and what the agent receives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Agent {
    /// An office of the founder, paid by a holding free of dues that the founder grants with it.
    Office {
        /// The office (M36), one of the founder's.
        office: Id,
    },
    /// The headship of the place, with a share of its fines.
    Headship {
        /// The office that heads the place.
        office: Id,
        /// The share of the place's fines, in thousandths from 1 to 1000.
        share: Number<u32>,
    },
    /// The right to a facility, such as a mill or an oven.
    Facility {
        /// The kind of work (M55), which stands on a parcel.
        work: Id,
    },
}

/// A way a founder comes by the land of a foundation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum FoundingLand {
    /// The founder's own land in hand.
    InHand {},
    /// Land bought at its value (M40), the price paid to those who held it.
    Bought {},
    /// Land taken, its holders losing their holdings.
    Taken {
        /// Whether those who held it are admitted as settlers; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        admitted: bool,
    },
}

impl FoundingLand {
    /// The way's kind, as the ruleset writes it.
    fn name(&self) -> &'static str {
        match self {
            Self::InHand {} => "in-hand",
            Self::Bought {} => "bought",
            Self::Taken { .. } => "taken",
        }
    }
}

/// The layout a foundation asks of the generator.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The module of a grid, in decimetres, at least 1. Absent, no grid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Number<u32>>,
    /// The lots. Absent, streets and reserved sites alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lots: Option<Lots>,
    /// The kinds of work whose sites are reserved, such as a market place, a church or the
    /// founder's house, each standing on a parcel and given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reserved: Vec<Id>,
}

/// The lots of a foundation's layout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lots {
    /// What a lot is.
    pub unit: LotUnit,
    /// The area of a lot, in square metres, at least 1.
    pub area: Number<u32>,
    /// The quarters of settlers of a status, each status given once, with the area of their
    /// lots.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quarters: Vec<Quarter>,
}

/// What a lot of a foundation is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LotUnit {
    /// A house plot.
    House,
    /// A garden.
    Garden,
    /// A measure of arable.
    Arable,
}

/// A quarter of settlers of a status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Quarter {
    /// The status (M25) of the head of a settler household.
    pub status: Id,
    /// The area of a lot in the quarter, in square metres, at least 1.
    pub area: Number<u32>,
}

/// The package of terms a foundation offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Package {
    /// The standings (M52) the place begins with, each given once, of the places it founds and
    /// gained by foundation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standings: Vec<Id>,
    /// The years for which the lots' dues are remitted, at least 1. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exemption: Option<Number<u32>>,
    /// The years within which a lot must be built on or revert, at least 1. Absent, a lot never
    /// reverts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_within: Option<Number<u32>>,
}

/// A founder's outlay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FoundingOutlay {
    /// The works it must build (M55), each kind given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub works: Vec<FoundingWork>,
    /// The land it must clear (M14), each conversion given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clear: Vec<Clearance>,
}

/// Works of a kind that a founder must build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FoundingWork {
    /// The kind of work.
    pub work: Id,
    /// How many, at least 1.
    pub count: Number<u32>,
}

/// Land that a founder must clear.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clearance {
    /// The conversion of land.
    pub conversion: Id,
    /// The hectares, at least 1.
    pub hectares: Number<u32>,
}

/// A way a foundation is peopled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Settlers {
    /// An open offer, which adds the package's terms to the pull on migrants (M62).
    Offer {},
    /// Discharge from the founder's institutional households of a kind.
    Discharge {
        /// The kind of institutional household, kept by the founder, whose members leave to a
        /// new household here with a bounty or a grant.
        institution: Id,
        /// The founder's fund from which the exit's bounty is paid, for an exit with one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fund: Option<Id>,
    },
    /// A quota of households laid on each existing body of a kind, filled by volunteers and
    /// settled as a body of its own.
    Quota {
        /// The kind of actor, a body.
        actor_kind: Id,
        /// The households laid on each body, at least 1.
        households: Number<u32>,
    },
    /// Holdings assigned for service to households whose heads hold a status.
    Service {
        /// The statuses (M25), at least one, each given once.
        statuses: Vec<Id>,
    },
    /// Free lots given to invited trades.
    Trades {
        /// The occupations (M30), at least one, each given once.
        occupations: Vec<Id>,
    },
    /// A dated movement the scenario gives (M62).
    Movement {},
}

impl Settlers {
    /// The way's kind, as the ruleset writes it.
    fn name(&self) -> &'static str {
        match self {
            Self::Offer {} => "offer",
            Self::Discharge { .. } => "discharge",
            Self::Quota { .. } => "quota",
            Self::Service { .. } => "service",
            Self::Trades { .. } => "trades",
            Self::Movement {} => "movement",
        }
    }
}

/// The order in which a foundation's lots are allotted, as grants (M40).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Allotment {
    /// By lot.
    Lot,
    /// By rank.
    Rank,
    /// In order of arrival.
    Arrival,
}

/// Checks a foundation template against the section's standings and kinds of work and the
/// switches, statuses, occupations, kinds of institutional household, kinds of actor, offices,
/// funds, conversions of land and grants of earlier sections.
pub(super) fn check_foundation(
    foundation: &Foundation,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if let Some(when) = &foundation.when {
        when.check(sections.terms.switches)
            .map_err(|error| error.within("when"))?;
    }
    let founder = sections.actors.actor_kind(&foundation.founder, "founder")?;
    check_partners(foundation, sections).map_err(|error| error.within("partners"))?;
    if let Some(agent) = &foundation.agent {
        check_agent(agent, foundation, founder, section, sections)
            .map_err(|error| error.within("agent"))?;
    }
    if foundation.land.is_empty() {
        return Err(FieldError::new(
            "land",
            "it gives no way to come by the land",
        ));
    }
    for (at, land) in foundation.land.iter().enumerate() {
        if foundation.land[..at]
            .iter()
            .any(|earlier| earlier.name() == land.name())
        {
            return Err(FieldError::new(
                format!("land[{at}]"),
                format!("`{}` is given twice", land.name()),
            ));
        }
    }
    if let Some(layout) = &foundation.layout {
        check_layout(layout, foundation, section, sections)
            .map_err(|error| error.within("layout"))?;
    }
    if let Some(package) = &foundation.package {
        check_package(package, foundation, section).map_err(|error| error.within("package"))?;
    }
    if let Some(outlay) = &foundation.outlay {
        check_outlay(outlay, section, sections).map_err(|error| error.within("outlay"))?;
    }
    if foundation.settlers.is_empty() {
        return Err(FieldError::new(
            "settlers",
            "it gives no way to people the place",
        ));
    }
    for (at, settlers) in foundation.settlers.iter().enumerate() {
        let field = format!("settlers[{at}]");
        if foundation.settlers[..at]
            .iter()
            .any(|earlier| earlier.name() == settlers.name())
        {
            return Err(FieldError::new(
                field,
                format!("`{}` is given twice", settlers.name()),
            ));
        }
        check_settlers(settlers, foundation, founder, sections)
            .map_err(|error| error.within(&field))?;
    }
    Ok(())
}

/// Checks a foundation's partners: each a declared kind of actor other than the founder, given
/// once, with a share of at least 1, the shares leaving the founder at least 1.
fn check_partners(foundation: &Foundation, sections: &Sections<'_>) -> Result<(), FieldError> {
    let mut total: u32 = 0;
    for (at, partner) in foundation.partners.iter().enumerate() {
        let field = format!("[{at}].actor_kind");
        sections.actors.actor_kind(&partner.actor_kind, &field)?;
        if partner.actor_kind == foundation.founder {
            return Err(FieldError::new(
                field,
                format!("`{}` is the founder", partner.actor_kind),
            ));
        }
        if foundation.partners[..at]
            .iter()
            .any(|earlier| earlier.actor_kind == partner.actor_kind)
        {
            return Err(FieldError::new(
                field,
                format!("`{}` is given twice", partner.actor_kind),
            ));
        }
        at_least_one(&partner.share, "a share")
            .map_err(|error| error.within(&format!("[{at}].share")))?;
        total = total.saturating_add(partner.share.get());
        if total >= 1000 {
            return Err(FieldError::new(
                format!("[{at}].share"),
                "the partners' shares come to 1000 or more, leaving the founder none",
            ));
        }
    }
    Ok(())
}

/// Checks a foundation's agent.
fn check_agent(
    agent: &Agent,
    foundation: &Foundation,
    founder: &ActorKind,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match agent {
        Agent::Office { office } => {
            if founder.offices.get(office.as_str()).is_none() {
                return Err(FieldError::new(
                    "office",
                    format!(
                        "the kind of actor `{}` has no office `{office}`",
                        foundation.founder
                    ),
                ));
            }
            let granted = sections.holdings.grants.iter().any(|grant| {
                grant.actor == foundation.founder
                    && matches!(&grant.occasion, Some(Occasion::Office { office: with }) if with == office)
            });
            if !granted {
                return Err(FieldError::new(
                    "office",
                    format!(
                        "no grant by `{}` is made with the office `{office}`, so it is paid by no \
                         holding",
                        foundation.founder
                    ),
                ));
            }
            Ok(())
        }
        Agent::Headship { office, share } => {
            let declared = sections
                .actors
                .actors
                .iter()
                .any(|kind| kind.offices.get(office.as_str()).is_some());
            if !declared {
                return Err(FieldError::new(
                    "office",
                    format!("there is no office `{office}`"),
                ));
            }
            at_least_one(share, "a share").map_err(|error| error.within("share"))?;
            at_most(share, 1000, "a share").map_err(|error| error.within("share"))
        }
        Agent::Facility { work } => {
            if !section.work(work, "work")?.stands_on_parcel() {
                return Err(FieldError::new(
                    "work",
                    format!("`{work}` does not stand on a parcel"),
                ));
            }
            Ok(())
        }
    }
}

/// Checks a foundation's layout: a grid of at least 1 decimetre; lots of at least 1 square
/// metre, the founder granting some at a foundation, with quarters of declared statuses each
/// given once; and reserved sites of kinds of work on a parcel, each given once.
fn check_layout(
    layout: &Layout,
    foundation: &Foundation,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if let Some(grid) = &layout.grid {
        at_least_one(grid, "a module").map_err(|error| error.within("grid"))?;
    }
    if let Some(lots) = &layout.lots {
        let granted = sections.holdings.grants.iter().any(|grant| {
            grant.actor == foundation.founder
                && matches!(grant.occasion, Some(Occasion::Foundation { .. }))
        });
        if !granted {
            return Err(FieldError::new(
                "lots",
                format!(
                    "no grant by `{}` is made at a foundation, so no lot is granted",
                    foundation.founder
                ),
            ));
        }
        at_least_one(&lots.area, "an area").map_err(|error| error.within("lots.area"))?;
        for (at, quarter) in lots.quarters.iter().enumerate() {
            let field = format!("lots.quarters[{at}]");
            sections
                .society
                .status(&quarter.status, &format!("{field}.status"))?;
            if lots.quarters[..at]
                .iter()
                .any(|earlier| earlier.status == quarter.status)
            {
                return Err(FieldError::new(
                    format!("{field}.status"),
                    format!("`{}` is given twice", quarter.status),
                ));
            }
            at_least_one(&quarter.area, "an area")
                .map_err(|error| error.within(&format!("{field}.area")))?;
        }
    }
    check_unique(&layout.reserved, "reserved")?;
    for (at, work) in layout.reserved.iter().enumerate() {
        let field = format!("reserved[{at}]");
        if !section.work(work, &field)?.stands_on_parcel() {
            return Err(FieldError::new(
                field,
                format!("`{work}` does not stand on a parcel"),
            ));
        }
    }
    Ok(())
}

/// Checks a foundation's package: its standings each given once, declared, of the places it
/// founds and gained by foundation; and its years each at least 1.
fn check_package(
    package: &Package,
    foundation: &Foundation,
    section: &SettlementsSection,
) -> Result<(), FieldError> {
    check_unique(&package.standings, "standings")?;
    for (at, id) in package.standings.iter().enumerate() {
        let field = format!("standings[{at}]");
        let standing = section.standing(id, &field)?;
        if standing.scope != foundation.founds {
            return Err(FieldError::new(
                field,
                format!("`{id}` is held by places of another scope than those founded"),
            ));
        }
        if !standing.gained.contains(&Gain::Foundation {}) {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not gained by foundation"),
            ));
        }
    }
    if let Some(years) = &package.exemption {
        at_least_one(years, "a number of years").map_err(|error| error.within("exemption"))?;
    }
    if let Some(years) = &package.build_within {
        at_least_one(years, "a number of years").map_err(|error| error.within("build_within"))?;
    }
    Ok(())
}

/// Checks a founder's outlay: declared kinds of work and conversions of land, each given once,
/// with counts and hectares of at least 1.
fn check_outlay(
    outlay: &FoundingOutlay,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    for (at, work) in outlay.works.iter().enumerate() {
        let field = format!("works[{at}]");
        section.work(&work.work, &format!("{field}.work"))?;
        if outlay.works[..at]
            .iter()
            .any(|earlier| earlier.work == work.work)
        {
            return Err(FieldError::new(
                format!("{field}.work"),
                format!("`{}` is given twice", work.work),
            ));
        }
        at_least_one(&work.count, "a count")
            .map_err(|error| error.within(&format!("{field}.count")))?;
    }
    for (at, clearance) in outlay.clear.iter().enumerate() {
        let field = format!("clear[{at}]");
        let declared = sections
            .production
            .land_use
            .as_ref()
            .is_some_and(|land_use| {
                land_use
                    .conversions
                    .get(clearance.conversion.as_str())
                    .is_some()
            });
        if !declared {
            return Err(FieldError::new(
                format!("{field}.conversion"),
                format!("there is no conversion of land `{}`", clearance.conversion),
            ));
        }
        if outlay.clear[..at]
            .iter()
            .any(|earlier| earlier.conversion == clearance.conversion)
        {
            return Err(FieldError::new(
                format!("{field}.conversion"),
                format!("`{}` is given twice", clearance.conversion),
            ));
        }
        at_least_one(&clearance.hectares, "an area")
            .map_err(|error| error.within(&format!("{field}.hectares")))?;
    }
    Ok(())
}

/// Checks a way a foundation is peopled.
fn check_settlers(
    settlers: &Settlers,
    foundation: &Foundation,
    founder: &ActorKind,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match settlers {
        Settlers::Offer {} | Settlers::Movement {} => Ok(()),
        Settlers::Discharge { institution, fund } => {
            let kind = sections
                .work
                .institutional_households
                .get(institution.as_str())
                .ok_or_else(|| {
                    FieldError::new(
                        "institution",
                        format!("there is no kind of institutional household `{institution}`"),
                    )
                })?;
            if kind.keeper.as_ref() != Some(&foundation.founder) {
                return Err(FieldError::new(
                    "institution",
                    format!(
                        "`{institution}` is not kept by the founder `{}`",
                        foundation.founder
                    ),
                ));
            }
            let exit = kind
                .exit
                .as_ref()
                .filter(|exit| {
                    exit.to == (ExitTo::Household {})
                        && (exit.bounty.is_some() || exit.grant.is_some())
                })
                .ok_or_else(|| {
                    FieldError::new(
                        "institution",
                        format!(
                            "a member who leaves `{institution}` goes to no new household here \
                             with a bounty or a grant"
                        ),
                    )
                })?;
            match (fund, &exit.bounty) {
                (Some(fund), Some(_)) => {
                    if founder.funds.get(fund.as_str()).is_none() {
                        return Err(FieldError::new(
                            "fund",
                            format!(
                                "the kind of actor `{}` has no fund `{fund}`",
                                foundation.founder
                            ),
                        ));
                    }
                    Ok(())
                }
                (None, Some(_)) => Err(FieldError::new(
                    "fund",
                    format!("the exit from `{institution}` pays a bounty, and no fund pays it"),
                )),
                (Some(_), None) => Err(FieldError::new(
                    "fund",
                    format!("the exit from `{institution}` pays no bounty"),
                )),
                (None, None) => Ok(()),
            }
        }
        Settlers::Quota {
            actor_kind,
            households,
        } => {
            sections.actors.body(actor_kind, "actor_kind")?;
            at_least_one(households, "a number of households")
                .map_err(|error| error.within("households"))
        }
        Settlers::Service { statuses } => {
            if statuses.is_empty() {
                return Err(FieldError::new("statuses", "it names no status"));
            }
            check_unique(statuses, "statuses")?;
            for (at, status) in statuses.iter().enumerate() {
                sections
                    .society
                    .status(status, &format!("statuses[{at}]"))?;
            }
            Ok(())
        }
        Settlers::Trades { occupations } => {
            if occupations.is_empty() {
                return Err(FieldError::new("occupations", "it names no occupation"));
            }
            check_unique(occupations, "occupations")?;
            for (at, occupation) in occupations.iter().enumerate() {
                sections
                    .work
                    .occupation(occupation, &format!("occupations[{at}]"))?;
            }
            Ok(())
        }
    }
}

/// Checks that each standing gained by foundation is one some foundation template's package
/// begins with.
pub(super) fn check_founded_standings(section: &SettlementsSection) -> Result<(), FieldError> {
    for standing in &section.standings {
        if standing.gained.contains(&Gain::Foundation {})
            && !section.foundations.iter().any(|foundation| {
                foundation
                    .package
                    .as_ref()
                    .is_some_and(|package| package.standings.contains(&standing.id))
            })
        {
            return Err(FieldError::new(
                format!("standings[{}].gained", standing.id),
                "it is gained by foundation, and no foundation's package begins with it",
            ));
        }
    }
    Ok(())
}

/// Checks that each kind of actor that grants holdings at a foundation founds with some
/// foundation template, among `foundations`.
pub(super) fn check_foundation_grants(
    foundations: &[Foundation],
    holdings: &HoldingsSection,
) -> Result<(), FieldError> {
    for grant in &holdings.grants {
        if matches!(grant.occasion, Some(Occasion::Foundation { .. }))
            && !foundations
                .iter()
                .any(|foundation| foundation.founder == grant.actor)
        {
            return Err(FieldError::new(
                format!("grants[{}].occasion", grant.id),
                format!(
                    "it is made at a foundation by `{}`, which founds with no foundation template",
                    grant.actor
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

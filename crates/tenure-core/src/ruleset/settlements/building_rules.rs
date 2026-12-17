//! Building rules (M54): what an actor's jurisdiction, or a place of a standing, allows to be built
//! and how its plots and buildings may be altered: limits on new building, keyed to street rank and
//! the holder's status; changes of plot; encroachment on streets and public ground; what follows
//! a hazard; and the share of builders who comply.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Grantee, Part, Sections, SettlementsSection, WorkForm};
use crate::document::Id;
use crate::fixed::{Money, Quantity};
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false, positive_quantity};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::switch::{SwitchCondition, at_most};

/// A building rule (M54) of an actor's jurisdiction or of the places that hold a standing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildingRule {
    /// The rule's identifier.
    pub id: Id,
    /// The switch values under which it is in force; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// Where it applies.
    pub over: RuleScope,
    /// Its limits on new building. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// The changes of plot it allows or refuses, each kind given once. A change not listed is
    /// allowed without consent, fee or fine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<PlotChange>,
    /// The encroachment it tolerates. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encroachment: Option<Encroachment>,
    /// What follows a hazard. Absent, rebuilding as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_hazard: Option<AfterHazard>,
    /// The share of builders who comply, in thousandths from 1 to 1000. Absent, 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compliance: Option<Number<u32>>,
}

impl Declared for BuildingRule {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where a building rule applies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RuleScope {
    /// The jurisdiction of each actor of a kind (M35), whose rule it is.
    Jurisdiction {
        /// The kind of actor.
        actor_kind: Id,
    },
    /// Each place that holds a standing (M52), as the rule of the standing's grantee.
    Standing {
        /// The standing, which has a grantee that is an actor.
        standing: Id,
    },
}

/// A building rule's limits on new building.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// The height allowed on streets of a rank, each rank given once. A rank not listed has no
    /// limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heights: Vec<Height>,
    /// The materials a roof may be of, each given once. Absent, any its building type allows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roof: Vec<Id>,
    /// The materials walls may be of, each given once. Absent, any its building type allows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wall: Vec<Id>,
    /// The forms allowed to the holders of a status, each status given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatusForms>,
    /// The share of a plot that may be covered, in thousandths from 1 to 1000. Absent, all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Number<u32>>,
    /// The works required on the street front of a building on streets of a rank, each rank given
    /// once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fronts: Vec<Front>,
    /// What separates buildings. Absent, they may share walls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separation: Option<Separation>,
    /// The kinds of work barred from its places, such as a cemetery inside a town, each given
    /// once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub barred: Vec<Id>,
    /// The least distance of works at a point, such as cesspits, from the boundary of a plot,
    /// each kind given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub distances: Vec<Distance>,
    /// The equipment a household or ward must keep against fire, each good given once for each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equipment: Vec<Equipment>,
}

/// The height allowed on streets of a rank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Height {
    /// The street rank.
    pub rank: Id,
    /// The most centimetres, the unit of a structure's height in the city document, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centimetres: Option<Number<u32>>,
    /// The most storeys, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storeys: Option<Number<u32>>,
}

/// The forms allowed to the holders of a status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusForms {
    /// The status (M25).
    pub status: Id,
    /// The most storeys, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storeys: Option<Number<u32>>,
    /// The roof materials allowed, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roof: Vec<Id>,
    /// The most bays, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bays: Option<Number<u32>>,
}

/// A work required on the street front of a building on streets of a rank, such as a portico.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Front {
    /// The street rank.
    pub rank: Id,
    /// The kind of work, which is a property of a street segment.
    pub work: Id,
}

/// What separates buildings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Separation {
    /// The least gap between buildings.
    Gap {
        /// The gap, in decimetres, at least 1.
        decimetres: Number<u32>,
    },
    /// Detached: no shared walls, with no gap required.
    Detached {},
}

/// The least distance of works of a kind from the boundary of a plot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Distance {
    /// The kind of work, which stands at a point.
    pub work: Id,
    /// The distance, in decimetres, at least 1.
    pub decimetres: Number<u32>,
}

/// Equipment that must be kept against fire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Equipment {
    /// Who keeps it.
    pub by: KeptBy,
    /// The good, which is not a flow good.
    pub good: Id,
    /// The quantity, in thousandths of the good's unit or in items, at least 1.
    pub quantity: Number<Quantity>,
}

/// Who keeps equipment against fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum KeptBy {
    /// Each household.
    Household,
    /// Each ward.
    Ward,
}

/// A change of plot, which is a command, and whether it is allowed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlotChange {
    /// The change.
    pub change: Change,
    /// Whether it is allowed; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub allowed: bool,
    /// For an allowed change, the kind of actor (M35) whose consent it needs. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent: Option<Id>,
    /// For an allowed change, the levy (M42) paid as its fee, or for a refused one, the levy
    /// paid as its fine. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub levy: Option<Id>,
    /// For dividing a plot, the least frontage of a part, in decimetres, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontage: Option<Number<u32>>,
    /// For building outside the gates or on field land, the kind of actor in whose jurisdiction
    /// the building then lies. Absent, the jurisdiction it lay in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<Id>,
    /// For demolition, whether the holder must give security to rebuild; false if absent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub security: bool,
}

/// A kind of change of plot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    /// Dividing a plot.
    Divide,
    /// Joining plots.
    Join,
    /// Building on the back of a plot.
    Back,
    /// Turning a plot to garden.
    Garden,
    /// Building out over a street.
    OverStreet,
    /// Building outside the gates or on field land at the town's edge.
    Outside,
    /// Making ground from water.
    MadeGround,
    /// Demolition.
    Demolition,
}

impl Change {
    /// The change's name, as the ruleset writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Divide => "divide",
            Self::Join => "join",
            Self::Back => "back",
            Self::Garden => "garden",
            Self::OverStreet => "over-street",
            Self::Outside => "outside",
            Self::MadeGround => "made-ground",
            Self::Demolition => "demolition",
        }
    }
}

/// The encroachment a building rule tolerates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Encroachment {
    /// Encroachment on streets of a rank, each rank given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub streets: Vec<StreetEncroachment>,
    /// Encroachment on public ground. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<GroundEncroachment>,
}

/// Encroachment on streets of a rank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreetEncroachment {
    /// The street rank.
    pub rank: Id,
    /// The width lost in a decade, in decimetres, at least 1.
    pub decade: Number<u32>,
    /// The least width left, in decimetres, at least 1.
    pub floor: Number<u32>,
    /// The yearly fee for each metre of frontage, in base units, at least 1. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<Number<Money>>,
    /// The cost of a clearance, in base units, at least 1. Absent, it is never cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<Number<Money>>,
}

/// Encroachment on public ground, such as a market place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GroundEncroachment {
    /// The share that may be built over, in thousandths from 1 to 1000.
    pub share: Number<u32>,
    /// The yearly fee for each metre of frontage, in base units, at least 1. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<Number<Money>>,
    /// The cost of a clearance, in base units, at least 1. Absent, it is never cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<Number<Money>>,
}

/// What follows a hazard (M58).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AfterHazard {
    /// Rebuilding as before.
    Rebuild {},
    /// A replanning.
    Replan {
        /// The widths to which streets of a rank are widened, each rank given once.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        widen: Vec<Widening>,
        /// The width of the strips cleared as firebreaks, in decimetres, at least 1. Absent, none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        firebreaks: Option<Number<u32>>,
        /// The statuses of the holders moved elsewhere, each given once.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        moved: Vec<Id>,
        /// Whether those who lose land are compensated; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        compensation: bool,
    },
}

/// The width to which streets of a rank are widened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Widening {
    /// The street rank.
    pub rank: Id,
    /// The width, in decimetres, at least 1.
    pub decimetres: Number<u32>,
}

/// Checks a building rule against the section's street ranks, materials, kinds of work and
/// standings, and the switches, kinds of actor, statuses, goods and levies of earlier sections.
pub(super) fn check_rule(
    rule: &BuildingRule,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if let Some(when) = &rule.when {
        when.check(sections.terms.switches)
            .map_err(|error| error.within("when"))?;
    }
    match &rule.over {
        RuleScope::Jurisdiction { actor_kind } => {
            sections.actors.actor_kind(actor_kind, "over.actor_kind")?;
        }
        RuleScope::Standing { standing } => {
            let declared = section.standing(standing, "over.standing")?;
            if !matches!(declared.grantee, Some(Grantee::Actor { .. })) {
                return Err(FieldError::new(
                    "over.standing",
                    format!(
                        "the standing `{standing}` is not granted to an actor, whose rule it would be"
                    ),
                ));
            }
        }
    }
    if let Some(limits) = &rule.limits {
        check_limits(limits, section, sections).map_err(|error| error.within("limits"))?;
    }
    for (at, change) in rule.changes.iter().enumerate() {
        let field = format!("changes[{at}]");
        if rule.changes[..at]
            .iter()
            .any(|earlier| earlier.change == change.change)
        {
            return Err(FieldError::new(
                format!("{field}.change"),
                format!("`{}` is given twice", change.change.name()),
            ));
        }
        check_change(change, sections).map_err(|error| error.within(&field))?;
    }
    if let Some(encroachment) = &rule.encroachment {
        check_encroachment(encroachment, section).map_err(|error| error.within("encroachment"))?;
    }
    if let Some(AfterHazard::Replan {
        widen,
        firebreaks,
        moved,
        ..
    }) = &rule.after_hazard
    {
        let within = |error: FieldError| error.within("after_hazard");
        ranks_once(
            widen.iter().map(|widening| &widening.rank),
            section,
            "widen",
        )
        .map_err(within)?;
        for (at, widening) in widen.iter().enumerate() {
            at_least_one(&widening.decimetres, "a width")
                .map_err(|error| within(error.within(&format!("widen[{at}].decimetres"))))?;
        }
        if let Some(firebreaks) = firebreaks {
            at_least_one(firebreaks, "a width")
                .map_err(|error| within(error.within("firebreaks")))?;
        }
        check_unique(moved, "moved").map_err(within)?;
        for (at, status) in moved.iter().enumerate() {
            sections
                .society
                .status(status, &format!("moved[{at}]"))
                .map_err(within)?;
        }
    }
    if let Some(compliance) = &rule.compliance {
        share(compliance, "a share that complies").map_err(|error| error.within("compliance"))?;
    }
    Ok(())
}

/// Checks a share in thousandths from 1 to 1000.
fn share(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    at_least_one(number, what)?;
    at_most(number, 1000, what)
}

/// Checks the street ranks of a list, `field`, keyed by rank: each declared and given once.
fn ranks_once<'a>(
    ranks: impl Iterator<Item = &'a Id>,
    section: &SettlementsSection,
    field: &str,
) -> Result<(), FieldError> {
    let mut seen: Vec<&Id> = Vec::new();
    for (at, rank) in ranks.enumerate() {
        let field = format!("{field}[{at}].rank");
        if seen.contains(&rank) {
            return Err(FieldError::new(field, format!("`{rank}` is given twice")));
        }
        if section.street_ranks.get(rank.as_str()).is_none() {
            return Err(FieldError::new(
                field,
                format!("there is no street rank `{rank}`"),
            ));
        }
        seen.push(rank);
    }
    Ok(())
}

/// Checks materials allowed for a part: each given once, declared and a material for the part.
fn check_materials(
    materials: &[Id],
    part: Part,
    section: &SettlementsSection,
    field: &str,
) -> Result<(), FieldError> {
    check_unique(materials, field)?;
    for (at, id) in materials.iter().enumerate() {
        let field = format!("{field}[{at}]");
        let material = section.material(id, &field)?;
        if !material.parts.contains(&part) {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not a material for a {}", part.name()),
            ));
        }
    }
    Ok(())
}

/// Checks a building rule's limits on new building.
fn check_limits(
    limits: &Limits,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    ranks_once(
        limits.heights.iter().map(|height| &height.rank),
        section,
        "heights",
    )?;
    for (at, height) in limits.heights.iter().enumerate() {
        let field = format!("heights[{at}]");
        if height.centimetres.is_none() && height.storeys.is_none() {
            return Err(FieldError::new(
                field,
                "it gives neither centimetres nor storeys",
            ));
        }
        for (number, name) in [
            (&height.centimetres, "centimetres"),
            (&height.storeys, "storeys"),
        ] {
            if let Some(number) = number {
                at_least_one(number, "a height")
                    .map_err(|error| error.within(&format!("{field}.{name}")))?;
            }
        }
    }
    check_materials(&limits.roof, Part::Roof, section, "roof")?;
    check_materials(&limits.wall, Part::Wall, section, "wall")?;
    for (at, forms) in limits.statuses.iter().enumerate() {
        let field = format!("statuses[{at}]");
        if limits.statuses[..at]
            .iter()
            .any(|earlier| earlier.status == forms.status)
        {
            return Err(FieldError::new(
                format!("{field}.status"),
                format!("`{}` is given twice", forms.status),
            ));
        }
        sections
            .society
            .status(&forms.status, &format!("{field}.status"))?;
        if forms.storeys.is_none() && forms.roof.is_empty() && forms.bays.is_none() {
            return Err(FieldError::new(
                field,
                "it limits neither storeys, roof nor bays",
            ));
        }
        for (number, name) in [(&forms.storeys, "storeys"), (&forms.bays, "bays")] {
            if let Some(number) = number {
                at_least_one(number, "a number")
                    .map_err(|error| error.within(&format!("{field}.{name}")))?;
            }
        }
        check_materials(&forms.roof, Part::Roof, section, &format!("{field}.roof"))?;
    }
    if let Some(coverage) = &limits.coverage {
        share(coverage, "a share of a plot").map_err(|error| error.within("coverage"))?;
    }
    ranks_once(
        limits.fronts.iter().map(|front| &front.rank),
        section,
        "fronts",
    )?;
    for (at, front) in limits.fronts.iter().enumerate() {
        let field = format!("fronts[{at}].work");
        if section.work(&front.work, &field)?.form != (WorkForm::Segment {}) {
            return Err(FieldError::new(
                field,
                format!("`{}` is not a property of a street segment", front.work),
            ));
        }
    }
    if let Some(Separation::Gap { decimetres }) = &limits.separation {
        at_least_one(decimetres, "a gap").map_err(|error| error.within("separation.decimetres"))?;
    }
    check_unique(&limits.barred, "barred")?;
    for (at, work) in limits.barred.iter().enumerate() {
        section.work(work, &format!("barred[{at}]"))?;
    }
    for (at, distance) in limits.distances.iter().enumerate() {
        let field = format!("distances[{at}]");
        if limits.distances[..at]
            .iter()
            .any(|earlier| earlier.work == distance.work)
        {
            return Err(FieldError::new(
                format!("{field}.work"),
                format!("`{}` is given twice", distance.work),
            ));
        }
        if section.work(&distance.work, &format!("{field}.work"))?.form != (WorkForm::Point {}) {
            return Err(FieldError::new(
                format!("{field}.work"),
                format!("`{}` is not a work at a point", distance.work),
            ));
        }
        at_least_one(&distance.decimetres, "a distance")
            .map_err(|error| error.within(&format!("{field}.decimetres")))?;
    }
    for (at, equipment) in limits.equipment.iter().enumerate() {
        let field = format!("equipment[{at}]");
        if limits.equipment[..at]
            .iter()
            .any(|earlier| earlier.by == equipment.by && earlier.good == equipment.good)
        {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is given twice for the same keeper", equipment.good),
            ));
        }
        let good = sections
            .terms
            .goods
            .good(&equipment.good, &format!("{field}.good"))?;
        if good.is_flow() {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is a flow good, which is never kept", equipment.good),
            ));
        }
        positive_quantity(&equipment.quantity, "a quantity")
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
    }
    Ok(())
}

/// Checks a change of plot: a consent or fee only for an allowed change, and each field only
/// for the change it belongs to.
fn check_change(change: &PlotChange, sections: &Sections<'_>) -> Result<(), FieldError> {
    if let Some(consent) = &change.consent {
        if !change.allowed {
            return Err(FieldError::new(
                "consent",
                "the change is refused, so no consent allows it",
            ));
        }
        sections.actors.actor_kind(consent, "consent")?;
    }
    if let Some(levy) = &change.levy {
        sections.levies.levy(levy, "levy")?;
    }
    let only = |given: bool, field: &str, kind: Change| {
        if given && change.change != kind {
            Err(FieldError::new(
                field,
                format!("only `{}` gives `{field}`", kind.name()),
            ))
        } else {
            Ok(())
        }
    };
    only(change.frontage.is_some(), "frontage", Change::Divide)?;
    only(
        change.jurisdiction.is_some(),
        "jurisdiction",
        Change::Outside,
    )?;
    only(change.security, "security", Change::Demolition)?;
    if let Some(frontage) = &change.frontage {
        at_least_one(frontage, "a frontage").map_err(|error| error.within("frontage"))?;
    }
    if let Some(jurisdiction) = &change.jurisdiction {
        sections.actors.actor_kind(jurisdiction, "jurisdiction")?;
    }
    if change.security && !change.allowed {
        return Err(FieldError::new(
            "security",
            "demolition is refused, so no security is given for it",
        ));
    }
    Ok(())
}

/// Checks the encroachment a building rule tolerates.
fn check_encroachment(
    encroachment: &Encroachment,
    section: &SettlementsSection,
) -> Result<(), FieldError> {
    if encroachment.streets.is_empty() && encroachment.ground.is_none() {
        return Err(FieldError::new("", "it tolerates no encroachment"));
    }
    ranks_once(
        encroachment.streets.iter().map(|street| &street.rank),
        section,
        "streets",
    )?;
    for (at, street) in encroachment.streets.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("streets[{at}]"));
        at_least_one(&street.decade, "a width lost in a decade")
            .map_err(|error| within(error.within("decade")))?;
        at_least_one(&street.floor, "a least width")
            .map_err(|error| within(error.within("floor")))?;
        check_charges(&street.fee, &street.clearance).map_err(within)?;
    }
    if let Some(ground) = &encroachment.ground {
        let within = |error: FieldError| error.within("ground");
        share(&ground.share, "a share built over")
            .map_err(|error| within(error.within("share")))?;
        check_charges(&ground.fee, &ground.clearance).map_err(within)?;
    }
    Ok(())
}

/// Checks the fee and the cost of clearance of encroachment: each at least 1.
fn check_charges(
    fee: &Option<Number<Money>>,
    clearance: &Option<Number<Money>>,
) -> Result<(), FieldError> {
    if let Some(fee) = fee {
        positive_money(fee, "a fee").map_err(|error| error.within("fee"))?;
    }
    if let Some(clearance) = clearance {
        positive_money(clearance, "a clearance").map_err(|error| error.within("clearance"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

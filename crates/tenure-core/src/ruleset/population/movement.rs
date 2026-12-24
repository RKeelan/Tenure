//! Rules for movement of persons and households (M62).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{at_least_one, at_most, distinct};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::actors::Filling;
use crate::ruleset::credit::DefaultStep;
use crate::ruleset::holdings::{ObjectKind, Regrant, Survey, TenureTerm};
use crate::ruleset::levies::DueAmount;
use crate::ruleset::mechanisms::{
    ACTORS_FILE, CREDIT_FILE, Mechanisms, SETTLEMENTS_FILE, SOCIETY_FILE, WORK_FILE,
};
use crate::ruleset::number::Number;
use crate::ruleset::settlements::{Change, HazardEvent, Loss, Settlers};
use crate::ruleset::society::{Ladder, Want};
use crate::ruleset::work::Schedule;

#[cfg(test)]
mod tests;

/// The movement rules available in a settlement.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    /// Migration into the settlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull: Option<Pull>,
    /// What happens if an arriving household finds no dwelling or post.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrival: Option<Arrival>,
    /// How households move to a home that suits their wealth. Absent, only a household without a
    /// home looks for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moving_house: Option<MovingHouse>,
    /// The last step of household recourse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaving_in_deficit: Option<LeavingInDeficit>,
    /// Flight from harvest failure or flooding in the countryside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refugees: Option<Refugees>,
    /// Flight under an epidemic measure, which supplies the classes, share and term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight: Option<MovementRule>,
    /// A displaced household seeks another dwelling as its class does, then uses arrival.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub displacement: Option<MovementRule>,
    /// A search for vacant holdings in other rural units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub between_rural_units: Option<RuralMovement>,
    /// Households move with their actor, office or institutional household.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached: Option<MovementRule>,
    /// Movement directed by foundations, campaigns and scenarios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directed: Option<MovementRule>,
}

/// A movement rule whose parameters come from the declarations that invoke it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MovementRule {}

/// Monthly pull from rural units and through gateways.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pull {
    /// Monthly share of a rural unit's population before scaling, in thousandths.
    pub base_rate: Number<u32>,
    /// Weight of the gap between town day wages and rural income per head.
    pub wage_gap: Number<u32>,
    /// Weight of open places on the named distributions.
    pub open_places: Number<u32>,
    /// Weight of the rural unit's shortage of land.
    pub land_shortage: Number<u32>,
    /// Weight of the rural unit's shortage of food.
    pub food_shortage: Number<u32>,
    /// Distributions that contribute to pull.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub distributions: Vec<Id>,
    /// Share of people barred by their statuses who can leave regardless, in thousandths.
    pub unfree_share: Number<u32>,
    /// The share and terms for migrants who move singly into service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub singles: Option<SingleMigrants>,
    /// Monthly arrivals from outside by gateway kind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gateways: Vec<GatewayArrivals>,
}

/// Single young migrants taking posts with keep.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SingleMigrants {
    /// Share of arrivals who move singly, in thousandths. The rest are in whole households.
    pub share: Number<u32>,
    /// Terms of hire with keep, in preference order.
    pub hire: Vec<Id>,
    /// Annual share who return home to marry, in thousandths.
    pub marriage_return: Number<u32>,
}

/// Arrivals from outside for a settlement with a kind of gateway.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GatewayArrivals {
    /// The kind of gateway.
    pub gateway: Id,
    /// Expected arrivals per month, in thousandths of a person, whatever the settlement's size.
    /// Exactly one of `rate` and `per_thousand_residents` is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Number<u32>>,
    /// Expected arrivals per month for each thousand residents of the settlement, in thousandths
    /// of a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_thousand_residents: Option<Number<u32>>,
}

/// Outcomes for households that find neither a dwelling nor a post.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arrival {
    /// Days to search.
    pub days: Number<u32>,
    /// The class whose test admits households with no occupation or holdings.
    pub idle_class: Id,
    /// Share who join that class, in thousandths.
    pub join: Number<u32>,
    /// Share turned away, in thousandths.
    pub turn_away: Number<u32>,
    /// Share sent back to their place of origin, in thousandths.
    pub send_home: Number<u32>,
}

/// When a household whose home does not suit it looks for another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MovingHouse {
    /// The months for which a household's money must have reached a step of dwelling other than
    /// its home's before it counts, at least 1.
    pub reached_months: Number<u32>,
    /// The months since it last moved before a household looks again, at least 1.
    pub settled_months: Number<u32>,
    /// The share of the households whose homes do not suit them that begin to look each month, in
    /// thousandths, from 1 to 1000.
    pub share: Number<u32>,
}

/// What a household does when its last step of recourse is to leave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeavingInDeficit {
    /// Where the household goes.
    pub destination: DeficitDestination,
    /// The share of its money it carries, in thousandths.
    pub money: Number<u32>,
    /// The share of its movable goods it carries, in thousandths.
    pub goods: Number<u32>,
    /// The share that returns once the cause has passed, in thousandths.
    pub return_share: Number<u32>,
    /// The limit in years for that return.
    pub return_years: Number<u32>,
}

/// A destination for households leaving at recourse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DeficitDestination {
    /// The household's place of origin.
    Origin,
    /// The nearest rural unit with holdings open to takers under the rural movement rule.
    RuralUnit,
    /// The outside world.
    Outside,
}

/// Refugees from rural units and their outcomes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Refugees {
    /// Trigger below this share of the assessed yield, in thousandths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harvest_below: Option<Number<u32>>,
    /// Flood hazards that trigger flight.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floods: Vec<Id>,
    /// The share of the unit's households that flee, in thousandths.
    pub share: Number<u32>,
    /// Distributions they seek, at the nearest settlement with one open.
    pub distributions: Vec<Id>,
    /// The share who go home, in thousandths.
    pub go_home: Number<u32>,
    /// The share who settle, in thousandths.
    pub settle: Number<u32>,
    /// Any share enlisted and the kind of household they enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enlist: Option<Enlistment>,
    /// The share who die, in thousandths.
    pub die: Number<u32>,
}

/// Enlistment of refugees in an institutional household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Enlistment {
    /// Kind of institutional household.
    pub household: Id,
    /// The share that enlists, in thousandths.
    pub share: Number<u32>,
}

/// Movement by households leaving a rural unit or forming where there is no vacant land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuralMovement {
    /// Maximum distance in metres to another rural unit.
    pub distance: Number<u32>,
    /// Tenures that can regrant land to takers.
    pub tenures: Vec<Id>,
    /// Weight of the due asked when choosing between holdings.
    pub due_weight: Number<u32>,
}

impl Movement {
    pub(super) fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub(super) fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        if let Some(pull) = &self.pull {
            pull.validate(sections)
                .map_err(|error| error.within("pull"))?;
        }
        if self.pull.is_some() || self.displacement.is_some() {
            require(&self.arrival, "arrival", "arrival")?;
        }
        if let Some(arrival) = &self.arrival {
            arrival
                .validate(sections)
                .map_err(|error| error.within("arrival"))?;
        }
        if let Some(moving) = &self.moving_house {
            moving
                .validate()
                .map_err(|error| error.within("moving_house"))?;
        }
        if let Some(leaving) = &self.leaving_in_deficit {
            if leaving.destination == DeficitDestination::RuralUnit {
                require(
                    &self.between_rural_units,
                    "leaving_in_deficit.destination",
                    "between_rural_units",
                )?;
            }
            check_shares(&[
                ("money", &leaving.money),
                ("goods", &leaving.goods),
                ("return_share", &leaving.return_share),
            ])
            .map_err(|error| error.within("leaving_in_deficit"))?;
            at_least_one(&leaving.return_years, "a return term")
                .map_err(|error| error.within("leaving_in_deficit.return_years"))?;
        }
        if let Some(refugees) = &self.refugees {
            refugees
                .validate(sections)
                .map_err(|error| error.within("refugees"))?;
        }
        if let Some(rural) = &self.between_rural_units {
            rural
                .validate(sections)
                .map_err(|error| error.within("between_rural_units"))?;
        }
        Ok(())
    }

    // These declarations can invoke a movement rule without naming it by identifier.
    pub(in crate::ruleset) fn resolve_earlier_sections(
        &self,
        sections: &Mechanisms,
    ) -> Result<(), crate::ruleset::LoadError> {
        for recourse in &sections.credit.recourse {
            if recourse.has_step("leave") {
                require(
                    &self.leaving_in_deficit,
                    &format!("recourse[{}].steps", recourse.id),
                    "leaving_in_deficit",
                )
                .map_err(|error| error.in_file(CREDIT_FILE))?;
            }
        }
        for class in &sections.society.classes {
            if !sections
                .credit
                .recourse
                .iter()
                .any(|recourse| recourse.classes.contains(&class.id))
            {
                require(
                    &self.leaving_in_deficit,
                    &format!("classes[{}]", class.id),
                    "leaving_in_deficit",
                )
                .map_err(|error| error.in_file(SOCIETY_FILE))?;
            }
        }
        for default in &sections.credit.defaults {
            for (index, step) in default.steps.iter().enumerate() {
                if matches!(step, DefaultStep::Eviction {}) {
                    require(
                        &self.displacement,
                        &format!("defaults[{}].steps[{index}]", default.id),
                        "displacement",
                    )
                    .map_err(|error| error.in_file(CREDIT_FILE))?;
                }
            }
        }
        for actor in &sections.actors.actors {
            for office in &actor.offices {
                if matches!(office.filling, Filling::Appointment { outside: true, .. }) {
                    require(
                        &self.attached,
                        &format!(
                            "actors[{}].offices[{}].filling.outside",
                            actor.id, office.id
                        ),
                        "attached",
                    )
                    .map_err(|error| error.in_file(ACTORS_FILE))?;
                }
            }
        }
        for household in &sections.work.institutional_households {
            if household
                .presence
                .as_ref()
                .is_some_and(|presence| !matches!(presence.schedule, Schedule::Permanent {}))
            {
                require(
                    &self.attached,
                    &format!(
                        "institutional_households[{}].presence.schedule",
                        household.id
                    ),
                    "attached",
                )
                .map_err(|error| error.in_file(WORK_FILE))?;
            }
        }
        for standing in &sections.settlements.standings {
            for (index, loss) in standing.lost.iter().enumerate() {
                if matches!(loss, Loss::Removal {}) {
                    require(
                        &self.attached,
                        &format!("standings[{}].lost[{index}]", standing.id),
                        "attached",
                    )
                    .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
                }
            }
        }
        for hazard in &sections.settlements.hazards {
            let displaces = match &hazard.event {
                HazardEvent::Fire(_) => true,
                HazardEvent::Flood { damage, .. } | HazardEvent::WorkFailure { damage, .. } => {
                    damage.displaced.value > 0
                }
            };
            if displaces {
                require(
                    &self.displacement,
                    &format!("hazards[{}].event", hazard.id),
                    "displacement",
                )
                .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            }
        }
        for rule in &sections.settlements.building_rules {
            for (index, change) in rule.changes.iter().enumerate() {
                if change.change == Change::Demolition && change.allowed {
                    require(
                        &self.displacement,
                        &format!("building_rules[{}].changes[{index}]", rule.id),
                        "displacement",
                    )
                    .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
                }
            }
        }
        if let Some(homes) = sections
            .settlements
            .private_building
            .as_ref()
            .and_then(|rule| rule.own_homes.as_ref())
        {
            require(
                &self.moving_house,
                "private_building.own_homes",
                "moving_house",
            )
            .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            if homes.sitting_tenants {
                require(
                    &self.displacement,
                    "private_building.own_homes.sitting_tenants",
                    "displacement",
                )
                .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            }
        }
        for foundation in &sections.settlements.foundations {
            for (index, settlers) in foundation.settlers.iter().enumerate() {
                let field = format!("foundations[{}].settlers[{index}]", foundation.id);
                match settlers {
                    Settlers::Offer {} => require(&self.pull, &field, "pull"),
                    Settlers::Quota { .. } | Settlers::Movement {} => {
                        require(&self.directed, &field, "directed")
                    }
                    _ => Ok(()),
                }
                .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            }
        }
        for campaign in &sections.settlements.campaigns {
            if campaign.captured.value > 0 {
                require(
                    &self.directed,
                    &format!("campaigns[{}].captured", campaign.id),
                    "directed",
                )
                .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            }
            if campaign
                .returns
                .as_ref()
                .is_some_and(|returns| returns.captives.is_some())
            {
                require(
                    &self.directed,
                    &format!("campaigns[{}].returns.captives", campaign.id),
                    "directed",
                )
                .map_err(|error| error.in_file(SETTLEMENTS_FILE))?;
            }
        }
        if self.moving_house.is_some() {
            check_rents(sections).map_err(|error| error.in_file(SOCIETY_FILE))?;
        }
        Ok(())
    }
}

impl Pull {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check_shares(&[
            ("base_rate", &self.base_rate),
            ("unfree_share", &self.unfree_share),
        ])?;
        check_distributions(sections, &self.distributions)?;
        distinct(&self.gateways, "gateways", |row| &row.gateway)?;
        for (index, row) in self.gateways.iter().enumerate() {
            sections
                .markets
                .gateway_kind(&row.gateway, &format!("gateways[{index}].gateway"))?;
            if row.rate.is_some() == row.per_thousand_residents.is_some() {
                return Err(FieldError::new(
                    format!("gateways[{index}]"),
                    "arrivals give a rate or a rate per thousand residents, exactly one",
                ));
            }
        }
        if let Some(singles) = &self.singles {
            check_shares(&[
                ("singles.share", &singles.share),
                ("singles.marriage_return", &singles.marriage_return),
            ])?;
            nonempty(&singles.hire, "singles.hire")?;
            distinct(&singles.hire, "singles.hire", |id| id)?;
            for (index, id) in singles.hire.iter().enumerate() {
                let field = format!("singles.hire[{index}]");
                if sections.work.term_of_hire(id, &field)?.keep.is_none() {
                    return Err(FieldError::new(
                        field,
                        format!("term of hire `{id}` gives no keep"),
                    ));
                }
            }
        }
        Ok(())
    }
}

impl Arrival {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        at_least_one(&self.days, "a search term").map_err(|error| error.within("days"))?;
        let class = sections.society.class(&self.idle_class, "idle_class")?;
        if !class.tests.iter().any(|test| test.idle) {
            return Err(FieldError::new(
                "idle_class",
                format!("class `{}` has no idle test", class.id),
            ));
        }
        check_outcomes(&[
            ("join", &self.join),
            ("turn_away", &self.turn_away),
            ("send_home", &self.send_home),
        ])
    }
}

impl MovingHouse {
    fn validate(&self) -> Result<(), FieldError> {
        at_least_one(&self.reached_months, "a number of months")
            .map_err(|error| error.within("reached_months"))?;
        at_least_one(&self.settled_months, "a number of months")
            .map_err(|error| error.within("settled_months"))?;
        at_least_one(&self.share, "a share")
            .and_then(|()| at_most(&self.share, 1000, "a share"))
            .map_err(|error| error.within("share"))
    }
}

impl Refugees {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        if let Some(below) = &self.harvest_below {
            at_least_one(below, "a harvest threshold")
                .and_then(|()| at_most(below, 1000, "a harvest threshold"))
                .map_err(|error| error.within("harvest_below"))?;
            if !sections
                .holdings
                .assessment
                .as_ref()
                .is_some_and(|assessment| matches!(assessment.survey, Survey::Yield { .. }))
            {
                return Err(FieldError::new(
                    "harvest_below",
                    "requires an assessment by yield",
                ));
            }
        } else if self.floods.is_empty() {
            return Err(FieldError::new(
                "floods",
                "give a harvest threshold or at least one flood hazard",
            ));
        }
        distinct(&self.floods, "floods", |id| id)?;
        for (index, id) in self.floods.iter().enumerate() {
            let field = format!("floods[{index}]");
            if !matches!(
                sections.settlements.hazard(id, &field)?.event,
                HazardEvent::Flood { .. }
            ) {
                return Err(FieldError::new(
                    field,
                    format!("hazard `{id}` is not a flood"),
                ));
            }
        }
        at_most(&self.share, 1000, "a share").map_err(|error| error.within("share"))?;
        nonempty(&self.distributions, "distributions")?;
        check_distributions(sections, &self.distributions)?;
        let mut outcomes = vec![
            ("go_home", &self.go_home),
            ("settle", &self.settle),
            ("die", &self.die),
        ];
        if let Some(enlist) = &self.enlist {
            sections
                .work
                .institution_kind(&enlist.household, "enlist.household")?;
            outcomes.push(("enlist.share", &enlist.share));
        }
        check_outcomes(&outcomes)
    }
}

impl RuralMovement {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        at_least_one(&self.distance, "a distance").map_err(|error| error.within("distance"))?;
        nonempty(&self.tenures, "tenures")?;
        distinct(&self.tenures, "tenures", |id| id)?;
        for (index, id) in self.tenures.iter().enumerate() {
            let field = format!("tenures[{index}]");
            let tenure = sections.holdings.tenure(id, &field)?;
            if !tenure.objects.contains(&ObjectKind::Land)
                || !tenure.admits_households()
                || !tenure
                    .regrant
                    .iter()
                    .flat_map(|rule| rule.branches())
                    .any(|branch| matches!(branch, Regrant::Taker { .. } | Regrant::Let { .. }))
            {
                return Err(FieldError::new(
                    field,
                    format!(
                        "tenure `{id}` does not regrant land to households that offer to take it"
                    ),
                ));
            }
        }
        Ok(())
    }
}

fn check_distributions(sections: &Mechanisms, ids: &[Id]) -> Result<(), FieldError> {
    distinct(ids, "distributions", |id| id)?;
    for (index, id) in ids.iter().enumerate() {
        if sections.levies.distributions.get(id.as_str()).is_none() {
            return Err(FieldError::new(
                format!("distributions[{index}]"),
                format!("there is no distribution `{id}`"),
            ));
        }
    }
    Ok(())
}

fn check_shares(shares: &[(&str, &Number<u32>)]) -> Result<(), FieldError> {
    for (field, share) in shares {
        at_most(share, 1000, "a share").map_err(|error| error.within(field))?;
    }
    Ok(())
}

fn check_outcomes(shares: &[(&str, &Number<u32>)]) -> Result<(), FieldError> {
    check_shares(shares)?;
    if shares.iter().map(|(_, share)| share.value).sum::<u32>() != 1000 {
        return Err(FieldError::new("", "outcome shares must total 1000"));
    }
    Ok(())
}

fn nonempty<T>(items: &[T], field: &str) -> Result<(), FieldError> {
    if items.is_empty() {
        return Err(FieldError::new(field, "give at least one entry"));
    }
    Ok(())
}

/// Checks that each step of dwelling on a ladder of wants has a rent, by which households that
/// move house compare homes: a due by dwelling under a tenure open to households, which is by the
/// night exactly when the dwelling's share is let by the night. Such a due charges any dwelling,
/// since its last rate has no condition.
fn check_rents(sections: &Mechanisms) -> Result<(), FieldError> {
    let rented = |by_night: bool| {
        sections.levies.levies.iter().any(|levy| {
            levy.due().is_some_and(|due| {
                let tenure = |id: &Id| sections.holdings.tenures.get(id.as_str());
                matches!(due.amount, DueAmount::Dwelling { .. })
                    && due.tenure.as_ref().and_then(tenure).is_some_and(|tenure| {
                        tenure.admits_households()
                            && (tenure.term == TenureTerm::Night {}) == by_night
                    })
            })
        })
    };
    let (rented_by_night, rented_by_term) = (rented(true), rented(false));
    let check = |ladder: &Ladder, field: &str| {
        for rung in &ladder.rungs {
            let Want::Dwelling { share, .. } = &rung.want else {
                continue;
            };
            let by_night = sections
                .society
                .dwelling_shares
                .get(share.as_str())
                .is_some_and(|share| share.by_night);
            let (found, tenure) = if by_night {
                (rented_by_night, "by the night")
            } else {
                (rented_by_term, "other than by the night")
            };
            if !found {
                return Err(FieldError::new(
                    format!("{field}.rungs[{}].want.share", rung.id),
                    format!(
                        "households move house by comparing rents, and no due by dwelling is \
                         under a tenure {tenure} that is open to households, so `{share}` has no \
                         rent"
                    ),
                ));
            }
        }
        Ok(())
    };
    for class in &sections.society.classes {
        if let Some(ladder) = &class.ladder {
            check(ladder, &format!("classes[{}].ladder", class.id))?;
        }
        for grade in &class.grades {
            if let Some(ladder) = &grade.ladder {
                check(
                    ladder,
                    &format!("classes[{}].grades[{}].ladder", class.id, grade.id),
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn require<T>(rule: &Option<T>, field: &str, kind: &str) -> Result<(), FieldError> {
    if rule.is_none() {
        return Err(FieldError::new(
            field,
            format!("population.json must declare movement.{kind}"),
        ));
    }
    Ok(())
}

//! The presence of a kind of institutional household (mechanism M34): when it is here, the
//! settlements it visits and passes through, the standing part that stays all year, how it
//! lodges and how it is funded.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::InstitutionKind;
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::TermsContext;
use crate::ruleset::society::SocietySection;
use crate::ruleset::switch::at_most;

/// When and where an institutional household is present, how it lodges and how it is funded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Presence {
    /// When it is here.
    pub schedule: Schedule,
    /// The settlements it visits, each given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visits: Vec<Id>,
    /// The settlements it passes through, each given once and none that it visits. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passes: Vec<Id>,
    /// The share of its places that stays here all year, in thousandths, from 1 to 999. Absent,
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<Number<u32>>,
    /// How it lodges while here, in order of use, each kind once. Absent, in its own building,
    /// which a kind without one gives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lodging: Vec<Lodging>,
    /// How it is funded while here. Absent, by its keeper's fund here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funding: Option<Funding>,
}

/// When an institutional household is here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Schedule {
    /// Always.
    Permanent {},
    /// On the days of marks (M1), such as law terms, a session or a fair.
    Marks {
        /// The marks, at least one, each given once.
        marks: Vec<Id>,
    },
    /// At a frequency and for a length of stay drawn each year.
    Drawn {
        /// The visits expected each year, in thousandths, at least 1.
        visits: Number<u32>,
        /// The days of a stay on average, at least 1.
        days: Number<u32>,
    },
    /// One year in a fixed cycle of years, such as alternate years.
    Cycle {
        /// The years of the cycle, at least 2.
        every: Number<u32>,
        /// The year of the cycle in which it is here, counted from 0 at the start of the
        /// scenario, below `every`; 0 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        year: Option<Number<u32>>,
        /// The marks (M1) on whose days it is here in those years, each given once, as in an
        /// examination year. Absent, it is here all of those years.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Id>,
    },
}

/// How an institutional household lodges while here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Lodging {
    /// In the keeper's own buildings.
    Keeper {},
    /// In rooms rented by the night, at a rent (M42).
    Rented {
        /// The rent.
        rent: Id,
    },
    /// With hosts who owe it lodging for so many persons and days.
    Hosts(Hosts),
}

impl Lodging {
    /// The kind of lodging.
    fn kind(&self) -> &'static str {
        match self {
            Self::Keeper {} => "keeper",
            Self::Rented { .. } => "rented",
            Self::Hosts(_) => "hosts",
        }
    }
}

/// Hosts who owe an institutional household lodging.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hosts {
    /// Who owes it: the households of a class (M27), the holders of a status (M25), or the
    /// actors of a kind (M35), such as religious houses that owe a right of hospitality. Exactly
    /// one is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Id>,
    /// The status whose holders owe it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
    /// The kind of actor whose actors owe it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_kind: Option<Id>,
    /// The persons each host lodges, at least 1.
    pub persons: Number<u32>,
    /// The days a year each host owes, at least 1.
    pub days: Number<u32>,
}

/// How an institutional household is funded while here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Funding {
    /// From the keeper's fund (M37) here.
    Keeper {
        /// The kind of fund.
        fund: Id,
    },
    /// By a remittance (M45) from the keeper's fund elsewhere.
    Remittance {
        /// The remittance.
        remittance: Id,
    },
    /// With money the visitors bring from the outside world.
    Outside {
        /// The money each member brings for each day here, in base units of the money of
        /// account, at least 1.
        per_day: Number<Money>,
    },
}

/// Checks the presence of a kind of institutional household, which a kind without a keeper
/// gives, funded from outside, and a kind without a building of its own gives, with its lodging.
pub(super) fn check(
    kind: &InstitutionKind,
    context: &TermsContext<'_>,
    society: &SocietySection,
) -> Result<(), FieldError> {
    let Some(presence) = &kind.presence else {
        if kind.keeper.is_none() {
            return Err(FieldError::new(
                "presence",
                "there is no keeper, so the visitors come from outside and it gives their \
                 presence and the money they bring",
            ));
        }
        if kind.building.is_none() {
            return Err(FieldError::new(
                "presence",
                "it has no building of its own, so it gives its presence and how it lodges",
            ));
        }
        return Ok(());
    };
    let within = |error: FieldError| error.within("presence");
    check_presence(kind, presence, context, society).map_err(within)
}

/// Checks the presence of a kind of institutional household.
fn check_presence(
    kind: &InstitutionKind,
    presence: &Presence,
    context: &TermsContext<'_>,
    society: &SocietySection,
) -> Result<(), FieldError> {
    check_schedule(&presence.schedule, context).map_err(|error| error.within("schedule"))?;
    let permanent = presence.schedule == (Schedule::Permanent {});
    let away = [
        (
            !presence.visits.is_empty(),
            "visits",
            "settlements it visits",
        ),
        (
            !presence.passes.is_empty(),
            "passes",
            "settlements it passes through",
        ),
        (presence.standing.is_some(), "standing", "standing part"),
    ];
    if permanent && let Some((_, field, what)) = away.iter().find(|(given, _, _)| *given) {
        return Err(FieldError::new(
            *field,
            format!("it is here always, so it has no {what}"),
        ));
    }
    check_unique(&presence.visits, "visits")?;
    check_unique(&presence.passes, "passes")?;
    for (at, settlement) in presence.passes.iter().enumerate() {
        if presence.visits.contains(settlement) {
            return Err(FieldError::new(
                format!("passes[{at}]"),
                format!("it visits `{settlement}`, so it does not only pass through it"),
            ));
        }
    }
    if let Some(standing) = &presence.standing {
        let within = |error: FieldError| error.within("standing");
        at_least_one(standing, "a standing part").map_err(within)?;
        at_most(standing, 999, "a standing part").map_err(within)?;
    }
    if presence.lodging.is_empty() && kind.building.is_none() {
        return Err(FieldError::new(
            "lodging",
            "it has no building of its own, so it gives how it lodges",
        ));
    }
    for (at, lodging) in presence.lodging.iter().enumerate() {
        let within = |error: FieldError| error.within(&format!("lodging[{at}]"));
        if presence.lodging[..at]
            .iter()
            .any(|earlier| earlier.kind() == lodging.kind())
        {
            return Err(within(FieldError::new(
                "kind",
                format!("`{}` is given twice", lodging.kind()),
            )));
        }
        match lodging {
            Lodging::Keeper {} if kind.keeper.is_none() => {
                return Err(within(FieldError::new(
                    "",
                    "there is no keeper whose buildings lodge it",
                )));
            }
            Lodging::Hosts(hosts) => check_hosts(hosts, society).map_err(within)?,
            _ => {}
        }
    }
    match &presence.funding {
        Some(Funding::Keeper { .. } | Funding::Remittance { .. }) | None
            if kind.keeper.is_none() =>
        {
            Err(FieldError::new(
                "funding",
                "there is no keeper, so the visitors bring money from outside",
            ))
        }
        Some(Funding::Outside { per_day }) => positive_money(per_day, "the money brought a day")
            .map_err(|error| error.within("funding.per_day")),
        _ => Ok(()),
    }
}

/// Checks when an institutional household is here.
fn check_schedule(schedule: &Schedule, context: &TermsContext<'_>) -> Result<(), FieldError> {
    match schedule {
        Schedule::Permanent {} => Ok(()),
        Schedule::Marks { marks } => {
            if marks.is_empty() {
                return Err(FieldError::new("marks", "it names no mark"));
            }
            check_marks(marks, context)
        }
        Schedule::Drawn { visits, days } => {
            at_least_one(visits, "a number of visits").map_err(|error| error.within("visits"))?;
            at_least_one(days, "a number of days").map_err(|error| error.within("days"))?;
            let year = context.calendar.longest_year();
            if days.get() > year {
                return Err(FieldError::new(
                    "days",
                    format!("a stay is at most a year, and the longest year has {year} days"),
                ));
            }
            Ok(())
        }
        Schedule::Cycle { every, year, marks } => {
            if every.get() < 2 {
                return Err(FieldError::new(
                    "every",
                    "a cycle of one year is every year, so a cycle is at least 2 years",
                ));
            }
            if let Some(year) = year
                && year.get() >= every.get()
            {
                return Err(FieldError::new(
                    "year",
                    format!(
                        "the years of the cycle are counted from 0, so the year is below {}",
                        every.get()
                    ),
                ));
            }
            check_marks(marks, context)
        }
    }
}

/// Checks that the marks of a schedule are declared marks, each given once, in the field
/// `marks`.
fn check_marks(marks: &[Id], context: &TermsContext<'_>) -> Result<(), FieldError> {
    check_unique(marks, "marks")?;
    for (at, mark) in marks.iter().enumerate() {
        if context.calendar.marks.get(mark.as_str()).is_none() {
            return Err(FieldError::new(
                format!("marks[{at}]"),
                format!("there is no mark `{mark}`"),
            ));
        }
    }
    Ok(())
}

/// Checks the hosts who owe an institutional household lodging.
fn check_hosts(hosts: &Hosts, society: &SocietySection) -> Result<(), FieldError> {
    let given = [
        hosts.class.is_some(),
        hosts.status.is_some(),
        hosts.actor_kind.is_some(),
    ];
    if given.iter().filter(|given| **given).count() != 1 {
        return Err(FieldError::new(
            "",
            "it gives exactly one of a class, a status and a kind of actor as the hosts",
        ));
    }
    if let Some(class) = &hosts.class {
        society.class(class, "class")?;
    }
    if let Some(status) = &hosts.status {
        society.status(status, "status")?;
    }
    at_least_one(&hosts.persons, "a number of persons").map_err(|error| error.within("persons"))?;
    at_least_one(&hosts.days, "a number of days").map_err(|error| error.within("days"))
}

#[cfg(test)]
mod tests;

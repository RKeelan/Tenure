//! Working time (mechanism M2): the minutes a person can work on a day, bounded by daylight less
//! a seasonal allowance, and by stoppages on marked days.
//!
//! This module holds the ruleset's daylight rule, allowances and stoppages, the checks on them, and
//! how long a day is light. Working out a day's hours is the simulation's work.
//! `docs/specs/ruleset.md` specifies the encoding.

mod daylight;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::calendar::{BaseYear, Calendar, check_unique};
use super::mechanisms::{Declarations, Declared};
use super::number::Number;
use super::switch::{SwitchCondition, Switched, Switches, at_most, check_when};
use crate::document::Id;

pub use self::daylight::Latitude;

/// The minutes in a day, which no daylight, allowance or cut exceeds.
pub const MINUTES_IN_A_DAY: u32 = 1440;

/// Working time: one daylight rule per ruleset, with its allowances and stoppages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkingTime {
    /// How long the day is light.
    pub daylight: Daylight,
    /// The minutes of daylight not worked, on a day in no season of `seasons`; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowance: Option<Switched<Number<u32>>>,
    /// The allowance in seasons, each a mark. A day takes the allowance of the first season in
    /// the list whose mark it falls in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seasons: Vec<Season>,
    /// The kinds of establishment that may work or trade after dark (M30). Absent, none may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_dark: Option<Switched<Vec<Id>>>,
    /// The stoppages: rules on marked days that withdraw labour or cut the day short.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub stoppages: Declarations<Stoppage>,
}

/// How long the day is light.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Daylight {
    /// Daylight at the city's latitude, a fact of the city, through the base year.
    Latitude {},
    /// The minutes of daylight in each month of the base year.
    Table {
        /// The minutes of daylight, one entry for each month of the base year in order, and one
        /// more for the extra days of a year that has them; each at most 1440.
        months: Vec<Number<u32>>,
    },
}

/// The allowance in a season.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Season {
    /// The mark whose days are the season.
    pub mark: Id,
    /// The minutes of daylight not worked, at most 1440.
    pub allowance: Switched<Number<u32>>,
}

/// A stoppage: on the days of a mark, a share of the labour of those it binds is withdrawn, or
/// the day is cut short, or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stoppage {
    /// The stoppage's identifier.
    pub id: Id,
    /// The switch values under which the stoppage holds; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The mark on whose days it falls.
    pub mark: Id,
    /// The kinds of establishment whose workers it binds (M30). With `occupations`, it binds
    /// whoever works in one of these kinds or at one of those occupations; with neither, it binds
    /// everyone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub establishment_kinds: Vec<Id>,
    /// The occupations whose workers it binds (M30).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub occupations: Vec<Id>,
    /// Whether it binds the town or the country; absent, both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<Area>,
    /// The share of their labour withdrawn, in thousandths, at most 1000; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Switched<Number<u32>>>,
    /// The minutes cut from the end of the day, at most 1440; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<Switched<Number<u32>>>,
    /// Whether markets close; false if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markets_close: Option<Switched<bool>>,
    /// Whether owed labour (M33) may be called; false if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed_labour: Option<Switched<bool>>,
}

impl Declared for Stoppage {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where a stoppage binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Area {
    /// The settlement on the city plane.
    Town,
    /// The rural units.
    Country,
}

/// Checks a number of minutes in a day.
fn minutes(number: &Number<u32>) -> Result<(), FieldError> {
    at_most(number, MINUTES_IN_A_DAY, "a number of minutes in a day")
}

/// Checks an optional switched number with `check`, as the field `field`.
fn check_switched(
    value: Option<&Switched<Number<u32>>>,
    field: &str,
    switches: &Switches,
    check: impl Fn(&Number<u32>) -> Result<(), FieldError>,
) -> Result<(), FieldError> {
    value.map_or(Ok(()), |value| {
        value
            .check(switches, check)
            .map_err(|error| error.within(field))
    })
}

impl WorkingTime {
    /// Checks working time against the calendar, whose marks it names, and the switches.
    ///
    /// # Errors
    ///
    /// The first field found, in the order daylight, allowance, seasons, after dark, stoppages,
    /// that breaks a rule, with its path from working time.
    pub fn validate(&self, calendar: &Calendar, switches: &Switches) -> Result<(), FieldError> {
        if let Daylight::Table { months } = &self.daylight {
            check_table(months, &calendar.year).map_err(|error| error.within("daylight.months"))?;
        }
        check_switched(self.allowance.as_ref(), "allowance", switches, minutes)?;
        for (at, season) in self.seasons.iter().enumerate() {
            let field = format!("seasons[{at}]");
            if self.seasons[..at]
                .iter()
                .any(|earlier| earlier.mark == season.mark)
            {
                return Err(FieldError::new(
                    format!("{field}.mark"),
                    format!("the mark `{}` is a season twice", season.mark),
                ));
            }
            check_mark(calendar, &season.mark).map_err(|error| error.within(&field))?;
            season
                .allowance
                .check(switches, minutes)
                .map_err(|error| error.within(&format!("{field}.allowance")))?;
        }
        if let Some(after_dark) = &self.after_dark {
            after_dark
                .check(switches, |kinds| check_unique(kinds, ""))
                .map_err(|error| error.within("after_dark"))?;
        }
        for stoppage in &self.stoppages {
            check_stoppage(stoppage, calendar, switches)
                .map_err(|error| error.within(&format!("stoppages[{}]", stoppage.id)))?;
        }
        Ok(())
    }
}

/// Checks a daylight table against the months of the base year.
fn check_table(months: &[Number<u32>], year: &BaseYear) -> Result<(), FieldError> {
    let expected = match year {
        BaseYear::Modern {} => 12,
        BaseYear::Declared {
            months, extra_days, ..
        }
        | BaseYear::World {
            months, extra_days, ..
        } => months.len() + usize::from(extra_days.is_some()),
    };
    if months.len() != expected {
        return Err(FieldError::new(
            "",
            format!(
                "there are {} entries for a year of {expected} months and extra days",
                months.len()
            ),
        ));
    }
    for (at, number) in months.iter().enumerate() {
        minutes(number).map_err(|error| error.within(&format!("[{at}]")))?;
    }
    Ok(())
}

/// Checks that the calendar has the mark `mark`, as the field `mark`.
fn check_mark(calendar: &Calendar, mark: &Id) -> Result<(), FieldError> {
    if calendar.marks.get(mark.as_str()).is_none() {
        return Err(FieldError::new(
            "mark",
            format!("there is no mark `{mark}` in the calendar"),
        ));
    }
    Ok(())
}

fn check_stoppage(
    stoppage: &Stoppage,
    calendar: &Calendar,
    switches: &Switches,
) -> Result<(), FieldError> {
    check_when(stoppage.when.as_ref(), switches)?;
    check_mark(calendar, &stoppage.mark)?;
    check_unique(&stoppage.establishment_kinds, "establishment_kinds")?;
    check_unique(&stoppage.occupations, "occupations")?;
    check_switched(stoppage.share.as_ref(), "share", switches, |share| {
        at_most(share, 1000, "a share in thousandths")
    })?;
    check_switched(stoppage.cut.as_ref(), "cut", switches, minutes)?;
    for (field, flag) in [
        ("markets_close", &stoppage.markets_close),
        ("owed_labour", &stoppage.owed_labour),
    ] {
        if let Some(flag) = flag {
            flag.check(switches, |_| Ok(()))
                .map_err(|error| error.within(field))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

//! The ruleset's calendar (mechanism M1): its seasons, marks and due dates, the reckoning its
//! dates are given in, and for an invented world its own year, months and weeks.
//!
//! The calendar maps the simulation's count of days to the dates in which a ruleset states its
//! rules. This module holds the calendar as a ruleset gives it, the checks on it, and in `days` the
//! days on which date expressions fall. `docs/specs/ruleset.md` specifies both.
//!
//! Solar dates use the proleptic Gregorian calendar (the modern calendar) or the Julian
//! calendar, both with astronomical year numbering, in which the year before 1 is 0.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::FieldError;
use super::chains::longest_chains;
use super::mechanisms::{Declarations, Declared};
use super::number::{Number, NumberVisitor};
use super::switch::{SwitchCondition, Switches, check_when};
use crate::document::Id;

mod days;

/// The most marks in a chain in which each is dated by the next.
pub const MAX_MARK_CHAIN: usize = 100;

/// The calendar: one per ruleset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    /// The base solar year: the modern calendar, a declared year laid over it, or the solar year
    /// of an invented world.
    pub year: BaseYear,
    /// Repeating cycles of days, such as a week or a market cycle.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub cycles: Declarations<Cycle>,
    /// The lunisolar reckoning, if the ruleset has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lunisolar: Option<Lunisolar>,
    /// Named date expressions that several mechanisms share, such as feasts, rest days, term days
    /// and seasons. A mark has no effect of its own.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub marks: Declarations<Mark>,
}

/// The base solar year, in which every day has a place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum BaseYear {
    /// The modern (proleptic Gregorian) calendar.
    Modern {},
    /// A year of named months, laid over the modern calendar: its year `first_year` begins on the
    /// modern or Julian date `first_day`, and the years before and after follow by its months and
    /// leap rule.
    Declared {
        /// The months, in order, each with its length in days.
        months: Declarations<Month>,
        /// Days at the end of the year that belong to no month.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        extra_days: Option<ExtraDays>,
        /// The leap rule, if the year has one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leap: Option<LeapRule>,
        /// The number of the year that begins on `first_day`.
        first_year: Number<i32>,
        /// The modern or Julian date on which the year `first_year` begins.
        first_day: Date,
    },
    /// The solar year of an invented world, which replaces the Earth's: its solstices and
    /// equinoxes fall on stated days of it, and daylight follows the fraction of the year
    /// elapsed. A ruleset with a world year has no modern or Julian dates.
    World {
        /// The months, in order, each with its length in days.
        months: Declarations<Month>,
        /// Days at the end of the year that belong to no month.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        extra_days: Option<ExtraDays>,
        /// The leap rule, if the year has one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leap: Option<LeapRule>,
        /// The day of equal day and night on which the days start to be longer than the nights.
        spring_equinox: DayOfYear,
        /// The longest day.
        summer_solstice: DayOfYear,
        /// The day of equal day and night on which the nights start to be longer than the days.
        autumn_equinox: DayOfYear,
        /// The shortest day.
        winter_solstice: DayOfYear,
    },
}

impl BaseYear {
    /// The months, extra days and leap rule of a declared or world year.
    fn shape(&self) -> Option<YearShape<'_>> {
        match self {
            Self::Modern {} => None,
            Self::Declared {
                months,
                extra_days,
                leap,
                ..
            }
            | Self::World {
                months,
                extra_days,
                leap,
                ..
            } => Some(YearShape {
                months,
                extra_days: extra_days.as_ref(),
                leap: leap.as_ref(),
            }),
        }
    }
}

/// The parts of a declared or world year.
#[derive(Clone, Copy)]
struct YearShape<'a> {
    months: &'a Declarations<Month>,
    extra_days: Option<&'a ExtraDays>,
    leap: Option<&'a LeapRule>,
}

impl YearShape<'_> {
    /// The days of its months and extra days, without leap days.
    fn common_days(&self) -> u32 {
        let extra = self.extra_days.map_or(0, |extra| extra.days.get());
        let months = self.months.iter();
        months.fold(extra, |days, month| days.saturating_add(month.days.get()))
    }

    /// The position in the year of the month or extra days named `id`, from 0, and their length
    /// in a year without leap days.
    fn find(&self, id: &str) -> Option<(usize, u32)> {
        if let Some(extra) = self.extra_days.filter(|extra| extra.id.as_str() == id) {
            return Some((self.months.len(), extra.days.get()));
        }
        let at = self
            .months
            .iter()
            .position(|month| month.id.as_str() == id)?;
        Some((at, self.months.get(id)?.days.get()))
    }
}

/// Days at the end of a declared or world year that belong to no month, such as the five
/// nemontemi of the Mexica year. Dates name them as they name a month, but they are not a month,
/// so a rule that falls each month does not fall in them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtraDays {
    /// The identifier by which dates name them, distinct from every month's.
    pub id: Id,
    /// Their number in a year without leap days, at least 1.
    pub days: Number<u32>,
}

/// Which years a day of a declared or world year must exist in.
#[derive(Clone, Copy)]
enum InYears {
    /// The given year.
    Year(i64),
    /// At least one year.
    Some,
    /// Every year.
    Every,
}

/// A month of a declared or world year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Month {
    /// The month's identifier, by which dates name it.
    pub id: Id,
    /// Its length in days in a year without leap days, at least 1.
    pub days: Number<u32>,
}

impl Declared for Month {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The leap rule of a declared or world year: the days added to or taken from one month in the
/// years each rule picks. A year's change is the sum over the rules that pick it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeapRule {
    /// The month that leap days lengthen or shorten.
    pub month: Id,
    /// The rules, such as one day every 4 years.
    pub rules: Vec<LeapTerm>,
}

/// One rule of a leap rule: in each year whose number less `offset` is a multiple of `every`,
/// `days` days are added to the leap month, or taken from it if negative.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeapTerm {
    /// The rule picks one year in this many, at least 1.
    pub every: Number<u32>,
    /// The rule picks the years whose number less this is a multiple of `every`; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<Number<i32>>,
    /// The days added, or taken away if negative.
    pub days: Number<i32>,
}

impl LeapRule {
    /// The days the rule adds to its month in the year `year`.
    #[must_use]
    pub fn days_in(&self, year: i64) -> i64 {
        self.rules
            .iter()
            .filter(|term| {
                let offset = term.offset.as_ref().map_or(0, |offset| offset.get());
                (year - i64::from(offset)).rem_euclid(i64::from(term.every.get().max(1))) == 0
            })
            .map(|term| i64::from(term.days.get()))
            .sum()
    }

    /// The number of years after which the rules repeat, the least common multiple of their
    /// `every`, or `None` if it is more than [`MAX_LEAP_PERIOD`].
    #[must_use]
    pub fn period(&self) -> Option<u64> {
        fn gcd(a: u64, b: u64) -> u64 {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        self.rules.iter().try_fold(1_u64, |period, term| {
            let every = u64::from(term.every.get().max(1));
            let period = period / gcd(period, every) * every;
            (period <= MAX_LEAP_PERIOD).then_some(period)
        })
    }

    /// The fewest and the most days the rules add to the month in any year, found over one
    /// period of the rules, or `None` if the period is more than [`MAX_LEAP_PERIOD`].
    #[must_use]
    pub fn extremes(&self) -> Option<(i64, i64)> {
        let period = i64::try_from(self.period()?).expect("the period is small");
        let days = (0..period).map(|year| self.days_in(year));
        Some((days.clone().min()?, days.max()?))
    }
}

/// The most years over which a leap rule's rules may repeat.
pub const MAX_LEAP_PERIOD: u64 = 10_000;

/// The most days that a cycle has, which is a hundred years of them.
pub const MAX_CYCLE_LENGTH: u32 = 36_525;

/// A day of a declared or world year, without a year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DayOfYear {
    /// The month.
    pub month: Id,
    /// The day of the month, from 1.
    pub day: Number<u32>,
}

/// A way of writing dates.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Reckoning {
    /// The modern (proleptic Gregorian) calendar, with months numbered 1 to 12.
    Modern,
    /// The Julian calendar, with months numbered 1 to 12.
    Julian,
    /// The declared or world year, with its months named.
    Declared,
    /// The lunisolar reckoning, with months numbered 1 to 12 and an intercalary month marked as
    /// a leap month.
    Lunisolar,
}

impl fmt::Display for Reckoning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Modern => "the modern calendar",
            Self::Julian => "the Julian calendar",
            Self::Declared => "the declared year",
            Self::Lunisolar => "the lunisolar reckoning",
        })
    }
}

/// A month or a day of a cycle, given by its number from 1 or by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ordinal {
    /// By number, from 1.
    Number(Number<u32>),
    /// By name.
    Name(Id),
}

impl Serialize for Ordinal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Number(number) => number.serialize(serializer),
            Self::Name(id) => id.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Ordinal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(OrdinalVisitor)
    }
}

/// Reads an ordinal: a name, or a number in either of its forms.
struct OrdinalVisitor;

impl<'de> Visitor<'de> for OrdinalVisitor {
    type Value = Ordinal;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number from 1 or a name")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Ordinal, E> {
        Id::new(text)
            .map(Ordinal::Name)
            .map_err(|error| E::custom(format_args!("{text:?} is not a valid identifier: {error}")))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Ordinal, E> {
        number().visit_i64(value).map(Ordinal::Number)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Ordinal, E> {
        number().visit_u64(value).map(Ordinal::Number)
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Ordinal, E> {
        number().visit_f64(value).map(Ordinal::Number)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Ordinal, A::Error> {
        number().visit_map(map).map(Ordinal::Number)
    }
}

/// The visitor of an ordinal's number.
fn number() -> NumberVisitor<u32> {
    NumberVisitor(PhantomData)
}

/// A day of a lunisolar month: its number from 1, or `last`, the month's last day, whatever its
/// length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LunarDay {
    /// By number, from 1.
    Number(Number<u32>),
    /// The last day of the month.
    Last,
}

impl Serialize for LunarDay {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Number(number) => number.serialize(serializer),
            Self::Last => serializer.serialize_str("last"),
        }
    }
}

impl<'de> Deserialize<'de> for LunarDay {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Ordinal::deserialize(deserializer)? {
            Ordinal::Number(number) => Ok(Self::Number(number)),
            Ordinal::Name(name) if name.as_str() == "last" => Ok(Self::Last),
            Ordinal::Name(name) => Err(de::Error::custom(format_args!(
                "`{name}` is not a day of a lunisolar month: give a number or `last`"
            ))),
        }
    }
}

impl JsonSchema for LunarDay {
    fn schema_name() -> Cow<'static, str> {
        "LunarDay".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let number = generator.subschema_for::<Number<u32>>();
        json_schema!({
            "description": "A day of a lunisolar month: its number from 1, or `last` for the \
                month's last day, whatever its length.",
            "anyOf": [number, {"const": "last"}],
        })
    }
}

impl JsonSchema for Ordinal {
    fn schema_name() -> Cow<'static, str> {
        "Ordinal".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let id = generator.subschema_for::<Id>();
        let number = generator.subschema_for::<Number<u32>>();
        json_schema!({
            "description": "A month or a day of a cycle, given by its number from 1 or by its \
                name.",
            "anyOf": [number, id],
        })
    }
}

/// One day, with its year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Date {
    /// The reckoning: modern, Julian or declared. Absent, it is the declared year in a ruleset
    /// with a world year and the modern calendar otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reckoning: Option<Reckoning>,
    /// The year, in astronomical numbering: the year before 1 is 0.
    pub year: Number<i32>,
    /// The month: a number from 1 to 12 in the modern and Julian calendars, a name in the
    /// declared year.
    pub month: Ordinal,
    /// The day of the month, from 1.
    pub day: Number<u32>,
}

/// A repeating cycle of days, such as a week, a market cycle or a sixty-day cycle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cycle {
    /// The cycle's identifier.
    pub id: Id,
    /// Its length in days, at least 1.
    pub length: Number<u32>,
    /// The names of its days, in order from its first, one for each day; absent, its days are
    /// given only by number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<Id>>,
    /// A day that is the cycle's first.
    pub epoch: Date,
}

impl Declared for Cycle {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The lunisolar reckoning: a table of years, a rule for the years beyond it, or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lunisolar {
    /// Consecutive lunisolar years, in order, each beginning on the day after the one before
    /// ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<LunisolarYear>,
    /// The rule for years beyond the table, with months by mean lunation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<Intercalation>,
}

/// One year of the lunisolar table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LunisolarYear {
    /// The modern or Julian date of its first day.
    pub begins: Date,
    /// The length of each of its months in days, 29 or 30: 12 months, or 13 in a year with an
    /// intercalary month.
    pub months: Vec<Number<u32>>,
    /// In a year of 13 months, the position of the intercalary month in `months`, from 2 to 13.
    /// It repeats the number of the month before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leap: Option<Number<u32>>,
}

/// How the rule beyond the table adds an intercalary month.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Intercalation {
    /// A month that contains no mid-point solar term is intercalary.
    SolarTerms,
    /// A thirteenth month is added to a year whose first day would otherwise fall before the
    /// spring equinox.
    SpringEquinox,
}

/// A day the simulation computes, from a fixed set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    /// Easter Sunday by the Julian computus.
    Easter,
    /// The spring equinox.
    SpringEquinox,
    /// The summer solstice.
    SummerSolstice,
    /// The autumn equinox.
    AutumnEquinox,
    /// The winter solstice.
    WinterSolstice,
    /// The day of the solar term at the given longitude of the sun, a multiple of 15 degrees
    /// from 0 (the spring equinox) to 345.
    SolarTerm(Number<u32>),
    /// The first day of the lunisolar year.
    LunisolarNewYear,
    /// The first day of the named crop's harvest.
    HarvestStart(Id),
    /// The last day of the named crop's harvest.
    HarvestEnd(Id),
}

/// Which day of a cycle an anchored day moves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    /// The day itself if it is the cycle's day, or the first such day after it.
    OnOrAfter,
    /// The day itself if it is the cycle's day, or the last such day before it.
    OnOrBefore,
    /// The cycle's day nearest it, the later of two equally near.
    Nearest,
}

/// The move of an anchored day to a named day of a cycle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// The cycle.
    pub cycle: Id,
    /// The day of the cycle.
    pub day: Ordinal,
    /// Which such day.
    pub direction: Direction,
}

/// A date expression: the days on which something falls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DateExpr {
    /// A month and day, every year.
    Date {
        /// The reckoning. Absent, it is the declared year in a ruleset with a world year and the
        /// modern calendar otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reckoning: Option<Reckoning>,
        /// The month: a number from 1 to 12 in the modern and Julian calendars and the
        /// lunisolar reckoning, a name in the declared year.
        month: Ordinal,
        /// The day of the month, from 1. A day past the end of a month in some years, such as
        /// 29 February, falls only in the years the month has it.
        day: Number<u32>,
        /// Whether the month is the intercalary month of its number, in the lunisolar
        /// reckoning only.
        #[serde(default, skip_serializing_if = "is_false")]
        leap: bool,
    },
    /// An anchor's day.
    Anchor {
        /// The anchor.
        anchor: Anchor,
    },
    /// Days before or after another day, optionally moved to a day of a cycle.
    Offset {
        /// The day it is counted from: a date, an anchor, an offset, or a mark that is one of
        /// these.
        from: Box<DateExpr>,
        /// Days after it, or before it if negative; 0 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        days: Option<Number<i32>>,
        /// The day of a cycle the day moves to, after the days are counted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        moved: Option<Move>,
    },
    /// Every occurrence of a day of a cycle.
    CycleDay {
        /// The cycle.
        cycle: Id,
        /// The day of the cycle.
        day: Ordinal,
    },
    /// Days of every lunisolar month, regular or intercalary, in ascending order. A day 30 falls
    /// only in months of 30 days.
    LunarDays {
        /// The days of the month, from 1 to 30, and `last` for the month's last day, which may
        /// come only at the end.
        days: Vec<LunarDay>,
    },
    /// The days from one day to the next occurrence of another, both included.
    Range {
        /// The first day: a date, an anchor, an offset, or a mark that is one of these.
        from: Box<DateExpr>,
        /// The last day: a date, an anchor, an offset, or a mark that is one of these.
        to: Box<DateExpr>,
    },
    /// An expression that holds only in the years whose number less `offset` is a multiple of
    /// `years`, numbered in the base year.
    Every {
        /// One year in this many, at least 1.
        years: Number<u32>,
        /// 0 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        offset: Option<Number<i32>>,
        /// The expression.
        date: Box<DateExpr>,
    },
    /// A day counted from the start of the obligation that holds the expression. Only an
    /// obligation's own dates may use it.
    FromStart {
        /// Days after the start.
        days: Number<u32>,
    },
    /// The days of a mark.
    Mark {
        /// The mark.
        mark: Id,
    },
    /// A slot that each settlement fills with a date expression of its own, such as its market
    /// day. Only a mark's whole expression may be a slot; the mark is the slot's name.
    Slot {
        /// The expression for a settlement that does not fill the slot.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Box<DateExpr>>,
    },
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// A reference that a date expression makes to something whose days it depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DateRef<'a> {
    /// A mark, named by a `mark` expression.
    Mark(&'a Id),
    /// A crop, named by a harvest anchor.
    Crop(&'a Id),
}

impl DateExpr {
    /// The marks and crops the expression names, each with the path of its field from the
    /// expression, in the order they are written. The marks it names are not followed.
    #[must_use]
    pub fn references(&self) -> Vec<(String, DateRef<'_>)> {
        let mut out = Vec::new();
        self.collect_references("", &mut out);
        out
    }

    fn collect_references<'a>(&'a self, path: &str, out: &mut Vec<(String, DateRef<'a>)>) {
        let join = |key: &str| {
            if path.is_empty() {
                key.to_owned()
            } else {
                format!("{path}.{key}")
            }
        };
        match self {
            Self::Mark { mark } => out.push((join("mark"), DateRef::Mark(mark))),
            Self::Anchor {
                anchor: Anchor::HarvestStart(crop),
            } => out.push((join("anchor.harvest-start"), DateRef::Crop(crop))),
            Self::Anchor {
                anchor: Anchor::HarvestEnd(crop),
            } => out.push((join("anchor.harvest-end"), DateRef::Crop(crop))),
            Self::Offset { from, .. } => from.collect_references(&join("from"), out),
            Self::Range { from, to } => {
                from.collect_references(&join("from"), out);
                to.collect_references(&join("to"), out);
            }
            Self::Every { date, .. } => date.collect_references(&join("date"), out),
            Self::Slot {
                default: Some(default),
            } => default.collect_references(&join("default"), out),
            _ => {}
        }
    }
}

/// A mark:a named date expression that several mechanisms share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// The mark's identifier.
    pub id: Id,
    /// Its days.
    pub date: DateExpr,
    /// Tags that reports group marks by, such as `feast` or `term-day`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Id>,
    /// The kinds of settlement it applies to; absent or empty, it applies to all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The switch values under which the mark holds, such as a feast that a reform abolishes;
    /// absent, it always does. The calendar is checked before the switches, so the condition is
    /// checked with them, by [`Calendar::check_conditions`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
}

impl Declared for Mark {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Where a date expression is held, which decides the forms it may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A mark, or a rule of a mechanism that is not an obligation.
    Shared,
    /// An obligation, whose dates may be counted from its start.
    Obligation,
}

/// Whether a year of the modern calendar is a leap year.
fn gregorian_leap(year: i64) -> bool {
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

/// Whether a year of the Julian calendar is a leap year.
fn julian_leap(year: i64) -> bool {
    year.rem_euclid(4) == 0
}

/// The length of a month from 1 to 12 of the modern or Julian calendar, in a year that is a leap
/// year if `leap`.
fn solar_month_length(month: u32, leap: bool) -> u32 {
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The days of the March-based year before the first of `month`, for the day-number formulas.
fn days_before_month(month: i64, day: i64) -> i64 {
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    (153 * shifted + 2) / 5 + day - 1
}

/// The number of days from 1 January 1970 in the modern calendar to the given day of the modern
/// calendar, negative before it.
#[must_use]
pub fn days_from_modern(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100
        + days_before_month(i64::from(month), i64::from(day));
    era * 146_097 + day_of_era - 719_468
}

/// The number of days from 1 January 1970 in the modern calendar to the given day of the Julian
/// calendar, negative before it.
#[must_use]
pub fn days_from_julian(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(4);
    let year_of_era = year - era * 4;
    let day_of_era = year_of_era * 365 + days_before_month(i64::from(month), i64::from(day));
    era * 1461 + day_of_era - 719_470
}

/// Checks a list of identifiers for one given twice.
pub(crate) fn check_unique(ids: &[Id], field: &str) -> Result<(), FieldError> {
    let mut seen = BTreeSet::new();
    for (at, id) in ids.iter().enumerate() {
        if !seen.insert(id) {
            return Err(FieldError::new(
                format!("{field}[{at}]"),
                format!("`{id}` is given twice"),
            ));
        }
    }
    Ok(())
}

impl Calendar {
    /// The days of the longest year: 366 for the modern year, and for a declared or world year
    /// its months and extra days with the most days its leap rule adds in any year.
    #[must_use]
    pub fn longest_year(&self) -> u32 {
        let Some(shape) = self.year.shape() else {
            return 366;
        };
        let leap = shape.leap.and_then(LeapRule::extremes);
        let leap = leap.map_or(0, |(_, most)| u32::try_from(most.max(0)).unwrap_or(0));
        shape.common_days().saturating_add(leap)
    }

    /// The days of the shortest year: 365 for the modern year, and for a declared or world year
    /// its months and extra days with the fewest days its leap rule adds in any year.
    #[must_use]
    pub fn shortest_year(&self) -> u32 {
        let Some(shape) = self.year.shape() else {
            return 365;
        };
        let leap = shape.leap.and_then(LeapRule::extremes);
        let days = i64::from(shape.common_days()) + leap.map_or(0, |(least, _)| least);
        u32::try_from(days.max(0)).unwrap_or(u32::MAX)
    }

    /// The reckoning of a date that does not name one: the declared year in a ruleset with a
    /// world year, the modern calendar otherwise.
    #[must_use]
    pub fn default_reckoning(&self) -> Reckoning {
        match self.year {
            BaseYear::World { .. } => Reckoning::Declared,
            _ => Reckoning::Modern,
        }
    }

    /// Whether the base year is the Earth's, so that the modern and Julian calendars, Easter and
    /// the solar terms exist.
    fn on_earth(&self) -> bool {
        !matches!(self.year, BaseYear::World { .. })
    }

    /// Checks the calendar.
    ///
    /// # Errors
    ///
    /// The first field found, in the order base year, cycles, lunisolar reckoning, marks, that
    /// breaks a rule of the calendar, with its path from the calendar. If marks refer to one another
    /// in several loops, it is a mark of one of them, always the same one for the same calendar.
    pub fn validate(&self) -> Result<(), FieldError> {
        self.check_year().map_err(|error| error.within("year"))?;
        for cycle in &self.cycles {
            self.check_cycle(cycle)
                .map_err(|error| error.within(&format!("cycles[{}]", cycle.id)))?;
        }
        if let Some(lunisolar) = &self.lunisolar {
            self.check_lunisolar(lunisolar)
                .map_err(|error| error.within("lunisolar"))?;
        }
        self.check_mark_references()?;
        for mark in &self.marks {
            let field = format!("marks[{}]", mark.id);
            check_unique(&mark.tags, "tags").map_err(|error| error.within(&field))?;
            check_unique(&mark.settlement_kinds, "settlement_kinds")
                .map_err(|error| error.within(&field))?;
            let checked = match &mark.date {
                DateExpr::Slot {
                    default: Some(default),
                } => self
                    .check_expr(default, Holder::Shared)
                    .map_err(|error| error.within("default")),
                DateExpr::Slot { default: None } => Ok(()),
                date => self.check_expr(date, Holder::Shared),
            };
            checked.map_err(|error| error.within(&format!("{field}.date")))?;
        }
        Ok(())
    }

    /// Checks the marks' conditions against the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first condition, in the order of the marks, that [`SwitchCondition::check`] refuses,
    /// with its path from the calendar.
    pub fn check_conditions(&self, switches: &Switches) -> Result<(), FieldError> {
        for mark in &self.marks {
            check_when(mark.when.as_ref(), switches)
                .map_err(|error| error.within(&format!("marks[{}]", mark.id)))?;
        }
        Ok(())
    }

    /// Checks a date expression held by `holder`, so that the mechanisms that hold dates check
    /// them by the calendar's rules.
    ///
    /// # Errors
    ///
    /// The first field of the expression that breaks a rule, with its path from the expression.
    pub fn check_expr(&self, expr: &DateExpr, holder: Holder) -> Result<(), FieldError> {
        match expr {
            DateExpr::Date {
                reckoning,
                month,
                day,
                leap,
            } => self.check_yearly_date(*reckoning, month, day, *leap),
            DateExpr::Anchor { anchor } => self
                .check_anchor(anchor)
                .map_err(|error| error.within("anchor")),
            DateExpr::Offset { from, days, moved } => {
                if days.is_none() && moved.is_none() {
                    return Err(FieldError::new("", "an offset has `days`, `moved` or both"));
                }
                if !self.is_single_day(from) {
                    return Err(FieldError::new(
                        "from",
                        "an offset is counted from a date, an anchor, an offset, or a mark that \
                         is one of these",
                    ));
                }
                self.check_expr(from, holder)
                    .map_err(|error| error.within("from"))?;
                if let Some(moved) = moved {
                    self.check_cycle_day(&moved.cycle, &moved.day)
                        .map_err(|error| error.within("moved"))?;
                }
                Ok(())
            }
            DateExpr::CycleDay { cycle, day } => self.check_cycle_day(cycle, day),
            DateExpr::LunarDays { days } => {
                if self.lunisolar.is_none() {
                    return Err(FieldError::new(
                        "",
                        "the calendar has no lunisolar reckoning",
                    ));
                }
                if days.is_empty() {
                    return Err(FieldError::new("days", "there are no days"));
                }
                let mut previous = 0;
                for (at, day) in days.iter().enumerate() {
                    let day = match day {
                        LunarDay::Last if at + 1 == days.len() => continue,
                        LunarDay::Last => {
                            return Err(FieldError::new(
                                format!("days[{at}]"),
                                "`last` may come only at the end of the days",
                            ));
                        }
                        LunarDay::Number(day) => day.get(),
                    };
                    if !(1..=30).contains(&day) {
                        return Err(FieldError::new(
                            format!("days[{at}]"),
                            format!("{day} is not a day of a lunisolar month, from 1 to 30"),
                        ));
                    }
                    if day <= previous {
                        return Err(FieldError::new(
                            format!("days[{at}]"),
                            format!("{day} does not come after {previous}: the days must ascend"),
                        ));
                    }
                    previous = day;
                }
                Ok(())
            }
            DateExpr::Range { from, to } => {
                for (key, end) in [("from", from), ("to", to)] {
                    if !self.is_single_day(end) {
                        return Err(FieldError::new(
                            key,
                            "an end of a range must be a date, an anchor, an offset, or a mark \
                             that is one of these",
                        ));
                    }
                    self.check_expr(end, holder)
                        .map_err(|error| error.within(key))?;
                }
                Ok(())
            }
            DateExpr::Every { years, date, .. } => {
                if years.get() == 0 {
                    return Err(FieldError::new("years", "it must be at least 1"));
                }
                if matches!(**date, DateExpr::FromStart { .. }) {
                    return Err(FieldError::new(
                        "date",
                        "a day counted from the start of an obligation does not repeat by years",
                    ));
                }
                self.check_expr(date, holder)
                    .map_err(|error| error.within("date"))
            }
            DateExpr::FromStart { .. } => match holder {
                Holder::Obligation => Ok(()),
                Holder::Shared => Err(FieldError::new(
                    "",
                    "only an obligation's own dates can be counted from its start",
                )),
            },
            DateExpr::Mark { mark } => match self.marks.get(mark.as_str()) {
                Some(_) => Ok(()),
                None => Err(FieldError::new(
                    "mark",
                    format!("there is no mark `{mark}`"),
                )),
            },
            DateExpr::Slot { .. } => Err(FieldError::new(
                "",
                "only a mark's whole expression can be a slot",
            )),
        }
    }

    /// Whether an expression gives one day a year: a date, an anchor, an offset, or a mark that
    /// is one of these. Marks that refer to one another in a loop, or in a long chain, are refused
    /// before this is asked.
    pub(crate) fn is_single_day(&self, expr: &DateExpr) -> bool {
        matches!(
            self.behind_marks(expr),
            Some(DateExpr::Date { .. } | DateExpr::Anchor { .. } | DateExpr::Offset { .. })
        )
    }

    /// The expression itself, or if it is a mark, the first expression that is not one on the way
    /// from mark to mark. It is `None` if a mark on the way does not exist.
    fn behind_marks<'a>(&'a self, mut expr: &'a DateExpr) -> Option<&'a DateExpr> {
        while let DateExpr::Mark { mark } = expr {
            expr = &self.marks.get(mark.as_str())?.date;
        }
        Some(expr)
    }

    /// Checks an expression held by a rule that is not an obligation, which gives a span of days
    /// a year: a single day, or a range, or a mark that is one of these.
    ///
    /// # Errors
    ///
    /// The first field of the expression that breaks a rule, with its path from the expression,
    /// or the expression itself if it is not a span.
    pub fn check_span(&self, expr: &DateExpr) -> Result<(), FieldError> {
        self.check_expr(expr, Holder::Shared)?;
        if !self.is_span(expr) {
            return Err(FieldError::new(
                "",
                "it must be a date, an anchor, an offset or a range, or a mark that is one of \
                 these",
            ));
        }
        Ok(())
    }

    /// Whether an expression is a single day or a range, or a mark that is one of these.
    fn is_span(&self, expr: &DateExpr) -> bool {
        matches!(self.behind_marks(expr), Some(DateExpr::Range { .. })) || self.is_single_day(expr)
    }

    /// Refuses marks that refer to one another in a loop, or in a chain of more than
    /// [`MAX_MARK_CHAIN`].
    fn check_mark_references(&self) -> Result<(), FieldError> {
        let marks: Vec<&Mark> = self.marks.iter().collect();
        let positions: BTreeMap<&Id, usize> = (0..marks.len())
            .map(|position| (&marks[position].id, position))
            .collect();
        let references = marks.iter().map(|mark| {
            let references = mark.date.references().into_iter();
            let marks = references.filter_map(|(_, reference)| match reference {
                DateRef::Mark(mark) => positions.get(mark).copied(),
                DateRef::Crop(_) => None,
            });
            marks.collect()
        });
        let references: Vec<Vec<usize>> = references.collect();
        let refused = |position: usize, message: String| {
            let field = format!("marks[{}].date", marks[position].id);
            Err(FieldError::new(field, message))
        };
        let lengths = match longest_chains(&references) {
            Ok(lengths) => lengths,
            Err(found) => return refused(found[0], "the mark refers back to itself".to_owned()),
        };
        let longest = lengths.iter().max().copied().unwrap_or(0);
        if longest > MAX_MARK_CHAIN {
            let start = lengths.iter().position(|&length| length == longest);
            return refused(
                start.unwrap_or(0),
                format!(
                    "the mark starts a chain of {longest} marks, each dated by the next, and a \
                     chain has at most {MAX_MARK_CHAIN}"
                ),
            );
        }
        Ok(())
    }

    fn check_year(&self) -> Result<(), FieldError> {
        let Some(shape) = self.year.shape() else {
            return Ok(());
        };
        let YearShape {
            months,
            extra_days,
            leap,
        } = shape;
        if months.is_empty() {
            return Err(FieldError::new("months", "the year has no months"));
        }
        for month in months {
            if month.days.get() == 0 {
                return Err(FieldError::new(
                    format!("months[{}].days", month.id),
                    "a month has at least 1 day",
                ));
            }
        }
        if let Some(extra) = extra_days {
            if months.get(extra.id.as_str()).is_some() {
                return Err(FieldError::new(
                    "extra_days.id",
                    format!("`{}` is already the name of a month", extra.id),
                ));
            }
            if extra.days.get() == 0 {
                return Err(FieldError::new(
                    "extra_days.days",
                    "there is at least 1 extra day",
                ));
            }
        }
        if let Some(leap) = leap {
            let Some((_, length)) = shape.find(leap.month.as_str()) else {
                return Err(FieldError::new(
                    "leap.month",
                    format!("there is no month `{}`", leap.month),
                ));
            };
            if leap.rules.is_empty() {
                return Err(FieldError::new("leap.rules", "there are no rules"));
            }
            for (at, term) in leap.rules.iter().enumerate() {
                if term.every.get() == 0 {
                    return Err(FieldError::new(
                        format!("leap.rules[{at}].every"),
                        "it must be at least 1",
                    ));
                }
            }
            let Some((fewest, _)) = leap.extremes() else {
                return Err(FieldError::new(
                    "leap.rules",
                    format!(
                        "the rules repeat only over more than {MAX_LEAP_PERIOD} years; the least \
                         common multiple of their `every` may be at most {MAX_LEAP_PERIOD}"
                    ),
                ));
            };
            let shortest = i64::from(length) + fewest;
            if shortest < 1 {
                return Err(FieldError::new(
                    "leap.rules",
                    format!(
                        "the rules can leave the month `{}` with {shortest} days; a month has at \
                         least 1",
                        leap.month
                    ),
                ));
            }
        }
        match &self.year {
            BaseYear::Declared { first_day, .. } => self
                .check_date(first_day, &[Reckoning::Modern, Reckoning::Julian])
                .map(|_| ())
                .map_err(|error| error.within("first_day")),
            BaseYear::World {
                spring_equinox,
                summer_solstice,
                autumn_equinox,
                winter_solstice,
                ..
            } => {
                let seasons = [
                    ("spring_equinox", spring_equinox),
                    ("summer_solstice", summer_solstice),
                    ("autumn_equinox", autumn_equinox),
                    ("winter_solstice", winter_solstice),
                ];
                let mut places = Vec::new();
                for (key, day) in seasons {
                    self.check_declared_day(&day.month, &day.day, InYears::Every)
                        .map_err(|error| error.within(key))?;
                    let (at, _) = shape
                        .find(day.month.as_str())
                        .expect("the month was checked");
                    places.push((at, day.day.get()));
                }
                // In seasonal order around the year, the days fall later each time but once,
                // where the order passes the end of the year.
                let wraps = (0..4).filter(|&i| places[i] >= places[(i + 1) % 4]).count();
                if wraps != 1 {
                    return Err(FieldError::new(
                        "",
                        "the equinoxes and solstices must be four different days, falling in the \
                         order spring equinox, summer solstice, autumn equinox, winter solstice \
                         around the year",
                    ));
                }
                Ok(())
            }
            BaseYear::Modern {} => Ok(()),
        }
    }

    fn check_cycle(&self, cycle: &Cycle) -> Result<(), FieldError> {
        let length = cycle.length.get();
        if length == 0 {
            return Err(FieldError::new("length", "a cycle has at least 1 day"));
        }
        if length > MAX_CYCLE_LENGTH {
            return Err(FieldError::new(
                "length",
                format!("{length} days is more than the {MAX_CYCLE_LENGTH} that a cycle may have"),
            ));
        }
        if let Some(names) = &cycle.names {
            if names.len() != length as usize {
                return Err(FieldError::new(
                    "names",
                    format!(
                        "there are {} names for a cycle of {length} days",
                        names.len()
                    ),
                ));
            }
            check_unique(names, "names")?;
        }
        self.check_date(
            &cycle.epoch,
            &[Reckoning::Modern, Reckoning::Julian, Reckoning::Declared],
        )
        .map(|_| ())
        .map_err(|error| error.within("epoch"))
    }

    fn check_lunisolar(&self, lunisolar: &Lunisolar) -> Result<(), FieldError> {
        if !self.on_earth() {
            return Err(FieldError::new(
                "",
                "a lunisolar reckoning follows the Earth's moon and sun, and the base year is \
                 the world's own",
            ));
        }
        if lunisolar.table.is_empty() && lunisolar.rule.is_none() {
            return Err(FieldError::new(
                "",
                "the reckoning has neither a table nor a rule",
            ));
        }
        let mut next_begins: Option<i64> = None;
        for (at, year) in lunisolar.table.iter().enumerate() {
            let field = format!("table[{at}]");
            let begins = self
                .check_date(&year.begins, &[Reckoning::Modern, Reckoning::Julian])
                .map_err(|error| error.within(&format!("{field}.begins")))?;
            if let Some(expected) = next_begins
                && begins != expected
            {
                let gap = (begins - expected).unsigned_abs();
                return Err(FieldError::new(
                    format!("{field}.begins"),
                    format!(
                        "the year must begin on the day after the year before ends, and it begins \
                         {gap} {} {}",
                        if gap == 1 { "day" } else { "days" },
                        if begins > expected {
                            "later"
                        } else {
                            "earlier"
                        },
                    ),
                ));
            }
            let count = year.months.len();
            if count != 12 && count != 13 {
                return Err(FieldError::new(
                    format!("{field}.months"),
                    format!("a lunisolar year has 12 or 13 months, not {count}"),
                ));
            }
            for (index, length) in year.months.iter().enumerate() {
                if !matches!(length.get(), 29 | 30) {
                    return Err(FieldError::new(
                        format!("{field}.months[{index}]"),
                        format!("a lunisolar month has 29 or 30 days, not {}", length.get()),
                    ));
                }
            }
            match (&year.leap, count) {
                (None, 12) => {}
                (None, _) => {
                    return Err(FieldError::new(
                        format!("{field}.leap"),
                        "a year of 13 months says which is intercalary",
                    ));
                }
                (Some(_), 12) => {
                    return Err(FieldError::new(
                        format!("{field}.leap"),
                        "a year of 12 months has no intercalary month",
                    ));
                }
                (Some(leap), _) => {
                    if !(2..=13).contains(&leap.get()) {
                        return Err(FieldError::new(
                            format!("{field}.leap"),
                            format!(
                                "the intercalary month is the 2nd to the 13th, not {}",
                                leap.get()
                            ),
                        ));
                    }
                }
            }
            let days: i64 = year.months.iter().map(|days| i64::from(days.get())).sum();
            next_begins = Some(begins + days);
        }
        Ok(())
    }

    fn check_anchor(&self, anchor: &Anchor) -> Result<(), FieldError> {
        match anchor {
            Anchor::Easter if !self.on_earth() => Err(FieldError::new(
                "",
                "Easter is reckoned on the Earth's year, and the base year is the world's own",
            )),
            Anchor::SolarTerm(longitude) => {
                if !self.on_earth() {
                    return Err(FieldError::new(
                        "",
                        "the solar terms are the Earth's, and the base year is the world's own",
                    ));
                }
                let longitude = longitude.get();
                if longitude % 15 != 0 || longitude >= 360 {
                    return Err(FieldError::new(
                        "solar-term",
                        format!(
                            "{longitude} is not the longitude of a solar term, a multiple of 15 \
                             from 0 to 345"
                        ),
                    ));
                }
                Ok(())
            }
            Anchor::LunisolarNewYear if self.lunisolar.is_none() => Err(FieldError::new(
                "",
                "the calendar has no lunisolar reckoning",
            )),
            _ => Ok(()),
        }
    }

    fn check_cycle_day(&self, cycle: &Id, day: &Ordinal) -> Result<(), FieldError> {
        let Some(found) = self.cycles.get(cycle.as_str()) else {
            return Err(FieldError::new(
                "cycle",
                format!("there is no cycle `{cycle}`"),
            ));
        };
        match day {
            Ordinal::Number(number) => {
                let length = found.length.get();
                if !(1..=length).contains(&number.get()) {
                    return Err(FieldError::new(
                        "day",
                        format!(
                            "{} is not a day of the cycle `{cycle}`, from 1 to {length}",
                            number.get()
                        ),
                    ));
                }
            }
            Ordinal::Name(name) => {
                if !found
                    .names
                    .as_ref()
                    .is_some_and(|names| names.contains(name))
                {
                    return Err(FieldError::new(
                        "day",
                        format!("the cycle `{cycle}` has no day `{name}`"),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Checks that `reckoning` exists in this calendar and is one of `allowed`.
    fn check_reckoning(
        &self,
        reckoning: Option<Reckoning>,
        allowed: &[Reckoning],
    ) -> Result<Reckoning, FieldError> {
        let field = if reckoning.is_some() { "reckoning" } else { "" };
        let reckoning = reckoning.unwrap_or_else(|| self.default_reckoning());
        if !allowed.contains(&reckoning) {
            return Err(FieldError::new(
                field,
                format!("this date cannot be given in {reckoning}"),
            ));
        }
        let exists = match reckoning {
            Reckoning::Modern | Reckoning::Julian => self.on_earth(),
            Reckoning::Declared => self.year.shape().is_some(),
            Reckoning::Lunisolar => self.lunisolar.is_some(),
        };
        if exists {
            return Ok(reckoning);
        }
        let message = match reckoning {
            Reckoning::Modern | Reckoning::Julian => {
                "the base year is the world's own, so there are no modern or Julian dates"
            }
            Reckoning::Declared => {
                "the base year is the modern calendar, so there is no declared year"
            }
            Reckoning::Lunisolar => "the calendar has no lunisolar reckoning",
        };
        Err(FieldError::new(field, message))
    }

    /// Checks a month, or the extra days, and a day of the declared year, in the years `years`.
    fn check_declared_day(
        &self,
        month: &Id,
        day: &Number<u32>,
        years: InYears,
    ) -> Result<(), FieldError> {
        let shape = self
            .year
            .shape()
            .expect("the reckoning was checked to exist");
        let Some((_, base)) = shape.find(month.as_str()) else {
            return Err(FieldError::new(
                "month",
                format!("there is no month `{month}`"),
            ));
        };
        let mut length = i64::from(base);
        if let Some(leap) = shape.leap.filter(|leap| leap.month == *month) {
            let extremes = leap.extremes().unwrap_or_default();
            length += match years {
                InYears::Year(year) => leap.days_in(year),
                InYears::Some => extremes.1,
                InYears::Every => extremes.0,
            };
        }
        check_day(day, length, &format!("the month `{month}`"))
    }

    /// Checks a month and day of a reckoning, every year.
    fn check_yearly_date(
        &self,
        reckoning: Option<Reckoning>,
        month: &Ordinal,
        day: &Number<u32>,
        leap: bool,
    ) -> Result<(), FieldError> {
        let reckoning = self.check_reckoning(
            reckoning,
            &[
                Reckoning::Modern,
                Reckoning::Julian,
                Reckoning::Declared,
                Reckoning::Lunisolar,
            ],
        )?;
        if leap && reckoning != Reckoning::Lunisolar {
            return Err(FieldError::new(
                "leap",
                "only a month of the lunisolar reckoning can be intercalary",
            ));
        }
        match reckoning {
            Reckoning::Modern | Reckoning::Julian => {
                let month = numbered_month(month, reckoning)?;
                check_day(day, i64::from(solar_month_length(month, true)), "the month")
            }
            Reckoning::Lunisolar => {
                numbered_month(month, reckoning)?;
                check_day(day, 30, "a lunisolar month")
            }
            Reckoning::Declared => match month {
                Ordinal::Name(name) => self.check_declared_day(name, day, InYears::Some),
                Ordinal::Number(_) => Err(FieldError::new(
                    "month",
                    "the months of the declared year are given by name",
                )),
            },
        }
    }

    /// Checks one day with its year, in the modern or Julian calendar or the declared year, and
    /// gives where it falls, for comparing it with another.
    ///
    /// # Errors
    ///
    /// A reckoning the calendar does not have, or a day that does not exist.
    pub fn check_dated_day(&self, date: &Date) -> Result<DatedDay, FieldError> {
        let days = self.check_date(
            date,
            &[Reckoning::Modern, Reckoning::Julian, Reckoning::Declared],
        )?;
        match (&date.month, self.year.shape()) {
            (Ordinal::Name(name), Some(shape)) => {
                let (month, _) = shape
                    .find(name.as_str())
                    .expect("a checked month is a month of the year");
                Ok(DatedDay::Declared {
                    year: date.year.get(),
                    month,
                    day: date.day.get(),
                })
            }
            _ => Ok(DatedDay::Solar(days)),
        }
    }

    /// Checks one day with its year in one of the `allowed` reckonings, and gives its number of
    /// days from 1 January 1970 in the modern calendar, or 0 for a day of the declared year.
    fn check_date(&self, date: &Date, allowed: &[Reckoning]) -> Result<i64, FieldError> {
        let reckoning = self.check_reckoning(date.reckoning, allowed)?;
        let year = i64::from(date.year.get());
        match reckoning {
            Reckoning::Modern | Reckoning::Julian => {
                let month = numbered_month(&date.month, reckoning)?;
                let leap = if reckoning == Reckoning::Modern {
                    gregorian_leap(year)
                } else {
                    julian_leap(year)
                };
                check_day(
                    &date.day,
                    i64::from(solar_month_length(month, leap)),
                    "the month",
                )?;
                let day = date.day.get();
                Ok(if reckoning == Reckoning::Modern {
                    days_from_modern(year, month, day)
                } else {
                    days_from_julian(year, month, day)
                })
            }
            Reckoning::Declared => match &date.month {
                Ordinal::Name(name) => self
                    .check_declared_day(name, &date.day, InYears::Year(year))
                    .map(|()| 0),
                Ordinal::Number(_) => Err(FieldError::new(
                    "month",
                    "the months of the declared year are given by name",
                )),
            },
            Reckoning::Lunisolar => unreachable!("no caller allows a lunisolar date with a year"),
        }
    }
}

/// Where a day with a year falls. Two days compare in the order they fall if both are solar or
/// both are of the declared year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DatedDay {
    /// A day of the modern or Julian calendar, as its days from 1 January 1970 in the modern
    /// calendar.
    Solar(i64),
    /// A day of the declared year.
    Declared {
        /// The year.
        year: i32,
        /// The position of the month, or of the extra days, in the year, from 0.
        month: usize,
        /// The day of the month.
        day: u32,
    },
}

/// The number of a month of a reckoning whose months are numbered 1 to 12.
fn numbered_month(month: &Ordinal, reckoning: Reckoning) -> Result<u32, FieldError> {
    match month {
        Ordinal::Number(number) if (1..=12).contains(&number.get()) => Ok(number.get()),
        Ordinal::Number(number) => Err(FieldError::new(
            "month",
            format!(
                "{} is not a month of {reckoning}, which are numbered 1 to 12",
                number.get()
            ),
        )),
        Ordinal::Name(name) => Err(FieldError::new(
            "month",
            format!("`{name}` is a name, and the months of {reckoning} are numbered 1 to 12"),
        )),
    }
}

/// Checks that `day` is a day of a month of `length` days.
fn check_day(day: &Number<u32>, length: i64, month: &str) -> Result<(), FieldError> {
    let day = day.get();
    if day == 0 || i64::from(day) > length {
        return Err(FieldError::new(
            "day",
            format!("{day} is not a day of {month}, which has {length}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;

//! The ruleset's instances of the mechanisms specified in `docs/specs/mechanisms.md`, other than
//! the calendar, which is in [`super::calendar`].
//!
//! The mechanisms are grouped in sections, following the sections of the specification, and each
//! section is one file of the ruleset directory, holding a JSON object with one key for each of
//! its mechanisms. [`Mechanisms`] has a field for each section and [`FILES`] names their files.
//! A section is added by giving it a type with `validate`, a field of [`Mechanisms`], an entry in
//! [`FILES`], and a line in each of [`Mechanisms::read`] and [`Mechanisms::validate`].
//!
//! A section's `validate` resolves the references within it. References from one section to
//! another, such as a harvest anchor naming a crop, are resolved, and loops through them refused,
//! in a final pass after every section is checked, which grows with the sections it names.
//!
//! The switches (M3) are the exception: the time section is checked first, and every later
//! section's `validate` is given its switches, against which it checks its switched values and
//! conditions with [`super::switch::Switched::check`] and
//! [`super::switch::SwitchCondition::check`].
//!
//! The instances a ruleset declares of one kind, such as its goods or its marks, are a
//! [`Declarations`]: a list of objects, each with an `id` unique in the list.

use std::borrow::Cow;
use std::collections::BTreeMap;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::calendar::Calendar;
use super::money::MoneySection;
use super::switch::{self, Switches};
use super::working_time::WorkingTime;
use super::{FieldError, Files, LoadError};
use crate::document::Id;

/// The files of the ruleset directory that hold the sections of the mechanisms, in the order
/// they are read.
pub const FILES: &[&str] = &[TIME_FILE, MONEY_FILE];

/// The file of the time section.
pub const TIME_FILE: &str = "time.json";

/// The file of the section of money and obligations.
pub const MONEY_FILE: &str = "money.json";

/// Every section of the mechanisms, one file each.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct Mechanisms {
    /// Time and changing rules.
    #[schemars(rename = "time.json")]
    pub time: Time,
    /// Money and obligations.
    #[schemars(rename = "money.json")]
    pub money: MoneySection,
}

impl Mechanisms {
    /// Reads every section from its file.
    pub(super) fn read(files: &Files) -> Result<Self, LoadError> {
        Ok(Self {
            time: files.required(TIME_FILE)?,
            money: files.required(MONEY_FILE)?,
        })
    }

    /// Checks every section, reporting the first error found, section by section in the order
    /// of [`FILES`].
    pub(super) fn validate(&self) -> Result<(), LoadError> {
        self.time
            .validate()
            .map_err(|error| error.in_file(TIME_FILE))?;
        self.money
            .validate(&self.time.switches)
            .map_err(|error| error.in_file(MONEY_FILE))
    }
}

/// The section of time and changing rules: the calendar (M1), working time (M2) and switches
/// (M3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Time {
    /// The calendar (M1): the base year, cycles, any lunisolar reckoning, and the marks.
    pub calendar: Calendar,
    /// Working time (M2): daylight, its allowances, and the stoppages on marked days.
    pub working_time: WorkingTime,
    /// The switches (M3), each with its triggers.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub switches: Switches,
}

impl Time {
    /// Checks the section: the calendar, then the switches, then the marks' conditions on them,
    /// then working time, which refers to marks and switches.
    ///
    /// # Errors
    ///
    /// The first field found that breaks a rule of its mechanism.
    pub fn validate(&self) -> Result<(), FieldError> {
        self.calendar
            .validate()
            .map_err(|error| error.within("calendar"))?;
        switch::validate(&self.switches).map_err(|error| error.within("switches"))?;
        self.calendar
            .check_conditions(&self.switches)
            .map_err(|error| error.within("calendar"))?;
        self.working_time
            .validate(&self.calendar, &self.switches)
            .map_err(|error| error.within("working_time"))
    }
}

/// An instance the ruleset declares, with an identifier unique among those of its kind.
pub trait Declared {
    /// The instance's identifier.
    fn id(&self) -> &Id;
}

/// The instances a ruleset declares of one kind, in the order it gives them. In JSON it is a list
/// of objects, each with an `id` that no other in the list has.
#[derive(Clone, Debug)]
pub struct Declarations<T> {
    items: Vec<T>,
    index: BTreeMap<Id, usize>,
}

impl<T: Declared> Declarations<T> {
    /// The declarations, or the identifier that two of them share.
    ///
    /// # Errors
    ///
    /// The first identifier, in list order, that an earlier declaration already has.
    pub fn new(items: Vec<T>) -> Result<Self, Id> {
        let mut index = BTreeMap::new();
        for (at, item) in items.iter().enumerate() {
            if index.insert(item.id().clone(), at).is_some() {
                return Err(item.id().clone());
            }
        }
        Ok(Self { items, index })
    }

    /// The declaration with the identifier `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&T> {
        self.index.get(id).map(|&at| &self.items[at])
    }

    /// The declarations in the order the ruleset gives them.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// The number of declarations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Declarations<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            index: BTreeMap::new(),
        }
    }
}

impl<T: PartialEq> PartialEq for Declarations<T> {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl<T: Eq> Eq for Declarations<T> {}

impl<'a, T> IntoIterator for &'a Declarations<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T: Serialize> Serialize for Declarations<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.items.serialize(serializer)
    }
}

impl<'de, T: Declared + Deserialize<'de>> Deserialize<'de> for Declarations<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?)
            .map_err(|id| D::Error::custom(format_args!("`{id}` is declared twice")))
    }
}

impl<T: JsonSchema> JsonSchema for Declarations<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("Declarations_of_{}", T::schema_name()).into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = Vec::<T>::json_schema(generator);
        schema.insert(
            "description".into(),
            "A list of declarations, each with an `id` that no other in the list has.".into(),
        );
        schema
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Thing {
        id: Id,
        size: u32,
    }

    impl Declared for Thing {
        fn id(&self) -> &Id {
            &self.id
        }
    }

    #[test]
    fn declarations_keep_their_order_and_are_found_by_identifier() {
        let json = json!([{"id": "b", "size": 1}, {"id": "a", "size": 2}]);
        let things: Declarations<Thing> = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(things.len(), 2);
        assert!(!things.is_empty());
        assert_eq!(things.get("a").unwrap().size, 2);
        assert!(things.get("c").is_none());
        let ids: Vec<&str> = things.iter().map(|thing| thing.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(serde_json::to_value(&things).unwrap(), json);
        assert_eq!(things.clone(), things);
        assert!(Declarations::<Thing>::default().is_empty());
    }

    #[test]
    fn an_identifier_declared_twice_is_refused() {
        let json = json!([{"id": "a", "size": 1}, {"id": "a", "size": 2}]);
        let error = serde_json::from_value::<Declarations<Thing>>(json).unwrap_err();
        assert_eq!(error.to_string(), "`a` is declared twice");
    }
}

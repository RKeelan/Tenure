//! Switches (mechanism M3), and the forms by which any mechanism depends on them.
//!
//! A switch is a named choice with two or more values, declared by the ruleset and set from
//! outside it: by the scenario, by a command, or by a trigger, a rule by which an actor sets the
//! switch while a condition holds. The value in force is run state; this module holds the
//! declarations and the checks on them, and evaluating triggers is the simulation's work.
//!
//! Every other mechanism depends on switches in two ways, which its section's types opt into
//! field by field:
//!
//! - [`Switched<T>`] is a parameter that may take a value for each of a switch's values: in JSON,
//!   the field's ordinary form, or `{"switch": ..., "values": {...}, "default": ...}`. Its
//!   [`Switched::check`] resolves the switch and its values, requires a value for each value of
//!   the switch or a default, and runs the field's own check on every branch.
//! - [`SwitchCondition`] is the `when` of an instance that is present only while a switch has
//!   certain values. Its [`SwitchCondition::check`] resolves it.
//!
//! A field that must not vary, such as those that fix the accounts, keeps its plain type, so the
//! switched form is refused when the ruleset is read. A plain [`super::number::Number`] says so
//! in its error.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, Error as _, MapAccess, SeqAccess, Visitor,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::FieldError;
use super::calendar::check_unique;
use super::mechanisms::{Declarations, Declared};
use super::number::{Number, Scalar};
use crate::document::Id;
use crate::fixed::Money;

/// The switches a ruleset declares, against which every switched value and condition is checked.
pub type Switches = Declarations<Switch>;

/// A switch: a named choice whose value can change during a run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    /// The switch's identifier, by which switched values and conditions name it.
    pub id: Id,
    /// Its values, at least two, each an identifier.
    pub values: Vec<Id>,
    /// The value in force until something sets another.
    pub default: Id,
    /// Whether one value is held for the run, or one for each place or each jurisdiction. Absent,
    /// it is `run`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub scope: Scope,
    /// Who other than its triggers may set it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_by: Vec<Setter>,
    /// The rules by which actors set it while a condition holds.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub triggers: Declarations<Trigger>,
}

impl Declared for Switch {
    fn id(&self) -> &Id {
        &self.id
    }
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Where a switch holds one value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Scope {
    /// One value for the whole run.
    #[default]
    Run,
    /// One value for each place: each settlement, district or ward, and rural unit.
    Place,
    /// One value for each actor's jurisdiction.
    Jurisdiction,
}

/// Who may set a switch, besides its triggers.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Setter {
    /// The scenario, at the start of the run, as a regional variant.
    ScenarioStart,
    /// The scenario, by a schedule of dates.
    ScenarioSchedule,
    /// A command in Builder mode.
    Command,
    /// A player's command in Scenario mode.
    PlayerCommand,
}

/// A rule by which each actor of a kind sets a switch in its jurisdiction, or in each place of it
/// for a switch held for each place, while a condition holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    /// The trigger's identifier, unique among the switch's triggers.
    pub id: Id,
    /// The kind of actor that acts on it (M35).
    pub actor_kind: Id,
    /// The switch values under which the trigger is in force; absent, it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The condition on which the actor acts.
    pub condition: TriggerCondition,
    /// What ends it.
    pub ends: TriggerEnd,
    /// Days from the condition's holding to the switch's being set; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay: Option<Number<u32>>,
    /// The value it sets.
    pub value: Id,
    /// What it does in Scenario mode. Absent, it is `acts`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub scenario: ScenarioAction,
}

impl Declared for Trigger {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// What a trigger does in Scenario mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ScenarioAction {
    /// The actor sets the switch, as in Builder mode.
    #[default]
    Acts,
    /// The actor raises a finding for the player, who may take the measure in its place.
    RaisesFinding,
}

/// A threshold that a measure crosses: `{"above": n}` or `{"below": n}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", bound = "")]
pub enum Threshold<T: Scalar> {
    /// The measure is above the number.
    Above(Number<T>),
    /// The measure is below the number.
    Below(Number<T>),
}

impl<T: Scalar> Threshold<T> {
    /// The number.
    #[must_use]
    pub fn number(&self) -> &Number<T> {
        match self {
            Self::Above(number) | Self::Below(number) => number,
        }
    }

    /// The field of the number, below the threshold's own path.
    fn field(&self) -> &'static str {
        match self {
            Self::Above(_) => "above",
            Self::Below(_) => "below",
        }
    }
}

impl<T: Scalar> JsonSchema for Threshold<T> {
    fn schema_name() -> Cow<'static, str> {
        format!("Threshold_{}", T::SCHEMA_NAME).into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let number = generator.subschema_for::<Number<T>>();
        let side = |key: &str| {
            json_schema!({
                "type": "object",
                "properties": { key: number.clone() },
                "required": [key],
                "additionalProperties": false,
            })
        };
        json_schema!({
            "description": "A threshold: `above` or `below` a number.",
            "oneOf": [side("above"), side("below")],
        })
    }
}

/// The condition on which a trigger acts, measured in the actor's jurisdiction, or in the place for
/// a switch held for each place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TriggerCondition {
    /// A good's price, as a multiple of its reference price (M18) or as a sum of money, for a
    /// number of days.
    Price {
        /// The good.
        good: Id,
        /// The price in thousandths of the reference price. Exactly one of `multiple` and
        /// `amount` is given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        multiple: Option<Threshold<u32>>,
        /// The price of one unit of the good in money.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<Threshold<Money>>,
        /// The days in a row it must hold, at least 1; 1 if absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        days: Option<Number<u32>>,
    },
    /// The days a good in the actor's stores would last at the jurisdiction's daily use.
    Supply {
        /// The good.
        good: Id,
        /// The days of supply.
        days: Threshold<u32>,
    },
    /// The assessed harvest (M15) of a crop on the jurisdiction's units.
    Harvest {
        /// The crop.
        crop: Id,
        /// The harvest factor in thousandths.
        factor: Threshold<u32>,
    },
    /// The count of households in the jurisdiction.
    Households {
        /// The count.
        count: Threshold<u32>,
    },
    /// The actor's revenue in the last completed month.
    Revenue {
        /// The revenue.
        amount: Threshold<Money>,
    },
    /// The arrears owed to the actor by those in its jurisdiction.
    Arrears {
        /// The arrears.
        amount: Threshold<Money>,
    },
    /// The condition of the actor's works of a kind (M55), the worst of them.
    Work {
        /// The kind of work.
        work_kind: Id,
        /// The condition in thousandths of sound.
        condition: Threshold<u32>,
    },
    /// The share of the jurisdiction's buildings or land a hazard (M58) destroyed in its last
    /// occurrence.
    Hazard {
        /// The hazard.
        hazard: Id,
        /// Whether the share is of buildings or of land.
        of: HazardShare,
        /// The share in thousandths.
        share: Threshold<u32>,
    },
    /// An outbreak of a disease (M61), in the jurisdiction or behind one of its gateways.
    Outbreak {
        /// The disease.
        disease: Id,
        /// Where the outbreak is.
        at: OutbreakPlace,
    },
    /// The count of households in the jurisdiction at a step of recourse (M50), or with a member
    /// in service for a debt.
    Recourse {
        /// The step: a kind of step of the recourse lists of households, or `service`, a member
        /// in service for a debt under a rule of default.
        step: Id,
        /// The count.
        households: Threshold<u32>,
    },
}

/// What a hazard's share is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum HazardShare {
    /// The buildings.
    Buildings,
    /// The land.
    Land,
}

/// Where an outbreak is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OutbreakPlace {
    /// In the jurisdiction.
    Here,
    /// Behind a gateway (M23) of the jurisdiction.
    BehindGateway,
}

/// What ends a trigger's setting of its switch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum TriggerEnd {
    /// The jurisdiction's next harvest.
    NextHarvest {},
    /// The outbreak named by the trigger ends.
    Outbreak {},
    /// The condition's measure back on the other side of its threshold by a margin.
    Margin {
        /// The margin in thousandths of the threshold, at most 1000.
        margin: Number<u32>,
    },
    /// A term of days from the switch's being set.
    Term {
        /// The days, at least 1.
        days: Number<u32>,
    },
}

/// The condition of an instance on a switch: the instance is present only while the switch has
/// one of `values`. In JSON it is the instance's `when`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SwitchCondition {
    /// The switch.
    pub switch: Id,
    /// The values under which the instance is present: at least one, and not every value.
    pub values: Vec<Id>,
}

/// A parameter that may take a value for each of a switch's values. In JSON it is either the
/// field's ordinary form, or an object with `switch`, `values` and an optional `default`:
///
/// ```json
/// {"switch": "dearth", "values": {"declared": 120}, "default": 60}
/// ```
///
/// Each branch is read as the field's ordinary form, so it has the field's type; the field's
/// bounds are checked on every branch by [`Switched::check`]. A switched value does not nest: a
/// branch is never itself switched. A type whose own JSON object has a key `switch` cannot be
/// switched, since the two forms could not be told apart; generating the schema of such a type
/// panics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Switched<T> {
    /// The same value under every switch.
    Fixed(T),
    /// A value for each of a switch's values.
    BySwitch(BySwitch<T>),
}

/// The values a parameter takes for each of a switch's values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>")
)]
pub struct BySwitch<T> {
    /// The switch.
    pub switch: Id,
    /// The parameter's value for each value of the switch that has its own.
    pub values: BTreeMap<Id, T>,
    /// The parameter's value for every value of the switch not in `values`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<T>,
}

impl<T> Switched<T> {
    /// Every value it may take: the fixed value, or each switch value's and the default.
    pub fn branches(&self) -> impl Iterator<Item = &T> {
        let (fixed, by) = match self {
            Self::Fixed(fixed) => (Some(fixed), None),
            Self::BySwitch(by) => (None, Some(by)),
        };
        fixed.into_iter().chain(
            by.into_iter()
                .flat_map(|by| by.values.values().chain(by.default.as_ref())),
        )
    }

    /// The switch the value depends on, if it depends on one.
    #[must_use]
    pub fn switch(&self) -> Option<&Id> {
        match self {
            Self::Fixed(_) => None,
            Self::BySwitch(by) => Some(&by.switch),
        }
    }

    /// The value while the switch it depends on has the value `value`. A checked value has a
    /// value for every value of its switch, so it is `None` only for something that is not one.
    #[must_use]
    pub fn get(&self, value: &str) -> Option<&T> {
        match self {
            Self::Fixed(fixed) => Some(fixed),
            Self::BySwitch(by) => by.values.get(value).or(by.default.as_ref()),
        }
    }

    /// Checks the value against the ruleset's switches, and every branch with `check`, the
    /// field's own check, so that each branch keeps the field's bounds.
    ///
    /// # Errors
    ///
    /// The first of: a switch that is not declared; a branch for something that is not a value
    /// of the switch; a value of the switch with no branch and no default; a default that no
    /// value uses; a branch that `check` refuses, in the order of the switch's values and then
    /// the default. Each names its field from the parameter.
    pub fn check(
        &self,
        switches: &Switches,
        mut check: impl FnMut(&T) -> Result<(), FieldError>,
    ) -> Result<(), FieldError> {
        let by = match self {
            Self::Fixed(value) => return check(value),
            Self::BySwitch(by) => by,
        };
        let switch = find_switch(switches, &by.switch)?;
        if by.values.is_empty() {
            return Err(FieldError::new("values", "it gives no value"));
        }
        if let Some(value) = by
            .values
            .keys()
            .find(|value| !switch.values.contains(value))
        {
            return Err(FieldError::new(
                format!("values.{value}"),
                format!("`{value}` is not a value of the switch `{}`", switch.id),
            ));
        }
        let missing = switch
            .values
            .iter()
            .find(|value| !by.values.contains_key(*value));
        match (missing, &by.default) {
            (Some(value), None) => {
                return Err(FieldError::new(
                    "values",
                    format!(
                        "there is no value for `{value}` of the switch `{}`, and no default",
                        switch.id
                    ),
                ));
            }
            (None, Some(_)) => {
                return Err(FieldError::new(
                    "default",
                    format!(
                        "every value of the switch `{}` has its own, so the default is never used",
                        switch.id
                    ),
                ));
            }
            _ => {}
        }
        for value in &switch.values {
            if let Some(branch) = by.values.get(value) {
                check(branch).map_err(|error| error.within(&format!("values.{value}")))?;
            }
        }
        if let Some(default) = &by.default {
            check(default).map_err(|error| error.within("default"))?;
        }
        Ok(())
    }
}

impl<T> From<T> for Switched<T> {
    fn from(value: T) -> Self {
        Self::Fixed(value)
    }
}

/// The declared switch `id`, or an error in the field `switch`.
fn find_switch<'a>(switches: &'a Switches, id: &Id) -> Result<&'a Switch, FieldError> {
    switches
        .get(id.as_str())
        .ok_or_else(|| FieldError::new("switch", format!("there is no switch `{id}`")))
}

impl SwitchCondition {
    /// Checks the condition against the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first of: a switch that is not declared; no values; a value given twice or that is
    /// not a value of the switch; every value of the switch, so that the condition always holds.
    pub fn check(&self, switches: &Switches) -> Result<(), FieldError> {
        let switch = find_switch(switches, &self.switch)?;
        if self.values.is_empty() {
            return Err(FieldError::new("values", "it names no value"));
        }
        check_unique(&self.values, "values")?;
        for (at, value) in self.values.iter().enumerate() {
            if !switch.values.contains(value) {
                return Err(FieldError::new(
                    format!("values[{at}]"),
                    format!("`{value}` is not a value of the switch `{}`", switch.id),
                ));
            }
        }
        if self.values.len() == switch.values.len() {
            return Err(FieldError::new(
                "values",
                format!(
                    "it names every value of the switch `{}`, so it always holds",
                    switch.id
                ),
            ));
        }
        Ok(())
    }
}

/// Checks the condition `when`, if there is one, as the field `when`.
///
/// # Errors
///
/// The first error [`SwitchCondition::check`] finds.
pub fn check_when(when: Option<&SwitchCondition>, switches: &Switches) -> Result<(), FieldError> {
    when.map_or(Ok(()), |when| {
        when.check(switches).map_err(|error| error.within("when"))
    })
}

impl Switch {
    /// Checks the switch and its triggers, given every switch of the ruleset.
    ///
    /// # Errors
    ///
    /// The first field found, in the order values, default, setters, scope, triggers, that breaks a
    /// rule, with its path from the switch.
    pub fn validate(&self, switches: &Switches) -> Result<(), FieldError> {
        if self.values.len() < 2 {
            return Err(FieldError::new(
                "values",
                "a switch has at least two values",
            ));
        }
        check_unique(&self.values, "values")?;
        if !self.values.contains(&self.default) {
            return Err(FieldError::new(
                "default",
                format!("`{}` is not one of the switch's values", self.default),
            ));
        }
        for (at, setter) in self.set_by.iter().enumerate() {
            if self.set_by[..at].contains(setter) {
                return Err(FieldError::new(
                    format!("set_by[{at}]"),
                    "it is given twice",
                ));
            }
        }
        if self.set_by.is_empty() && self.triggers.is_empty() {
            return Err(FieldError::new(
                "set_by",
                "nothing can set the switch: it has no setter and no trigger",
            ));
        }
        // An actor's trigger sets the value of its own jurisdiction, or of each place in it, so a
        // switch that holds one value for the run has no triggers.
        if !self.triggers.is_empty() && self.scope == Scope::Run {
            return Err(FieldError::new(
                "triggers",
                "a switch whose scope is `run` has no triggers, since a trigger sets the value of \
                 an actor's jurisdiction or of a place in it",
            ));
        }
        for trigger in &self.triggers {
            self.check_trigger(trigger, switches)
                .map_err(|error| error.within(&format!("triggers[{}]", trigger.id)))?;
        }
        Ok(())
    }

    fn check_trigger(&self, trigger: &Trigger, switches: &Switches) -> Result<(), FieldError> {
        check_when(trigger.when.as_ref(), switches)?;
        check_condition(&trigger.condition).map_err(|error| error.within("condition"))?;
        if self.scope == Scope::Place && !trigger.condition.in_place() {
            return Err(FieldError::new(
                "condition",
                format!(
                    "the `{}` condition is measured in the jurisdiction, not in a place, so it \
                     cannot set a switch held for each place",
                    trigger.condition.name()
                ),
            ));
        }
        match &trigger.ends {
            TriggerEnd::NextHarvest {} => {}
            TriggerEnd::Outbreak {} => {
                if !matches!(&trigger.condition, TriggerCondition::Outbreak { .. }) {
                    return Err(FieldError::new(
                        "ends",
                        "this end requires an outbreak condition",
                    ));
                }
            }
            TriggerEnd::Margin { .. } if !trigger.condition.has_threshold() => {
                return Err(FieldError::new(
                    "ends",
                    "the condition has no threshold, so it cannot end by a margin",
                ));
            }
            TriggerEnd::Margin { margin } => at_most(margin, 1000, "a margin in thousandths")
                .map_err(|error| error.within("ends.margin"))?,
            TriggerEnd::Term { days } => {
                at_least_one(days, "a term").map_err(|error| error.within("ends.days"))?;
            }
        }
        if !self.values.contains(&trigger.value) {
            return Err(FieldError::new(
                "value",
                format!(
                    "`{}` is not a value of the switch `{}`",
                    trigger.value, self.id
                ),
            ));
        }
        if trigger.scenario == ScenarioAction::RaisesFinding
            && !self.set_by.contains(&Setter::PlayerCommand)
        {
            return Err(FieldError::new(
                "scenario",
                format!(
                    "the trigger raises a finding for the player, but the switch `{}` is not set \
                     by `player-command`",
                    self.id
                ),
            ));
        }
        Ok(())
    }
}

impl TriggerCondition {
    /// Whether the condition compares a measure with a threshold, which a margin is taken from.
    #[must_use]
    pub fn has_threshold(&self) -> bool {
        match self {
            Self::Outbreak { .. } => false,
            Self::Price { .. }
            | Self::Supply { .. }
            | Self::Harvest { .. }
            | Self::Households { .. }
            | Self::Revenue { .. }
            | Self::Arrears { .. }
            | Self::Work { .. }
            | Self::Hazard { .. }
            | Self::Recourse { .. } => true,
        }
    }

    /// Whether the condition can be measured in one place of the actor's jurisdiction, so that a
    /// trigger on a switch held for each place can read it there: a count of households, the
    /// actor's revenue or arrears from the place, or the condition of its works there.
    #[must_use]
    pub fn in_place(&self) -> bool {
        matches!(
            self,
            Self::Households { .. }
                | Self::Revenue { .. }
                | Self::Arrears { .. }
                | Self::Work { .. }
        )
    }

    /// The condition's kind, as the ruleset writes it.
    fn name(&self) -> &'static str {
        match self {
            Self::Price { .. } => "price",
            Self::Supply { .. } => "supply",
            Self::Harvest { .. } => "harvest",
            Self::Households { .. } => "households",
            Self::Revenue { .. } => "revenue",
            Self::Arrears { .. } => "arrears",
            Self::Work { .. } => "work",
            Self::Hazard { .. } => "hazard",
            Self::Outbreak { .. } => "outbreak",
            Self::Recourse { .. } => "recourse",
        }
    }
}

fn check_condition(condition: &TriggerCondition) -> Result<(), FieldError> {
    match condition {
        TriggerCondition::Price {
            multiple,
            amount,
            days,
            ..
        } => {
            match (multiple, amount) {
                (Some(_), Some(_)) => {
                    return Err(FieldError::new(
                        "amount",
                        "a price is a multiple or an amount, not both",
                    ));
                }
                (None, None) => {
                    return Err(FieldError::new(
                        "multiple",
                        "a price needs a `multiple` of the reference price or an `amount`",
                    ));
                }
                (Some(multiple), None) => {
                    at_least_one(multiple.number(), "a multiple of the reference price")
                        .map_err(|error| error.within(&format!("multiple.{}", multiple.field())))?;
                }
                (None, Some(_)) => {}
            }
            if let Some(days) = days {
                at_least_one(days, "a run of days").map_err(|error| error.within("days"))?;
            }
            Ok(())
        }
        TriggerCondition::Work { condition, .. } => {
            at_most(condition.number(), 1000, "a condition in thousandths")
                .map_err(|error| error.within(&format!("condition.{}", condition.field())))
        }
        TriggerCondition::Hazard { share, .. } => {
            at_most(share.number(), 1000, "a share in thousandths")
                .map_err(|error| error.within(&format!("share.{}", share.field())))
        }
        TriggerCondition::Supply { .. }
        | TriggerCondition::Harvest { .. }
        | TriggerCondition::Households { .. }
        | TriggerCondition::Revenue { .. }
        | TriggerCondition::Arrears { .. }
        | TriggerCondition::Outbreak { .. }
        | TriggerCondition::Recourse { .. } => Ok(()),
    }
}

/// Checks that a number is at most `max`, as `what` must be.
pub(crate) fn at_most(number: &Number<u32>, max: u32, what: &str) -> Result<(), FieldError> {
    let value = number.get();
    if value > max {
        return Err(FieldError::new(
            "",
            format!("{value} is too large for {what}, which is at most {max}"),
        ));
    }
    Ok(())
}

/// Checks that a number is at least 1, as `what` must be.
fn at_least_one(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    if number.get() == 0 {
        return Err(FieldError::new("", format!("{what} is at least 1")));
    }
    Ok(())
}

/// Checks every switch of the ruleset.
///
/// # Errors
///
/// The first switch, in the order the ruleset gives them, that breaks a rule, with the path of
/// the field from the list of switches.
pub fn validate(switches: &Switches) -> Result<(), FieldError> {
    for switch in switches {
        switch
            .validate(switches)
            .map_err(|error| error.within(&format!("[{}]", switch.id)))?;
    }
    Ok(())
}

impl<T: Serialize> Serialize for Switched<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(value) => value.serialize(serializer),
            Self::BySwitch(by) => by.serialize(serializer),
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Switched<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The two forms are told apart by the key `switch`, wherever it comes in the object, so
        // the value is read whole first. Reading it refuses a key given twice at any depth.
        let value = StrictValue.deserialize(deserializer)?;
        let switched = value
            .as_object()
            .is_some_and(|object| object.contains_key("switch"));
        if switched {
            BySwitch::deserialize(value).map(Self::BySwitch)
        } else {
            T::deserialize(value).map(Self::Fixed)
        }
        .map_err(D::Error::custom)
    }
}

impl<T: JsonSchema> JsonSchema for Switched<T> {
    fn schema_name() -> Cow<'static, str> {
        format!("Switched_{}", T::schema_name()).into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        assert!(
            !has_switch_key(T::json_schema(&mut generator.clone()).as_value()),
            "{} has a key `switch`, so it cannot be switched",
            T::schema_name()
        );
        let value = generator.subschema_for::<T>();
        let id = generator.subschema_for::<Id>();
        json_schema!({
            "description": "The value, or a value for each of a switch's values: `switch` names \
                the switch, `values` gives the value for each value of the switch that has its \
                own, and `default` gives it for the rest. `default` is given if and only if some \
                value of the switch is not in `values`.",
            "anyOf": [
                value,
                {
                    "type": "object",
                    "properties": {
                        "switch": id,
                        "values": {
                            "type": "object",
                            "propertyNames": id,
                            "additionalProperties": value,
                            "minProperties": 1,
                        },
                        "default": value,
                    },
                    "required": ["switch", "values"],
                    "additionalProperties": false,
                },
            ],
        })
    }
}

/// Whether a schema, or any of its alternatives, describes an object with a key `switch`.
fn has_switch_key(schema: &Value) -> bool {
    let Some(object) = schema.as_object() else {
        return false;
    };
    object
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(|properties| properties.contains_key("switch"))
        || ["anyOf", "oneOf"].iter().any(|key| {
            object
                .get(*key)
                .and_then(Value::as_array)
                .is_some_and(|alternatives| alternatives.iter().any(has_switch_key))
        })
}

/// Reads any JSON value, refusing a key given twice in any object, as every file of a ruleset
/// does.
pub(crate) struct StrictValue;

impl<'de> DeserializeSeed<'de> for StrictValue {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for StrictValue {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("any JSON value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(StrictValue)? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut object = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if object.contains_key(&key) {
                return Err(A::Error::custom(format_args!("duplicate field `{key}`")));
            }
            let value = map.next_value_seed(StrictValue)?;
            object.insert(key, value);
        }
        Ok(Value::Object(object))
    }
}

#[cfg(test)]
mod tests;

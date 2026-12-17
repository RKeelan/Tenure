//! The terms of an obligation (mechanism M7), which every section that creates obligations
//! shares: a wage, a rent, a levy and a loan each hold an [`ObligationTerms`].
//!
//! The terms say what the amount an instance gives is stated in, how it is divided into parts
//! when a row of the ledger is created, in what else each part may be settled and who chooses,
//! when it falls due, where goods are delivered and who carries them, and whether the creditor's
//! side can be sold. The amount itself, and when rows are created, are the instance's. The
//! ledger is run state. A section checks the terms it holds with [`ObligationTerms::check`].

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{DeserializeSeed, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::FieldError;
use super::calendar::{Calendar, DateExpr, Holder};
use super::goods::GoodsSection;
use super::money::{MoneySection, check_factor};
use super::number::Number;
use super::switch::{StrictValue, Switched, Switches, at_most};
use crate::document::Id;

/// The terms on which an obligation is denominated and settled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObligationTerms {
    /// What the amount is stated in.
    pub denomination: Denomination,
    /// The parts the amount is divided into when a row is created, with their shares. Absent,
    /// the whole is one part in the denomination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Switched<Vec<Component>>>,
    /// What else each part may be settled in, and who chooses. Absent, a part is settled only in
    /// its own denomination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement: Option<Switched<Settlement>>,
    /// When a row falls due. Absent, it falls due on the day it is created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<Due>,
    /// Where goods are delivered and who carries them. Only terms under which goods can be owed
    /// or paid have it; absent, the payer carries them to the payee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery: Option<Switched<Delivery>>,
    /// Whether the creditor's side can be transferred, so that the row is a claim that may be
    /// sold; false if absent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transferable: bool,
    /// For a claim on an actor that is payable on presentation, the fund (M37) at which it is
    /// presented. Only a transferable obligation due on presentation has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redeemed: Option<Redemption>,
}

/// What an obligation, or a part of one, is stated in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Denomination {
    /// The money of account, in base units.
    Money {},
    /// A good (M9) that is not a flow good, in thousandths of its SI unit or in items.
    Good {
        /// The good.
        good: Id,
    },
    /// A reckoning unit of the rate tables (M8), in thousandths of the unit.
    ReckoningUnit {
        /// The reckoning unit.
        unit: Id,
    },
    /// Days of labour of a labour group (M32), in thousandths of a day.
    Labour {
        /// The labour group.
        group: Id,
    },
}

impl Denomination {
    fn is_labour(&self) -> bool {
        matches!(self, Self::Labour { .. })
    }

    fn is_reckoning_unit(&self) -> bool {
        matches!(self, Self::ReckoningUnit { .. })
    }
}

impl fmt::Display for Denomination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money {} => f.write_str("money"),
            Self::Good { good } => write!(f, "the good `{good}`"),
            Self::ReckoningUnit { unit } => write!(f, "the reckoning unit `{unit}`"),
            Self::Labour { group } => write!(f, "days of the labour group `{group}`"),
        }
    }
}

/// A part of an obligation: a share of its amount, in a denomination of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// The share of the amount, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// What the part is stated in.
    pub denomination: Denomination,
    /// How the share of the amount is converted into the part's denomination. A part in another
    /// denomination than the obligation's has it, unless the two are money and the money good,
    /// which convert at par; no other part has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Conversion>,
}

/// What an obligation's parts may be settled in, besides their own denominations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Settlement {
    /// The media of settlement in the chooser's order of preference, at least one.
    pub media: Vec<Medium>,
    /// Whose preference the order of the media is.
    pub chosen_by: Party,
}

/// A medium of settlement: a denomination a part may be settled in, at a rate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Medium {
    /// What is paid: money or a good.
    pub denomination: Denomination,
    /// How a part is converted into it. A medium has it unless every part in another
    /// denomination converts into it at par, as money and the money good do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Conversion>,
}

/// How an amount in one denomination is converted into another. A table or market conversion
/// values each side in money: money at its amount, the money good at par (M5), and a good or a
/// reckoning unit at the rate. A day rate converts days of labour directly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Conversion {
    /// The rates of a rate table (M8), which has an entry for each good and reckoning unit on
    /// either side.
    Table {
        /// The rate table.
        table: Id,
    },
    /// Each side at its market price, with the amount paid multiplied by a factor. Neither side
    /// is a reckoning unit.
    Market {
        /// The factor in thousandths, from 1 to 1,000,000.
        factor: Number<u32>,
    },
    /// What a day of labour comes to: from days of labour into money or a good only, by exactly
    /// one of an amount a day and a share of the labour group's reference day wage (M32).
    DayRate {
        /// The amount a day comes to, at least 1: base units of money, thousandths of the good's
        /// SI unit, or items.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_day: Option<Number<u32>>,
        /// The share of the reference day wage of the labour group whose days are converted, in
        /// thousandths, from 1 to 1,000,000. It converts into money only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wage_factor: Option<Number<u32>>,
    },
}

/// A party to an obligation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Party {
    /// The debtor.
    Payer,
    /// The creditor.
    Payee,
}

/// When a row falls due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Due {
    /// On the first day of a date expression after the row is created.
    Date(DateExpr),
    /// When the holder presents it, at the fund that redeems it.
    OnPresentation,
    /// Never, so that it is never in arrears.
    Never,
}

/// The kinds of [`Due`] that are not date expressions.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum DueEvent {
    OnPresentation {},
    Never {},
}

impl Serialize for Due {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Date(expr) => expr.serialize(serializer),
            Self::OnPresentation => DueEvent::OnPresentation {}.serialize(serializer),
            Self::Never => DueEvent::Never {}.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Due {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The kinds of due that are not date expressions are told apart by `kind`.
        let value = StrictValue.deserialize(deserializer)?;
        let kind = value.get("kind").and_then(serde_json::Value::as_str);
        if matches!(kind, Some("on-presentation" | "never")) {
            DueEvent::deserialize(value).map(|event| match event {
                DueEvent::OnPresentation {} => Self::OnPresentation,
                DueEvent::Never {} => Self::Never,
            })
        } else {
            DateExpr::deserialize(value).map(Self::Date)
        }
        .map_err(D::Error::custom)
    }
}

impl JsonSchema for Due {
    fn schema_name() -> Cow<'static, str> {
        "Due".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let date = generator.subschema_for::<DateExpr>();
        json_schema!({
            "description": "When a row falls due: a date expression, `{\"kind\": \
                \"on-presentation\"}` for a claim payable when it is presented, or `{\"kind\": \
                \"never\"}`.",
            "anyOf": [
                date,
                {
                    "type": "object",
                    "properties": { "kind": { "enum": ["on-presentation", "never"] } },
                    "required": ["kind"],
                    "additionalProperties": false,
                },
            ],
        })
    }
}

/// Where goods owed are delivered, and who carries them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    /// The place of delivery.
    pub place: DeliveryPlace,
    /// Who bears the carriage; the payer if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carriage: Option<Party>,
    /// The distance in metres beyond which the payer's duty to carry ends, at least 1. Only a
    /// delivery the payer carries to a place other than its own has it; absent, the duty has no
    /// limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<Number<u32>>,
}

/// The place where goods owed are delivered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DeliveryPlace {
    /// The payee's store.
    Payee {},
    /// The payer's store, or the field for a crop, where the payee takes them.
    Payer {},
    /// The payee's nearest store of a kind (M20), such as a depot.
    Store {
        /// The kind of store.
        store_kind: Id,
    },
}

/// Where a claim on an actor is payable on presentation. It is payable in its denomination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Redemption {
    /// The kind of fund (M37) of the issuer that redeems it, as far as the fund holds the money
    /// or the good.
    pub fund: Id,
}

/// What the terms of an obligation are checked against: the calendar for their dates, the
/// switches for their switched values, the section of money for its rate tables, reckoning
/// units and money good, and the section of goods for the goods they name.
#[derive(Clone, Copy)]
pub struct TermsContext<'a> {
    /// The calendar.
    pub calendar: &'a Calendar,
    /// The switches.
    pub switches: &'a Switches,
    /// The section of money and obligations.
    pub money: &'a MoneySection,
    /// The section of goods.
    pub goods: &'a GoodsSection,
}

impl TermsContext<'_> {
    /// Whether an amount in `from` is converted into `to` at a rate: they differ, and are not
    /// money and the money good, which convert at par.
    fn needs_rate(&self, from: &Denomination, to: &Denomination) -> bool {
        let is_money_good = |side: &Denomination| match side {
            Denomination::Good { good } => self
                .money
                .money_good
                .as_ref()
                .is_some_and(|money| money.good == *good),
            _ => false,
        };
        let at_par = matches!(from, Denomination::Money {}) && is_money_good(to)
            || matches!(to, Denomination::Money {}) && is_money_good(from);
        from != to && !at_par
    }
}

impl ObligationTerms {
    /// Checks the terms.
    ///
    /// # Errors
    ///
    /// The first field found, in the order denomination, components, settlement, due, delivery,
    /// redemption, that breaks a rule, with its path from the terms:
    ///
    /// - a good or a reckoning unit that is not declared, or a flow good;
    /// - components with no part, a part given twice, a share of 0 or above 1000, shares that do
    ///   not sum to 1000, or a part's rate missing or needless;
    /// - no medium, one given twice, one in a reckoning unit or in days of labour, or a medium's
    ///   rate missing or needless;
    /// - a conversion into days of labour, out of them other than at a day rate, by a table that
    ///   is missing or has no entry for a side, at market price for a reckoning unit, or by a
    ///   factor or day rate out of bounds;
    /// - a part in a reckoning unit with no settlement;
    /// - a due date that breaks a rule of date expressions or is counted 0 days from the start,
    ///   or a row due on presentation with no redemption;
    /// - a delivery for terms under which no good is owed or paid, or a limit of distance on a
    ///   carriage the payer does not bear, to its own place, or of 0;
    /// - a redemption for an obligation that is not transferable, is not due on presentation,
    ///   has parts, is not in money or a good, or has a settlement.
    pub fn check(&self, context: &TermsContext<'_>) -> Result<(), FieldError> {
        check_denomination(&self.denomination, context)
            .map_err(|error| error.within("denomination"))?;
        if let Some(components) = &self.components {
            components
                .check(context.switches, |parts| {
                    self.check_components(parts, context)
                })
                .map_err(|error| error.within("components"))?;
        }
        let parts = self.part_denominations();
        match &self.settlement {
            Some(settlement) => settlement
                .check(context.switches, |settlement| {
                    check_settlement(settlement, &parts, context)
                })
                .map_err(|error| error.within("settlement"))?,
            None => {
                if let Some(unit) = parts.iter().find(|part| part.is_reckoning_unit()) {
                    return Err(FieldError::new(
                        "settlement",
                        format!(
                            "nobody holds {unit}, so a part in it is paid in a medium of \
                             settlement, and the terms have none"
                        ),
                    ));
                }
            }
        }
        match &self.due {
            Some(Due::Date(DateExpr::FromStart { days })) if days.get() == 0 => {
                return Err(FieldError::new(
                    "due.days",
                    "a row falls due after the day it is created, so a due date counted from its \
                     start is at least 1 day",
                ));
            }
            Some(Due::Date(due)) => context
                .calendar
                .check_expr(due, Holder::Obligation)
                .map_err(|error| error.within("due"))?,
            Some(Due::OnPresentation) if self.redeemed.is_none() => {
                return Err(FieldError::new(
                    "due",
                    "a row due on presentation is presented at a fund, so the terms need \
                     `redeemed`",
                ));
            }
            Some(Due::OnPresentation | Due::Never) | None => {}
        }
        if let Some(delivery) = &self.delivery {
            if !self.involves_goods() {
                return Err(FieldError::new(
                    "delivery",
                    "no good is owed or paid under these terms, so nothing is delivered",
                ));
            }
            delivery
                .check(context.switches, check_delivery)
                .map_err(|error| error.within("delivery"))?;
        }
        if self.redeemed.is_some() {
            self.check_redemption()?;
        }
        Ok(())
    }

    fn check_redemption(&self) -> Result<(), FieldError> {
        if !self.transferable {
            return Err(FieldError::new(
                "redeemed",
                "only a transferable obligation is a claim payable on presentation",
            ));
        }
        if self.due != Some(Due::OnPresentation) {
            return Err(FieldError::new(
                "redeemed",
                "a claim redeemed at a fund is payable when it is presented, so it is due \
                 `on-presentation`",
            ));
        }
        if self.components.is_some() {
            return Err(FieldError::new(
                "redeemed",
                "a claim redeemed at a fund is payable in its denomination, so it has no parts",
            ));
        }
        if matches!(
            self.denomination,
            Denomination::ReckoningUnit { .. } | Denomination::Labour { .. }
        ) {
            return Err(FieldError::new(
                "redeemed",
                format!(
                    "a fund holds money and goods, so a claim it redeems is in one of them, not \
                     in {}",
                    self.denomination
                ),
            ));
        }
        if self.settlement.is_some() {
            return Err(FieldError::new(
                "redeemed",
                "a claim redeemed at a fund is paid in its denomination, so it has no other \
                 medium of settlement",
            ));
        }
        Ok(())
    }

    fn check_components(
        &self,
        parts: &[Component],
        context: &TermsContext<'_>,
    ) -> Result<(), FieldError> {
        if parts.is_empty() {
            return Err(FieldError::new("", "there is no part"));
        }
        let mut total = 0_u64;
        for (at, part) in parts.iter().enumerate() {
            let field = format!("[{at}]");
            let share = part.share.get();
            if share == 0 {
                return Err(FieldError::new(
                    format!("{field}.share"),
                    "a part's share is at least 1",
                ));
            }
            at_most(&part.share, 1000, "a share in thousandths")
                .map_err(|error| error.within(&format!("{field}.share")))?;
            total += u64::from(share);
            check_denomination(&part.denomination, context)
                .map_err(|error| error.within(&format!("{field}.denomination")))?;
            if parts[..at]
                .iter()
                .any(|earlier| earlier.denomination == part.denomination)
            {
                return Err(FieldError::new(
                    format!("{field}.denomination"),
                    format!("{} is a part twice", part.denomination),
                ));
            }
            let needs_rate = context.needs_rate(&self.denomination, &part.denomination);
            match (&part.rate, needs_rate) {
                (Some(_), false) => {
                    let message = if part.denomination == self.denomination {
                        "the part is in the obligation's own denomination, so it is not converted"
                    } else {
                        "money and the money good convert at par, so the part has no rate"
                    };
                    return Err(FieldError::new(format!("{field}.rate"), message));
                }
                (None, true) => {
                    return Err(FieldError::new(
                        format!("{field}.rate"),
                        format!(
                            "the part is in {}, not the obligation's denomination, so it needs a \
                             rate",
                            part.denomination
                        ),
                    ));
                }
                (None, false) => {}
                (Some(rate), true) => {
                    check_conversion(&self.denomination, &part.denomination, rate, context)
                        .map_err(|error| error.within(&format!("{field}.rate")))?;
                }
            }
        }
        if total != 1000 {
            return Err(FieldError::new(
                "",
                format!("the parts' shares sum to {total}, not 1000"),
            ));
        }
        Ok(())
    }

    /// The kinds of store (M20) that the terms deliver to, under any value of a switch, each with
    /// the path of its field from the terms.
    #[must_use]
    pub fn store_kinds(&self) -> Vec<(String, &Id)> {
        let Some(delivery) = &self.delivery else {
            return Vec::new();
        };
        let branches: Vec<(String, &Delivery)> = match delivery {
            Switched::Fixed(delivery) => vec![("delivery".to_owned(), delivery)],
            Switched::BySwitch(by) => by
                .values
                .iter()
                .map(|(value, delivery)| (format!("delivery.values.{value}"), delivery))
                .chain(
                    by.default
                        .iter()
                        .map(|delivery| ("delivery.default".to_owned(), delivery)),
                )
                .collect(),
        };
        branches
            .into_iter()
            .filter_map(|(field, delivery)| match &delivery.place {
                DeliveryPlace::Store { store_kind } => {
                    Some((format!("{field}.place.store_kind"), store_kind))
                }
                DeliveryPlace::Payee {} | DeliveryPlace::Payer {} => None,
            })
            .collect()
    }

    /// The labour groups (M32) whose days the terms are stated in, under any value of a switch,
    /// each with the path of its field from the terms: those of the denomination and of the
    /// parts. Nothing is paid or converted into days of labour, so no medium names one.
    #[must_use]
    pub fn labour_groups(&self) -> Vec<(String, &Id)> {
        let mut groups = Vec::new();
        if let Denomination::Labour { group } = &self.denomination {
            groups.push(("denomination.group".to_owned(), group));
        }
        let Some(components) = &self.components else {
            return groups;
        };
        let lists: Vec<(String, &Vec<Component>)> = match components {
            Switched::Fixed(parts) => vec![("components".to_owned(), parts)],
            Switched::BySwitch(by) => by
                .values
                .iter()
                .map(|(value, parts)| (format!("components.values.{value}"), parts))
                .chain(
                    by.default
                        .iter()
                        .map(|parts| ("components.default".to_owned(), parts)),
                )
                .collect(),
        };
        for (field, parts) in lists {
            for (at, part) in parts.iter().enumerate() {
                if let Denomination::Labour { group } = &part.denomination {
                    groups.push((format!("{field}[{at}].denomination.group"), group));
                }
            }
        }
        groups
    }

    /// Whether anything other than days of labour may be paid under the terms, under some value
    /// of a switch: a part in another denomination, or a medium of settlement.
    #[must_use]
    pub fn pays_besides_labour(&self) -> bool {
        self.settlement.is_some()
            || self
                .part_denominations()
                .into_iter()
                .any(|part| !part.is_labour())
    }

    /// The denomination of every part under any value of a switch, each once.
    fn part_denominations(&self) -> Vec<&Denomination> {
        let mut parts = Vec::new();
        let mut add = |denomination| {
            if !parts.contains(&denomination) {
                parts.push(denomination);
            }
        };
        match &self.components {
            None => add(&self.denomination),
            Some(components) => {
                for list in branches(components) {
                    list.iter().for_each(|part| add(&part.denomination));
                }
            }
        }
        parts
    }

    /// Whether the good `good` is owed or paid under some value of a switch, as the denomination
    /// of a part or a medium of settlement.
    #[must_use]
    pub fn involves_good(&self, good: &Id) -> bool {
        let is_it = |denomination: &Denomination| matches!(denomination, Denomination::Good { good: named } if named == good);
        self.part_denominations().into_iter().any(is_it)
            || self.settlement.as_ref().is_some_and(|settlement| {
                branches(settlement)
                    .flat_map(|settlement| &settlement.media)
                    .any(|medium| is_it(&medium.denomination))
            })
    }

    /// Whether a good is owed or paid under some value of a switch.
    fn involves_goods(&self) -> bool {
        let is_good =
            |denomination: &Denomination| matches!(denomination, Denomination::Good { .. });
        self.part_denominations().into_iter().any(is_good)
            || self.settlement.as_ref().is_some_and(|settlement| {
                branches(settlement)
                    .flat_map(|settlement| &settlement.media)
                    .any(|medium| is_good(&medium.denomination))
            })
    }
}

/// Every value a switched value may take.
fn branches<T>(value: &Switched<T>) -> Box<dyn Iterator<Item = &T> + '_> {
    match value {
        Switched::Fixed(value) => Box::new(std::iter::once(value)),
        Switched::BySwitch(by) => Box::new(by.values.values().chain(&by.default)),
    }
}

/// Checks that a good is declared and is not a flow good, and that a reckoning unit is
/// declared. Labour groups are resolved by the section that holds the terms, against the
/// section of work, with [`ObligationTerms::labour_groups`].
fn check_denomination(
    denomination: &Denomination,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if let Denomination::Good { good } = denomination
        && context.goods.good(good, "good")?.is_flow()
    {
        return Err(FieldError::new(
            "good",
            format!(
                "`{good}` is a flow good, which is used the day it is taken, so nothing is owed \
                 or paid in it"
            ),
        ));
    }
    if let Denomination::ReckoningUnit { unit } = denomination
        && context
            .money
            .rate_tables
            .reckoning_units
            .get(unit.as_str())
            .is_none()
    {
        return Err(FieldError::new(
            "unit",
            format!("there is no reckoning unit `{unit}`"),
        ));
    }
    Ok(())
}

/// Checks a settlement of terms whose parts, under one value of the components, are in the
/// denominations `parts`.
pub(super) fn check_settlement(
    settlement: &Settlement,
    parts: &[&Denomination],
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if settlement.media.is_empty() {
        return Err(FieldError::new("media", "there is no medium of settlement"));
    }
    for (at, medium) in settlement.media.iter().enumerate() {
        let field = format!("media[{at}]");
        let paid = &medium.denomination;
        check_denomination(paid, context)
            .map_err(|error| error.within(&format!("{field}.denomination")))?;
        let unpaid = match paid {
            Denomination::ReckoningUnit { .. } => Some("nobody holds it"),
            Denomination::Labour { .. } => Some("days of labour are served (M33)"),
            Denomination::Money {} | Denomination::Good { .. } => None,
        };
        if let Some(reason) = unpaid {
            return Err(FieldError::new(
                format!("{field}.denomination"),
                format!("nothing is paid in {paid}, since {reason}"),
            ));
        }
        if settlement.media[..at]
            .iter()
            .any(|earlier| earlier.denomination == *paid)
        {
            return Err(FieldError::new(
                format!("{field}.denomination"),
                format!("{paid} is a medium twice"),
            ));
        }
        if parts.iter().all(|part| *part == paid) {
            return Err(FieldError::new(
                format!("{field}.denomination"),
                format!("every part is in {paid}, so it is not another medium"),
            ));
        }
        let at_rate: Vec<&&Denomination> = parts
            .iter()
            .filter(|part| context.needs_rate(part, paid))
            .collect();
        match (&medium.rate, at_rate.first()) {
            (None, Some(part)) => {
                return Err(FieldError::new(
                    format!("{field}.rate"),
                    format!("a part in {part} is converted into {paid}, so it needs a rate"),
                ));
            }
            (Some(_), None) => {
                return Err(FieldError::new(
                    format!("{field}.rate"),
                    format!("every other part converts into {paid} at par, so it has no rate"),
                ));
            }
            (Some(rate), Some(_)) => {
                for part in at_rate {
                    check_conversion(part, paid, rate, context)
                        .map_err(|error| error.within(&format!("{field}.rate")))?;
                }
            }
            (None, None) => {}
        }
    }
    Ok(())
}

/// Checks a conversion from `from` into `to`.
pub(super) fn check_conversion(
    from: &Denomination,
    to: &Denomination,
    conversion: &Conversion,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if to.is_labour() {
        return Err(FieldError::new(
            "",
            format!("nothing is converted into {to}, which are served (M33)"),
        ));
    }
    if from.is_labour() && !matches!(conversion, Conversion::DayRate { .. }) {
        return Err(FieldError::new(
            "",
            format!("{from} are converted only at a day rate"),
        ));
    }
    match conversion {
        Conversion::Table { table } => {
            let Some(rates) = context.money.rate_tables.tables.get(table.as_str()) else {
                return Err(FieldError::new(
                    "table",
                    format!("there is no rate table `{table}`"),
                ));
            };
            let money_good = context.money.money_good.as_ref().map(|money| &money.good);
            for side in [from, to] {
                let has_entry = match side {
                    Denomination::Money {} | Denomination::Labour { .. } => true,
                    Denomination::Good { good } if Some(good) == money_good => true,
                    Denomination::Good { good } => rates
                        .entries
                        .iter()
                        .any(|entry| entry.good.as_ref() == Some(good)),
                    Denomination::ReckoningUnit { unit } => rates
                        .entries
                        .iter()
                        .any(|entry| entry.unit.as_ref() == Some(unit)),
                };
                if !has_entry {
                    return Err(FieldError::new(
                        "table",
                        format!("the rate table `{table}` has no entry for {side}"),
                    ));
                }
            }
            Ok(())
        }
        Conversion::Market { factor } => {
            if let Some(unit) = [from, to].into_iter().find(|side| side.is_reckoning_unit()) {
                return Err(FieldError::new(
                    "",
                    format!("{unit} has no market price, so it is converted by a rate table"),
                ));
            }
            check_factor(factor).map_err(|error| error.within("factor"))
        }
        Conversion::DayRate {
            per_day,
            wage_factor,
        } => {
            if !from.is_labour() {
                return Err(FieldError::new(
                    "",
                    format!("a day rate converts days of labour, not {from}"),
                ));
            }
            if to.is_reckoning_unit() {
                return Err(FieldError::new(
                    "",
                    format!("a day rate converts days of labour into money or a good, not {to}"),
                ));
            }
            match (per_day, wage_factor) {
                (Some(per_day), None) => {
                    if per_day.get() == 0 {
                        return Err(FieldError::new("per_day", "a day rate is at least 1"));
                    }
                }
                (None, Some(factor)) => {
                    if *to != (Denomination::Money {}) {
                        return Err(FieldError::new(
                            "wage_factor",
                            format!(
                                "a share of the day wage is a sum of money, so it converts into \
                                 money, not {to}"
                            ),
                        ));
                    }
                    check_factor(factor).map_err(|error| error.within("wage_factor"))?;
                }
                _ => {
                    return Err(FieldError::new(
                        "",
                        "a day rate gives an amount a day or a share of the day wage, exactly one",
                    ));
                }
            }
            Ok(())
        }
    }
}

fn check_delivery(delivery: &Delivery) -> Result<(), FieldError> {
    if let Some(distance) = &delivery.distance {
        if delivery.carriage == Some(Party::Payee) {
            return Err(FieldError::new(
                "distance",
                "the payee bears the carriage, so the payer has no duty to carry",
            ));
        }
        if delivery.place == (DeliveryPlace::Payer {}) {
            return Err(FieldError::new(
                "distance",
                "the goods are delivered at the payer's, so the payer carries them nowhere",
            ));
        }
        if distance.get() == 0 {
            return Err(FieldError::new(
                "distance",
                "a distance is at least 1 metre",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

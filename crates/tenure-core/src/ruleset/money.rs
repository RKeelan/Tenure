//! Money and obligations (mechanisms M4 to M8): the money of account, the money good, mints, the
//! sale of claims, and rate tables with their reckoning units.
//!
//! The terms on which an obligation is denominated and settled, which every section that creates
//! obligations shares, are in [`super::obligation`]. A price the ruleset gives is a
//! [`UnitPrice`]: whole base units of money for one unit of a good, or for a stated number of
//! units, so that no price needs a fraction. `docs/specs/ruleset.md` specifies the encoding.

use std::borrow::Cow;
use std::cmp::Ordering;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{DeserializeSeed, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::FieldError;
use super::mechanisms::{Declarations, Declared};
use super::number::Number;
use super::switch::{StrictValue, SwitchCondition, Switched, Switches, at_most, check_when};
use crate::document::Id;
use crate::fixed::{Money, Price, Quantity};

/// The section of money and obligations: the money of account (M4), the money good (M5), mints
/// (M6), the sale of claims (M7) and rate tables (M8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneySection {
    /// The money of account (M4): the base unit, the named units and the unit of account.
    pub money_of_account: MoneyOfAccount,
    /// The money good (M5), if the money is made of a good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub money_good: Option<MoneyGood>,
    /// The mints (M6), recipes whose product is money.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub mints: Declarations<Mint>,
    /// Obligations (M7): who buys claims, and at what discount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obligations: Option<Obligations>,
    /// Rate tables (M8) and the reckoning units their entries convert.
    #[serde(default, skip_serializing_if = "RateTables::is_empty")]
    pub rate_tables: RateTables,
}

/// The money of account: the units in which sums are stated, and the base unit in which they are
/// held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyOfAccount {
    /// The name of the base unit, the unit of [`Money`], finer than any coin.
    pub base_unit: Id,
    /// The named units, each a whole number of base units.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub units: Declarations<MoneyUnit>,
    /// The unit accounts and reports are kept in: a named unit or the base unit.
    pub accounts_in: Id,
}

/// A named unit of the money of account, which need not be a coin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyUnit {
    /// The unit's identifier.
    pub id: Id,
    /// The base units in one of it, at least 1.
    pub base_units: Number<Money>,
}

impl Declared for MoneyUnit {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The good the money is made of, which converts to and from money at par.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyGood {
    /// The good (M9).
    pub good: Id,
    /// The base units of money to a thousandth of the good's unit, or to one item of a counted
    /// good; at least 1 and less than 2³¹, the highest price the simulation holds.
    pub par: Number<Money>,
    /// The prices at which the outside world sells and buys the good at each gateway (M23).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside: Vec<OutsidePrice>,
}

/// The prices at which the outside world sells and buys the money good at one gateway.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutsidePrice {
    /// The gateway (M23).
    pub gateway: Id,
    /// The price at which the outside world sells the good.
    pub sells: UnitPrice,
    /// The price at which the outside world buys the good, at most the price at which it sells.
    pub buys: UnitPrice,
}

/// A mint: a recipe (M13) whose product is money, struck from the issue account at face value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mint {
    /// The mint's identifier.
    pub id: Id,
    /// The switch values under which the mint works; absent, it always does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The recipe (M13) whose inputs and labour make a batch.
    pub recipe: Id,
    /// The kind of actor (M35) in whose establishments alone the recipe may be worked.
    pub actor_kind: Id,
    /// The money a batch comes to, at least 1.
    pub face_value: Switched<Number<Money>>,
    /// The most money the mint may strike in a year, at least 1.
    pub quota: Switched<Number<Money>>,
}

impl Declared for Mint {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The ruleset's parameters of obligations themselves, as distinct from the terms each kind of
/// obligation has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Obligations {
    /// Who buys claims, and at what discount from their face.
    pub claims: ClaimSale,
}

/// The sale of claims: rows of the ledger whose creditor's side can be transferred.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimSale {
    /// Who buys claims, at least one, each given once.
    pub buyers: Vec<ClaimBuyer>,
    /// The discount from a claim's face.
    pub discount: ClaimDiscount,
}

/// Who buys claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ClaimBuyer {
    /// Dealers of an occupation (M30).
    Occupation {
        /// The occupation.
        occupation: Id,
    },
    /// The lenders of M48.
    Lenders {},
}

/// The discount from a claim's face: a rate for the time to its due date, plus a share that
/// rises with its issuer's outstanding claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimDiscount {
    /// The discount for each year to the due date, in thousandths of the face; 0 if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_year: Option<Switched<Number<u32>>>,
    /// The discount by the issuer's outstanding claims, as steps in ascending order of the
    /// multiple. Absent, there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_issue: Option<Switched<Vec<IssueStep>>>,
}

/// A step of the discount by issue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IssueStep {
    /// The issuer's outstanding claims from which the step applies, in thousandths of its yearly
    /// revenue.
    pub multiple: Number<u32>,
    /// The discount in thousandths of the face, at most 1000.
    pub share: Number<u32>,
}

/// The rate tables and the reckoning units their entries convert.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RateTables {
    /// The reckoning units: named units that nobody holds, in which obligations may be stated.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub reckoning_units: Declarations<ReckoningUnit>,
    /// The rate tables.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub tables: Declarations<RateTable>,
}

impl RateTables {
    /// Whether there are no reckoning units and no tables.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.reckoning_units.is_empty() && self.tables.is_empty()
    }
}

/// A reckoning unit: a named unit that nobody holds, such as a second money at a moving rate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReckoningUnit {
    /// The unit's identifier.
    pub id: Id,
}

impl Declared for ReckoningUnit {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A list of official rates at which goods and reckoning units convert to money in settling
/// obligations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RateTable {
    /// The table's identifier.
    pub id: Id,
    /// The kind of actor (M35) that posts the table. Absent, the ruleset posts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posted_by: Option<Id>,
    /// The entries, at least one.
    pub entries: Vec<RateEntry>,
}

impl Declared for RateTable {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The rate of one good or reckoning unit in a rate table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RateEntry {
    /// The good (M9). Exactly one of `good` and `unit` is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<Id>,
    /// The reckoning unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<Id>,
    /// The rate.
    pub rate: Switched<Rate>,
    /// How far the poster may revise the rate. Only an entry of a table an actor posts has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<RateBounds>,
}

/// The rate of an entry in a rate table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rate {
    /// A fixed price.
    Fixed {
        /// The price of the good or reckoning unit.
        price: UnitPrice,
    },
    /// A table of rates by date, which the scenario gives.
    Scenario {
        /// The price on a day for which the scenario gives no rate.
        default: UnitPrice,
    },
    /// The good's market price times a factor.
    Market {
        /// The factor in thousandths, from 1 to 1,000,000.
        factor: Number<u32>,
    },
}

/// The largest factor of a rate or a conversion, and the largest share by which a poster may
/// raise a rate, in thousandths: a thousandfold.
pub const MAX_FACTOR: u32 = 1_000_000;

/// How far the poster of a rate table may revise a rate, in thousandths of the rate the table
/// gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RateBounds {
    /// How far below it, less than 1000, so that a revised rate is never 0.
    pub below: Number<u32>,
    /// How far above it, at most 1,000,000.
    pub above: Number<u32>,
}

/// A price as the ruleset gives it: whole base units of money for one unit of a good, an SI unit
/// or an item, or for a stated number of units. In JSON it is a [`Number`] of money for one unit,
/// or an object with `money` and `per`:
///
/// ```json
/// 120
/// {"money": 1, "per": 400}
/// ```
///
/// [`UnitPrice::to_price`] divides it once, on load, into the [`Price`] the simulation holds,
/// which is per thousandth of an SI unit or per item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitPrice {
    /// The money, in base units, at least 1.
    pub money: Number<Money>,
    /// The number of units the money buys, at least 1; one if absent.
    pub per: Option<Number<u32>>,
}

impl UnitPrice {
    /// The number of units the money buys.
    #[must_use]
    pub fn per(&self) -> u32 {
        self.per.as_ref().map_or(1, Number::get)
    }

    /// The price per unit of [`Quantity`] of a good that is counted, if `counted`, or measured in
    /// an SI unit, rounded to the nearest 2⁻³² of a base unit with halves rounded to even. `None`
    /// if `per` is 0 or the price is too high for a [`Price`].
    #[must_use]
    pub fn to_price(&self, counted: bool) -> Option<Price> {
        let units = i64::from(self.per());
        let quantity = if counted { units } else { units * 1000 };
        Price::from_ratio(self.money.get(), Quantity(quantity))
    }

    /// Whether the price, raised by `above` thousandths of itself, is still less than 2³¹ base
    /// units for an item, so that the simulation can hold the highest rate a poster may set.
    #[must_use]
    pub fn raised_fits(&self, above: u32) -> bool {
        // money × (1000 + above) / (per × 1000) < 2³¹, in 128 bits, where nothing overflows.
        let raised = i128::from(self.money.get().0) * (1000 + i128::from(above));
        raised < (1_i128 << 31) * i128::from(self.per()) * 1000
    }

    /// Whether the price, lowered by `below` thousandths of itself, still does not round to
    /// nothing for a thousandth of an SI unit, so that the lowest rate a poster may set is a
    /// price. `below` is less than 1000.
    #[must_use]
    pub fn lowered_fits(&self, below: u32) -> bool {
        // money × (1000 − below) / (per × 1000 × 1000) is more than half of 2⁻³², which rounds
        // to nothing at exactly half, in 128 bits, where nothing overflows.
        let lowered = i128::from(self.money.get().0) * (1000 - i128::from(below));
        2 * (lowered << Price::FRACTION_BITS) > i128::from(self.per()) * 1_000_000
    }

    /// Compares two prices of the same good as the amounts they are, without rounding.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        let left = i128::from(self.money.get().0) * i128::from(other.per());
        let right = i128::from(other.money.get().0) * i128::from(self.per());
        left.cmp(&right)
    }

    /// Checks that the price is at least 1 base unit for at least 1 unit, and that the
    /// simulation can hold it for any good: no more than [`Price::MAX`] for an item, and not so
    /// small that it rounds to nothing for a thousandth of an SI unit.
    ///
    /// # Errors
    ///
    /// The first of these that fails, in the field `money` or `per`.
    pub fn check(&self) -> Result<(), FieldError> {
        let money = self.money.get().0;
        if money < 1 {
            return Err(FieldError::new(
                "money",
                format!("{money} is not a price, which is at least 1 base unit"),
            ));
        }
        if self.per() == 0 {
            return Err(FieldError::new(
                "per",
                "a price is for at least 1 unit of the good",
            ));
        }
        if self.to_price(true).is_none() {
            return Err(FieldError::new(
                "money",
                format!(
                    "{money} base units for {} units is too high a price: a price is less than \
                     2^31 base units for an item",
                    self.per()
                ),
            ));
        }
        if self.to_price(false) == Some(Price::ZERO) {
            return Err(FieldError::new(
                "per",
                format!(
                    "{money} base units for {} units is too low a price: it is less than half of \
                     2^-32 of a base unit for a thousandth of a unit, which rounds to nothing",
                    self.per()
                ),
            ));
        }
        Ok(())
    }
}

impl From<Money> for UnitPrice {
    fn from(money: Money) -> Self {
        Self {
            money: Number::new(money),
            per: None,
        }
    }
}

/// The object form of a [`UnitPrice`].
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UnitPriceObject {
    money: Number<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    per: Option<Number<u32>>,
}

impl Serialize for UnitPrice {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.per {
            None => self.money.serialize(serializer),
            Some(per) => UnitPriceObject {
                money: self.money.clone(),
                per: Some(per.clone()),
            }
            .serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for UnitPrice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The two forms are told apart by the key `money`, which a number's object form lacks.
        let value = StrictValue.deserialize(deserializer)?;
        let object = value
            .as_object()
            .is_some_and(|object| object.contains_key("money"));
        if object {
            UnitPriceObject::deserialize(value).map(|price| Self {
                money: price.money,
                per: price.per,
            })
        } else {
            Number::deserialize(value).map(|money| Self { money, per: None })
        }
        .map_err(D::Error::custom)
    }
}

impl JsonSchema for UnitPrice {
    fn schema_name() -> Cow<'static, str> {
        "UnitPrice".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let money = generator.subschema_for::<Number<Money>>();
        let count = generator.subschema_for::<Number<u32>>();
        json_schema!({
            "description": "A price: whole base units of money for one unit of a good, an SI \
                unit or an item, or an object with the base units as `money` and the number of \
                units they buy as `per`.",
            "anyOf": [
                money,
                {
                    "type": "object",
                    "properties": { "money": money, "per": count },
                    "required": ["money"],
                    "additionalProperties": false,
                },
            ],
        })
    }
}

/// Checks that a number of money is at least 1, as `what` must be.
fn positive_money(number: &Number<Money>, what: &str) -> Result<(), FieldError> {
    let value = number.get().0;
    if value < 1 {
        return Err(FieldError::new(
            "",
            format!("{what} is at least 1, not {value}"),
        ));
    }
    Ok(())
}

/// Checks that a count is at least 1, as `what` must be.
fn positive(number: &Number<u32>, what: &str) -> Result<(), FieldError> {
    if number.get() == 0 {
        return Err(FieldError::new("", format!("{what} is at least 1")));
    }
    Ok(())
}

impl MoneySection {
    /// Checks the section against the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first field found, in the order money of account, money good, mints, obligations, rate
    /// tables, that breaks a rule, with its path from the top of the file.
    pub fn validate(&self, switches: &Switches) -> Result<(), FieldError> {
        self.money_of_account
            .validate()
            .map_err(|error| error.within("money_of_account"))?;
        if let Some(good) = &self.money_good {
            good.validate()
                .map_err(|error| error.within("money_good"))?;
        }
        for mint in &self.mints {
            mint.validate(switches)
                .map_err(|error| error.within(&format!("mints[{}]", mint.id)))?;
        }
        if let Some(obligations) = &self.obligations {
            obligations
                .claims
                .validate(switches)
                .map_err(|error| error.within("obligations.claims"))?;
        }
        self.rate_tables
            .validate(self.money_good.as_ref(), switches)
            .map_err(|error| error.within("rate_tables"))
    }
}

impl MoneyOfAccount {
    /// Checks the money of account.
    ///
    /// # Errors
    ///
    /// The first of: a named unit with the base unit's name, or of fewer than 1 base unit; a
    /// unit of account that is neither the base unit nor a named unit.
    pub fn validate(&self) -> Result<(), FieldError> {
        for unit in &self.units {
            let field = format!("units[{}]", unit.id);
            if unit.id == self.base_unit {
                return Err(FieldError::new(
                    format!("{field}.id"),
                    format!("`{}` is the name of the base unit", unit.id),
                ));
            }
            positive_money(&unit.base_units, "a named unit's number of base units")
                .map_err(|error| error.within(&format!("{field}.base_units")))?;
        }
        if self.accounts_in != self.base_unit && self.units.get(self.accounts_in.as_str()).is_none()
        {
            return Err(FieldError::new(
                "accounts_in",
                format!(
                    "`{}` is neither the base unit nor a named unit",
                    self.accounts_in
                ),
            ));
        }
        Ok(())
    }
}

impl MoneyGood {
    /// Checks the money good.
    ///
    /// # Errors
    ///
    /// The first of: a par below 1 or too high for a [`Price`]; a gateway given twice; a price
    /// that does not check; a gateway at which the outside world buys the good dearer than it
    /// sells it.
    pub fn validate(&self) -> Result<(), FieldError> {
        positive_money(&self.par, "a par").map_err(|error| error.within("par"))?;
        let par = self.par.get();
        if Price::from_money(par).is_none() {
            return Err(FieldError::new(
                "par",
                format!(
                    "{} is too high a par: a par is less than 2^31 base units, the highest price \
                     the simulation holds",
                    par.0
                ),
            ));
        }
        for (at, outside) in self.outside.iter().enumerate() {
            let field = format!("outside[{at}]");
            if self.outside[..at]
                .iter()
                .any(|earlier| earlier.gateway == outside.gateway)
            {
                return Err(FieldError::new(
                    format!("{field}.gateway"),
                    format!("the gateway `{}` is given twice", outside.gateway),
                ));
            }
            outside
                .sells
                .check()
                .map_err(|error| error.within(&format!("{field}.sells")))?;
            outside
                .buys
                .check()
                .map_err(|error| error.within(&format!("{field}.buys")))?;
            if outside.buys.compare(&outside.sells) == Ordering::Greater {
                return Err(FieldError::new(
                    format!("{field}.buys"),
                    "the outside world buys the good dearer than it sells it",
                ));
            }
        }
        Ok(())
    }
}

impl Mint {
    /// Checks the mint against the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first of: its condition; a face value or quota below 1 under some value.
    pub fn validate(&self, switches: &Switches) -> Result<(), FieldError> {
        check_when(self.when.as_ref(), switches)?;
        self.face_value
            .check(switches, |face| positive_money(face, "a face value"))
            .map_err(|error| error.within("face_value"))?;
        self.quota
            .check(switches, |quota| positive_money(quota, "a quota"))
            .map_err(|error| error.within("quota"))
    }
}

impl ClaimSale {
    /// Checks the sale of claims against the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first of: no buyer, or one given twice; a discount by issue whose multiples do not
    /// ascend, whose shares fall, or whose share is above 1000, under some value.
    pub fn validate(&self, switches: &Switches) -> Result<(), FieldError> {
        if self.buyers.is_empty() {
            return Err(FieldError::new("buyers", "there is no buyer of claims"));
        }
        for (at, buyer) in self.buyers.iter().enumerate() {
            if self.buyers[..at].contains(buyer) {
                return Err(FieldError::new(
                    format!("buyers[{at}]"),
                    "it is given twice",
                ));
            }
        }
        if let Some(per_year) = &self.discount.per_year {
            per_year
                .check(switches, |_| Ok(()))
                .map_err(|error| error.within("discount.per_year"))?;
        }
        if let Some(by_issue) = &self.discount.by_issue {
            by_issue
                .check(switches, |steps| check_steps(steps))
                .map_err(|error| error.within("discount.by_issue"))?;
        }
        Ok(())
    }
}

/// Checks the steps of a discount by issue.
fn check_steps(steps: &[IssueStep]) -> Result<(), FieldError> {
    for (at, step) in steps.iter().enumerate() {
        let field = format!("[{at}]");
        at_most(&step.share, 1000, "a share in thousandths")
            .map_err(|error| error.within(&format!("{field}.share")))?;
        if let Some(before) = at.checked_sub(1).map(|before| &steps[before]) {
            if step.multiple.get() <= before.multiple.get() {
                return Err(FieldError::new(
                    format!("{field}.multiple"),
                    "the multiples ascend from step to step",
                ));
            }
            if step.share.get() < before.share.get() {
                return Err(FieldError::new(
                    format!("{field}.share"),
                    "the discount does not fall as the issuer's claims rise",
                ));
            }
        }
    }
    Ok(())
}

impl RateTables {
    /// Checks the rate tables against the money good and the ruleset's switches.
    ///
    /// # Errors
    ///
    /// The first table, in the order the ruleset gives them, with an entry that breaks a rule.
    pub fn validate(
        &self,
        money_good: Option<&MoneyGood>,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        for table in &self.tables {
            self.check_table(table, money_good, switches)
                .map_err(|error| error.within(&format!("tables[{}]", table.id)))?;
        }
        Ok(())
    }

    fn check_table(
        &self,
        table: &RateTable,
        money_good: Option<&MoneyGood>,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        if table.entries.is_empty() {
            return Err(FieldError::new("entries", "the table has no entry"));
        }
        for (at, entry) in table.entries.iter().enumerate() {
            self.check_entry(table, at, entry, money_good, switches)
                .map_err(|error| error.within(&format!("entries[{at}]")))?;
        }
        Ok(())
    }

    fn check_entry(
        &self,
        table: &RateTable,
        at: usize,
        entry: &RateEntry,
        money_good: Option<&MoneyGood>,
        switches: &Switches,
    ) -> Result<(), FieldError> {
        match (&entry.good, &entry.unit) {
            (Some(_), Some(_)) => {
                return Err(FieldError::new(
                    "unit",
                    "an entry is for a good or a reckoning unit, not both",
                ));
            }
            (None, None) => {
                return Err(FieldError::new(
                    "good",
                    "an entry needs a `good` or a reckoning `unit`",
                ));
            }
            (Some(good), None) => {
                if money_good.is_some_and(|money| money.good == *good) {
                    return Err(FieldError::new(
                        "good",
                        format!(
                            "`{good}` is the money good, which converts to money at par and has \
                             no rate"
                        ),
                    ));
                }
            }
            (None, Some(unit)) => {
                if self.reckoning_units.get(unit.as_str()).is_none() {
                    return Err(FieldError::new(
                        "unit",
                        format!("there is no reckoning unit `{unit}`"),
                    ));
                }
            }
        }
        if table.entries[..at]
            .iter()
            .any(|earlier| earlier.good == entry.good && earlier.unit == entry.unit)
        {
            let (field, id) = match (&entry.good, &entry.unit) {
                (Some(good), _) => ("good", good),
                (_, Some(unit)) => ("unit", unit),
                (None, None) => unreachable!("an entry names a good or a unit"),
            };
            return Err(FieldError::new(
                field,
                format!("`{id}` has an earlier entry in the table"),
            ));
        }
        let is_unit = entry.unit.is_some();
        entry
            .rate
            .check(switches, |rate| check_rate(rate, is_unit))
            .map_err(|error| error.within("rate"))?;
        if let Some(bounds) = &entry.bounds {
            if table.posted_by.is_none() {
                return Err(FieldError::new(
                    "bounds",
                    "only an actor that posts a table revises its rates, and the ruleset posts \
                     this one",
                ));
            }
            entry
                .rate
                .check(switches, |rate| match rate {
                    Rate::Scenario { .. } => Err(FieldError::new(
                        "",
                        "a rate the scenario gives by date is not revised by the poster",
                    )),
                    Rate::Fixed { .. } | Rate::Market { .. } => Ok(()),
                })
                .map_err(|error| error.within("rate"))?;
            at_most(&bounds.below, 999, "a share below the rate in thousandths")
                .map_err(|error| error.within("bounds.below"))?;
            at_most(
                &bounds.above,
                MAX_FACTOR,
                "a share above the rate in thousandths",
            )
            .map_err(|error| error.within("bounds.above"))?;
            let (below, above) = (bounds.below.get(), bounds.above.get());
            entry
                .rate
                .check(switches, |rate| match rate {
                    Rate::Fixed { price } if !price.raised_fits(above) => Err(FieldError::new(
                        "price",
                        format!(
                            "raised by {above} thousandths, the price is too high: a price is \
                             less than 2^31 base units for an item"
                        ),
                    )),
                    Rate::Fixed { price } if !price.lowered_fits(below) => Err(FieldError::new(
                        "price",
                        format!(
                            "lowered by {below} thousandths, the price is too low: it rounds to \
                             nothing for a thousandth of a unit"
                        ),
                    )),
                    _ => Ok(()),
                })
                .map_err(|error| error.within("rate"))?;
        }
        Ok(())
    }
}

/// Checks a rate, of a reckoning unit if `is_unit` and otherwise of a good.
fn check_rate(rate: &Rate, is_unit: bool) -> Result<(), FieldError> {
    match rate {
        Rate::Fixed { price } => price.check().map_err(|error| error.within("price")),
        Rate::Scenario { default } => default.check().map_err(|error| error.within("default")),
        Rate::Market { .. } if is_unit => Err(FieldError::new(
            "",
            "a reckoning unit has no market price, so its rate is fixed or the scenario's",
        )),
        Rate::Market { factor } => check_factor(factor).map_err(|error| error.within("factor")),
    }
}

/// Checks that a factor in thousandths is from 1 to [`MAX_FACTOR`].
pub(crate) fn check_factor(factor: &Number<u32>) -> Result<(), FieldError> {
    positive(factor, "a factor")?;
    at_most(factor, MAX_FACTOR, "a factor in thousandths")
}

#[cfg(test)]
mod tests;

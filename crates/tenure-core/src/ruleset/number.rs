//! A number in a ruleset, which may carry a note and a source that reports can cite.
//!
//! Every number a ruleset gives is a [`Number`]: an integer in the unit its field states, such as
//! a whole base unit of money, a thousandth of an SI unit or a day, with an optional note and an
//! optional source. In JSON it is either the bare integer or an object:
//!
//! ```json
//! 650
//! {"value": 650, "note": "a ration of 0.65 kg of bread", "source": "Duby 1968, p. 112"}
//! ```
//!
//! There are no fractional numbers. A quantity that the sources give with a fraction is stated in
//! a finer unit, as [`crate::fixed`] holds it: goods in thousandths of their SI unit, shares in
//! thousandths, money in the base unit.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, DeserializeSeed, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::fixed::{Money, Quantity};

/// A type a [`Number`] can hold: an integer, or a fixed-point amount held as one.
pub trait Scalar: Copy {
    /// The smallest value the ruleset may give.
    const MIN: i64;
    /// The largest value the ruleset may give.
    const MAX: i64;
    /// The name of the number's schema, which says what it measures.
    const SCHEMA_NAME: &'static str;
    /// What the integer counts, for the schema's description.
    const DESCRIPTION: &'static str;

    /// The value for an integer from [`Self::MIN`] to [`Self::MAX`].
    fn from_i64(value: i64) -> Self;
    /// The value as an integer.
    fn to_i64(self) -> i64;
}

macro_rules! integer_scalar {
    ($type:ty, $name:literal, $description:literal) => {
        impl Scalar for $type {
            const MIN: i64 = <$type>::MIN as i64;
            const MAX: i64 = <$type>::MAX as i64;
            const SCHEMA_NAME: &'static str = $name;
            const DESCRIPTION: &'static str = $description;

            fn from_i64(value: i64) -> Self {
                <$type>::try_from(value).expect("the value was checked against the bounds")
            }

            fn to_i64(self) -> i64 {
                i64::from(self)
            }
        }
    };
}

integer_scalar!(u32, "Count", "A whole number from 0.");
integer_scalar!(i32, "Integer", "A whole number, which may be negative.");
integer_scalar!(
    i64,
    "LargeInteger",
    "A whole number, which may be negative, in 64 bits."
);

impl Scalar for Money {
    const MIN: i64 = i64::MIN;
    const MAX: i64 = i64::MAX;
    const SCHEMA_NAME: &'static str = "Money";
    const DESCRIPTION: &'static str =
        "An amount of money in whole base units of the money of account.";

    fn from_i64(value: i64) -> Self {
        Self(value)
    }

    fn to_i64(self) -> i64 {
        self.0
    }
}

impl Scalar for Quantity {
    const MIN: i64 = i64::MIN;
    const MAX: i64 = i64::MAX;
    const SCHEMA_NAME: &'static str = "Quantity";
    const DESCRIPTION: &'static str = "An amount of a good: thousandths of its SI unit, or whole items for a good that is counted.";

    fn from_i64(value: i64) -> Self {
        Self(value)
    }

    fn to_i64(self) -> i64 {
        self.0
    }
}

/// A string that is not empty, such as a note, a source or a name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Text(Box<str>);

impl Text {
    /// The text, or `None` if it is empty.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.into()))
    }

    /// The text as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Text {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).ok_or_else(|| D::Error::custom("the text is empty"))
    }
}

impl JsonSchema for Text {
    fn schema_name() -> Cow<'static, str> {
        "Text".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A string that is not empty.",
            "type": "string",
            "minLength": 1,
        })
    }
}

/// A number the ruleset gives, with an optional note and source that reports can cite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number<T> {
    /// The value.
    pub value: T,
    /// A note on the value, such as how it was estimated.
    pub note: Option<Text>,
    /// Where the value comes from, such as a citation of a book and page.
    pub source: Option<Text>,
}

impl<T: Scalar> Number<T> {
    /// A number with no note or source.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            value,
            note: None,
            source: None,
        }
    }

    /// The value.
    #[must_use]
    pub fn get(&self) -> T {
        self.value
    }
}

impl<T: Scalar> From<T> for Number<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

/// The value for an integer, if it is within the bounds of `T`.
fn scalar<T: Scalar, E: de::Error>(value: i128) -> Result<T, E> {
    match i64::try_from(value) {
        Ok(value) if (T::MIN..=T::MAX).contains(&value) => Ok(T::from_i64(value)),
        _ => Err(E::custom(format_args!(
            "{value} is out of range: it must be from {} to {}",
            T::MIN,
            T::MAX
        ))),
    }
}

/// Reads the value of a number: an integer within the bounds of `T`.
struct ScalarVisitor<T>(PhantomData<T>);

impl<T: Scalar> Visitor<'_> for ScalarVisitor<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer")
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<T, E> {
        scalar(i128::from(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<T, E> {
        scalar(i128::from(value))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<T, E> {
        Err(E::custom(format_args!("{value} is not an integer")))
    }
}

impl<'de, T: Scalar> DeserializeSeed<'de> for ScalarVisitor<T> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<T, D::Error> {
        deserializer.deserialize_any(self)
    }
}

/// Reads a number in either of its forms. Other types whose JSON may be a number, such as
/// [`super::calendar::Ordinal`], hand their numbers to it.
pub(crate) struct NumberVisitor<T>(pub(crate) PhantomData<T>);

impl<'de, T: Scalar> Visitor<'de> for NumberVisitor<T> {
    type Value = Number<T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an integer, or an object with `value` and optional `note` and `source`")
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Number<T>, E> {
        ScalarVisitor(PhantomData).visit_i64(value).map(Number::new)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Number<T>, E> {
        ScalarVisitor(PhantomData).visit_u64(value).map(Number::new)
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Number<T>, E> {
        ScalarVisitor(PhantomData).visit_f64(value).map(Number::new)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Number<T>, A::Error> {
        const FIELDS: &[&str] = &["value", "note", "source"];
        let mut value = None;
        let mut note = None;
        let mut source = None;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "value" if value.is_some() => return Err(de::Error::duplicate_field("value")),
                "value" => value = Some(map.next_value_seed(ScalarVisitor(PhantomData))?),
                "note" if note.is_some() => return Err(de::Error::duplicate_field("note")),
                "note" => note = Some(map.next_value()?),
                "source" if source.is_some() => return Err(de::Error::duplicate_field("source")),
                "source" => source = Some(map.next_value()?),
                // The keys of a switched value (`super::switch::Switched`), which a field that
                // does not take one is given.
                "switch" | "values" | "default" => {
                    return Err(de::Error::custom("this number cannot depend on a switch"));
                }
                other => return Err(de::Error::unknown_field(other, FIELDS)),
            }
        }
        Ok(Number {
            value: value.ok_or_else(|| de::Error::missing_field("value"))?,
            note,
            source,
        })
    }
}

impl<T: Scalar> Serialize for Number<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Annotated<'a> {
            value: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            note: Option<&'a Text>,
            #[serde(skip_serializing_if = "Option::is_none")]
            source: Option<&'a Text>,
        }
        if self.note.is_none() && self.source.is_none() {
            serializer.serialize_i64(self.value.to_i64())
        } else {
            Annotated {
                value: self.value.to_i64(),
                note: self.note.as_ref(),
                source: self.source.as_ref(),
            }
            .serialize(serializer)
        }
    }
}

impl<'de, T: Scalar> Deserialize<'de> for Number<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NumberVisitor(PhantomData))
    }
}

impl<T: Scalar> JsonSchema for Number<T> {
    fn schema_name() -> Cow<'static, str> {
        T::SCHEMA_NAME.into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let text = generator.subschema_for::<Text>();
        let integer = json_schema!({
            "type": "integer",
            "minimum": T::MIN,
            "maximum": T::MAX,
        });
        json_schema!({
            "description": format!(
                "{} It is the integer, or an object with the integer as `value` and an optional \
                 `note` and `source` that reports can cite.",
                T::DESCRIPTION
            ),
            "anyOf": [
                integer,
                {
                    "type": "object",
                    "properties": {
                        "value": integer,
                        "note": text,
                        "source": text,
                    },
                    "required": ["value"],
                    "additionalProperties": false,
                },
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_bare_integer_is_a_number_with_no_note_or_source() {
        let number: Number<u32> = serde_json::from_value(json!(650)).unwrap();
        assert_eq!(number, Number::new(650));
        assert_eq!(number.get(), 650);
        assert_eq!(serde_json::to_value(&number).unwrap(), json!(650));
    }

    #[test]
    fn an_object_carries_a_note_and_a_source() {
        let json = json!({"value": -3, "note": "estimate", "source": "Duby 1968, p. 112"});
        let number: Number<i32> = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(number.value, -3);
        assert_eq!(number.note.as_ref().unwrap().as_str(), "estimate");
        assert_eq!(
            number.source.as_ref().unwrap().to_string(),
            "Duby 1968, p. 112"
        );
        assert_eq!(serde_json::to_value(&number).unwrap(), json);
    }

    #[test]
    fn a_note_or_a_source_may_come_alone() {
        for json in [
            json!({"value": 1, "note": "n"}),
            json!({"value": 1, "source": "s"}),
        ] {
            let number: Number<u32> = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(serde_json::to_value(&number).unwrap(), json);
        }
    }

    #[test]
    fn an_object_with_only_a_value_is_written_back_bare() {
        let number: Number<u32> = serde_json::from_value(json!({"value": 7})).unwrap();
        assert_eq!(number, Number::from(7));
        assert_eq!(serde_json::to_value(&number).unwrap(), json!(7));
    }

    #[test]
    fn money_and_quantities_are_numbers() {
        let money: Number<Money> = serde_json::from_value(json!(-12)).unwrap();
        assert_eq!(money.get(), Money(-12));
        let quantity: Number<Quantity> = serde_json::from_value(json!(650)).unwrap();
        assert_eq!(quantity.get(), Quantity(650));
        assert_eq!(serde_json::to_value(&quantity).unwrap(), json!(650));
        assert_eq!(serde_json::to_value(&money).unwrap(), json!(-12));
    }

    #[test]
    fn numbers_that_are_not_integers_in_range_are_refused() {
        let cases = [
            (json!(1.5), "1.5 is not an integer"),
            (
                json!(-1),
                "-1 is out of range: it must be from 0 to 4294967295",
            ),
            (json!(4_294_967_296_u64), "out of range"),
            (json!(u64::MAX), "18446744073709551615 is out of range"),
            (
                json!("7"),
                "invalid type: string \"7\", expected an integer, or an object",
            ),
            (
                json!({"value": "7"}),
                "invalid type: string \"7\", expected an integer",
            ),
            (json!({"value": 1.5}), "1.5 is not an integer"),
            (json!({"note": "n"}), "missing field `value`"),
            (json!({"value": 1, "unit": "kg"}), "unknown field `unit`"),
            (json!({"value": 1, "note": ""}), "the text is empty"),
            (json!({"value": 1, "source": 3}), "expected a string"),
        ];
        for (json, expected) in cases {
            let error = serde_json::from_value::<Number<u32>>(json.clone()).unwrap_err();
            assert!(
                error.to_string().contains(expected),
                "{json}: {error} does not contain {expected:?}"
            );
        }
    }

    #[test]
    fn a_key_given_twice_is_refused() {
        for key in ["value", "note", "source"] {
            let text = format!(r#"{{"value": 1, "note": "n", "source": "s", "{key}": "x"}}"#);
            let error = serde_json::from_str::<Number<u32>>(&text).unwrap_err();
            assert!(
                error
                    .to_string()
                    .starts_with(&format!("duplicate field `{key}`")),
                "{error}"
            );
        }
    }

    #[test]
    fn text_is_never_empty() {
        assert!(Text::new("").is_none());
        assert!(serde_json::from_value::<Text>(json!("")).is_err());
        let text: Text = serde_json::from_value(json!("Duby")).unwrap();
        assert_eq!(serde_json::to_value(&text).unwrap(), json!("Duby"));
    }

    #[test]
    fn the_schema_accepts_both_forms() {
        let schema = schemars::schema_for!(Number<u32>);
        let json = schema.as_value();
        assert_eq!(json["anyOf"][0]["type"], "integer");
        assert_eq!(json["anyOf"][0]["maximum"], u32::MAX);
        assert_eq!(json["anyOf"][1]["required"], json!(["value"]));
        assert_eq!(json["title"], "Count");
    }
}

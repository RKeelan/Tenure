//! Feature identifiers and the scheme that derives a generated feature's identifier.

use std::borrow::Borrow;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The most bytes an identifier may have.
pub const MAX_ID_LEN: usize = 128;

/// Names that Windows reserves for devices, with any extension. A city block's identifier names
/// its generated file, so no identifier may be one of these.
const RESERVED: [&str; 4] = ["aux", "con", "nul", "prn"];

/// The identifier of a feature of the city document: kebab-case, unique across the document and
/// never reused.
///
/// An identifier is one or more segments of lowercase ASCII letters and digits joined by single
/// hyphens, at most [`MAX_ID_LEN`] bytes long, and not a name Windows reserves for a device.
/// Identifiers are ordered by their bytes, which for these characters is the order of `-`, then
/// `0` to `9`, then `a` to `z`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(Box<str>);

/// Why a text is not an identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdError {
    /// It is empty.
    Empty,
    /// It is longer than [`MAX_ID_LEN`] bytes; the length is given.
    TooLong(usize),
    /// It has a character other than a lowercase ASCII letter, a digit or a hyphen, at the given
    /// byte offset.
    BadChar(char, usize),
    /// It starts or ends with a hyphen, or has two hyphens together.
    EmptySegment,
    /// It is a name Windows reserves for a device.
    Reserved,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "it is empty"),
            Self::TooLong(len) => write!(f, "it is {len} bytes long, more than {MAX_ID_LEN}"),
            Self::BadChar(c, at) => write!(
                f,
                "{c:?} at byte {at} is not a lowercase ASCII letter, a digit or a hyphen"
            ),
            Self::EmptySegment => write!(
                f,
                "it starts or ends with a hyphen, or has two hyphens together"
            ),
            Self::Reserved => write!(f, "Windows reserves it as the name of a device"),
        }
    }
}

impl std::error::Error for IdError {}

/// Checks that `text` is an identifier.
fn check(text: &str) -> Result<(), IdError> {
    if text.is_empty() {
        return Err(IdError::Empty);
    }
    if text.len() > MAX_ID_LEN {
        return Err(IdError::TooLong(text.len()));
    }
    if let Some((at, c)) = text
        .char_indices()
        .find(|&(_, c)| !matches!(c, 'a'..='z' | '0'..='9' | '-'))
    {
        return Err(IdError::BadChar(c, at));
    }
    if text.split('-').any(str::is_empty) {
        return Err(IdError::EmptySegment);
    }
    if is_reserved(text) {
        return Err(IdError::Reserved);
    }
    Ok(())
}

fn is_reserved(text: &str) -> bool {
    RESERVED.contains(&text)
        || ["com", "lpt"].iter().any(|prefix| {
            text.strip_prefix(prefix)
                .is_some_and(|rest| rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit())
        })
}

/// A whole number written without a sign or leading zeros, as `u32` holds it, or `None`.
fn canonical_number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if text.len() > 1 && text.starts_with('0') {
        return None;
    }
    text.parse().ok()
}

impl Id {
    /// `text` as an identifier.
    ///
    /// # Errors
    ///
    /// If `text` breaks a rule of [`Id`].
    pub fn new(text: &str) -> Result<Self, IdError> {
        check(text)?;
        Ok(Self(text.into()))
    }

    /// The identifier of the `index`th feature made by generation `generation` of the feature
    /// `scope`: `<scope>-g<generation>-<index>`, with both numbers in decimal without leading
    /// zeros. For features inside city blocks the scope is the city block.
    ///
    /// Distinct scopes, generations and indices give distinct identifiers, and
    /// [`Id::generated_parts`] recovers them.
    ///
    /// # Errors
    ///
    /// [`IdError::TooLong`] if the result is longer than [`MAX_ID_LEN`] bytes.
    ///
    /// # Panics
    ///
    /// If `generation` is zero: generations are counted from one.
    pub fn generated(scope: &Self, generation: u32, index: u32) -> Result<Self, IdError> {
        assert!(generation > 0, "generations are counted from one");
        Self::new(&format!("{scope}-g{generation}-{index}"))
    }

    /// The scope, generation and index this identifier was made from by [`Id::generated`], if it
    /// has that form: its last two segments are `g` followed by a number from 1 and a number from
    /// 0, both without leading zeros and within `u32`, and the segments before them are an
    /// identifier, the scope. Every scope this gives is therefore a valid identifier, as every
    /// scope [`Id::generated`] takes is.
    #[must_use]
    pub fn generated_parts(&self) -> Option<GeneratedParts<'_>> {
        let (rest, index) = self.0.rsplit_once('-')?;
        let (scope, generation) = rest.rsplit_once('-')?;
        let generation = canonical_number(generation.strip_prefix('g')?)?;
        let index = canonical_number(index)?;
        // The scope is a run of whole segments of an identifier and shorter than it, so the only
        // rule it can break is the one against reserved names.
        (generation > 0 && !is_reserved(scope)).then_some(GeneratedParts {
            scope,
            generation,
            index,
        })
    }

    /// The identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a generated identifier was made from: see [`Id::generated`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratedParts<'a> {
    /// The identifier of the feature whose generation made it, such as a city block.
    pub scope: &'a str,
    /// The generation, from 1.
    pub generation: u32,
    /// The index within the generation, from 0.
    pub index: u32,
}

impl TryFrom<&str> for Id {
    type Error = IdError;

    fn try_from(text: &str) -> Result<Self, IdError> {
        Self::new(text)
    }
}

impl Borrow<str> for Id {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for Id {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, f)
    }
}

impl Serialize for Id {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Self::new(&text).map_err(|error| {
            serde::de::Error::custom(format_args!("{text:?} is not a valid identifier: {error}"))
        })
    }
}

impl schemars::JsonSchema for Id {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Id".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "A kebab-case identifier: one or more segments of lowercase ASCII \
                letters and digits joined by single hyphens, at most 128 bytes, and not a name \
                Windows reserves for a device (aux, con, nul, prn, or com or lpt followed by \
                one digit).",
            "type": "string",
            "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$",
            "maxLength": MAX_ID_LEN,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn the_schema_states_the_rules() {
        let schema = schemars::schema_for!(Id);
        assert_eq!(schema.as_value()["pattern"], "^[a-z0-9]+(-[a-z0-9]+)*$");
        assert_eq!(schema.as_value()["maxLength"], MAX_ID_LEN);
    }

    #[test]
    fn kebab_case_identifiers_are_accepted() {
        for text in [
            "forum",
            "house-17",
            "17",
            "rue-saint-denis",
            "a-0-b",
            "comb",
            "com10",
        ] {
            assert_eq!(Id::new(text).unwrap().as_str(), text);
        }
        let longest = "a".repeat(MAX_ID_LEN);
        assert!(Id::new(&longest).is_ok());
    }

    #[test]
    fn identifiers_that_break_a_rule_are_rejected_with_the_reason() {
        let cases = [
            ("", IdError::Empty),
            ("House", IdError::BadChar('H', 0)),
            ("rue_st", IdError::BadChar('_', 3)),
            ("rue st", IdError::BadChar(' ', 3)),
            ("café", IdError::BadChar('é', 3)),
            ("-forum", IdError::EmptySegment),
            ("forum-", IdError::EmptySegment),
            ("rue--st", IdError::EmptySegment),
            ("-", IdError::EmptySegment),
            ("con", IdError::Reserved),
            ("nul", IdError::Reserved),
            ("com1", IdError::Reserved),
            ("lpt9", IdError::Reserved),
        ];
        for (text, error) in cases {
            assert_eq!(Id::new(text), Err(error), "{text:?}");
        }
        let long = "a".repeat(MAX_ID_LEN + 1);
        assert_eq!(Id::new(&long), Err(IdError::TooLong(MAX_ID_LEN + 1)));
    }

    #[test]
    fn errors_say_what_is_wrong() {
        assert_eq!(
            IdError::BadChar('H', 0).to_string(),
            "'H' at byte 0 is not a lowercase ASCII letter, a digit or a hyphen"
        );
        assert_eq!(IdError::Empty.to_string(), "it is empty");
        assert_eq!(
            IdError::TooLong(129).to_string(),
            "it is 129 bytes long, more than 128"
        );
        assert!(IdError::EmptySegment.to_string().contains("two hyphens"));
        assert!(IdError::Reserved.to_string().contains("Windows"));
    }

    #[test]
    fn identifiers_sort_by_their_bytes() {
        let mut ids: Vec<Id> = ["house-9", "house-10", "house", "house-a", "house0", "b"]
            .into_iter()
            .map(|t| Id::new(t).unwrap())
            .collect();
        ids.sort();
        let sorted: Vec<&str> = ids.iter().map(Id::as_str).collect();
        assert_eq!(
            sorted,
            ["b", "house", "house-10", "house-9", "house-a", "house0"]
        );
    }

    #[test]
    fn generated_identifiers_are_fixed_by_scope_generation_and_index() {
        let block = Id::new("rue-saint-denis-4").unwrap();
        let id = Id::generated(&block, 3, 12).unwrap();
        assert_eq!(id.as_str(), "rue-saint-denis-4-g3-12");
        assert_eq!(
            id.generated_parts(),
            Some(GeneratedParts {
                scope: "rue-saint-denis-4",
                generation: 3,
                index: 12
            })
        );
        assert_eq!(Id::generated(&block, 3, 12).unwrap(), id);
        assert_eq!(
            Id::generated(&block, 1, 0).unwrap().as_str(),
            "rue-saint-denis-4-g1-0"
        );
        let max = Id::generated(&block, u32::MAX, u32::MAX).unwrap();
        assert_eq!(max.generated_parts().unwrap().generation, u32::MAX);
    }

    #[test]
    fn a_generated_identifier_longer_than_the_limit_is_refused() {
        let scope = Id::new(&"a".repeat(MAX_ID_LEN - 4)).unwrap();
        assert!(matches!(
            Id::generated(&scope, 1, 0),
            Err(IdError::TooLong(_))
        ));
    }

    #[test]
    #[should_panic(expected = "counted from one")]
    fn generation_zero_is_not_a_generation() {
        let _ = Id::generated(&Id::new("b").unwrap(), 0, 0);
    }

    #[test]
    fn only_identifiers_of_the_generated_form_have_generated_parts() {
        for text in [
            "house",
            "house-17",
            "g1-0",
            "b-g0-1",
            "b-g01-1",
            "b-g1-01",
            "b-g-1",
            "b-1-1",
            "b-g1-x",
            "b-g4294967296-0",
            "b-g1-4294967296",
            // Valid identifiers whose scope would be a reserved name.
            "con-g1-0",
            "lpt1-g2-3",
        ] {
            assert_eq!(Id::new(text).unwrap().generated_parts(), None, "{text:?}");
        }
        let parts = Id::new("b-g1-2-g3-4").unwrap();
        assert_eq!(parts.generated_parts().unwrap().scope, "b-g1-2");
    }

    #[test]
    fn identifiers_serialise_as_strings_and_are_checked_when_read() {
        let id = Id::new("forum").unwrap();
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"forum\"");
        assert_eq!(serde_json::from_str::<Id>("\"forum\"").unwrap(), id);
        let error = serde_json::from_str::<Id>("\"Forum\"").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("\"Forum\" is not a valid identifier")
        );
        assert_eq!(format!("{id:?}"), "\"forum\"");
        assert_eq!(Id::try_from("forum").unwrap(), id);
        assert_eq!(<Id as AsRef<str>>::as_ref(&id), "forum");
    }

    fn scope() -> impl Strategy<Value = Id> {
        "[a-z0-9]{1,8}(-[a-z0-9]{1,8}){0,4}".prop_filter_map("reserved", |text| Id::new(&text).ok())
    }

    proptest! {
        #[test]
        fn generated_identifiers_give_back_their_parts(
            scope in scope(),
            generation in 1u32..,
            index in any::<u32>(),
        ) {
            let id = Id::generated(&scope, generation, index).unwrap();
            prop_assert_eq!(
                id.generated_parts(),
                Some(GeneratedParts { scope: scope.as_str(), generation, index })
            );
        }

        #[test]
        fn distinct_parts_give_distinct_identifiers(
            a in (scope(), 1u32..4, 0u32..4),
            b in (scope(), 1u32..4, 0u32..4),
        ) {
            let ida = Id::generated(&a.0, a.1, a.2).unwrap();
            let idb = Id::generated(&b.0, b.1, b.2).unwrap();
            prop_assert_eq!(ida == idb, a == b);
        }
    }
}

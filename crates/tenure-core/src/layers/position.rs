//! Positions along a street, a wall or a frontage, each given as a feature, a side and an offset.
//!
//! A position is a value carried by a feature's record, not a feature of its own. It is generic
//! over how it refers to the feature it lies along: by identifier in a record, by handle in a row
//! of the place.

use serde::{Deserialize, Serialize};

/// Which side of a directed line something lies on, looking along the line from its start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// To the left.
    Left,
    /// To the right.
    Right,
    /// On the line itself, across it, as a gate stands across a street.
    Centre,
}

/// A point along a linear feature: the feature, the side of it, and the distance along it from
/// its start in decimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position<T> {
    /// The feature the position lies along.
    pub along: T,
    /// The side of the feature.
    pub side: Side,
    /// The distance along the feature from its start, in decimetres.
    pub offset: u32,
}

/// A stretch of one side of a linear feature, from one distance along it to another, in
/// decimetres from its start, such as a parcel's frontage on a street segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span<T> {
    /// The feature the span lies along.
    pub along: T,
    /// The side of the feature.
    pub side: Side,
    /// Where the span starts, in decimetres from the start of the feature.
    pub from: u32,
    /// Where the span ends, in decimetres from the start of the feature.
    pub to: u32,
}

impl<T> Position<T> {
    /// The same position, with the feature it lies along referred to by `f`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Position<U> {
        Position {
            along: f(self.along),
            side: self.side,
            offset: self.offset,
        }
    }

    /// The same position, with the feature it lies along referred to by `f`, which may fail.
    ///
    /// # Errors
    ///
    /// The error `f` gives.
    pub fn try_map<U, E>(self, f: impl FnOnce(T) -> Result<U, E>) -> Result<Position<U>, E> {
        Ok(Position {
            along: f(self.along)?,
            side: self.side,
            offset: self.offset,
        })
    }
}

impl<T> Span<T> {
    /// The same span, with the feature it lies along referred to by `f`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Span<U> {
        Span {
            along: f(self.along),
            side: self.side,
            from: self.from,
            to: self.to,
        }
    }

    /// The same span, with the feature it lies along referred to by `f`, which may fail.
    ///
    /// # Errors
    ///
    /// The error `f` gives.
    pub fn try_map<U, E>(self, f: impl FnOnce(T) -> Result<U, E>) -> Result<Span<U>, E> {
        Ok(Span {
            along: f(self.along)?,
            side: self.side,
            from: self.from,
            to: self.to,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_written_with_its_side_in_lowercase() {
        let position = Position {
            along: "high-street-1".to_owned(),
            side: Side::Centre,
            offset: 125,
        };
        let text = serde_json::to_string(&position).unwrap();
        assert_eq!(
            text,
            "{\"along\":\"high-street-1\",\"side\":\"centre\",\"offset\":125}"
        );
        assert_eq!(
            serde_json::from_str::<Position<String>>(&text).unwrap(),
            position
        );
        let mapped = position.try_map(|along| Ok::<_, ()>(along.len())).unwrap();
        assert_eq!(mapped.along, 13);
    }

    #[test]
    fn a_span_is_written_from_and_to() {
        let span = Span {
            along: 7,
            side: Side::Right,
            from: 0,
            to: 80,
        };
        let text = serde_json::to_string(&span).unwrap();
        assert_eq!(
            text,
            "{\"along\":7,\"side\":\"right\",\"from\":0,\"to\":80}"
        );
        assert!(
            serde_json::from_str::<Span<u8>>("{\"along\":7,\"side\":\"up\",\"from\":0,\"to\":80}")
                .is_err()
        );
        assert_eq!(span.try_map(|_| Err::<u8, _>("no")), Err("no"));
    }
}

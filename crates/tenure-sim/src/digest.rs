//! A number that stands for the whole of a run state, so that two states can be compared without
//! listing either: a run on two platforms, or a run straight through and one that is saved and
//! loaded halfway.
//!
//! The digest is the sum, modulo 2⁶⁴, of a hash of each value in the state. A value is hashed with
//! the name of its column and the identifier of its row, so the sum does not depend on where rows
//! are stored or on the order in which they are added. Each column also has its own sum, which
//! says where two states differ.
//!
//! A value is given as a 64-bit word, and zero adds nothing. Each column writes its default value
//! as zero, so a column that is added later, and is still at its default in every row, leaves the
//! digest as it was.
//!
//! It is a check against mistakes and not against forgery.

use std::collections::BTreeMap;

use tenure_core::random::{mix13, text_key};

/// What is added to a word before it is mixed, so that a run of zeros does not hash to zero. It is
/// SplitMix64's increment.
const STEP: u64 = 0x9e37_79b9_7f4a_7c15;

/// The digest of a state, by column.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Digest {
    columns: BTreeMap<&'static str, u64>,
}

impl Digest {
    /// Adds the value `word` that the row with the identifier `row` has in `column`. Zero adds
    /// nothing. A row may have several values in a column if no two are the same, and the digest
    /// then stands for the set of them.
    pub fn add(&mut self, column: &'static str, row: u64, word: u64) {
        if word == 0 {
            return;
        }
        let hash = fold(text_key(column), [row, word]);
        let sum = self.columns.entry(column).or_default();
        *sum = sum.wrapping_add(hash);
    }

    /// The digest of the whole state.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.columns.values().copied().fold(0, u64::wrapping_add)
    }

    /// The digest of each column that has a value other than its default, by name.
    pub fn columns(&self) -> impl Iterator<Item = (&'static str, u64)> {
        self.columns.iter().map(|(&name, &sum)| (name, sum))
    }
}

/// One word for a list of words whose order counts, for a column that holds a list in each row. An
/// empty list is zero.
pub(crate) fn list_word(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut words = words.into_iter().peekable();
    match words.peek() {
        Some(_) => fold(0, words),
        None => 0,
    }
}

/// Mixes each word into `hash` in turn.
fn fold(hash: u64, words: impl IntoIterator<Item = u64>) -> u64 {
    words
        .into_iter()
        .fold(hash, |hash, word| mix13((hash ^ word).wrapping_add(STEP)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(values: &[(&'static str, u64, u64)]) -> Digest {
        let mut digest = Digest::default();
        for &(column, row, word) in values {
            digest.add(column, row, word);
        }
        digest
    }

    #[test]
    fn the_order_of_rows_does_not_matter_and_everything_else_does() {
        let state = digest(&[("size", 1, 5), ("size", 2, 6), ("money", 1, 5)]);
        let shuffled = digest(&[("money", 1, 5), ("size", 2, 6), ("size", 1, 5)]);
        assert_eq!(state, shuffled);
        assert_ne!(state.total(), 0);
        for other in [
            // Two rows exchange their values, or a row's two columns theirs.
            [("size", 1, 6), ("size", 2, 5), ("money", 1, 5)],
            [("size", 5, 1), ("size", 2, 6), ("money", 1, 5)],
            [("size", 1, 5), ("money", 2, 6), ("money", 1, 5)],
        ] {
            assert_ne!(digest(&other).total(), state.total());
        }
    }

    #[test]
    fn a_list_is_known_by_its_words_and_their_order() {
        assert_eq!(list_word([]), 0);
        let lists: [&[u64]; 5] = [&[0], &[0, 0], &[1, 2], &[2, 1], &[1, 2, 0]];
        let words = lists.map(|list| list_word(list.iter().copied()));
        for (i, word) in words.iter().enumerate() {
            assert_ne!(*word, 0);
            assert!(!words[..i].contains(word), "{:?}", lists[i]);
        }
    }

    #[test]
    fn a_column_at_its_default_leaves_the_digest_as_it_was() {
        let state = digest(&[("size", 1, 5)]);
        let with_new_column = digest(&[("size", 1, 5), ("money", 1, 0)]);
        assert_eq!(state, with_new_column);
    }

    #[test]
    fn a_change_is_found_in_its_column() {
        let before = digest(&[("size", 1, 5), ("money", 1, 5)]);
        let after = digest(&[("size", 1, 5), ("money", 1, 4)]);
        let differing: Vec<&str> = before
            .columns()
            .zip(after.columns())
            .filter(|(before, after)| before != after)
            .map(|((name, _), _)| name)
            .collect();
        assert_eq!(differing, ["money"]);
    }
}

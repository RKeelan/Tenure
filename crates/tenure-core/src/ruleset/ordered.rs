//! Lists whose entries are tried in order, the first that applies winning. An entry that an
//! earlier entry covers, applying wherever it does, could never apply, so it is refused.

use super::FieldError;

/// Whether a condition that holds for any of `earlier`, or for anything where it is empty, holds
/// wherever one that holds for any of `later` does, whatever the order of either list.
pub(super) fn covers<T: PartialEq>(earlier: &[T], later: &[T]) -> bool {
    earlier.is_empty() || (!later.is_empty() && later.iter().all(|item| earlier.contains(item)))
}

/// Whether a condition that holds for `earlier`, or for anything where it is absent, holds wherever
/// one that holds for `later` does.
pub(super) fn covers_one<T: PartialEq>(earlier: Option<&T>, later: Option<&T>) -> bool {
    earlier.is_none() || earlier == later
}

/// Checks that no entry of `entries` before the one at `at` covers it, as `covers` says, for the
/// list `list` of entries each called `what`.
pub(super) fn check_uncovered<T>(
    entries: &[T],
    at: usize,
    list: &str,
    what: &str,
    covers: impl Fn(&T, &T) -> bool,
) -> Result<(), FieldError> {
    match entries[..at]
        .iter()
        .position(|earlier| covers(earlier, &entries[at]))
    {
        Some(earlier) => Err(FieldError::new(
            "",
            format!(
                "`{list}[{earlier}]` applies wherever this {what} does, so this one never applies"
            ),
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_covers_its_subsets_in_any_order() {
        assert!(covers(&[1, 2], &[2, 1]));
        assert!(covers(&[1, 2, 3], &[3]));
        assert!(covers::<u8>(&[], &[3]));
        assert!(covers::<u8>(&[], &[]));
        assert!(!covers(&[1], &[1, 2]));
        assert!(!covers(&[1], &[]));
    }

    #[test]
    fn an_absent_condition_covers_any() {
        assert!(covers_one(None, Some(&1)));
        assert!(covers_one::<u8>(None, None));
        assert!(covers_one(Some(&1), Some(&1)));
        assert!(!covers_one(Some(&1), Some(&2)));
        assert!(!covers_one(Some(&1), None));
    }

    #[test]
    fn the_first_earlier_entry_that_covers_is_named() {
        let entries = [vec![1], vec![1, 2], vec![2]];
        let covered = |earlier: &Vec<u8>, later: &Vec<u8>| covers(earlier, later);
        assert!(check_uncovered(&entries, 1, "rows", "row", covered).is_ok());
        assert_eq!(
            check_uncovered(&entries, 2, "rows", "row", covered),
            Err(FieldError::new(
                "",
                "`rows[1]` applies wherever this row does, so this one never applies"
            ))
        );
    }
}

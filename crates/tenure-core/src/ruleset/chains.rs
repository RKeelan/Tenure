//! Chains of references among the declarations of one kind, such as marks that are each dated by
//! another.
//!
//! A ruleset may come from anybody, and a chain in it may be as long as the ruleset. So the chains
//! are followed in a loop and not by recursion, and in time in proportion to the references.

use std::mem::replace;

/// The number of items in the longest chain of references that starts at each item, the item
/// itself included. `references` has the positions of the items that each item refers to.
///
/// # Errors
///
/// If items refer to one another in a loop: the items of one loop, each before the one that it
/// refers to, starting with the first of them in the list.
///
/// If there are several loops, it is the one that is reached from the first item that is in a loop
/// or leads to one, by taking at each item the first reference that is in a loop or leads to one.
/// So the same references always give the same loop, but an item of another loop may be earlier in
/// the list.
pub(super) fn longest_chains(references: &[Vec<usize>]) -> Result<Vec<usize>, Vec<usize>> {
    let mut referrers = vec![Vec::new(); references.len()];
    for (item, to) in references.iter().enumerate() {
        for &to in to {
            referrers[to].push(item);
        }
    }
    // An item's chains are known once those of all that it refers to are.
    let mut unknown: Vec<usize> = references.iter().map(Vec::len).collect();
    let mut lengths = vec![1; references.len()];
    let mut known: Vec<usize> = (0..references.len())
        .filter(|&item| unknown[item] == 0)
        .collect();
    while let Some(item) = known.pop() {
        for &referrer in &referrers[item] {
            lengths[referrer] = lengths[referrer].max(lengths[item] + 1);
            unknown[referrer] -= 1;
            if unknown[referrer] == 0 {
                known.push(referrer);
            }
        }
    }
    match unknown.iter().position(|&unknown| unknown > 0) {
        Some(start) => Err(find_loop(references, &unknown, start)),
        None => Ok(lengths),
    }
}

/// The loop to which the references lead from `start`, going only through items with some
/// `unknown`. Each of those refers to another.
fn find_loop(references: &[Vec<usize>], unknown: &[usize], start: usize) -> Vec<usize> {
    let mut seen = vec![false; references.len()];
    let mut path = Vec::new();
    let mut item = start;
    while !replace(&mut seen[item], true) {
        path.push(item);
        let mut to = references[item].iter();
        let to = to.find(|&&to| unknown[to] > 0);
        item = *to.expect("an item waits only for one that waits");
    }
    // The path came back to `item`. What is before that leads to the loop and is not in it.
    let mut found: Vec<usize> = path.into_iter().skip_while(|&one| one != item).collect();
    let first = (0..found.len()).min_by_key(|&at| found[at]);
    found.rotate_left(first.unwrap_or(0));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_of_the_chains_from_an_item_counts() {
        let references = [vec![1, 2], vec![2, 2], vec![3], vec![], vec![0, 3]];
        assert_eq!(longest_chains(&references), Ok(vec![4, 3, 2, 1, 5]));
        assert_eq!(longest_chains(&[]), Ok(vec![]));
    }

    #[test]
    fn a_loop_is_given_from_its_first_item_without_what_leads_to_it() {
        // Item 0 leads to the loop of 3, 1 and 2, and item 4 is led to from it.
        let references = [vec![4, 3], vec![2], vec![4, 3], vec![1], vec![]];
        assert_eq!(longest_chains(&references), Err(vec![1, 2, 3]));
        assert_eq!(longest_chains(&[vec![0]]), Err(vec![0]));
        // Item 0 leads to the loop of 3 and 4, though that of 1 and 2 is earlier.
        let references = [vec![3], vec![2], vec![1], vec![4], vec![3]];
        assert_eq!(longest_chains(&references), Err(vec![3, 4]));
    }

    #[test]
    fn a_chain_may_be_a_million_long() {
        let count = 1_000_000;
        let mut references: Vec<Vec<usize>> = (1..count).map(|next| vec![next]).collect();
        references.push(Vec::new());
        assert_eq!(longest_chains(&references).unwrap()[0], count);
        references[count - 1].push(0);
        assert_eq!(longest_chains(&references).unwrap_err().len(), count);
    }
}

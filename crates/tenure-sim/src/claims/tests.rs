//! Tests of the settling of claims, against plain slow models of the same rules.

use tenure_core::random::{Purpose, Seed, Stream, random};

use super::*;

const SEED: Seed = Seed(5);
const CASES: Purpose = Purpose(0);
const LOTS: Purpose = Purpose(1);

/// The random numbers for making up a case.
fn draws(case: u64) -> Stream {
    Stream::new(SEED, case, 0, CASES)
}

/// `count` identifiers in a random order, all different and not consecutive.
fn identifiers(draws: &mut Stream, count: usize) -> Vec<u64> {
    let mut ids: Vec<u64> = (0..count as u64).map(|n| n * 7 + draws.below(7)).collect();
    shuffle(draws, &mut ids);
    ids
}

fn shuffle<T>(draws: &mut Stream, rows: &mut [T]) {
    for last in (1..rows.len()).rev() {
        rows.swap(last, draws.below(last as u64 + 1) as usize);
    }
}

fn wants(sought: &[i64]) -> Vec<Want> {
    (1..)
        .zip(sought)
        .map(|(id, &sought)| Want { id, sought })
        .collect()
}

/// Each claimant's share by the definition: claimants stand in a row by identifier, each as wide
/// as what it seeks, and there is a unit at every `total / amount` along it, from a random start.
fn slow_share(amount: i64, wants: &[Want], start: u64) -> Vec<i64> {
    let total: i64 = wants.iter().map(|want| want.sought).sum();
    if amount >= total {
        return wants.iter().map(|want| want.sought).collect();
    }
    let start = (u128::from(start) * total as u128) >> 64;
    let units_before = |width: i64| (start + amount as u128 * width as u128) / total as u128;
    wants
        .iter()
        .map(|want| {
            let before: i64 = wants
                .iter()
                .filter(|other| other.id < want.id)
                .map(|other| other.sought)
                .sum();
            (units_before(before + want.sought) - units_before(before)) as i64
        })
        .collect()
}

#[test]
fn shares_match_the_model_and_give_out_exactly_what_there_is() {
    for case in 0..3000 {
        let mut draws = draws(case);
        let count = draws.below(12) as usize;
        // Amounts up to a few units, where rounding matters most, or up to very many.
        let size = [4, 1000, 1 << 58][draws.below(3) as usize];
        let mut wants: Vec<Want> = identifiers(&mut draws, count)
            .into_iter()
            .map(|id| Want {
                id,
                sought: draws.below(size) as i64,
            })
            .collect();
        let total: i64 = wants.iter().map(|want| want.sought).sum();
        let amount = draws.below(total as u64 * 5 / 4 + 2) as i64;
        let start = draws.next_u64();
        let shares = share(amount, &wants, start);
        assert_eq!(shares, slow_share(amount, &wants, start), "case {case}");
        assert_eq!(shares.iter().sum::<i64>(), amount.min(total));
        for (want, &share) in wants.iter().zip(&shares) {
            assert!((0..=want.sought).contains(&share), "case {case}");
            if amount < total {
                // Within a unit of the exact share, on either side.
                let exact = i128::from(amount) * i128::from(want.sought);
                let error = i128::from(share) * i128::from(total) - exact;
                assert!(error.abs() < i128::from(total), "case {case}");
            }
        }

        let by_id = |wants: &[Want], shares: &[i64]| {
            let mut pairs: Vec<(u64, i64)> = wants
                .iter()
                .zip(shares)
                .map(|(want, &share)| (want.id, share))
                .collect();
            pairs.sort_unstable();
            pairs
        };
        let expected = by_id(&wants, &shares);
        shuffle(&mut draws, &mut wants);
        let shuffled = share(amount, &wants, start);
        assert_eq!(by_id(&wants, &shuffled), expected, "case {case}");
    }
}

/// The claimants seek 16 in all, so there are 16 remainders to start from, and these starts give
/// each of them once.
#[test]
fn over_all_starts_everyone_averages_their_exact_share() {
    let wants = wants(&[1, 3, 1, 2, 4, 1, 3, 1]);
    for amount in 0..=16 {
        let mut received = vec![0; wants.len()];
        for remainder in 0..16_u64 {
            for (sum, given) in received
                .iter_mut()
                .zip(share(amount, &wants, remainder << 60))
            {
                *sum += given;
            }
        }
        let exact: Vec<i64> = wants.iter().map(|want| amount * want.sought).collect();
        assert_eq!(received, exact, "{amount} to share");
    }
}

#[test]
fn the_largest_values_are_shared_exactly() {
    let shares = share(i64::MAX - 1, &wants(&[i64::MAX]), u64::MAX);
    assert_eq!(shares, [i64::MAX - 1]);
}

#[test]
#[should_panic(expected = "the sum of what is sought fits in 64 bits")]
fn seeking_more_than_fits_is_a_mistake() {
    let _ = share(1, &wants(&[i64::MAX, 1]), 0);
}

#[test]
fn claims_on_nothing_and_for_nothing_are_ordinary() {
    assert_eq!(share(10, &[], 3), [0_i64; 0]);
    assert_eq!(share(0, &wants(&[2, 1]), 3), [0, 0]);
    assert_eq!(share(0, &wants(&[0, 0]), 3), [0, 0]);
    assert_eq!(share(2, &wants(&[0, 5, 0]), u64::MAX), [0, 2, 0]);
    assert_eq!(share(9, &wants(&[0, 5, 0]), u64::MAX), [0, 5, 0]);
}

#[test]
#[should_panic(expected = "the amount to share is negative")]
fn a_negative_amount_is_a_mistake() {
    let _ = share(-1, &wants(&[1]), 0);
}

#[test]
#[should_panic(expected = "seeks a negative amount")]
fn seeking_a_negative_amount_is_a_mistake() {
    let _ = share(1, &wants(&[3, -1]), 0);
}

#[test]
#[should_panic(expected = "a claimant is given twice")]
fn two_wants_of_one_claimant_are_a_mistake() {
    let want = Want { id: 4, sought: 1 };
    let _ = share(1, &[want, Want { id: 5, sought: 1 }, want], 0);
}

/// A claimant with its choices, in order.
type Listed = (Claimant, Vec<Choice>);

fn assign_lists(openings: &[u32], lists: &[Listed]) -> Vec<Option<u32>> {
    let claimants: Vec<Claimant> = lists.iter().map(|&(claimant, _)| claimant).collect();
    assign(openings, &claimants, |claimant, n| {
        lists[claimant].1.get(n).copied()
    })
}

/// The same rule in rounds: everyone stands at their current choice, each place sends away all but
/// the best of those who stand at it, and those sent away move to their next choice.
fn slow_assign(openings: &[u32], lists: &[Listed]) -> Vec<Option<u32>> {
    let mut at = vec![0; lists.len()];
    loop {
        let mut sent_away = Vec::new();
        for (place, &open) in (0..).zip(openings) {
            let mut standing: Vec<_> = lists
                .iter()
                .enumerate()
                .filter_map(|(index, (claimant, choices))| {
                    let choice = choices.get(at[index])?;
                    let key = (choice.rank, claimant.lot, claimant.id, index);
                    (choice.place == place).then_some(key)
                })
                .collect();
            standing.sort_unstable();
            sent_away.extend(standing.iter().skip(open as usize).map(|key| key.3));
        }
        if sent_away.is_empty() {
            break;
        }
        for index in sent_away {
            at[index] += 1;
        }
    }
    lists
        .iter()
        .zip(at)
        .map(|((_, choices), at)| choices.get(at).map(|choice| choice.place))
        .collect()
}

#[test]
fn places_match_the_model_and_go_to_the_best_claims() {
    for case in 0..3000 {
        let mut draws = draws(case);
        let openings: Vec<u32> = (0..1 + draws.below(6))
            .map(|_| draws.below(4) as u32)
            .collect();
        let count = draws.below(16) as usize;
        let mut lists: Vec<Listed> = identifiers(&mut draws, count)
            .into_iter()
            .map(|id| {
                // Few enough lots that some are equal.
                let lot = draws.below(8);
                let mut choices: Vec<Choice> = (0..openings.len() as u32)
                    .map(|place| Choice {
                        place,
                        rank: draws.below(3) as u32,
                    })
                    .collect();
                shuffle(&mut draws, &mut choices);
                choices.truncate(draws.below(openings.len() as u64 + 1) as usize);
                (Claimant { id, lot }, choices)
            })
            .collect();
        let places = assign_lists(&openings, &lists);
        assert_eq!(places, slow_assign(&openings, &lists), "case {case}");

        // No place has more than it can take, and one that a claimant would rather have had is
        // filled by better claims.
        for (place, &open) in (0..).zip(&openings) {
            let mut holders = Vec::new();
            let mut refused = Vec::new();
            for ((claimant, choices), &got) in lists.iter().zip(&places) {
                for choice in choices {
                    if choice.place == place {
                        let key = (choice.rank, claimant.lot, claimant.id);
                        if got == Some(place) {
                            holders.push(key);
                        } else {
                            refused.push(key);
                        }
                    }
                    if got == Some(choice.place) {
                        break;
                    }
                }
            }
            assert!(holders.len() <= open as usize, "case {case}");
            if let Some(best) = refused.iter().min() {
                assert_eq!(holders.len(), open as usize, "case {case}");
                assert!(holders.iter().all(|holder| holder < best), "case {case}");
            }
        }

        let by_id = |lists: &[Listed], places: &[Option<u32>]| {
            let mut pairs: Vec<(u64, Option<u32>)> = lists
                .iter()
                .zip(places)
                .map(|((claimant, _), &place)| (claimant.id, place))
                .collect();
            pairs.sort_unstable();
            pairs
        };
        let expected = by_id(&lists, &places);
        shuffle(&mut draws, &mut lists);
        let shuffled = assign_lists(&openings, &lists);
        assert_eq!(by_id(&lists, &shuffled), expected, "case {case}");
    }
}

/// Kin have first refusal of one home, and stand as everyone else does for the other.
#[test]
fn a_rank_counts_only_for_the_place_it_is_given_for() {
    let choice = |place, rank| Choice { place, rank };
    let claimant = |id, lot| Claimant { id, lot };
    let lists = vec![
        // The best lot, which wins home 0 until the kin of its seller asks for it.
        (claimant(1, 10), vec![choice(0, 1), choice(1, 1)]),
        // Holds home 1 until the first is put out of home 0 and asks for it.
        (claimant(2, 20), vec![choice(1, 1), choice(2, 1)]),
        // The kin, who would rather have home 1, but whose lot is worse than its holder's.
        (claimant(3, 30), vec![choice(1, 1), choice(0, 0)]),
        // Loses both that it asks for, and has no more choices.
        (claimant(4, 40), vec![choice(0, 1), choice(1, 1)]),
    ];
    assert_eq!(
        assign_lists(&[1, 1, 1], &lists),
        [Some(1), Some(2), Some(0), None]
    );
}

#[test]
fn over_many_days_no_claimant_is_favoured() {
    const DAYS: u32 = 3000;
    let mut wins = [0_i32; 20];
    for day in 0..DAYS {
        let claimants: Vec<Claimant> = (1..=20)
            .map(|id| Claimant {
                id,
                lot: random(SEED, id, day, LOTS, 900),
            })
            .collect();
        let places = assign(&[5], &claimants, |_, n| {
            (n == 0).then_some(Choice { place: 0, rank: 0 })
        });
        for (wins, place) in wins.iter_mut().zip(places) {
            *wins += i32::from(place.is_some());
        }
    }
    assert_eq!(wins.iter().sum::<i32>(), 5 * 3000);
    for (index, wins) in wins.iter().enumerate() {
        // The deviation is 24, so this is five of them.
        assert!((wins - 750).abs() < 120, "claimant {index}: {wins}");
    }
}

#[test]
fn places_without_openings_and_claimants_without_choices_are_ordinary() {
    let claimants = [Claimant { id: 1, lot: 1 }, Claimant { id: 2, lot: 2 }];
    let only_first = |claimant: usize, n: usize| {
        (claimant == 0 && n < 2).then_some(Choice {
            place: n as u32,
            rank: 0,
        })
    };
    assert_eq!(assign(&[0, 3], &claimants, only_first), [Some(1), None]);
    assert_eq!(assign(&[0, 0], &claimants, only_first), [None, None]);
    assert_eq!(assign(&[], &claimants, |_, _| None), [None, None]);
    assert!(assign(&[1], &[], |_, _| None).is_empty());
}

/// Each claimant asks for the one place twice. The first of them has the better lot, but the
/// second stands better the second time it asks.
#[test]
fn a_place_can_be_twice_on_a_list() {
    let claimants = [Claimant { id: 1, lot: 1 }, Claimant { id: 2, lot: 2 }];
    let ranks = [[1, 1], [1, 0]];
    let choice = |claimant: usize, n: usize| {
        let rank = *ranks[claimant].get(n)?;
        Some(Choice { place: 0, rank })
    };
    assert_eq!(assign(&[1], &claimants, choice), [None, Some(0)]);
    assert_eq!(assign(&[2], &claimants, choice), [Some(0), Some(0)]);
}

#[test]
#[should_panic(expected = "a claimant is given twice")]
fn the_same_claimant_twice_is_a_mistake() {
    let claimant = Claimant { id: 1, lot: 1 };
    let _ = assign(&[2], &[claimant, claimant], |_, _| None);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn a_place_that_does_not_exist_is_a_mistake() {
    let claimants = [Claimant { id: 1, lot: 1 }];
    let _ = assign(&[1], &claimants, |_, _| Some(Choice { place: 1, rank: 0 }));
}

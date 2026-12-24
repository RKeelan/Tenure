use super::*;

/// A household with `members`, children born at these factors, and as many dependants of the
/// first kind as `number`.
fn household(members: u64, children: &[u32], number: u64) -> Makeup {
    let want = Want {
        kind: 0,
        number,
        more: Some(2),
    };
    Makeup {
        members,
        children: children.to_vec(),
        wants: vec![want],
        ..Makeup::default()
    }
}

/// A town whose first kind of dependant has the share `range` of its people.
fn town(households: Vec<Makeup>, range: u64, held: u64) -> Headcount {
    Headcount {
        households,
        kinds: vec![Some(0), None],
        shares: vec![Share { range, held }],
        others: 0,
    }
}

/// The children and the dependants of a household at a factor on births of 1.
fn there(household: &Makeup) -> (Vec<usize>, Vec<u64>) {
    let present = household.present(1000);
    assert!(present.spouse);
    (present.children, present.dependants)
}

#[test]
fn a_home_without_room_leaves_out_dependants_and_then_the_eldest() {
    let mut household = household(2, &[900, 1500, 100, 1000], 2);
    household.wants.push(Want {
        kind: 1,
        ..household.wants[0]
    });
    assert_eq!(there(&household), (vec![0, 2, 3], vec![2, 2]));
    let mut with = |home| {
        household.home = Some(home);
        there(&household)
    };
    assert_eq!(with(9), (vec![0, 2, 3], vec![2, 2]));
    assert_eq!(with(8), (vec![0, 2, 3], vec![2, 1]));
    assert_eq!(with(6), (vec![0, 2, 3], vec![1, 0]));
    assert_eq!(with(4), (vec![2, 3], vec![0, 0]));
    // Nobody else is left out, however small the home is.
    assert_eq!(with(1), (vec![], vec![0, 0]));
}

#[test]
fn a_size_adds_children_and_then_dependants() {
    let mut household = household(2, &[1900, 1500, 100, 1200], 1);
    household.home = Some(3);
    let mut with = |size| {
        household.size = Some(size);
        there(&household)
    };
    assert_eq!(with(3), (vec![2], vec![0]));
    assert_eq!(with(4), (vec![2], vec![1]));
    // Those come first whom the least greater factors would give.
    assert_eq!(with(5), (vec![2, 3], vec![1]));
    assert_eq!(with(7), (vec![0, 1, 2, 3], vec![1]));
    assert_eq!(with(9), (vec![0, 1, 2, 3], vec![3]));
    assert_eq!(with(20), (vec![0, 1, 2, 3], vec![3]));

    let mut fit = |size, drawn_spouse| {
        let mut fit = Fit::default();
        household.size = Some(size);
        household.drawn_spouse = drawn_spouse;
        household.add_to(&mut fit, &household.present(1000), 1000);
        (fit.cut, fit.overfull, fit.short, fit.crowded)
    };
    assert_eq!(fit(4, true), (0, 0, 0, 1));
    assert_eq!(fit(3, true), (1, 0, 0, 0));
    assert_eq!(fit(20, true), (0, 0, 1, 1));
    // Only a spouse who is drawn makes way.
    assert_eq!(fit(1, true), (1, 0, 0, 0));
    assert_eq!(fit(1, false), (1, 1, 0, 0));
}

#[test]
fn dependants_are_no_more_than_the_share_of_their_status() {
    let households = || {
        let mut households: Vec<_> = (0..100).map(|_| household(8, &[1200], 5)).collect();
        // A kind that no share limits.
        households[0].wants.push(Want {
            kind: 1,
            number: 10,
            more: None,
        });
        households
    };
    // A fifth of everyone, and so a quarter of the 810 others.
    let count = |town: &Headcount, births| town.count(births).people;
    let mut town = town(households(), 400, 0);
    assert!((1010..=1013).contains(&count(&town, 1199)));
    assert!((1135..=1138).contains(&count(&town, 1200)));
    // Those who hold the status already count towards it, and so do the people who are not in the
    // households.
    town.shares[0].held = 50;
    assert!((948..=950).contains(&count(&town, 1199)));
    town.others = 50;
    assert!((960..=963).contains(&count(&town, 1199)));
    // A household whose size the document gives keeps its dependants, and the others go short.
    town.households[1].size = Some(13);
    let settled = town.settle(None, |at, _| at as u64);
    assert_eq!(settled.present[1].dependants, [5]);
    assert!(settled.present[2].dependants[0] < 3);
    assert_eq!(settled.present[0].dependants[1], 10);
    town.shares[0].range = 2000;
    assert_eq!(count(&town, 1000), 8 * 99 + 10 + 5 * 99);
}

#[test]
fn everyone_goes_short_in_proportion_and_the_odd_ones_go_by_turn() {
    let claim = |kind, number, turn| Claim { kind, number, turn };
    let mut claims = vec![claim(0, 12, 0), claim(0, 12, 0)];
    claims.extend((0..10).map(|at| claim(1, 1, 9 - at)));
    assert_eq!(share_out(34, &claims), [&[12; 2][..], &[1; 10]].concat());
    let half = share_out(17, &claims);
    assert_eq!(half[..2], [6, 6]);
    // The five with the earliest turns are the last five.
    assert_eq!(half[2..], [0, 0, 0, 0, 0, 1, 1, 1, 1, 1]);
    assert_eq!(share_out(0, &claims), [0; 12]);
    assert!(share_out(5, &[]).is_empty());
}

#[test]
fn the_factor_is_the_nearest_that_brings_the_mean_to_the_range() {
    // A child more for each 10 thousandths, in 200 households of 2.
    let households = (0..200).map(|at| household(2, &[5 + at * 10], 0));
    let town = town(households.collect(), 400, 0);
    let births = |least, most| town.births(Some((least, most)));
    assert_eq!(town.births(None), 1000);
    // At a factor of 1, 100 of the households have a child.
    assert_eq!(births(2, 3), 1000);
    assert_eq!(births(3, 3), 1995);
    assert_eq!(births(4, 4), 2000);
    assert_eq!(births(1, 2), 500);
    let mut town = town;
    town.households.truncate(80);
    town.households
        .extend((0..20).map(|_| household(0, &[], 0)));
    // Up to 200 people of the 100 households, of whom 160 are no children.
    assert_eq!(town.births(Some((1, 2))), 500);
    let settled = town.settle(Some((1, 2)), |_, _| 0);
    assert_eq!(settled.size.mean, 2100);
    // An empty town has no mean.
    town.households.clear();
    let settled = town.settle(Some((4, 5)), |_, _| 0);
    assert_eq!((settled.size.births, settled.size.mean), (1000, 0));
}

use tenure_core::layers::actors::Sex;
use tenure_core::random::Seed;
use tenure_core::ruleset::mechanisms::{Declarations, Declared};
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::{Access, MAX_DIMENSIONS};
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::digest::Digest;
use crate::populate::tests::{Filled, Town, class_of, id};
use crate::populate::{MOST_POSITIONS, Populated};

/// The name of what is at a position in the ruleset's list.
fn name_at<T: Declared>(declared: &Declarations<T>, position: usize) -> String {
    declared.iter().nth(position).unwrap().id().to_string()
}

/// Changes the declarations of a ruleset one by one.
fn change<T: Declared + Clone>(declared: &mut Declarations<T>, change: impl Fn(&mut T)) {
    let mut changed: Vec<T> = declared.iter().cloned().collect();
    changed.iter_mut().for_each(change);
    *declared = Declarations::new(changed).unwrap();
}

/// Adds copies of the first declaration, each with a name of its own, until there are `count`.
fn pad<T: Declared + Clone>(
    declared: &mut Declarations<T>,
    count: usize,
    rename: impl Fn(&mut T, Id),
) {
    let mut padded: Vec<T> = declared.iter().cloned().collect();
    for at in padded.len()..count {
        let mut copy = padded[0].clone();
        rename(&mut copy, id(&format!("another-{at}")));
        padded.push(copy);
    }
    *declared = Declarations::new(padded).unwrap();
}

/// Limits an occupation to a labour group.
fn only_for(town: &mut Town, occupation: &str, group: &str) {
    let occupations = &mut town.ruleset.mechanisms.work.occupations;
    change(occupations, |own| {
        if own.id == id(occupation) {
            own.groups = vec![id(group)];
        }
    });
}

/// The people of a household, each with the name of their occupation if they have one.
fn people(
    town: &Town,
    populated: &Populated,
    household: Handle<Household>,
) -> Vec<(PersonRow, Option<String>)> {
    let members = populated.population.members(household);
    let occupations = &town.ruleset.mechanisms.work.occupations;
    let occupation = |row: &PersonRow| Some(name_at(occupations, row.occupation?.get()));
    let people = members.map(|(_, row)| {
        let occupation = occupation(&row);
        (row, occupation)
    });
    people.collect()
}

/// The household that runs an establishment of the document, if one does.
fn operator(filled: &Filled, establishment: &str) -> Option<Handle<Household>> {
    let features = &filled.layers.establishments;
    let rows = filled.populated.establishments.establishments().table();
    let mut rows = rows.iter().filter_map(|row| rows.get(row));
    let row = rows.find(|row| *features.id(row.feature.unwrap()).unwrap() == id(establishment));
    match row.unwrap().operator {
        Some(Holder::Household(household)) => Some(household),
        Some(Holder::Actor(_)) => panic!("an actor runs {establishment}"),
        None => None,
    }
}

/// The name in the document of a household's home.
fn home(filled: &Filled, household: Handle<Household>) -> String {
    let population = &filled.populated.population;
    let row = population.households().table().get(household).unwrap();
    let home = population.dwellings().table().get(row.home.unwrap());
    let feature = home.unwrap().feature;
    filled.layers.dwellings.id(feature).unwrap().to_string()
}

/// The positions that nobody fills at an establishment, by post.
fn openings(filled: &Filled, establishment: &str) -> Vec<(u8, u32)> {
    let features = &filled.layers.establishments;
    let rows = filled.populated.establishments.establishments().table();
    let openings = filled.populated.openings.iter().filter(|opening| {
        let feature = rows.get(opening.establishment).unwrap().feature.unwrap();
        *features.id(feature).unwrap() == id(establishment)
    });
    openings
        .map(|opening| (opening.post, opening.positions))
        .collect()
}

/// Checks every job of a town against its post and the person who has it, and that the openings are
/// the positions without one. Gives the number of jobs, and of those that are filled by hire.
fn check_jobs(town: &Town, filled: &Filled) -> [usize; 2] {
    let Populated {
        population,
        establishments,
        jobs,
        ..
    } = &filled.populated;
    let mechanisms = &town.ruleset.mechanisms;
    let work = &mechanisms.work;
    let table = establishments.establishments();
    let rows: Vec<_> = table.index().iter().map(|(_, row)| row).collect();
    let operator = |establishment| table.table().get(establishment).unwrap().operator;
    let mut counts = [0; 2];
    let mut open = Vec::new();
    for &establishment in &rows {
        let kind = table.table().get(establishment).unwrap().kind;
        let kind = work.establishments.iter().nth(kind.into()).unwrap();
        let mut filled = vec![0; kind.posts.len()];
        for job in jobs.at(establishment) {
            assert_eq!(jobs.workplace(job.person), Some(establishment));
            let occupation = &kind.posts[usize::from(job.post)].occupation;
            let person = population.person(job.person).unwrap();
            let own = name_at(&work.occupations, person.occupation.unwrap().get());
            assert_eq!(own, occupation.as_str());
            let household = population.address(job.person).unwrap().household;
            let runs = |row: &Handle<_>| operator(*row) == Some(Holder::Household(household));
            counts[0] += 1;
            filled[usize::from(job.post)] += 1;
            let Some(term) = job.term else {
                assert!(runs(&establishment));
                continue;
            };
            // One who is hired heads a household that lives by the trade and runs nothing, and
            // does not live with the employer.
            counts[1] += 1;
            assert!(operator(establishment).is_some() && !rows.iter().any(runs));
            assert_eq!(person.relation, Relation::Head);
            let standing = population.households().table().get(household).unwrap();
            let mut tests = class_of(town, Some(standing.standing)).tests.iter();
            assert!(tests.any(|test| test.occupations.contains(occupation)));
            let term = term.get() - mechanisms.society.bonds.len();
            let term = work.terms_of_hire.iter().nth(term).unwrap();
            assert_eq!(term.occupation, *occupation);
            assert_ne!(term.keep, Some(Keep::Resident));
            assert_eq!(term.status, None);
        }
        for (post, filled) in (0_u8..).zip(filled) {
            let positions = positions(&kind.posts[usize::from(post)]) - filled;
            if positions > 0 {
                open.push(Opening {
                    establishment,
                    post,
                    positions,
                });
            }
        }
    }
    assert_eq!(open, filled.populated.openings);
    assert_eq!(jobs.len(), counts[0]);
    counts
}

/// What a town starts with: its establishments and those that actors run, the jobs and those that
/// are filled by hire, the positions that nobody fills by occupation, the ordinary heads without an
/// occupation, and the heads who follow each occupation that has a share, by class.
type Expected = (
    [usize; 2],
    [usize; 2],
    &'static [(&'static str, u32)],
    usize,
    [(&'static str, &'static [u64]); 3],
);

fn expected(town: &str) -> Expected {
    match town {
        "high-medieval-france" => (
            [30, 5],
            [29, 4],
            &[("servant", 1)],
            28,
            [
                ("notables", &[3, 3, 2, 1, 1, 0, 0]),
                (
                    "artisans",
                    &[
                        3, 2, 2, 2, 1, 2, 1, 1, 1, 2, 1, 1, 1, 1, 2, 1, 1, 1, 2, 1, 0, 1, 0, 0, 0,
                        0, 1, 0, 1, 0, 1, 1, 0, 0, 1,
                    ],
                ),
                ("labourers", &[10, 8, 3, 2, 1, 1]),
            ],
        ),
        "high-medieval-france-large" => (
            [125, 7],
            [124, 6],
            &[("servant", 1)],
            196,
            [
                ("notables", &[21, 21, 16, 10, 6, 4, 4]),
                (
                    "artisans",
                    &[
                        29, 22, 18, 14, 11, 13, 12, 4, 4, 16, 12, 10, 9, 8, 8, 6, 6, 3, 3, 4, 3, 3,
                        2, 2, 2, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2,
                    ],
                ),
                ("labourers", &[70, 56, 18, 17, 7, 7]),
            ],
        ),
        "imperial-rome" => (
            [19, 0],
            [32, 9],
            &[("baker", 1), ("clerk", 2)],
            68,
            [
                ("rich-traders", &[1, 1, 0, 0]),
                (
                    "shopkeepers",
                    &[3, 4, 1, 2, 0, 1, 1, 1, 1, 0, 1, 1, 0, 1, 0],
                ),
                ("labourers", &[2, 9, 1, 1, 0, 0, 0, 0]),
            ],
        ),
        "imperial-rome-large" => (
            [368, 0],
            [620, 194],
            &[],
            742,
            [
                ("rich-traders", &[30, 12, 8, 8]),
                (
                    "shopkeepers",
                    &[203, 106, 57, 49, 33, 33, 32, 32, 24, 17, 21, 9, 8, 8, 8],
                ),
                ("labourers", &[272, 186, 91, 61, 30, 24, 18, 18]),
            ],
        ),
        town => panic!("say here what `{town}` starts with"),
    }
}

#[test]
fn a_reference_town_starts_with_its_establishments_run_and_staffed_and_its_heads_at_work() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let Filled { layers, populated } = &filled;
        let work = &town.ruleset.mechanisms.work;
        let (establishments, jobs, open, idle, heads) = expected(checked_in.name);

        // Every establishment of the document has its row, and somebody runs it.
        let table = populated.establishments.establishments();
        let rows = table.index().iter();
        let rows: Vec<_> = rows
            .map(|(_, row)| table.table().get(row).unwrap())
            .collect();
        let mut features = layers.establishments.index().iter();
        for row in &rows {
            let (_, feature) = features.next().unwrap();
            assert_eq!(row.feature, Some(feature));
            let (_, given) = layers.establishments.get(feature).unwrap();
            assert_eq!(
                name_at(&work.establishments, row.kind.into()),
                given.kind.as_str()
            );
            assert_eq!(row.premises, given.premises);
        }
        assert!(features.next().is_none());
        let by_actors = rows.iter().map(|row| row.operator.unwrap());
        let by_actors = by_actors.filter(|operator| matches!(operator, Holder::Actor(_)));
        assert_eq!([rows.len(), by_actors.count()], establishments);

        // The head of a household that runs one follows its trade, unless it is closed to them.
        let rules = Rules::read(&town.ruleset);
        for row in &rows {
            let Some(Holder::Household(household)) = row.operator else {
                continue;
            };
            let kind = work.establishments.iter().nth(row.kind.into()).unwrap();
            let (trade, occupation) = rules.occupation(&kind.posts[0].occupation).unwrap();
            let (_, head) = populated.population.members(household).next().unwrap();
            assert!(head.occupation == Some(trade) || !rules.may_follow(&head, occupation));
        }

        assert_eq!(check_jobs(&town, &filled), jobs, "{}", checked_in.name);
        let mut left: BTreeMap<_, u32> = BTreeMap::new();
        for opening in &populated.openings {
            let row = table.table().get(opening.establishment).unwrap();
            let kind = work.establishments.iter().nth(row.kind.into()).unwrap();
            let occupation = kind.posts[usize::from(opening.post)].occupation.as_str();
            *left.entry(occupation).or_default() += opening.positions;
        }
        assert_eq!(
            left.into_iter().collect::<Vec<_>>(),
            open,
            "{}",
            checked_in.name
        );

        let mut without = 0;
        for household in populated.population.households().table().iter() {
            let row = populated.population.households().table().get(household);
            let (_, head) = populated.population.members(household).next().unwrap();
            let ordinary = matches!(row.unwrap().standing, Standing::Ordinary { .. });
            without += usize::from(ordinary && head.occupation.is_none());
        }
        assert_eq!(without, idle, "{}", checked_in.name);

        let mut counts = populated.occupations.as_slice();
        for (class, expected) in heads {
            let (own, others) = counts.split_at(expected.len());
            assert!(own.iter().all(|count| count.class == id(class)));
            let own: Vec<_> = own.iter().map(|count| count.heads).collect();
            assert_eq!(own, expected, "{}, {class}", checked_in.name);
            counts = others;
        }
        assert!(counts.is_empty());
    }
}

#[test]
fn the_people_of_a_town_have_the_occupations_of_their_place_in_it() {
    let town = Town::named("high-medieval-france");
    let filled = town.fill(1).unwrap().populated;
    let mechanisms = &town.ruleset.mechanisms;
    assert!(mechanisms.society.bonds.is_empty());
    let mut hired = BTreeMap::new();
    let mut institutions = BTreeMap::new();
    let table = filled.population.households().table();
    for household in table.iter() {
        let standing = table.get(household).unwrap().standing;
        for (person, occupation) in people(&town, &filled, household) {
            match standing {
                Standing::Institution { kind } => {
                    let kind = name_at(&mechanisms.work.institutional_households, kind.into());
                    *institutions.entry((kind, occupation)).or_default() += 1;
                    assert_eq!(person.kept_by, None);
                }
                Standing::Ordinary { .. } if person.relation == Relation::Dependant => {
                    let term = person.kept_by.unwrap().get();
                    let term = name_at(&mechanisms.work.terms_of_hire, term);
                    *hired.entry((term, occupation.unwrap())).or_default() += 1;
                }
                // Each of the town's posts that a household fills has its head.
                Standing::Ordinary { .. } => {
                    assert!(person.relation == Relation::Head || occupation.is_none());
                    assert_eq!(person.kept_by, None);
                }
            }
        }
    }
    let hired: Vec<_> = hired.into_iter().collect();
    let pair = |term: &str, occupation: &str| (term.to_owned(), occupation.to_owned());
    let expected = [
        (pair("ploughman-by-year", "ploughman"), 10),
        (pair("resident-service", "servant"), 42),
    ];
    assert_eq!(hired, expected);
    // The prior, whom the document makes a priest, has his turn. The sick have no work.
    let in_house = |kind: &str, occupation: Option<&str>| {
        let key = (kind.to_owned(), occupation.map(str::to_owned));
        institutions.get(&key).copied().unwrap_or(0)
    };
    let priory = ["priest", "religious-servant", "scribe"];
    let priory = priory.map(|occupation| in_house("priory-household", Some(occupation)));
    assert_eq!(priory, [3, 3, 2]);
    assert_eq!(in_house("hospital-household", None), 12);
    assert_eq!(institutions.values().sum::<i32>(), 20);

    // A slave is kept by the one bond, whether in a household or by the town, and has no
    // occupation in a household but by a post.
    let town = Town::named("imperial-rome");
    let filled = town.fill(1).unwrap();
    let table = filled.populated.population.households().table();
    for household in table.iter() {
        let standing = table.get(household).unwrap().standing;
        let people = people(&town, &filled.populated, household);
        for (person, _) in &people {
            let kept = person.kept_by.map(Position::get);
            assert_eq!(kept, (person.statuses[0] == 5).then_some(0));
        }
        if matches!(standing, Standing::Institution { .. }) {
            let mut followed: Vec<_> = people
                .into_iter()
                .map(|(_, occupation)| occupation.unwrap())
                .collect();
            followed.sort_unstable();
            assert_eq!(followed, ["builder", "clerk", "labourer", "water-worker"]);
        }
    }
}

/// What keeps each person of the first magistrate's household and of the town's slaves who is a
/// slave, by relation, in a town where a bond with the same status comes before slavery.
fn bonds_of_slaves(town: &mut Town) -> Vec<(Relation, Option<usize>)> {
    let bonds = &mut town.ruleset.mechanisms.society.bonds;
    let mut both: Vec<_> = bonds.iter().cloned().collect();
    both.insert(0, both[0].clone());
    both[0].id = id("captivity");
    *bonds = Declarations::new(both).unwrap();
    let filled = town.fill(1).unwrap().populated;
    let mut kept = Vec::new();
    for household in filled.population.households().table().iter() {
        let people = people(town, &filled, household);
        let is_decurion = people[0].0.statuses[1] == 3;
        let slaves = people.iter().filter(|(row, _)| row.statuses[0] == 5);
        if is_decurion || people[0].0.statuses[0] == 5 {
            kept.extend(slaves.map(|(row, _)| (row.relation, row.kept_by.map(Position::get))));
        }
    }
    kept.sort_unstable_by_key(|&(relation, bond)| (relation as u8, bond));
    kept.dedup();
    kept
}

#[test]
fn a_bond_is_that_by_which_the_household_keeps_people() {
    use Relation::{Child, Dependant, Head, Spouse};
    let wife = r#""relation":"spouse","sex":"female","statuses":[{"dimension":"legal-status","status":"citizen"}"#;
    let mut town = Town::named("imperial-rome");
    let slavery = bonds_of_slaves(&mut town);
    assert_eq!(slavery, [(Head, Some(1)), (Dependant, Some(1))]);

    // A household is the master of neither the head's wife nor their son, who are slaves here.
    let mut town = Town::named("imperial-rome");
    let slave = wife.replace("citizen", "slave");
    town.replace("persons", wife, &slave);
    let son = r#"{"id":"a-son","status":"canon","household":"first-magistrate-household","relation":"child","sex":"male","statuses":[{"dimension":"legal-status","status":"slave"}]}"#;
    let first = r#"{"id":"first-magistrate""#;
    town.replace("persons", first, &format!("{son}\n{first}"));
    let kept = [
        (Head, Some(1)),
        (Spouse, None),
        (Child, None),
        (Dependant, Some(1)),
    ];
    assert_eq!(bonds_of_slaves(&mut town), kept);

    // Where neither the class nor the kind names a bond, the ruleset's first is the one.
    let mut town = Town::named("imperial-rome");
    let mechanisms = &mut town.ruleset.mechanisms;
    change(&mut mechanisms.society.classes, |class| {
        class.dependants.clear()
    });
    change(&mut mechanisms.work.institutional_households, |kind| {
        kind.admission.clear();
    });
    let captivity = [(Head, Some(0)), (Dependant, Some(0))];
    assert_eq!(bonds_of_slaves(&mut town), captivity);
}

/// The small Roman town with shopkeepers in the first two of the dwellings above a tavern.
fn town_with_two_shopkeepers() -> Town {
    let mut town = Town::named("imperial-rome");
    let home = |class: &str| {
        format!(
            r#""dwelling":"south-west-3-building-dwelling-2","tenure":"dwelling-lease","held_of":"south-west-3-holding","owner_kind":"owner-occupied","class":"{class}""#
        )
    };
    town.replace("holdings", &home("smallholders"), &home("shopkeepers"));
    town
}

#[test]
fn the_households_of_a_building_share_its_establishments() {
    let mut town = town_with_two_shopkeepers();
    let first = |rest: &str| format!(r#"{{"id":"south-west-3-establishment-{rest}"#);
    let shop = |number: u32| {
        let rest = r#""status":"canon","kind":"tavern","structure":"south-west-3-building""#;
        let open = r#""tenure":"dwelling-lease","owner_kind":"owner-occupied""#;
        first(&format!(r#"{number}",{rest},{open}}}"#))
    };
    town.replace(
        "establishments",
        &shop(1),
        &format!("{}\n{}\n{}", shop(1), shop(2), shop(3)),
    );
    let filled = town.fill(1).unwrap();
    // Seven households of smallholders and labourers live there too, and no innkeeper is of either
    // class.
    let homes = [1, 2, 3].map(|number| {
        let establishment = format!("south-west-3-establishment-{number}");
        home(&filled, operator(&filled, &establishment).unwrap())
    });
    let dwelling = |number| format!("south-west-3-building-dwelling-{number}");
    assert_eq!(homes, [dwelling(1), dwelling(2), dwelling(1)]);
}

#[test]
fn a_household_whose_head_has_another_trade_is_the_last_to_run_an_establishment() {
    let mut town = town_with_two_shopkeepers();
    let tavern = "south-west-3-establishment-1";
    let dwelling = |number| format!("south-west-3-building-dwelling-{number}");
    // Makes the household of a dwelling one of the document, whose head has an occupation.
    let settle = |town: &mut Town, number: u32, occupation: &str| {
        let (dwelling, name) = (dwelling(number), format!("a-household-{number}"));
        let held = |by: &str| {
            let lease = r#""tenure":"dwelling-lease","held_of":"south-west-3-holding""#;
            format!(r#""dwelling":"{dwelling}",{lease},{by}"#)
        };
        let open = held(r#""owner_kind":"owner-occupied","class":"shopkeepers""#);
        town.replace("holdings", &open, &held(&format!(r#""holder":"{name}""#)));
        let first = r#"{"id":"first-magistrate-household""#;
        let own = format!(r#"{{"id":"{name}","status":"canon","class":"shopkeepers"}}"#);
        town.replace("households", first, &format!("{own}\n{first}"));
        let first = r#"{"id":"first-magistrate""#;
        let head = format!(
            r#"{{"id":"a-head-{number}","status":"canon","household":"{name}","head":true,"sex":"male","occupation":"{occupation}"}}"#
        );
        town.replace("persons", first, &format!("{head}\n{first}"));
    };
    let runs = |town: &Town| {
        let filled = town.fill(1).unwrap();
        home(&filled, operator(&filled, tavern).unwrap())
    };
    assert_eq!(runs(&town), dwelling(1));
    settle(&mut town, 1, "weaver");
    assert_eq!(runs(&town), dwelling(2));

    // It comes after one that runs another tavern already, and runs one if there is no other.
    let line = |number: u32| {
        format!(
            r#"{{"id":"south-west-3-establishment-{number}","status":"canon","kind":"tavern","structure":"south-west-3-building","tenure":"dwelling-lease","owner_kind":"owner-occupied"}}"#
        )
    };
    let two = format!("{}\n{}", line(1), line(2));
    town.replace("establishments", &line(1), &two);
    let filled = town.fill(1).unwrap();
    let second = operator(&filled, "south-west-3-establishment-2");
    assert_eq!(home(&filled, second.unwrap()), dwelling(2));
    settle(&mut town, 2, "weaver");
    assert_eq!(runs(&town), dwelling(1));

    // One whose head keeps a tavern already has no other trade.
    let mut town = town_with_two_shopkeepers();
    settle(&mut town, 1, "tavern-keeper");
    assert_eq!(runs(&town), dwelling(1));
}

#[test]
fn an_establishment_where_nobody_lives_is_run_from_the_lot_or_by_its_holder() {
    // A warehouse stands behind the dwellings, on a lot that a landlord lets.
    let behind = |kind: &str, tenure: &str, closed: &[Id]| {
        let mut town = Town::named("imperial-rome");
        change(&mut town.ruleset.mechanisms.society.statuses, |status| {
            status.occupations = Some(Access::Closed(closed.to_vec()));
        });
        let on = |lot: &str| {
            format!(r#""id":"forum-west-11-building","status":"canon","parcel":"{lot}""#)
        };
        town.replace("structures", &on("forum-west-11"), &on("south-west-3"));
        let shop = |kind: &str, building: &str, tenure: &str| {
            format!(r#""kind":"{kind}","structure":"{building}","tenure":"{tenure}""#)
        };
        let old = shop("tavern", "south-west-3-building", "dwelling-lease");
        town.replace(
            "establishments",
            &old,
            &shop(kind, "forum-west-11-building", tenure),
        );
        town.fill(1).unwrap()
    };
    let establishment = "south-west-3-establishment-1";
    let filled = behind("tavern", "dwelling-lease", &[]);
    let resident = operator(&filled, establishment).unwrap();
    assert_eq!(home(&filled, resident), "south-west-3-building-dwelling-1");

    let filled = behind("grain-shop", "urban-ownership", &[]);
    let holdings = filled.populated.holdings.holdings().table();
    let mut rows = holdings.iter().filter_map(|row| holdings.get(row));
    let lot = rows.find(|row| {
        let feature = row
            .feature
            .and_then(|feature| filled.layers.holdings.id(feature));
        feature == Some(&id("south-west-3-holding"))
    });
    let landlord = operator(&filled, establishment).unwrap();
    assert_eq!(lot.unwrap().holder, Some(Holder::Household(landlord)));
    assert!(!home(&filled, landlord).starts_with("south-west-3-"));
    // The landlord must be free to follow the trade as well.
    let filled = behind("grain-shop", "urban-ownership", &[id("merchant")]);
    assert_eq!(operator(&filled, establishment), None);
}

#[test]
fn an_establishment_that_no_household_of_its_building_can_run_has_no_operator() {
    let bakery = "water-middle-8-establishment-1";
    let mut town = Town::named("high-medieval-france");
    let filled = town.fill(1).unwrap();
    let household = operator(&filled, bakery).unwrap();
    let head = |filled: &Filled| people(&town, &filled.populated, household)[0].1.clone();
    assert_eq!(head(&filled).as_deref(), Some("baker"));
    assert_eq!(openings(&filled, bakery), []);
    let bakers = |filled: &Filled| {
        let mut counts = filled.populated.occupations.iter();
        let count = counts.find(|count| count.occupation == id("baker"));
        count.unwrap().heads
    };
    let before = bakers(&filled);

    // On the open ground of the same lot, the same household runs it.
    let mut outside = Town::named("high-medieval-france");
    let (within, on) = (
        r#""structure":"water-middle-8-building","tenure""#,
        r#""parcel":"water-middle-8","tenure""#,
    );
    outside.replace("establishments", within, on);
    let filled = outside.fill(1).unwrap();
    assert_eq!(operator(&filled, bakery), Some(household));

    // The artisan there holds the lot as a burgage. The post is as open as an actor's.
    let on = |tenure: &str| format!(r#""structure":"water-middle-8-building","tenure":"{tenure}""#);
    town.replace("establishments", &on("burgage"), &on("censive"));
    let filled = town.fill(1).unwrap();
    assert_eq!(operator(&filled, bakery), None);
    assert_eq!(openings(&filled, bakery), [(0, 1)]);
    // The shares are of all the artisans, so the town has as many bakers.
    assert_eq!(bakers(&filled), before);
}

/// A household of a class of the town's ruleset, whose people are given by their relation to the
/// head, their sex, their age and their occupation, with the first bond keeping its dependants.
fn household(
    town: &Town,
    population: &mut Population,
    given: &[(Relation, Sex, i32, Option<&str>)],
) -> (Handle<Household>, Vec<PersonId>) {
    let household = population.add_household(Standing::Ordinary {
        class: 2,
        grade: None,
    });
    let add = |&(relation, sex, age, occupation): &(_, _, i32, Option<&str>)| {
        let occupation = occupation.map(|name| occupation_at(&town.ruleset, &id(name)).unwrap());
        let person = PersonRow {
            born: -(age * 1461 / 4) - 100,
            sex,
            relation,
            statuses: [0; MAX_DIMENSIONS],
            occupation,
            kept_by: None,
        };
        population.add_person(household, person).unwrap()
    };
    let people = given.iter().map(add).collect();
    (household, people)
}

/// Establishments of the kinds given, each with the household that runs it, if one does.
fn establishments_of<'a>(
    town: &Town,
    kinds: impl Iterator<Item = (&'a str, Option<Handle<Household>>)>,
) -> Establishments {
    let layers = town.layers();
    let (_, structure) = layers.physical.structures.index().iter().next().unwrap();
    let declared = &town.ruleset.mechanisms.work.establishments;
    let mut establishments = Establishments::default();
    for (kind, operator) in kinds {
        establishments.add(EstablishmentRow {
            feature: None,
            kind: position(declared, "kind of establishment", &id(kind)).unwrap(),
            premises: Premises::Structure(structure),
            operator: operator.map(Holder::Household),
        });
    }
    establishments
}

/// The post and the number of positions of each opening.
fn left(openings: &[Opening]) -> Vec<(u8, u32)> {
    let openings = openings.iter();
    openings
        .map(|opening| (opening.post, opening.positions))
        .collect()
}

/// The occupation of each person, after the posts of establishments of the kinds given, which the
/// household runs, are filled from it, and the positions that are left.
fn filled_from(
    town: &Town,
    kinds: &[&str],
    given: &[(Relation, Sex, i32, Option<&str>)],
) -> (Vec<Option<String>>, Vec<(u8, u32)>) {
    let mut population = Population::default();
    let (household, people) = household(town, &mut population, given);
    let establishments = establishments_of(town, kinds.iter().map(|&kind| (kind, Some(household))));
    let rules = Rules::read(&town.ruleset);
    let mut jobs = Jobs::default();
    let openings = posts(&rules, &establishments, &mut population, &mut jobs).unwrap();
    let occupations = &town.ruleset.mechanisms.work.occupations;
    let occupation = |person: PersonId| {
        let occupation = population.person(person).unwrap().occupation?;
        Some(name_at(occupations, occupation.get()))
    };
    let occupations = people.into_iter().map(occupation).collect();
    (occupations, left(&openings))
}

/// The place of an establishment in a list, and the name of the term on which it hires somebody.
type Hired = (usize, String);

/// The place of the establishment among those given at which each head works, with the name of the
/// term, after the heads of households of the classes given are hired, and the positions that are
/// left. Each establishment is run by an institutional household with nobody in it, or by nobody.
/// The households are at `home-0`, `home-1` and so on.
fn hired_from(
    town: &Town,
    kinds: &[(&str, bool)],
    given: &[(u8, Sex, i32, Option<&str>)],
) -> (Vec<Option<Hired>>, Vec<(u8, u32)>) {
    let mut population = Population::default();
    let mut households = Vec::new();
    let mut heads = Vec::new();
    let keys: Vec<_> = (0..given.len()).map(home_key).collect();
    let mut planned = Vec::new();
    for (key, &(class, sex, age, occupation)) in keys.iter().zip(given) {
        let head = (Relation::Head, sex, age, occupation);
        let (household, people) = household(town, &mut population, &[head]);
        households.push(household);
        heads.push(people[0]);
        planned.push(Planned {
            key,
            authored: None,
            home: None,
            options: Options::Classes(vec![class]),
        });
    }
    let institution = population.add_household(Standing::Institution { kind: 0 });
    let kinds = kinds.iter();
    let kinds = kinds.map(|&(kind, is_run)| (kind, is_run.then_some(institution)));
    let establishments = establishments_of(town, kinds);
    let rules = Rules::read(&town.ruleset);
    let mut jobs = Jobs::default();
    let mut openings = posts(&rules, &establishments, &mut population, &mut jobs).unwrap();
    let layers = town.layers();
    let hiring = Heads {
        start: town.start(&layers, 1),
        rules,
        planned: &planned,
        households: &households,
        operators: BTreeSet::new(),
    };
    hire(
        &hiring,
        &establishments,
        &mut openings,
        &mut population,
        &mut jobs,
    )
    .unwrap();
    let mechanisms = &town.ruleset.mechanisms;
    let work = |person| {
        let establishment = jobs.workplace(person)?;
        let mut there = jobs.at(establishment);
        let job = there.find(|job| job.person == person).unwrap();
        let term = job.term.unwrap().get() - mechanisms.society.bonds.len();
        let term = name_at(&mechanisms.work.terms_of_hire, term);
        Some((establishment.slot(), term))
    };
    (heads.into_iter().map(work).collect(), left(&openings))
}

/// The key of the household that [`hired_from`] makes at `place`.
fn home_key(place: usize) -> Id {
    id(&format!("home-{place}"))
}

#[test]
fn positions_filled_by_hire_go_by_lot() {
    let town = Town::named("imperial-rome");
    let shopkeeper = (2, Sex::Male, 40, None);
    let bakeries = [("bakery", true), ("bakery", true)];
    let (hired, open) = hired_from(&town, &bakeries, &[shopkeeper; 5]);
    let keys: Vec<_> = (0..5).map(home_key).collect();
    let turns = turns(Seed(1), HIRE_LOT, keys.iter());
    let places: Vec<_> = turns
        .into_iter()
        .map(|head| hired[head].as_ref().map(|(place, _)| *place))
        .collect();
    assert_eq!(places, [Some(0), Some(0), Some(1), Some(1), None]);
    assert_eq!(open, []);

    // One who is out of luck in the first trade has another that nobody better placed takes.
    let two = [("bakery", true), ("bank", true)];
    let (hired, open) = hired_from(&town, &two, &[shopkeeper; 3]);
    let count = |place| {
        let there = hired.iter().flatten();
        there.filter(|(at, _)| *at == place).count()
    };
    assert_eq!([count(0), count(1)], [2, 1]);
    // A banker is not hired.
    assert_eq!(open, [(0, 1)]);
}

#[test]
fn the_heads_who_are_hired_live_by_the_trade_and_have_no_other_work() {
    use Sex::{Female, Male};
    let mut town = Town::named("imperial-rome");
    let heads = [
        (2, Male, 40, None),
        (2, Female, 40, None),
        (2, Male, 40, Some("baker")),
        (2, Male, 40, Some("weaver")),
        // Bakers are neither smallholders nor labourers, and one of 12 has no work.
        (3, Male, 40, None),
        (4, Male, 40, None),
        (2, Male, 12, None),
    ];
    let hired = |town: &Town| {
        let two = [("bakery", true), ("bakery", true)];
        let (hired, open) = hired_from(town, &two, &heads);
        let hired: Vec<_> = hired.iter().map(Option::is_some).collect();
        let open: u32 = open.iter().map(|(_, positions)| positions).sum();
        (hired, open)
    };
    let (no, yes) = (false, true);
    assert_eq!(hired(&town), (vec![yes, yes, yes, no, no, no, no], 1));
    only_for(&mut town, "baker", "woman");
    // One who has the occupation already is held to the same rule.
    assert_eq!(hired(&town), (vec![no, yes, no, no, no, no, no], 3));

    // The test that names the trade asks for a status that nobody here has.
    let mut town = Town::named("imperial-rome");
    change(&mut town.ruleset.mechanisms.society.classes, |class| {
        for test in &mut class.tests {
            if test.occupations.contains(&id("baker")) {
                test.statuses = vec![id("slave")];
            }
        }
    });
    assert_eq!(hired(&town), (vec![no; 7], 4));
}

#[test]
fn a_post_is_filled_by_hire_where_no_source_but_the_household_comes_before() {
    use Source::{Hire, Household, Owed};
    let town = Town::named("imperial-rome");
    let heads = [(2, Sex::Male, 40, None); 3];
    let hired = |town: &Town, kind: &str, is_run: bool| {
        let (hired, open) = hired_from(town, &[(kind, is_run)], &heads);
        (hired.into_iter().flatten().count(), open)
    };
    assert_eq!(hired(&town, "bakery", true), (2, vec![]));
    // Nobody is there to hire them.
    assert_eq!(hired(&town, "bakery", false), (0, vec![(0, 2)]));
    // The members of an institution come before the clerks who are hired.
    let office = vec![(0, 40), (1, 10)];
    assert_eq!(hired(&town, "grain-office", true), (0, office));

    let with_sources = |sources: &[Source]| {
        let mut town = Town::named("imperial-rome");
        let kinds = &mut town.ruleset.mechanisms.work.establishments;
        change(kinds, |kind| kind.posts[0].sources = sources.to_vec());
        hired(&town, "bakery", true)
    };
    assert_eq!(with_sources(&[Hire, Household]), (2, vec![]));
    assert_eq!(with_sources(&[Household, Hire, Owed]), (2, vec![]));
    assert_eq!(with_sources(&[Household, Owed, Hire]), (0, vec![(0, 2)]));
}

#[test]
fn a_head_is_hired_on_the_first_term_by_which_they_stay_at_home_and_take_no_status() {
    let mut town = Town::named("imperial-rome");
    let heads = [(2, Sex::Male, 40, None)];
    let term = |town: &Town| {
        let (hired, _) = hired_from(town, &[("weaving-shop", true)], &heads);
        hired[0].as_ref().map(|(_, term)| term.clone())
    };
    // An apprentice weaver, whose term is listed first, lives with the master.
    assert_eq!(term(&town).as_deref(), Some("weaver-by-day"));
    let terms = &mut town.ruleset.mechanisms.work.terms_of_hire;
    change(terms, |term| term.keep = Some(Keep::Table));
    assert_eq!(term(&town).as_deref(), Some("weaver-apprenticeship"));
    // A term that gives the worker a status is passed over too, and so may be all there are.
    let with_status = |town: &mut Town, given: &[&str]| {
        let terms = &mut town.ruleset.mechanisms.work.terms_of_hire;
        change(terms, |term| {
            let gives = given.contains(&term.id.as_str());
            term.status = gives.then(|| id("freedman"));
        });
    };
    with_status(&mut town, &["weaver-apprenticeship"]);
    assert_eq!(term(&town).as_deref(), Some("weaver-by-day"));
    with_status(&mut town, &["weaver-apprenticeship", "weaver-by-day"]);
    assert_eq!(term(&town), None);
    with_status(&mut town, &[]);
    let terms = &mut town.ruleset.mechanisms.work.terms_of_hire;
    change(terms, |term| term.keep = Some(Keep::Resident));
    assert_eq!(term(&town), None);
}

#[test]
fn more_positions_than_a_number_holds_are_left_open() {
    let mut town = Town::named("imperial-rome");
    let kinds = &mut town.ruleset.mechanisms.work.establishments;
    let all = u32::MAX;
    change(kinds, |kind| {
        kind.posts[0].number = PostNumber::Fixed {
            count: Number::new(all),
        };
    });
    let bakeries = [("bakery", true), ("bakery", true)];
    let (hired, open) = hired_from(&town, &bakeries, &[(2, Sex::Male, 40, None); 3]);
    assert!(hired.iter().flatten().all(|(place, _)| *place == 0));
    assert_eq!(open, [(0, all - 3), (0, all)]);
}

#[test]
fn a_household_fills_the_posts_of_its_establishments_in_order() {
    use Relation::{Child, Dependant, Head, Kin, Spouse};
    use Sex::{Female, Male};
    let family = [
        (Head, Male, 40, None),
        (Spouse, Female, 38, None),
        (Child, Male, 20, None),
        (Child, Female, 12, None),
        (Kin, Female, 60, None),
        (Dependant, Male, 30, None),
        (Dependant, Male, 30, Some("servant")),
        (Dependant, Male, 30, Some("clerk")),
    ];
    let mut town = Town::named("imperial-rome");
    let posts = |town: &Town, kinds: &[&str]| {
        let (occupations, openings) = filled_from(town, kinds, &family);
        let occupations = occupations.into_iter();
        let occupations: Vec<_> = occupations.map(Option::unwrap_or_default).collect();
        (occupations.join(" "), openings)
    };
    // A dependant with a term of hire or an occupation keeps to it, and a child of 12 has no work.
    let (occupations, left) = posts(&town, &["bakery"]);
    assert_eq!(occupations, "baker     baker servant clerk");
    assert_eq!(left, []);
    let (occupations, left) = posts(&town, &["builders-yard"]);
    let yard = "building-contractor builder builder  builder builder servant clerk";
    assert_eq!(occupations, yard);
    assert_eq!(left, [(1, 6)]);
    let (occupations, left) = posts(&town, &["bank"]);
    assert_eq!(occupations, "banker      servant clerk");
    assert_eq!(left, []);

    // Nobody is in two places. The wife is the last to be asked.
    let shops = ["tavern", "tavern", "tavern", "tavern"];
    let (occupations, left) = posts(&town, &shops);
    let keepers = "tavern-keeper  tavern-keeper  tavern-keeper tavern-keeper servant clerk";
    assert_eq!(occupations, keepers);
    assert_eq!(left, []);

    // The household is no source of the posts of a grain office, which are left.
    let (occupations, left) = posts(&town, &["grain-office"]);
    assert_eq!(occupations, "      servant clerk");
    assert_eq!(left, [(0, 40), (1, 10)]);

    // Neither is a post filled for which hire comes before the household.
    let mut hiring = Town::named("imperial-rome");
    let kinds = &mut hiring.ruleset.mechanisms.work.establishments;
    change(kinds, |kind| kind.posts[0].sources.reverse());
    let (occupations, left) = posts(&hiring, &["bakery"]);
    assert_eq!(occupations, "      servant clerk");
    assert_eq!(left, [(0, 2)]);

    // The most positions that a ruleset can give.
    let most = |post: &mut tenure_core::ruleset::work::Post| {
        post.number = PostNumber::Fixed {
            count: Number::new(u32::MAX),
        };
    };
    let kinds = &mut town.ruleset.mechanisms.work.establishments;
    change(kinds, |kind| kind.posts.iter_mut().for_each(most));
    let (_, left) = posts(&town, &["builders-yard", "grain-office"]);
    let all = u32::MAX;
    assert_eq!(left, [(0, all - 5), (1, all), (0, all), (1, all)]);
}

#[test]
fn a_head_who_may_not_fill_the_first_post_leaves_it_to_another() {
    use Relation::{Child, Head};
    use Sex::{Female, Male};
    // Only men are bankers. The widow does not become the clerk of her own bank.
    let town = Town::named("imperial-rome");
    let widow = (Head, Female, 45, None);
    let (occupations, left) = filled_from(&town, &["bank"], &[widow, (Child, Male, 20, None)]);
    assert_eq!(occupations, [None, Some("banker".to_owned())]);
    assert_eq!(left, [(1, 1)]);
    let (occupations, left) = filled_from(&town, &["bank"], &[widow]);
    assert_eq!(occupations, [None]);
    assert_eq!(left, [(0, 1), (1, 1)]);
    // She does carry on a craft.
    let (occupations, _) = filled_from(&town, &["smithy"], &[widow]);
    assert_eq!(occupations, [Some("smith".to_owned())]);

    // The head of the town's bank is one or the other, and may not be a banker if the other sex
    // is alone in following it. The household still runs the bank, and its head has no share.
    let mut town = Town::named("imperial-rome");
    let bank = "south-east-4-establishment-1";
    let household = operator(&town.fill(1).unwrap(), bank).unwrap();
    let head = people(&town, &town.fill(1).unwrap().populated, household);
    let others = match head[0].0.sex {
        Female => "man",
        Male => "woman",
    };
    only_for(&mut town, "banker", others);
    let filled = town.fill(1).unwrap();
    assert_eq!(operator(&filled, bank), Some(household));
    assert_eq!(people(&town, &filled.populated, household)[0].1, None);
}

/// Checks that burgesses alone follow the occupations `kept` in the French town, as the head of a
/// household does who runs an open bakery or tavern, and that somebody does and somebody is barred.
fn check_burgesses_alone_follow(mut town: Town, kept: &[Id]) {
    // About one adult in three is a burgess.
    for prior in &mut town.ruleset.mechanisms.generation.priors {
        if let Some(people) = &mut prior.people {
            change(&mut people.statuses, |status| {
                (status.range.least, status.range.most) = (Number::new(250), Number::new(250));
            });
        }
    }
    let kinds = &town.ruleset.mechanisms.work.establishments;
    let mut run = 0;
    let mut left = 0;
    for seed in 1..=4 {
        let filled = town.fill(seed).unwrap();
        let Filled { layers, populated } = &filled;
        let mut followers = 0;
        let table = populated.population.households().table();
        for household in table.iter() {
            for (person, occupation) in people(&town, populated, household) {
                if occupation.is_some_and(|name| kept.contains(&id(&name))) {
                    assert_eq!(person.statuses[2], 1);
                    followers += 1;
                }
            }
        }
        // The shares are filled from those who may follow them.
        assert!(followers > 0);
        // The document has each of the open bakeries and taverns run on the tenure of its lot.
        let holdings = populated.holdings.holdings().table();
        let burgess_holds = |structure| {
            let (_, building) = layers.physical.structures.get(structure).unwrap();
            let mut holdings = holdings.iter().filter_map(|row| holdings.get(row));
            let lot = holdings.find(|row| row.object == Object::Parcel(building.parcel));
            let Some(Holder::Household(household)) = lot.unwrap().holder else {
                panic!("a household holds the lot");
            };
            people(&town, populated, household)[0].0.statuses[2] == 1
        };
        let rows = populated.establishments.establishments().table();
        for row in rows.iter().filter_map(|row| rows.get(row)) {
            let (_, given) = layers.establishments.get(row.feature.unwrap()).unwrap();
            let kind = kinds.iter().nth(row.kind.into()).unwrap();
            let Premises::Structure(structure) = row.premises else {
                continue;
            };
            if matches!(given.operator, Operator::Open(_))
                && kept.contains(&kind.posts[0].occupation)
            {
                assert_eq!(row.operator.is_some(), burgess_holds(structure));
                match row.operator {
                    Some(_) => run += 1,
                    None => left += 1,
                }
            }
        }
    }
    assert!(run > 0 && left > 0, "{run} {left}");
}

/// The trades of an open bakery and an open tavern.
fn food_trades() -> [Id; 2] {
    [id("baker"), id("tavern-keeper")]
}

#[test]
fn a_status_that_closes_an_occupation_keeps_a_head_from_it() {
    let mut town = Town::named("high-medieval-france");
    // Those who are not burgesses are inhabitants, the default.
    change(&mut town.ruleset.mechanisms.society.statuses, |status| {
        if status.id == id("inhabitant") {
            status.occupations = Some(Access::Closed(food_trades().to_vec()));
        }
    });
    check_burgesses_alone_follow(town, &food_trades());
}

#[test]
fn a_test_of_the_class_admits_a_head_by_the_statuses_that_the_head_holds() {
    let mut town = Town::named("high-medieval-france");
    // An artisan of one of these trades is a burgess, and one of another trade need not be.
    change(&mut town.ruleset.mechanisms.society.classes, |class| {
        for test in &mut class.tests {
            if food_trades()
                .iter()
                .any(|trade| test.occupations.contains(trade))
            {
                test.statuses = vec![id("burgess")];
            }
        }
    });
    check_burgesses_alone_follow(town, &food_trades());
}

#[test]
fn a_town_that_a_run_has_no_room_or_no_name_for_is_refused() {
    let error = |change: &dyn Fn(&mut Town)| {
        let mut town = Town::named("imperial-rome");
        change(&mut town);
        town.fill(1).err()
    };
    let occupations = |count| {
        error(&move |town| {
            let occupations = &mut town.ruleset.mechanisms.work.occupations;
            pad(occupations, count, |occupation, id| occupation.id = id);
        })
    };
    let too_many = |what, most| Some(PopulateError::TooMany { what, most });
    assert_eq!(occupations(255), None);
    assert_eq!(occupations(256), too_many("occupations", 255));

    // There is one bond.
    let terms = |count| {
        error(&move |town| {
            let terms = &mut town.ruleset.mechanisms.work.terms_of_hire;
            pad(terms, count, |term, id| term.id = id);
        })
    };
    assert_eq!(terms(254), None);
    let refused = terms(255);
    assert_eq!(refused, too_many("bonds and terms of hire", 255));
    let text = refused.unwrap().to_string();
    assert!(text.contains("more than 255 bonds and terms"), "{text}");

    let posts = |count| {
        error(&move |town| {
            let kinds = &mut town.ruleset.mechanisms.work.establishments;
            change(kinds, |kind| {
                // Every kind is checked, and the town has no establishment of this one.
                if kind.id == id("grain-office") {
                    let post = kind.posts[0].clone();
                    kind.posts.resize(count, post);
                }
            });
        })
    };
    assert_eq!(posts(MOST_POSITIONS), None);
    let what = "posts in a kind of establishment";
    assert_eq!(posts(MOST_POSITIONS + 1), too_many(what, MOST_POSITIONS));

    let kinds = |count| {
        error(&move |town| {
            let kinds = &mut town.ruleset.mechanisms.work.establishments;
            pad(kinds, count, |kind, id| kind.id = id);
        })
    };
    assert_eq!(kinds(MOST_POSITIONS), None);
    let what = "kinds of establishment";
    assert_eq!(kinds(MOST_POSITIONS + 1), too_many(what, MOST_POSITIONS));

    let undeclared = |what, name| Some(PopulateError::Undeclared { what, id: id(name) });
    let given = |layer, old, new| error(&move |town| town.replace(layer, old, new));
    let (bank, mint) = (r#""kind":"bank""#, r#""kind":"mint""#);
    let refused = given("establishments", bank, mint);
    assert_eq!(refused, undeclared("kind of establishment", "mint"));
    let (merchant, moneyer) = (r#""occupation":"merchant""#, r#""occupation":"moneyer""#);
    let refused = given("persons", merchant, moneyer);
    assert_eq!(refused, undeclared("occupation", "moneyer"));
    let (lease, loan) = (r#""tenure":"dwelling-lease""#, r#""tenure":"loan""#);
    let refused = given("establishments", lease, loan);
    assert_eq!(refused, undeclared("tenure", "loan"));
    let (owner, guest) = ("owner-occupied", "guest");
    let refused = given("establishments", owner, guest);
    assert_eq!(refused, undeclared("kind of owner", "guest"));
}

#[test]
fn every_value_of_an_establishment_counts_in_the_digest() {
    let filled = Town::named("high-medieval-france").fill(1).unwrap();
    let Filled { layers, populated } = &filled;
    let (population, actors) = (&populated.population, &populated.actors);
    let mut structures = layers.physical.structures.index().iter();
    let structures = [(); 2].map(|()| Premises::Structure(structures.next().unwrap().1));
    let mut parcels = layers.physical.cadastre.parcels.index().iter();
    let parcels = [(); 2].map(|()| Premises::Parcel(parcels.next().unwrap().1));
    let mut features = layers.establishments.index().iter();
    let features = [(); 2].map(|()| features.next().map(|(_, feature)| feature));
    let mut households = population.households().table().iter();
    let mut actors_there = actors.actors().table().iter();
    let operators = [
        Holder::Household(households.next().unwrap()),
        Holder::Household(households.next().unwrap()),
        Holder::Actor(actors_there.next().unwrap()),
        Holder::Actor(actors_there.next().unwrap()),
    ];
    let base = EstablishmentRow {
        feature: None,
        kind: 0,
        premises: structures[0],
        operator: None,
    };
    let total = |rows: &[EstablishmentRow]| {
        let mut establishments = Establishments::default();
        for row in rows {
            establishments.add(row.clone());
        }
        let mut digest = Digest::default();
        establishments.add_to_digest(layers, population, actors, &mut digest);
        digest.total()
    };
    assert_eq!(total(&[]), 0);
    let mut rows = vec![base.clone()];
    rows.extend(features.map(|feature| EstablishmentRow { feature, ..base }));
    rows.extend([1, 2].map(|kind| EstablishmentRow { kind, ..base }));
    let premises = [structures[1], parcels[0], parcels[1]];
    rows.extend(premises.map(|premises| EstablishmentRow { premises, ..base }));
    let operators = operators.map(Some);
    rows.extend(operators.map(|operator| EstablishmentRow { operator, ..base }));
    let mut totals: Vec<_> = rows.into_iter().map(|row| total(&[row])).collect();
    totals.push(total(&[base.clone(), base]));
    let different: BTreeSet<_> = totals.iter().collect();
    assert_eq!(different.len(), totals.len());
}

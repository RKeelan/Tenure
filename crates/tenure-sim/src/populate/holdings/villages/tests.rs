use std::collections::BTreeSet;

use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::population::FertilityBand;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::digest::Digest;
use crate::populate::tests::{Filled, Town, id};
use crate::rural::{LandHolder, RuralUnits};

/// Who lives in a rural unit of a filled town.
#[derive(Debug, PartialEq, Eq)]
struct Lives {
    /// The number of households of each class.
    households: BTreeMap<String, u32>,
    people: Vec<People>,
}

impl Lives {
    fn households(&self) -> u32 {
        self.households.values().sum()
    }

    /// The numbers of people of each set, by bond.
    fn numbers(&self) -> Vec<(Option<u8>, u32)> {
        let people = self.people.iter();
        people.map(|set| (set.bond, total(&set.bands))).collect()
    }
}

fn total(bands: &[BandRow]) -> u32 {
    bands.iter().map(|band| band.female + band.male).sum()
}

/// Who lives in each rural unit of a filled town, by the unit's identifier in the document.
fn units(town: &Town, filled: &Filled) -> BTreeMap<String, Lives> {
    let classes: Vec<_> = town.ruleset.mechanisms.society.classes.iter().collect();
    let rural = &filled.populated.rural;
    let lives = |unit| Lives {
        households: rural
            .households_of(unit)
            .map(|row| (classes[usize::from(row.class)].id.to_string(), row.number))
            .collect(),
        people: rural
            .people_of(unit)
            .map(|people| People {
                statuses: people.statuses,
                bond: people.bond,
                bands: rural.bands_of(&people).collect(),
            })
            .collect(),
    };
    let units = rural.units().index().iter();
    units
        .map(|(_, unit)| {
            let feature = rural.units().table().get(unit).unwrap().feature;
            let feature = filled.layers.region.rural_units.id(feature).unwrap();
            (feature.to_string(), lives(unit))
        })
        .collect()
}

/// Who lives in the rural unit `unit` of `town`.
fn in_unit(town: &Town, unit: &str) -> Lives {
    let mut units = units(town, &town.fill(1).unwrap());
    units.remove(unit).unwrap()
}

/// Households by class, for comparing.
fn by_class(households: &[(&str, u32)]) -> BTreeMap<String, u32> {
    let households = households.iter();
    let households = households.map(|&(class, number)| (class.to_owned(), number));
    households.collect()
}

#[test]
fn the_households_and_people_of_each_unit_are_as_many_as_the_document_gives() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let lives = units(&town, &filled);
        let features = &filled.layers.region.rural_units;
        assert_eq!(lives.len(), features.index().iter().count());
        let mut classes: BTreeMap<String, u32> = BTreeMap::new();
        for (name, feature) in features.index().iter() {
            let (_, given) = features.get(feature).unwrap();
            let lives = &lives[name.as_str()];
            assert_eq!(lives.households(), given.households, "{name}");
            // The rulesets give households of 4 to 5 people. The towns have no people of a status.
            let mut numbers = Vec::new();
            if given.households > 0 {
                numbers.push((None, (given.households * 9).div_ceil(2)));
            }
            let bonds = given.people.iter();
            numbers.extend(bonds.map(|people| (Some(0), people.number.get())));
            assert_eq!(lives.numbers(), numbers, "{name}");
            for (class, number) in &lives.households {
                *classes.entry(class.clone()).or_default() += number;
            }
        }
        let expected: &[(&str, u32)] = match checked_in.name {
            "high-medieval-france" => &[
                ("labourers", 60),
                ("smallholders", 144),
                ("substantial-peasants", 36),
            ],
            "high-medieval-france-large" => &[
                ("labourers", 420),
                ("smallholders", 1008),
                ("substantial-peasants", 252),
            ],
            "imperial-rome" => &[("labourers", 30), ("smallholders", 127)],
            "imperial-rome-large" => &[("labourers", 200), ("smallholders", 800)],
            name => panic!("nothing says what households live in the country of `{name}`"),
        };
        assert_eq!(classes, by_class(expected), "{}", checked_in.name);
    }
}

#[test]
fn every_class_that_holds_land_in_a_unit_has_households_there() {
    for checked_in in CHECKED_IN {
        let filled = Town::new(checked_in).fill(1).unwrap();
        let rural = &filled.populated.rural;
        let mut held = 0;
        for (_, unit) in rural.units().index().iter() {
            let classes: BTreeSet<_> = rural.households_of(unit).map(|row| row.class).collect();
            for (_, holding) in rural.holdings_of(unit) {
                if let Some(LandHolder::Class(class)) = holding.holder {
                    assert!(classes.contains(&class), "{}", checked_in.name);
                    held += 1;
                }
            }
        }
        assert!(held > 0);
    }
}

#[test]
fn spare_households_go_to_the_holdings_of_one_kind_of_land_before_they_are_landless() {
    // Twenty households own wheat land and twenty rent some, and all the pasture is owned.
    let town = Town::named("imperial-rome-large");
    let village = in_unit(&town, "east-village-1");
    let expected = by_class(&[("smallholders", 40), ("labourers", 10)]);
    assert_eq!(village.households, expected);

    // Of 30 households, only ten can be the tenants.
    let mut town = Town::named("imperial-rome-large");
    let given = |households: u32| {
        format!(r#""id":"east-village-1","status":"canon","households":{households},"#)
    };
    town.replace("rural-units", &given(50), &given(30));
    let village = in_unit(&town, "east-village-1");
    assert_eq!(village.households, by_class(&[("smallholders", 30)]));
}

/// The French town with so many households in its eastern village, which has 6 holdings of
/// substantial peasants, 24 of smallholders and 10 of labourers.
fn with_households(households: u32) -> Town {
    let given = |households: u32| {
        format!(r#""id":"east-village","status":"canon","households":{households},"#)
    };
    let mut town = Town::named("high-medieval-france");
    town.replace("rural-units", &given(40), &given(households));
    town
}

#[test]
fn a_unit_with_too_few_households_has_some_of_each_class_while_they_last() {
    let village = in_unit(&with_households(10), "east-village");
    let expected = [
        ("substantial-peasants", 2),
        ("smallholders", 5),
        ("labourers", 3),
    ];
    assert_eq!(village.households, by_class(&expected));

    // The labourers have no household, so nobody holds their land.
    let town = with_households(2);
    let filled = town.fill(1).unwrap();
    let village = &units(&town, &filled)["east-village"];
    let expected = [("substantial-peasants", 1), ("smallholders", 1)];
    assert_eq!(village.households, by_class(&expected));
    let rural = &filled.populated.rural;
    let (_, unit) = rural.units().index().iter().next().unwrap();
    let open: Vec<_> = rural
        .holdings_of(unit)
        .filter(|(_, row)| row.holder.is_none())
        .map(|(_, row)| (row.number, row.area))
        .collect();
    assert_eq!(open, [(10, 80_000)]);
}

#[test]
fn nobody_lives_in_a_unit_without_households_or_people() {
    let fields = in_unit(&Town::named("imperial-rome"), "town-fields");
    assert_eq!(fields.households(), 0);
    assert!(fields.people.is_empty());
}

#[test]
fn people_under_a_bond_are_of_any_age_and_have_no_household() {
    let estate = in_unit(&Town::named("imperial-rome"), "hill-estate");
    assert_eq!(estate.households(), 0);
    let [slaves] = &estate.people[..] else {
        panic!("the estate has {:?}", estate.people);
    };
    // A slave is the sixth of the statuses in the first dimension.
    assert_eq!(
        (slaves.statuses, slaves.bond),
        ([5, 0, 0, 0, 0, 0], Some(0))
    );
    assert_eq!(total(&slaves.bands), 22);
    let females: u32 = slaves.bands.iter().map(|band| band.female).sum();
    assert!((9..=13).contains(&females), "{females}");
    // The first four bands are those of children below 15, who are 33% of the life table.
    let children = total(&slaves.bands[..4]);
    assert!((7..=8).contains(&children), "{children}");
}

/// The French town with people in its own fields, where nobody lives otherwise.
fn with_people(people: &str) -> Town {
    let fields = r#""id":"town-fields","status":"canon","households":0,"#;
    let mut town = Town::named("high-medieval-france");
    town.replace(
        "rural-units",
        fields,
        &format!(r#"{fields}"people":[{people}],"#),
    );
    town
}

#[test]
fn people_of_a_status_form_households_of_the_usual_size() {
    let fields = in_unit(
        &with_people(r#"{"status":"unfree","number":90}"#),
        "town-fields",
    );
    let expected = [("substantial-peasants", 5), ("smallholders", 15)];
    assert_eq!(fields.households, by_class(&expected));
    assert_eq!(fields.numbers(), [(None, 90)]);
    assert_eq!(fields.people[0].statuses, [1, 0, 0, 0, 0, 0]);

    // A single person is a household.
    let fields = in_unit(
        &with_people(r#"{"status":"unfree","number":1}"#),
        "town-fields",
    );
    assert_eq!(fields.households, by_class(&[("substantial-peasants", 1)]));
    assert_eq!(fields.numbers(), [(None, 1)]);
}

#[test]
fn people_of_the_default_status_are_counted_with_those_of_the_households() {
    let village = r#""id":"east-village","status":"canon","households":40,"#;
    let people = |people: &str| {
        let mut town = Town::named("high-medieval-france");
        town.replace(
            "rural-units",
            village,
            &format!(r#"{village}"people":[{people}],"#),
        );
        in_unit(&town, "east-village")
    };
    let free = people(r#"{"status":"free","number":10}"#);
    assert_eq!((free.households(), free.numbers()), (42, vec![(None, 190)]));

    // Other people leave the draw for those of the households as it was.
    let unfree = people(r#"{"status":"unfree","number":10}"#);
    assert_eq!(unfree.numbers(), [(None, 180), (None, 10)]);
    let alone = in_unit(&Town::named("high-medieval-france"), "east-village");
    assert_eq!(unfree.people[0], alone.people[0]);
}

#[test]
fn every_band_of_age_has_its_share_of_the_people_to_within_one() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let villages = Villages::read(town.start(&layers, 1)).unwrap();
    let line: u64 = villages.living.iter().flatten().sum();
    for number in [0, 1, 7, 225, 100_000] {
        let mut counts = vec![0_u64; 2 * villages.living.len()];
        let draws = 1000;
        for key in 0..draws {
            let bands = villages.bands(number, key);
            assert_eq!(total(&bands), number);
            let parts = bands.iter().flat_map(|band| [band.female, band.male]);
            for ((part, living), count) in
                parts.zip(villages.living.iter().flatten()).zip(&mut counts)
            {
                let share = living * u64::from(number);
                let (least, most) = (share / line, share.div_ceil(line));
                assert!((least..=most).contains(&u64::from(part)), "{part}");
                *count += u64::from(part);
            }
        }
        // Over many draws, the counts come to the shares: their means are within 0.06 of them.
        for (living, count) in villages.living.iter().flatten().zip(counts) {
            let share = living * u64::from(number) * draws / line;
            assert!(count.abs_diff(share) <= 60, "{count} for {share}");
        }
    }
}

#[test]
fn the_landless_are_of_the_last_class_that_an_occupation_alone_makes() {
    let class = |change: &dyn Fn(&mut Vec<Class>)| {
        let town = Town::named("high-medieval-france");
        let mut society = town.ruleset.mechanisms.society.clone();
        let mut classes: Vec<_> = society.classes.iter().cloned().collect();
        change(&mut classes);
        society.classes = Declarations::new(classes).unwrap();
        let at = usize::from(landless(&society));
        society.classes.iter().nth(at).unwrap().id.to_string()
    };
    assert_eq!(class(&|_| {}), "labourers");
    // Nobody with the default statuses is of a class for nobles.
    let nobles = |classes: &mut Vec<Class>| {
        let labourers = classes.iter_mut().find(|class| class.id == id("labourers"));
        labourers.unwrap().statuses = vec![id("noble")];
    };
    assert_eq!(class(&nobles), "artisans");
    let without_occupations = |classes: &mut Vec<Class>| {
        for class in classes {
            class.tests.retain(|test| test.occupations.is_empty());
        }
    };
    assert_eq!(class(&without_occupations), "destitute");
}

#[test]
fn a_size_of_household_is_needed_only_where_households_live_in_the_country() {
    let without_size = || {
        let mut town = Town::named("imperial-rome");
        for prior in &mut town.ruleset.mechanisms.generation.priors {
            if let Some(people) = &mut prior.people {
                people.household_size = None;
            }
        }
        town
    };
    let error = without_size().fill(1).err().unwrap();
    assert_eq!(error, PopulateError::NoHouseholdSize);
    assert!(error.to_string().contains("no size of household"));

    let mut town = without_size();
    for households in [7, 40, 50, 60] {
        let given = format!(r#""households":{households},"#);
        town.replace("rural-units", &given, r#""households":0,"#);
    }
    assert_eq!(in_unit(&town, "hill-estate").numbers(), [(Some(0), 22)]);
}

/// The French town, with households of `size` people at the least and at the most, and with
/// households and people of a status in the fields around it, where nobody lives otherwise.
fn with_many(size: u32, households: u32, unfree: u32) -> Town {
    let fields = |rest: &str| format!(r#""id":"town-fields","status":"canon",{rest}"#);
    let people = match unfree {
        0 => String::new(),
        _ => format!(r#""people":[{{"status":"unfree","number":{unfree}}}],"#),
    };
    let mut town = Town::named("high-medieval-france");
    town.replace(
        "rural-units",
        &fields(r#""households":0,"#),
        &fields(&format!(r#""households":{households},{people}"#)),
    );
    for prior in &mut town.ruleset.mechanisms.generation.priors {
        let people = prior.people.as_mut();
        if let Some(own) = people.and_then(|people| people.household_size.as_mut()) {
            (own.least, own.most) = (size.into(), size.into());
        }
    }
    town
}

#[test]
fn a_unit_with_more_households_or_people_than_a_run_has_room_for_is_refused() {
    let refused = |size, households, unfree| {
        let error = with_many(size, households, unfree).fill(1).err()?;
        let PopulateError::TooManyInUnit { what, unit } = &error else {
            panic!("the town is refused for another reason: {error}");
        };
        assert_eq!(unit, &id("town-fields"));
        let expected = format!("`town-fields` has more than 4294967295 {what}");
        assert!(error.to_string().contains(&expected), "{error}");
        Some(*what)
    };
    // Every person of a status is a household here, and there is room for the last of them.
    assert_eq!(refused(1, u32::MAX - 5, 5), None);
    assert_eq!(refused(1, u32::MAX - 5, 6), Some("households"));
    assert_eq!(refused(1, u32::MAX, 1), Some("households"));

    // Five times the first of these numbers is the most that there is room for.
    assert_eq!(refused(5, 858_993_459, 0), None);
    assert_eq!(refused(5, 858_993_460, 0), Some("people"));

    // The people of a status have room alone, and so do those of the households.
    assert_eq!(refused(5, 0, 1), None);
    assert_eq!(refused(5, 858_993_459, 1), Some("people"));
}

#[test]
fn the_largest_numbers_that_a_document_and_a_ruleset_can_give_are_counted() {
    let count = |households, unfree| {
        let town = with_many(u32::MAX, households, unfree);
        let layers = town.layers();
        let villages = Villages::read(town.start(&layers, 1)).unwrap();
        let features = &layers.region.rural_units;
        let mut units = features.index().iter();
        let fields = units.find(|(name, _)| name.as_str() == "town-fields");
        let (name, feature) = fields.unwrap();
        let (_, row) = features.get(feature).unwrap();
        let count = villages.count(name, &row);
        count.map(|count| (count.households, count.in_households))
    };
    let refused = |what| {
        let unit = id("town-fields");
        Err(PopulateError::TooManyInUnit { what, unit })
    };
    assert_eq!(count(1, 0), Ok((1, u32::MAX)));
    assert_eq!(count(0, u32::MAX), Ok((1, 0)));
    assert_eq!(count(u32::MAX, 0), refused("people"));
    assert_eq!(count(u32::MAX, u32::MAX), refused("households"));
}

#[test]
fn a_ruleset_with_more_bands_of_age_than_a_run_has_room_for_is_refused() {
    let refused = |bands: u32| {
        let mut town = Town::named("high-medieval-france");
        let rates = &mut town.ruleset.mechanisms.population.vital_rates;
        let births = Number::new(100);
        let ages = (0..bands).map(Number::new);
        let births = ages.map(|age| FertilityBand {
            age,
            births: births.clone(),
        });
        rates.fertility.bands = births.collect();
        let layers = town.layers();
        Villages::read(town.start(&layers, 1)).err()
    };
    // No other age in the ruleset is above these.
    assert_eq!(refused(128), None);
    let (what, most) = ("bands of age", 128);
    assert_eq!(refused(129), Some(PopulateError::TooMany { what, most }));
}

#[test]
fn an_undeclared_bond_or_status_is_refused() {
    for (people, what) in [
        (r#"{"bond":"camp","number":3}"#, "bond"),
        (r#"{"status":"camp","number":3}"#, "status of its dimension"),
    ] {
        let error = PopulateError::Undeclared {
            what,
            id: id("camp"),
        };
        assert_eq!(with_people(people).fill(1).err(), Some(error));
    }
}

#[test]
fn every_value_of_those_who_live_in_a_unit_counts_in_the_digest() {
    let filled = Town::named("high-medieval-france").fill(1).unwrap();
    let Filled { layers, populated } = &filled;
    let features = &layers.region.rural_units;
    let (_, feature) = features.index().iter().next().unwrap();
    let digest = |households: &[(u8, u32)], people: &[People]| {
        let mut rural = RuralUnits::default();
        let unit = rural.add(feature, Vec::new());
        let households = households.iter();
        let households = households.map(|&(class, number)| ClassRow { class, number });
        rural.add_households(unit, households.collect());
        for set in people {
            rural.add_people(unit, set.statuses, set.bond, set.bands.clone());
        }
        let mut digest = Digest::default();
        let (population, actors) = (&populated.population, &populated.actors);
        rural.add_to_digest(
            features,
            population,
            actors,
            &populated.holdings,
            &mut digest,
        );
        digest.total()
    };
    let set = |status: u8, bond, bands: &[(u32, u32)]| People {
        statuses: [0, status, 0, 0, 0, 0],
        bond,
        bands: bands
            .iter()
            .map(|&(female, male)| BandRow { female, male })
            .collect(),
    };
    let empty = digest(&[], &[]);
    let totals = [
        empty,
        digest(&[(0, 1)], &[]),
        digest(&[(1, 1)], &[]),
        digest(&[(0, 2)], &[]),
        digest(&[], &[set(0, None, &[(1, 0), (0, 0)])]),
        digest(&[], &[set(0, None, &[(0, 1), (0, 0)])]),
        digest(&[], &[set(0, None, &[(2, 0), (0, 0)])]),
        digest(&[], &[set(0, None, &[(0, 0), (1, 0)])]),
        digest(&[], &[set(1, None, &[(1, 0), (0, 0)])]),
        digest(&[], &[set(0, Some(0), &[(1, 0), (0, 0)])]),
        digest(&[], &[set(0, Some(1), &[(1, 0), (0, 0)])]),
    ];
    assert_eq!(totals.iter().collect::<BTreeSet<_>>().len(), totals.len());
    // A set in which nobody is left is as one that is not there.
    assert_eq!(digest(&[], &[set(0, None, &[(0, 0), (0, 0)])]), empty);
}

#[test]
fn another_seed_or_unit_changes_only_how_the_ages_are_rounded() {
    let town = Town::named("high-medieval-france");
    let first = units(&town, &town.fill(1).unwrap());
    let second = units(&town, &town.fill(2).unwrap());
    assert_ne!(first, second);
    for (name, lives) in &first {
        assert_eq!(lives.households, second[name].households);
        assert_eq!(lives.numbers(), second[name].numbers());
    }
    // These two villages have the same land and as many households.
    let (east, west) = (&first["east-village"], &first["west-village"]);
    assert_eq!(east.households, west.households);
    assert_ne!(east.people, west.people);
}
